# Записи 808001–809000

[По модулям](README.md) · [Предыдущий том](symbols-0808.md) · [Следующий том](symbols-0810.md)

<a id="sym-808001"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 262 · function

```
void SDisplayClusterLightCardOutliner::CreateWorldOutliner()
```

AST · строки 262–358

```
264 Вызывает FillActorList()
266 Объявляет — auto OutlinerFilterPredicate = [this](const AActor* InActor) { return TrackedActors.Contains(InActor); };
271 Объявляет — const FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
273 Если (SceneOutliner.IsValid() && SceneOutlinerSelectionChanged.IsValid())
275   Вызывает SceneOutliner->GetOnItemSelectionChanged().Remove(SceneOutlinerSelectionChanged)
278 Объявляет — FSceneOutlinerInitializationOptions SceneOutlinerOptions;
282 Вызывает SceneOutlinerOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Gutter(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Gutter_Localized()))
286 Вызывает SceneOutlinerOptions.ColumnMap.Add(FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetID(), FSceneOutlinerColumnInfo(FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 1, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShareable(new FDisplayClusterLightCardOutlinerHiddenInGameColumn(InSceneOutliner)); }), true, TOptional<float>(), FDisplayClusterLightCardOutlinerHiddenInGameColumn::GetDisplayText())))
292 Вызывает SceneOutlinerOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
300 Объявляет — const FGetTextForItem InternalNameInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (const AActor* Actor = ActorItem->Actor.Get()) { const FString ClassDisplayName = Actor->GetClass()->GetDisplayNameText().ToString(); if (const ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(Actor)) { const FString LightCardType = LightCardActor->IsLightCardFlag() ? TEXT("Flag") : ClassDisplayName; return LightCardActor->bIsUVLightCard ? FString::Printf(TEXT("UV %s"), *LightCardType) : FString::Printf(TEXT("%s"), *LightCardType); } return ClassDisplayName; } return FString(); } if (Item.IsA<FFolderTreeItem>()) { return LOCTEXT("FolderTypeName", "Folder").ToString(); } if (Item.IsA<FWorldTreeItem>()) { return LOCTEXT("WorldTypeName", "World").ToString(); } return FString(); });
334 Вызывает SceneOutlinerOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 20, FCreateSceneOutlinerColumn::CreateStatic(&FTextInfoColumn::CreateTextInfoColumn, FSceneOutlinerBuiltInColumnTypes::ActorInfo(), InternalNameInfoText, FText::GetEmpty()), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized()))
340 Записывает в SceneOutlinerOptions.ModifyContextMenu значение FSceneOutlinerModifyContextMenu::CreateSP(this, &SDisplayClusterLightCardOutliner::RegisterContextMenu)
341 Записывает в SceneOutlinerOptions.OutlinerIdentifier значение TEXT("LightCardEditorOutliner")
342 Вызывает SceneOutlinerOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(OutlinerFilterPredicate))
344 Объявляет — TWeakPtr<SDisplayClusterLightCardOutliner> WeakPtrThis = SharedThis(this);
345 Объявляет — UWorld* OutlinerWorld = RootActor.IsValid() ? RootActor->GetWorld() : nullptr;
346 Записывает в SceneOutlinerOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([WeakPtrThis, SpecifiedWorld = MakeWeakObjectPtr(OutlinerWorld)](SSceneOutliner* Outliner) { return new FDisplayClusterLightCardOutlinerMode(Outliner, WeakPtrThis, SpecifiedWorld); })
351 Записывает в SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutlinerModule.CreateSceneOutliner(SceneOutlinerOptions))
352 Записывает в SceneOutlinerSelectionChanged значение SceneOutliner->GetOnItemSelectionChanged().AddRaw(this, &SDisplayClusterLightCardOutliner::OnOutlinerSelectionChanged)
354 Операция — ChildSlot [ SceneOutliner.ToSharedRef() ]
```

<a id="sym-808002"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 267 · function

```
SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070102(const AActor* InActor)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [this]
268 Возвращает TrackedActors.Contains(InActor)
```

<a id="sym-808003"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 289 · function

```
SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070202(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 289–289

```
288 Захват лямбды — []
289 Возвращает MakeShareable(new FDisplayClusterLightCardOutlinerHiddenInGameColumn(InSceneOutliner))
```

<a id="sym-808004"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 301 · function

```
FString SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 301–332

```
300 Захват лямбды — []
302 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
304   Если (const AActor* Actor = ActorItem->Actor.Get())
306     Объявляет — const FString ClassDisplayName = Actor->GetClass()->GetDisplayNameText().ToString();
308     Если (const ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(Actor))
310       Объявляет — const FString LightCardType = LightCardActor->IsLightCardFlag() ? TEXT("Flag") : ClassDisplayName;
312       Возвращает LightCardActor->bIsUVLightCard ? FString::Printf(TEXT("UV %s"), *LightCardType) : FString::Printf(TEXT("%s"), *LightCardType)
317     Возвращает ClassDisplayName
320   Возвращает FString()
322 Если (Item.IsA<FFolderTreeItem>())
324   Возвращает LOCTEXT("FolderTypeName", "Folder").ToString()
326 Если (Item.IsA<FWorldTreeItem>())
328   Возвращает LOCTEXT("WorldTypeName", "World").ToString()
331 Возвращает FString()
```

<a id="sym-808005"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 347 · function

```
SDisplayClusterLightCardOutliner::CreateWorldOutliner::__anon04db36070402(SSceneOutliner* Outliner)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [WeakPtrThis, SpecifiedWorld = MakeWeakObjectPtr(OutlinerWorld)]
348 Возвращает new FDisplayClusterLightCardOutlinerMode(Outliner, WeakPtrThis, SpecifiedWorld)
```

<a id="sym-808006"></a>

## SDisplayClusterLightCardOutliner::FillActorList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 360 · function

```
bool SDisplayClusterLightCardOutliner::FillActorList()
```

AST · строки 360–407

```
362 Объявляет — TArray<TSharedPtr<FStageActorTreeItem>> OriginalTree = MoveTemp(StageActorTree);
363 Вызывает StageActorTreeItems.Empty()
365 Если (LightCardEditorPtr.IsValid())
367   Объявляет — TArray<AActor*> ManagedActors = LightCardEditorPtr.Pin()->FindAllManagedActors();
368   Вызывает StageActorTreeItems.Reserve(ManagedActors.Num())
370   Перебор — for (AActor* Actor : ManagedActors)
372     Объявляет — const TSharedPtr<FStageActorTreeItem> TreeItem = MakeShared<FStageActorTreeItem>();
373     Записывает в TreeItem->Actor значение Actor
374     Вызывает StageActorTree.Add(TreeItem)
375     Вызывает StageActorTreeItems.Add(TreeItem)
379 Вызывает TrackedActors.Empty(StageActorTreeItems.Num())
381 Перебор — for (const TSharedPtr<FStageActorTreeItem>& LightCard : StageActorTreeItems)
383   Вызывает TrackedActors.Add(LightCard->Actor.Get(), LightCard)
388 Если (OriginalTree.Num() != StageActorTree.Num())
390   Возвращает true
393 Перебор — for (const TSharedPtr<FStageActorTreeItem>& OriginalTreeItem : OriginalTree)
395   Если (!StageActorTree.ContainsByPredicate([OriginalTreeItem](const TSharedPtr<FStageActorTreeItem>& LightCardTreeItem) { return OriginalTreeItem.IsValid() && LightCardTreeItem.IsValid() && OriginalTreeItem->Actor.Get() == LightCardTreeItem->Actor.Get(); }))
401     Возвращает true
406 Возвращает false
```

<a id="sym-808007"></a>

## SDisplayClusterLightCardOutliner::FillActorList::__anon04db36070502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 396 · function

```
SDisplayClusterLightCardOutliner::FillActorList::__anon04db36070502(const TSharedPtr<FStageActorTreeItem>& LightCardTreeItem)
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [OriginalTreeItem]
397 Возвращает OriginalTreeItem.IsValid() && LightCardTreeItem.IsValid() && OriginalTreeItem->Actor.Get() == LightCardTreeItem->Actor.Get()
```

<a id="sym-808008"></a>

## SDisplayClusterLightCardOutliner::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 409 · function

```
void SDisplayClusterLightCardOutliner::OnOutlinerSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type Type)
```

AST · строки 409–430

```
412 Записывает в MostRecentSelectedItem значение TreeItem
415 Вызывает NonOutlinerSelectedActors.Empty()
417 Если (LightCardEditorPtr.IsValid())
419   Объявляет — TArray<AActor*> SelectedLightCards;
420   Вызывает GetSelectedActors(SelectedLightCards)
422   Записывает в bIsOutlinerChangingSelection значение true
423   Вызывает LightCardEditorPtr.Pin()->SelectActors(SelectedLightCards)
424   Вызывает LightCardEditorPtr.Pin()->SelectActorProxies(SelectedLightCards)
426   Записывает в CachedOutlinerItems значение SceneOutliner->GetSelectedItems()
428   Записывает в bIsOutlinerChangingSelection значение false
```

<a id="sym-808009"></a>

## SDisplayClusterLightCardOutliner::GetStageActorTreeItemFromOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 433 · function

```
TSharedPtr<SDisplayClusterLightCardOutliner::FStageActorTreeItem> SDisplayClusterLightCardOutliner::GetStageActorTreeItemFromOutliner(FSceneOutlinerTreeItemPtr InOutlinerTreeItem) const
```

AST · строки 433–445

```
435 Если (const FActorTreeItem* ActorTreeItem = InOutlinerTreeItem->CastTo<FActorTreeItem>())
437   Если (const TSharedPtr<FStageActorTreeItem>* MatchingLightCard = TrackedActors.Find( ActorTreeItem->Actor.Get()))
440     Возвращает *MatchingLightCard
444 Возвращает nullptr
```

<a id="sym-808010"></a>

## SDisplayClusterLightCardOutliner::GetActorFromTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 447 · function

```
AActor * SDisplayClusterLightCardOutliner::GetActorFromTreeItem(FSceneOutlinerTreeItemPtr InOutlinerTreeItem) const
```

AST · строки 447–458

```
449 Если (InOutlinerTreeItem != nullptr)
451   Если (const FActorTreeItem* ActorTreeItem = InOutlinerTreeItem->CastTo<FActorTreeItem>())
453     Возвращает ActorTreeItem->Actor.Get()
457 Возвращает nullptr
```

<a id="sym-808011"></a>

## SDisplayClusterLightCardOutliner::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 460 · function

```
FReply SDisplayClusterLightCardOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 460–467

```
462 Если (CommandList->ProcessCommandBindings(InKeyEvent))
464   Возвращает FReply::Handled()
466 Возвращает FReply::Unhandled()
```

<a id="sym-808012"></a>

## SDisplayClusterLightCardOutliner::RegisterContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 469 · function

```
void SDisplayClusterLightCardOutliner::RegisterContextMenu(FName & InName,FToolMenuContext & InContext)
```

AST · строки 469–535

```
471 Объявляет — static const FName LightCardEditorSectionName = "DynamicLightCardSection";
473 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
474 Если (ensure(ToolMenus->IsMenuRegistered(InName)))
476   Объявляет — UToolMenu* Menu = ToolMenus->FindMenu(InName);
478   Вызывает InContext.AddCleanup([Menu]() { Menu->RemoveSection(LightCardEditorSectionName); })
483   Вызывает check(LightCardEditorPtr.IsValid())
484   Вызывает InContext.AppendCommandList(LightCardEditorPtr.Pin()->GetCommandList())
486   Вызывает Menu->AddDynamicSection(LightCardEditorSectionName, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>(); if (!Context || !Context->SceneOutliner.IsValid()) { return; } AActor* Actor = GetActorFromTreeItem(MostRecentSelectedItem.Pin()); if (Actor == nullptr && Context->SceneOutliner.Pin()->GetSelection().Num() == 1) { // If a delete operation was undone the most recent selection will be invalid. // Assume a single entry light card is correct. TArray<AActor*> SelectedLightCardActors; GetSelectedActors(SelectedLightCardActors); if (SelectedLightCardActors.Num() == 1) { Actor = SelectedLightCardActors[0]; } } if (ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(Actor)) { FToolMenuSection& Section = InMenu->AddSection("LightCardDefaultSection", LOCTEXT("LightCardSectionName", "Light Cards")); Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().RemoveLightCard); Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().SaveLightCardTemplate); } // View section { FToolMenuSection& Section = InMenu->AddSection("LightCardViewSection", LOCTEXT("LightCardviewSectionName", "View")); Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().FrameSelection); } // Edit section { FToolMenuSection& Section = InMenu->AddSection("LightCardEditSection", LOCTEXT("LightCardEditSectionName", "Edit")); Section.AddMenuEntry(FGenericCommands::Get().Cut); Section.AddMenuEntry(FGenericCommands::Get().Copy); Section.AddMenuEntry(FGenericCommands::Get().Paste); Section.AddMenuEntry(FGenericCommands::Get().Duplicate); Section.AddMenuEntry(FGenericCommands::Get().Delete); Section.AddMenuEntry(FGenericCommands::Get().Rename); } }))
```

<a id="sym-808013"></a>

## SDisplayClusterLightCardOutliner::RegisterContextMenu::__anon04db36070602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 479 · function

```
SDisplayClusterLightCardOutliner::RegisterContextMenu::__anon04db36070602()
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [Menu]
480 Вызывает Menu->RemoveSection(LightCardEditorSectionName)
```

<a id="sym-808014"></a>

## SDisplayClusterLightCardOutliner::RegisterContextMenu::__anon04db36070702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.cpp, строка 487 · function

```
SDisplayClusterLightCardOutliner::RegisterContextMenu::__anon04db36070702(UToolMenu* InMenu)
```

Лямбда AST · строки 487–533

```
486 Захват лямбды — [this]
488 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
489 Если (!Context || !Context->SceneOutliner.IsValid())
491   Завершает вызов без значения
494 Объявляет — AActor* Actor = GetActorFromTreeItem(MostRecentSelectedItem.Pin());
496 Если (Actor == nullptr && Context->SceneOutliner.Pin()->GetSelection().Num() == 1)
500   Объявляет — TArray<AActor*> SelectedLightCardActors;
501   Вызывает GetSelectedActors(SelectedLightCardActors)
502   Если (SelectedLightCardActors.Num() == 1)
504     Записывает в Actor значение SelectedLightCardActors[0]
508 Если (ADisplayClusterLightCardActor* LightCardActor = Cast<ADisplayClusterLightCardActor>(Actor))
510   Объявляет — FToolMenuSection& Section = InMenu->AddSection("LightCardDefaultSection", LOCTEXT("LightCardSectionName", "Light Cards"));
512   Вызывает Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().RemoveLightCard)
513   Вызывает Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().SaveLightCardTemplate)
518 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LightCardViewSection", LOCTEXT("LightCardviewSectionName", "View"));
519 Вызывает Section.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().FrameSelection)
524 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LightCardEditSection", LOCTEXT("LightCardEditSectionName", "Edit"));
526 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
527 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
528 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Paste)
529 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
530 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
531 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename)
```

<a id="sym-808015"></a>

## SDisplayClusterLightCardOutliner::FStageActorTreeItem::FStageActorTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 29 · function

```
SDisplayClusterLightCardOutliner::FStageActorTreeItem::FStageActorTreeItem()
```

AST · строки 29–31

```
29 Инициализирует — : Actor(nullptr)
31 Пустое тело функции.
```

<a id="sym-808016"></a>

## SDisplayClusterLightCardOutliner::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 35 · function

```
SDisplayClusterLightCardOutliner::SLATE_BEGIN_ARGS(SDisplayClusterLightCardOutliner)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-808017"></a>

## SDisplayClusterLightCardOutliner::~SDisplayClusterLightCardOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 39 · prototype

```
SLATE_END_ARGS () SDisplayClusterLightCardOutliner::~SDisplayClusterLightCardOutliner()
```

Реализация для этой записи пока не установлена.

<a id="sym-808018"></a>

## SDisplayClusterLightCardOutliner::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 41 · prototype

```
void SDisplayClusterLightCardOutliner::Construct(const FArguments & InArgs,TSharedPtr<FDisplayClusterLightCardEditor> InLightCardEditor,TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0808.md#sym-807990)

<a id="sym-808019"></a>

## SDisplayClusterLightCardOutliner::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 43 · prototype

```
void SDisplayClusterLightCardOutliner::SetRootActor(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0808.md#sym-807991)

<a id="sym-808020"></a>

## SDisplayClusterLightCardOutliner::GetStageActorTreeItems

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 45 · function

```
const TArray<TSharedPtr<FStageActorTreeItem>> & SDisplayClusterLightCardOutliner::GetStageActorTreeItems() const
```

Границы Ctags · строки 45–45

```
45 Возвращает StageActorTreeItems
```

<a id="sym-808021"></a>

## SDisplayClusterLightCardOutliner::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 48 · prototype

```
void SDisplayClusterLightCardOutliner::GetSelectedActors(TArray<AActor * > & OutSelectedActors) const
```

[Разбор связанной реализации](symbols-0808.md#sym-807992)

Комментарий исходника

```
Gets a list of light card actors that are currently selected in the list
```

<a id="sym-808022"></a>

## SDisplayClusterLightCardOutliner::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 51 · prototype

```
void SDisplayClusterLightCardOutliner::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-0808.md#sym-807993)

Комментарий исходника

```
Select light cards in the outliner
```

<a id="sym-808023"></a>

## SDisplayClusterLightCardOutliner::RestoreCachedSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 54 · prototype

```
void SDisplayClusterLightCardOutliner::RestoreCachedSelection()
```

[Разбор связанной реализации](symbols-0808.md#sym-807994)

Комментарий исходника

```
Restores the last valid cached selection to the outliner
```

<a id="sym-808024"></a>

## SDisplayClusterLightCardOutliner::CanDeleteSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 59 · prototype

```
bool SDisplayClusterLightCardOutliner::CanDeleteSelectedFolder() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807995)

<a id="sym-808025"></a>

## SDisplayClusterLightCardOutliner::CanCutSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 60 · prototype

```
bool SDisplayClusterLightCardOutliner::CanCutSelectedFolder() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807996)

<a id="sym-808026"></a>

## SDisplayClusterLightCardOutliner::CanCopySelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 61 · prototype

```
bool SDisplayClusterLightCardOutliner::CanCopySelectedFolder() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807997)

<a id="sym-808027"></a>

## SDisplayClusterLightCardOutliner::CanPasteSelectedFolder

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 62 · prototype

```
bool SDisplayClusterLightCardOutliner::CanPasteSelectedFolder() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807998)

<a id="sym-808028"></a>

## SDisplayClusterLightCardOutliner::CanRenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 65 · prototype

```
bool SDisplayClusterLightCardOutliner::CanRenameSelectedItem() const
```

[Разбор связанной реализации](symbols-0808.md#sym-807999)

Комментарий исходника

```
If either a folder or actor should be renamed
```

<a id="sym-808029"></a>

## SDisplayClusterLightCardOutliner::RenameSelectedItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 67 · prototype

```
void SDisplayClusterLightCardOutliner::RenameSelectedItem()
```

[Разбор связанной реализации](symbols-0808.md#sym-808000)

Комментарий исходника

```
Rename the selected folder or actor
```

<a id="sym-808030"></a>

## SDisplayClusterLightCardOutliner::CreateWorldOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 71 · prototype

```
void SDisplayClusterLightCardOutliner::CreateWorldOutliner()
```

[Разбор связанной реализации](symbols-0809.md#sym-808001)

Комментарий исходника

```
Creates a world outliner based on the root actor world
```

<a id="sym-808031"></a>

## SDisplayClusterLightCardOutliner::FillActorList

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 77 · prototype

```
bool SDisplayClusterLightCardOutliner::FillActorList()
```

[Разбор связанной реализации](symbols-0809.md#sym-808006)

Комментарий исходника

```
Fill the outliner with available actors
@return True if the list has been modified
```

<a id="sym-808032"></a>

## SDisplayClusterLightCardOutliner::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 80 · prototype

```
void SDisplayClusterLightCardOutliner::OnOutlinerSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0809.md#sym-808008)

Комментарий исходника

```
Called when the user clicks on a selection in the outliner
```

<a id="sym-808033"></a>

## SDisplayClusterLightCardOutliner::GetStageActorTreeItemFromOutliner

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 83 · prototype

```
TSharedPtr<FStageActorTreeItem> SDisplayClusterLightCardOutliner::GetStageActorTreeItemFromOutliner(FSceneOutlinerTreeItemPtr InOutlinerTreeItem) const
```

Комментарий исходника

```
Return our stage actor tree item from the outliner tree item
```

<a id="sym-808034"></a>

## SDisplayClusterLightCardOutliner::GetActorFromTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 86 · prototype

```
AActor * SDisplayClusterLightCardOutliner::GetActorFromTreeItem(FSceneOutlinerTreeItemPtr InOutlinerTreeItem) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808010)

Комментарий исходника

```
Return an actor if the tree item is an actor tree item
```

<a id="sym-808035"></a>

## SDisplayClusterLightCardOutliner::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 88 · prototype

```
FReply SDisplayClusterLightCardOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808011)

<a id="sym-808036"></a>

## SDisplayClusterLightCardOutliner::RegisterContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Outliner/SDisplayClusterLightCardOutliner.h, строка 91 · prototype

```
void SDisplayClusterLightCardOutliner::RegisterContextMenu(FName & InName,struct FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0809.md#sym-808012)

Комментарий исходника

```
Registers a context menu for use with tool menus
```

<a id="sym-808037"></a>

## UDisplayClusterLightCardEditorProjectSettings::UDisplayClusterLightCardEditorProjectSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.cpp, строка 19 · function

```
UDisplayClusterLightCardEditorProjectSettings::UDisplayClusterLightCardEditorProjectSettings()
```

AST · строки 19–25

```
21 Записывает в LightCardTemplateDefaultPath.Path значение TEXT("/Game/VP/LightCards")
22 Записывает в LightCardLabelScale значение 1.f
23 Записывает в bDisplayLightCardLabels значение false
24 Записывает в LightCardLabelFlags значение EDisplayClusterLabelFlags::DisplayInGame | EDisplayClusterLabelFlags::DisplayInEditor
```

<a id="sym-808038"></a>

## FDisplayClusterLightCardEditorRecentItem::GetItemDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.cpp, строка 32 · function

```
FText FDisplayClusterLightCardEditorRecentItem::GetItemDisplayName() const
```

AST · строки 32–55

```
34 Если (ItemType == Type_LightCard)
36   Возвращает LOCTEXT("LightCardRecentItemName", "Light Card")
38 Если (ItemType == Type_Flag)
40   Возвращает LOCTEXT("FlagRecentItemName", "Flag")
42 Если (const UObject* Object = ObjectPath.LoadSynchronous())
44   Если (const UClass* Class = Cast<UClass>(Object))
46     Возвращает Class->GetDisplayNameText()
49   Объявляет — FString ObjectName = Object->GetName();
50   Вызывает ObjectName.RemoveFromEnd(TEXT("_C"))
51   Возвращает FText::FromString(MoveTemp(ObjectName))
54 Возвращает FText::GetEmpty()
```

<a id="sym-808039"></a>

## FDisplayClusterLightCardEditorRecentItem::GetSlateBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.cpp, строка 57 · function

```
const FSlateBrush * FDisplayClusterLightCardEditorRecentItem::GetSlateBrush() const
```

AST · строки 57–101

```
59 Если (ItemType == Type_Dynamic)
61   Если (const UObject* Object = ObjectPath.LoadSynchronous())
63     Если (const UClass* Class = Cast<UClass>(Object))
65       Возвращает FSlateIconFinder::FindIconBrushForClass(Class)
70 Если (ItemType == Type_LightCard || ItemType == Type_Flag || ItemType == Type_Dynamic)
72   Возвращает FSlateIconFinder::FindIconBrushForClass(ADisplayClusterLightCardActor::StaticClass())
75 Если (ItemType == Type_LightCardTemplate && !SlateBrush.IsValid())
77   Если (const UDisplayClusterLightCardTemplate* Template = Cast<UDisplayClusterLightCardTemplate>(ObjectPath.LoadSynchronous()))
79     Объявляет — UTexture* Texture = Template->LightCardActor != nullptr ? Template->LightCardActor->Texture.Get() : nullptr;
80     Если (Texture == nullptr)
82       Возвращает FSlateIconFinder::FindIconBrushForClass(Template->GetClass())
82       Операция — ;
85     Если (!SlateBrush.IsValid())
87       Записывает в SlateBrush значение MakeShared<FSlateBrush>()
90     Вызывает SlateBrush->SetResourceObject(Texture)
91     Записывает в SlateBrush->ImageSize значение FVector2D(16.f, 16.f)
95 Если (SlateBrush.IsValid())
97   Возвращает &*SlateBrush
100 Возвращает nullptr
```

<a id="sym-808040"></a>

## UDisplayClusterLightCardEditorSettings::UDisplayClusterLightCardEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.cpp, строка 103 · function

```
UDisplayClusterLightCardEditorSettings::UDisplayClusterLightCardEditorSettings()
```

AST · строки 103–110

```
105 Записывает в ProjectionMode значение EDisplayClusterMeshProjectionType::Azimuthal
106 Записывает в RenderViewportType значение ELevelViewportType::LVT_Perspective
108 Записывает в bDisplayIcons значение true
109 Записывает в IconScale значение 0.5f
```

<a id="sym-808041"></a>

## UDisplayClusterLightCardEditorProjectSettings::UDisplayClusterLightCardEditorProjectSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.h, строка 22 · prototype

```
UDisplayClusterLightCardEditorProjectSettings::UDisplayClusterLightCardEditorProjectSettings()
```

[Разбор связанной реализации](symbols-0809.md#sym-808037)

<a id="sym-808042"></a>

## FDisplayClusterLightCardEditorRecentItem::GetItemDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.h, строка 67 · prototype

```
FText FDisplayClusterLightCardEditorRecentItem::GetItemDisplayName() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808038)

<a id="sym-808043"></a>

## FDisplayClusterLightCardEditorRecentItem::GetSlateBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.h, строка 68 · prototype

```
const FSlateBrush * FDisplayClusterLightCardEditorRecentItem::GetSlateBrush() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808039)

<a id="sym-808044"></a>

## FDisplayClusterLightCardEditorRecentItem::operator ==

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.h, строка 70 · function

```
bool FDisplayClusterLightCardEditorRecentItem::operator ==(const FDisplayClusterLightCardEditorRecentItem & Rhs) const
```

AST · строки 70–73

```
72 Возвращает ObjectPath == Rhs.ObjectPath && ItemType == Rhs.ItemType
```

<a id="sym-808045"></a>

## UDisplayClusterLightCardEditorSettings::UDisplayClusterLightCardEditorSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Settings/DisplayClusterLightCardEditorSettings.h, строка 88 · prototype

```
UDisplayClusterLightCardEditorSettings::UDisplayClusterLightCardEditorSettings()
```

[Разбор связанной реализации](symbols-0809.md#sym-808040)

<a id="sym-808046"></a>

## FDisplayClusterLightCardEditorViewportClient::FDisplayClusterLightCardEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 80 · function

```
FDisplayClusterLightCardEditorViewportClient::FDisplayClusterLightCardEditorViewportClient(FPreviewScene & InPreviewScene,const TWeakPtr<SDisplayClusterLightCardEditorViewport> & InEditorViewportWidget)
```

AST · строки 80–140

```
82 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, InEditorViewportWidget) , LightCardEditorViewportPtr(InEditorViewportWidget)
85 Вызывает check(InEditorViewportWidget.IsValid())
87 Записывает в LightCardEditorPtr значение InEditorViewportWidget.Pin()->GetLightCardEditor()
88 Вызывает check(LightCardEditorPtr.IsValid())
90 Объявляет — IDisplayClusterScenePreview& PreviewModule = IDisplayClusterScenePreview::Get();
91 Записывает в PreviewRendererId значение PreviewModule.CreateRenderer()
92 Вызывает PreviewModule.SetRendererActorSelectedDelegate( PreviewRendererId, FDisplayClusterMeshProjectionRenderer::FSelection::CreateRaw(this, &FDisplayClusterLightCardEditorViewportClient::IsActorSelected) )
96 Вызывает PreviewModule.SetRendererRenderSimpleElementsDelegate( PreviewRendererId, FDisplayClusterMeshProjectionRenderer::FSimpleElementPass::CreateRaw(this, &FDisplayClusterLightCardEditorViewportClient::Draw) )
101 Записывает в ProjectionHelper значение MakeShared<FDisplayClusterLightCardEditorHelper>(PreviewRendererId)
103 Записывает в InputMode значение EInputMode::Idle
104 Записывает в DragWidgetOffset значение FVector::ZeroVector
106 Записывает в EditorWidget значение MakeShared<FDisplayClusterLightCardEditorWidget>()
109 Записывает в bUsesDrawHelper значение false
111 Вызывает EngineShowFlags.SetSelectionOutline(true)
113 Вызывает check(Widget)
114 Вызывает Widget->SetSnapEnabled(true)
116 Вызывает ShowWidget(true)
118 Вызывает SetViewMode(VMI_Unlit)
120 Записывает в ViewportType значение LVT_Perspective
121 Записывает в bSetListenerPosition значение false
122 Записывает в bUseNumpadCameraControl значение false
123 Вызывает SetRealtime(true)
124 Вызывает SetShowStats(true)
126 Вызывает ResetProjectionViewConfigurations()
129 Вызывает SetIsSimulateInEditorViewport(true)
131 Объявляет — const UDisplayClusterLightCardEditorSettings* Settings = GetDefault<UDisplayClusterLightCardEditorSettings>();
133 Вызывает SetProjectionMode(static_cast<EDisplayClusterMeshProjectionType>(Settings->ProjectionMode), static_cast<ELevelViewportType>(Settings->RenderViewportType))
136 Вызывает SetCameraSpeedSettings(FEditorViewportCameraSpeedSettings(1.0f))
138 Объявляет — IDisplayClusterLightCardExtenderModule& LightCardExtenderModule = IDisplayClusterLightCardExtenderModule::Get();
139 Вызывает LightCardExtenderModule.GetOnSequencerTimeChanged().AddRaw(this, &FDisplayClusterLightCardEditorViewportClient::OnSequencerTimeChanged)
```

<a id="sym-808047"></a>

## FDisplayClusterLightCardEditorViewportClient::~FDisplayClusterLightCardEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 142 · function

```
FDisplayClusterLightCardEditorViewportClient::~FDisplayClusterLightCardEditorViewportClient()
```

AST · строки 142–150

```
144 Вызывает IDisplayClusterScenePreview::Get().DestroyRenderer(PreviewRendererId)
146 Вызывает EndTransaction()
148 Объявляет — IDisplayClusterLightCardExtenderModule& LightCardExtenderModule = IDisplayClusterLightCardExtenderModule::Get();
149 Вызывает LightCardExtenderModule.GetOnSequencerTimeChanged().RemoveAll(this)
```

<a id="sym-808048"></a>

## FDisplayClusterLightCardEditorViewportClient::GetBackgroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 152 · function

```
FLinearColor FDisplayClusterLightCardEditorViewportClient::GetBackgroundColor() const
```

AST · строки 152–155

```
154 Возвращает FLinearColor::Gray
```

<a id="sym-808049"></a>

## FDisplayClusterLightCardEditorViewportClient::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 157 · function

```
void FDisplayClusterLightCardEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 157–222

```
159 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
162 Вызывает FixCameraTransform()
164 Вызывает CalcEditorWidgetTransform(CachedEditorWidgetWorldTransform)
168 Если (GEditor->PlayWorld == nullptr && !GEditor->bIsSimulatingInEditor)
170   Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_All : LEVELTICK_TimeOnly, DeltaSeconds)
172 Иначе
174   Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_ViewportsOnly : LEVELTICK_TimeOnly, DeltaSeconds)
179 Выбор ветви — switch (InputMode)
181   Ветка EInputMode::DraggingActor
182     Вызывает SetRequiredCursor(true, false)
183     Вызывает SetRequiredCursorOverride(true, EMouseCursor::GrabHandClosed)
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EInputMode::DrawingLightCard
187     Вызывает SetRequiredCursor(true, false)
188     Вызывает SetRequiredCursorOverride(true, EMouseCursor::Crosshairs)
189     Выходит из ближайшего цикла или switch — break;
192 Если (DesiredLookAtLocation.IsSet())
194   Объявляет — const FRotator LookAtRotation = UKismetMathLibrary::FindLookAtRotation(GetViewLocation(), *DesiredLookAtLocation);
195   Объявляет — const FRotator NewRotation = FMath::RInterpTo(GetViewRotation(), LookAtRotation, DeltaSeconds, DesiredLookAtSpeed);
196   Вызывает SetViewRotation(NewRotation)
198   Объявляет — FSceneViewInitOptions SceneVewInitOptions;
199   Вызывает GetSceneViewInitOptions(SceneVewInitOptions)
200   Объявляет — FViewMatrices ViewMatrices(SceneVewInitOptions);
202   Объявляет — FVector ProjectedEditorWidgetPosition = ProjectWorldPosition(CachedEditorWidgetWorldTransform.GetTranslation(), ViewMatrices);
204   Если (NewRotation.Equals(LookAtRotation, 2.f) || !IsLocationCloseToEdge(ProjectedEditorWidgetPosition))
207     Вызывает DesiredLookAtLocation.Reset()
212 Если (RootActorLevelInstance.IsStale() && LightCardEditorPtr.IsValid() && (LightCardEditorPtr.Pin()->GetActiveRootActor().IsValid() || LightCardEditorPtr.Pin()->GetActiveRootActor().IsExplicitlyNull()))
215   Вызывает UpdatePreviewActor(LightCardEditorPtr.Pin()->GetActiveRootActor().Get(), true)
218 Если (EditorWidget.IsValid())
220   Вызывает EditorWidget->Tick(this, DeltaSeconds)
```

<a id="sym-808050"></a>

## FDisplayClusterLightCardEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 224 · function

```
void FDisplayClusterLightCardEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 224–437

```
226 Объявляет — FViewport* ViewportBackup = Viewport;
227 Записывает в Viewport значение InViewport ? InViewport : Viewport
229 Объявляет — UWorld* World = GetWorld();
230 Объявляет — FGameTime Time;
231 Если (!World || (GetScene() != World->Scene) || UseAppTime())
233   Записывает в Time значение FGameTime::GetTimeSinceAppStart()
235 Иначе
237   Записывает в Time значение World->GetTime()
240 Объявляет — FEngineShowFlags UseEngineShowFlags = EngineShowFlags;
241 Если (OverrideShowFlagsFunc)
243   Вызывает OverrideShowFlagsFunc(UseEngineShowFlags)
247 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Canvas->GetRenderTarget(), GetScene(), UseEngineShowFlags) .SetTime(Time) .SetRealtimeUpdate(IsRealtime() && FSlateThrottleManager::Get().IsAllowingExpensiveTasks()) );
255 Записывает в ViewFamily.DebugDPIScale значение GetDPIScale()
256 Записывает в ViewFamily.bIsHDR значение Viewport->IsHDRViewport()
258 Записывает в ViewFamily.EngineShowFlags значение UseEngineShowFlags
259 Записывает в ViewFamily.EngineShowFlags.CameraInterpolation значение 0
260 Вызывает ViewFamily.EngineShowFlags.SetScreenPercentage(false)
262 Записывает в ViewFamily.ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(InViewport))
264 Перебор — for (auto ViewExt : ViewFamily.ViewExtensions)
266   Вызывает ViewExt->SetupViewFamily(ViewFamily)
269 Записывает в ViewFamily.ViewMode значение VMI_Unlit
271 Вызывает EngineShowFlagOverride(ESFIM_Editor, ViewFamily.ViewMode, ViewFamily.EngineShowFlags, false)
272 Вызывает EngineShowFlagOrthographicOverride(IsPerspective(), ViewFamily.EngineShowFlags)
274 Записывает в ViewFamily.ExposureSettings значение ExposureSettings
278 Вызывает checkf(ViewFamily.GetScreenPercentageInterface() == nullptr, TEXT("Some code has tried to set up an alien screen percentage driver, that could be wrong if not supported very well by the RHI."))
281 Если (SupportsLowDPIPreview() && IsLowDPIPreview() && ViewFamily.SupportsScreenPercentage())
283   Записывает в ViewFamily.SecondaryViewFraction значение GetDPIDerivedResolutionFraction()
287 Объявляет — FSceneView* View = nullptr;
289 Записывает в View значение CalcSceneView(&ViewFamily, INDEX_NONE)
290 Вызывает SetupViewForRendering(ViewFamily,*View)
292 Объявляет — FSlateRect SafeFrame;
293 Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
294 Если (CalculateEditorConstrainedViewRect(SafeFrame, Viewport, Canvas->GetDPIScale()))
296   Записывает в View->CameraConstrainedViewRect значение FIntRect(SafeFrame.Left, SafeFrame.Top, SafeFrame.Right, SafeFrame.Bottom)
301 Если (ViewFamily.GetScreenPercentageInterface() == nullptr)
303   Объявляет — float GlobalResolutionFraction = 1.0f;
305   Если (SupportsPreviewResolutionFraction() && ViewFamily.SupportsScreenPercentage())
307     Записывает в GlobalResolutionFraction значение GetDefaultPrimaryResolutionFractionTarget()
310     Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение (GlobalResolutionFraction != 1.0)
314   Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(ViewFamily, GlobalResolutionFraction))
317 Вызывает check(ViewFamily.GetScreenPercentageInterface() != nullptr)
320 Вызывает Canvas->Clear(FLinearColor::Black)
322 Объявляет — FSceneViewInitOptions SpriteSceneViewInitOptions;
324 Если (!bDisableCustomRenderer)
326   Объявляет — FDisplayClusterMeshProjectionRenderSettings RenderSettings;
327   Записывает в RenderSettings.RenderType значение EDisplayClusterMeshProjectionOutput::Color
328   Записывает в RenderSettings.EngineShowFlags значение EngineShowFlags
330   Вызывает ProjectionHelper->ConfigureRenderProjectionSettings(RenderSettings, GetViewTransform().GetLocation())
331   Записывает в RenderSettings.PrimitiveFilter.ShouldRenderPrimitiveDelegate значение ProjectionHelper->CreateDefaultShouldRenderPrimitiveFilter()
332   Записывает в RenderSettings.PrimitiveFilter.ShouldApplyProjectionDelegate значение ProjectionHelper->CreateDefaultShouldApplyProjectionToPrimitiveFilter()
334   Вызывает GetSceneViewInitOptions(RenderSettings.ViewInitOptions)
336   Записывает в SpriteSceneViewInitOptions значение RenderSettings.ViewInitOptions
338   Вызывает IDisplayClusterScenePreview::Get().Render(PreviewRendererId, RenderSettings, *Canvas)
340 Иначе
342   Если (BillboardComponentProxies.Num() > 0 || WidgetComponentProxies.Num() > 0)
344     Вызывает GetSceneViewInitOptions(SpriteSceneViewInitOptions)
347   Вызывает GetRendererModule().BeginRenderingViewFamily(Canvas, &ViewFamily)
350 Если (BillboardComponentProxies.Num() > 0 || WidgetComponentProxies.Num() > 0)
352   Объявляет — FScopeLock Lock(&SpriteComponentCS);
353   Записывает в SpriteViewMatrices значение FViewMatrices(SpriteSceneViewInitOptions)
356 Если (View)
358   Вызывает DrawCanvas(*Viewport, *View, *Canvas)
363 Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
364 Вызывает World->FlushLineBatchers(LineBatchersToFlush)
373 Если (bDrawAxes && !ViewFamily.EngineShowFlags.Game && !GLevelEditorModeTools().IsViewportUIHidden() && !IsVisualizeCalibrationMaterialEnabled())
376   Если (ProjectionMode != EDisplayClusterMeshProjectionType::UV)
378     Вызывает DrawAxes(Viewport, Canvas)
383 Объявляет — FCanvas* DebugCanvas = Viewport->GetDebugCanvas();
384 Вызывает UDebugDrawService::Draw(ViewFamily.EngineShowFlags, Viewport, View, DebugCanvas)
385 Объявляет — UCanvas* DebugCanvasObject = FindObjectChecked<UCanvas>(GetTransientPackage(),TEXT("DebugCanvasObject"));
386 Записывает в DebugCanvasObject->Canvas значение DebugCanvas
387 Вызывает DebugCanvasObject->Init( Viewport->GetSizeXY().X, Viewport->GetSizeXY().Y, View , DebugCanvas)
390 Если ( IsRealtime() && ShouldShowStats() && DebugCanvas)
392   Объявляет — const int32 XPos = 4;
393   Объявляет — TArray< FDebugDisplayProperty > EmptyPropertyArray;
394   Вызывает DrawStatsHUD( World, Viewport, DebugCanvas, NULL, EmptyPropertyArray, GetViewLocation(), GetViewRotation() )
398 Если (!IDisplayClusterScenePreview::Get().IsRealTimePreviewEnabled())
400   Объявляет — const FString WarningLines[] = { LOCTEXT("RealTimeWarningLine1", "WARNING: Real-time rendering is disabled.").ToString(), LOCTEXT("RealTimeWarningLine2", "nDisplay previews and light card positions may not update correctly.").ToString(), };
404   Объявляет — const int32 TextMargin = 8;
406   Объявляет — const float RightMarginX = Viewport->GetSizeXY().X - TextMargin;
407   Объявляет — FCanvasTextItem RealTimeWarningText( FVector2D(RightMarginX, Viewport->GetSizeXY().Y - TextMargin), FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::Yellow );
413   Вызывает RealTimeWarningText.EnableShadow(FLinearColor::Black)
416   Цикл — for (int32 LineIndex = sizeof(WarningLines) / sizeof(FString) - 1; LineIndex >= 0; --LineIndex)
418     Объявляет — const FString& LineString = WarningLines[LineIndex];
419     Объявляет — const int32 TextWidth = RealTimeWarningText.Font->GetStringSize(*LineString);
421     Записывает в RealTimeWarningText.Text значение FText::FromString(LineString)
422     Записывает в RealTimeWarningText.Position.X значение RightMarginX - TextWidth
423     Обновляет RealTimeWarningText.Position.Y операцией -= с RealTimeWarningText.Font->GetStringHeightSize(*LineString)
425     Вызывает Canvas->DrawItem(RealTimeWarningText)
429 Если (!IsRealtime())
433   Вызывает FlushRenderingCommands()
436 Записывает в Viewport значение ViewportBackup
```

<a id="sym-808051"></a>

## FDisplayClusterLightCardEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 439 · function

```
void FDisplayClusterLightCardEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 439–609

```
441 Объявляет — const bool bIsUVProjection = ProjectionMode == EDisplayClusterMeshProjectionType::UV;
447 Объявляет — FScopeLock Lock(&SpriteComponentCS);
448 Перебор — for (const TWeakObjectPtr<UBillboardComponent>& BillboardComponent : BillboardComponentProxies)
450   Если (!BillboardComponent.IsValid())
452     Переходит к следующей итерации — continue;
455   Если (const IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(BillboardComponent->GetOwner()))
457     Если ((bIsUVProjection && !StageActor->IsUVActor()) || (!bIsUVProjection && StageActor->IsUVActor()))
459       Переходит к следующей итерации — continue;
463   Объявляет — FSpriteProxy SpriteProxy = FSpriteProxy::FromBillboard(BillboardComponent.Get());
465   Объявляет — FVector ProjectedLocation = ProjectWorldPosition(SpriteProxy.WorldPosition, SpriteViewMatrices);
467   Вызывает PDI->SetHitProxy(new HActor(BillboardComponent->GetOwner(), BillboardComponent.Get()))
469   Если (const FTexture* TextureResource = SpriteProxy.Sprite ? SpriteProxy.Sprite->GetResource() : nullptr)
471     Объявляет — const UDisplayClusterLightCardEditorSettings* Settings = GetDefault<UDisplayClusterLightCardEditorSettings>();
473     Если (Settings->bDisplayIcons)
475       Объявляет — const float UL = SpriteProxy.UL == 0.0f ? TextureResource->GetSizeX() : SpriteProxy.UL;
476       Объявляет — const float VL = SpriteProxy.VL == 0.0f ? TextureResource->GetSizeY() : SpriteProxy.VL;
479       Объявляет — float ViewedSizeX = SpriteProxy.SpriteScale * UL;
480       Объявляет — float ViewedSizeY = SpriteProxy.SpriteScale * VL;
482       Если (SpriteProxy.bIsScreenSizeScaled && (View->ViewMatrices.GetViewToClip().M[3][3] != 1.0f))
484         Объявляет — const float ZoomFactor = FMath::Min<float>(View->ViewMatrices.GetViewToClip().M[0][0], View->ViewMatrices.GetViewToClip().M[1][1]);
485         Если (ZoomFactor != 0.0f)
487           Объявляет — const float Radius = View->WorldToScreen(ProjectedLocation).W * (SpriteProxy.ScreenSize / ZoomFactor);
489           Если (Radius < 1.0f)
491             Обновляет ViewedSizeX операцией *= с Radius
492             Обновляет ViewedSizeY операцией *= с Radius
497       Обновляет ViewedSizeX операцией *= с Settings->IconScale
498       Обновляет ViewedSizeY операцией *= с Settings->IconScale
500       Вызывает PDI->DrawSprite(ProjectedLocation, ViewedSizeX, ViewedSizeY, TextureResource, FLinearColor::White, SDPG_World, SpriteProxy.U, UL, SpriteProxy.V, VL, SE_BLEND_Masked, SpriteProxy.OpacityMaskRefVal)
505   Вызывает PDI->SetHitProxy(nullptr)
509 Если (!bIsUVProjection)
511   Объявляет — FScopeLock Lock(&SpriteComponentCS);
512   Перебор — for (const TWeakObjectPtr<UWidgetComponent>& WidgetComponent : WidgetComponentProxies)
514     Если (!WidgetComponent.IsValid())
516       Переходит к следующей итерации — continue;
519     Если (UTextureRenderTarget2D* RenderTarget = WidgetComponent->GetRenderTarget())
521       Если (const FTextureResource* Resource = RenderTarget->GetResource())
523         Объявляет — const FVector2D Size = WidgetComponent->GetDrawSize();
524         Объявляет — const float UL = Size.X;
525         Объявляет — const float VL = Size.Y;
528         Объявляет — const float ScaleModifier = ProjectionMode == EDisplayClusterMeshProjectionType::Azimuthal ? 0.125f : 0.25f;
530         Объявляет — const UDisplayClusterLightCardEditorProjectSettings* Settings = GetDefault<UDisplayClusterLightCardEditorProjectSettings>();
531         Объявляет — const float ViewedSizeX = (Settings->LightCardLabelScale * UL) * ScaleModifier;
532         Объявляет — const float ViewedSizeY = (Settings->LightCardLabelScale * VL) * ScaleModifier;
534         Объявляет — const FVector ProjectedLocation = ProjectWorldPosition(WidgetComponent->GetComponentLocation(), SpriteViewMatrices);
536         Вызывает PDI->SetHitProxy(new HActor(WidgetComponent->GetOwner(), WidgetComponent.Get()))
537         Вызывает PDI->DrawSprite(ProjectedLocation, ViewedSizeX, ViewedSizeY, Resource, FLinearColor::White, SDPG_World, 0, 0, 0, 0, SE_BLEND_Masked)
540         Вызывает PDI->SetHitProxy(nullptr)
546 Если (LastSelectedActor.IsValid() && LastSelectedActor->IsUVActor() == bIsUVProjection)
551   Объявляет — const bool bDrawZAxis = EditorWidget->GetWidgetMode() == FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate && EditorWidgetCoordinateSystem == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian;
554   Вызывает EditorWidget->SetTransform(CachedEditorWidgetWorldTransform)
555   Вызывает EditorWidget->SetProjectionTransform(FDisplayClusterMeshProjectionTransform(ProjectionMode, View->ViewMatrices.GetWorldToView()))
556   Вызывает EditorWidget->Draw(View, this, PDI, bDrawZAxis)
560 Если (DrawnMousePositions.Num())
562   Объявляет — const FDisplayClusterMeshProjectionTransform ProjectionTransform(ProjectionMode, View->ViewMatrices.GetWorldToView());
564   Объявляет — const FLinearColor LineColor = FLinearColor::Green;
565   Объявляет — constexpr float LineThickness = 5;
568   Объявляет — auto DrawLine = [&](const FIntPoint& MousePosA, const FIntPoint& MousePosB, const FLinearColor& LineColor) { FVector4 ScreenPosA = View->PixelToScreen(MousePosA.X, MousePosA.Y, 0); FVector4 ScreenPosB = View->PixelToScreen(MousePosB.X, MousePosB.Y, 0); // ScreenPos will have Z=0 here, but we need Z=1 to be in the near plane. ScreenPosA.Z = 1; ScreenPosB.Z = 1; FVector4 ViewPosA = View->ViewMatrices.GetClipToView().TransformFVector4(ScreenPosA); FVector4 ViewPosB = View->ViewMatrices.GetClipToView().TransformFVector4(ScreenPosB); constexpr float NearPlaneSafetyFactor = 1.01f; if (RenderViewportType == LVT_Perspective) { ViewPosA.W /= NearPlaneSafetyFactor; } else { ViewPosA.Z = GNearClippingPlane * NearPlaneSafetyFactor; } const FVector4 WorldPosA = View->ViewMatrices.GetViewToWorld().TransformFVector4(ViewPosA); const FVector4 WorldPosB = View->ViewMatrices.GetViewToWorld().TransformFVector4(ViewPosB); const FVector PointA = WorldPosA / WorldPosA.W; const FVector PointB = WorldPosB / WorldPosB.W; PDI->DrawLine(PointA, PointB, LineColor, ESceneDepthPriorityGroup::SDPG_Foreground, LineThickness, 0.0, true /* bScreenSpace */); };
601   Цикл — for (int32 PosIdx = 0; PosIdx < DrawnMousePositions.Num() - 1; PosIdx++)
603     Вызывает DrawLine(DrawnMousePositions[PosIdx], DrawnMousePositions[PosIdx + 1], LineColor)
607   Вызывает DrawLine(DrawnMousePositions[DrawnMousePositions.Num() - 1], FIntPoint(GetCachedMouseX(), GetCachedMouseY()), LineColor/2)
```

<a id="sym-808052"></a>

## FDisplayClusterLightCardEditorViewportClient::Draw::__anond5dc93760102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 569 · function

```
FDisplayClusterLightCardEditorViewportClient::Draw::__anond5dc93760102(const FIntPoint& MousePosA, const FIntPoint& MousePosB, const FLinearColor& LineColor)
```

Лямбда AST · строки 569–598

```
568 Захват лямбды — [&]
570 Объявляет — FVector4 ScreenPosA = View->PixelToScreen(MousePosA.X, MousePosA.Y, 0);
571 Объявляет — FVector4 ScreenPosB = View->PixelToScreen(MousePosB.X, MousePosB.Y, 0);
574 Записывает в ScreenPosA.Z значение 1
575 Записывает в ScreenPosB.Z значение 1
577 Объявляет — FVector4 ViewPosA = View->ViewMatrices.GetClipToView().TransformFVector4(ScreenPosA);
578 Объявляет — FVector4 ViewPosB = View->ViewMatrices.GetClipToView().TransformFVector4(ScreenPosB);
580 Объявляет — constexpr float NearPlaneSafetyFactor = 1.01f;
582 Если (RenderViewportType == LVT_Perspective)
584   Обновляет ViewPosA.W операцией /= с NearPlaneSafetyFactor
586 Иначе
588   Записывает в ViewPosA.Z значение GNearClippingPlane * NearPlaneSafetyFactor
591 Объявляет — const FVector4 WorldPosA = View->ViewMatrices.GetViewToWorld().TransformFVector4(ViewPosA);
592 Объявляет — const FVector4 WorldPosB = View->ViewMatrices.GetViewToWorld().TransformFVector4(ViewPosB);
594 Объявляет — const FVector PointA = WorldPosA / WorldPosA.W;
595 Объявляет — const FVector PointB = WorldPosB / WorldPosB.W;
597 Вызывает PDI->DrawLine(PointA, PointB, LineColor, ESceneDepthPriorityGroup::SDPG_Foreground, LineThickness, 0.0, true /* bScreenSpace */)
```

<a id="sym-808053"></a>

## FDisplayClusterLightCardEditorViewportClient::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 611 · function

```
FSceneView * FDisplayClusterLightCardEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 611–639

```
613 Объявляет — FSceneViewInitOptions ViewInitOptions;
614 Вызывает GetSceneViewInitOptions(ViewInitOptions)
616 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
618 Записывает в TimeForForceRedraw значение 0.0
620 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
622 Записывает в View->SubduedSelectionOutlineColor значение GEngine->GetSubduedSelectionOutlineColor()
624 Объявляет — int32 FamilyIndex = ViewFamily->Views.Add(View);
625 Вызывает check(FamilyIndex == View->StereoViewIndex || View->StereoViewIndex == INDEX_NONE)
627 Вызывает View->StartFinalPostprocessSettings(View->ViewLocation)
629 Вызывает OverridePostProcessSettings(*View)
631 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
633 Цикл — for (int ViewExt = 0; ViewExt < ViewFamily->ViewExtensions.Num(); ViewExt++)
635   Вызывает ViewFamily->ViewExtensions[ViewExt]->SetupView(*ViewFamily, *View)
638 Возвращает View
```

<a id="sym-808054"></a>

## FDisplayClusterLightCardEditorViewportClient::InputKey

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 641 · function

```
bool FDisplayClusterLightCardEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 641–692

```
643 Выбор ветви — switch (InputMode)
645   Ветка EInputMode::DrawingLightCard
647     Если ((EventArgs.Key == EKeys::LeftMouseButton) && (EventArgs.Event == IE_Released))
651       Объявляет — FIntPoint MousePos;
652       Вызывает EventArgs.Viewport->GetMousePos(MousePos)
654       Если (!DrawnMousePositions.Num() || (DrawnMousePositions.Last() != MousePos))
657         Вызывает DrawnMousePositions.Add(MousePos)
660     Иначе
660       Если ((EventArgs.Key == EKeys::RightMouseButton) && (EventArgs.Event == IE_Released))
663         Вызывает CreateDrawnLightCard(DrawnMousePositions)
666         Вызывает DrawnMousePositions.Empty()
669         Записывает в InputMode значение EInputMode::Idle
674     Возвращает true
676   Ветка default
678     Если ((EventArgs.Key == EKeys::MouseScrollUp || EventArgs.Key == EKeys::MouseScrollDown) && (EventArgs.Event == IE_Pressed))
680       Объявляет — const int32 Sign = EventArgs.Key == EKeys::MouseScrollUp ? -1 : 1;
681       Объявляет — const float CurrentFOV = GetProjectionModeFOV(ProjectionMode);
682       Объявляет — const float NewFOV = FMath::Clamp(CurrentFOV + Sign * FOVScrollIncrement, CameraController->GetConfig().MinimumAllowedFOV, CameraController->GetConfig().MaximumAllowedFOV);
684       Вызывает SetProjectionModeFOV(ProjectionMode, NewFOV)
685       Возвращает true
688     Выходит из ближайшего цикла или switch — break;
691 Возвращает FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-808055"></a>

## FDisplayClusterLightCardEditorViewportClient::InputWidgetDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 694 · function

```
bool FDisplayClusterLightCardEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 694–739

```
700 Объявляет — bool bHandled = false;
702 Если (FEditorViewportClient::InputWidgetDelta(InViewport, CurrentAxis, Drag, Rot, Scale))
704   Записывает в bHandled значение true
706 Иначе
708   Если (CurrentAxis != EAxisList::Type::None && SelectedActors.Num())
710     Выбор ветви — switch (EditorWidget->GetWidgetMode())
712       Ветка FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate
713         Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
715           Вызывает MoveSelectedUVActors(InViewport, CurrentAxis)
717         Иначе
719           Вызывает MoveSelectedActors(InViewport, CurrentAxis)
721         Выходит из ближайшего цикла или switch — break;
723       Ветка FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_RotateZ
724         Вызывает SpinSelectedActors(InViewport)
725         Выходит из ближайшего цикла или switch — break;
727       Ветка FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Scale
728         Вызывает ScaleSelectedActors(InViewport, CurrentAxis)
729         Выходит из ближайшего цикла или switch — break;
732     Записывает в bHandled значение true
735   Вызывает InViewport->GetMousePos(LastWidgetMousePos)
738 Возвращает bHandled
```

<a id="sym-808056"></a>

## FDisplayClusterLightCardEditorViewportClient::TrackingStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 741 · function

```
void FDisplayClusterLightCardEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 741–795

```
746 Если ((InputMode == EInputMode::Idle) && bIsDraggingWidget && InInputState.IsLeftMouseButtonPressed() && SelectedActors.Num())
749   Записывает в InputMode значение EInputMode::DraggingActor
751   Вызывает GEditor->DisableDeltaModification(true)
755   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
756   Вызывает GUnrealEd->SetPivotMovedIndependently(false)
759   Вызывает BeginTransaction(LOCTEXT("MoveLightCard", "Move Light Card"))
761   Вызывает DesiredLookAtLocation.Reset()
765   Объявляет — FIntPoint MousePos;
766   Вызывает InInputState.GetViewport()->GetMousePos(MousePos)
768   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InInputState.GetViewport(), GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
774   Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
776   Объявляет — FVector Origin;
777   Объявляет — FVector Direction;
778   Вызывает ProjectionHelper->PixelToWorld(*View, MousePos, Origin, Direction)
780   Если (RenderViewportType != LVT_Perspective)
784     Записывает в DragWidgetOffset значение Origin - FPlane::PointPlaneProject(CachedEditorWidgetWorldTransform.GetTranslation(), FPlane(Origin, Direction))
786   Иначе
788     Записывает в DragWidgetOffset значение Direction - (CachedEditorWidgetWorldTransform.GetTranslation() - Origin).GetSafeNormal()
791   Записывает в LastWidgetMousePos значение MousePos
794 Вызывает FEditorViewportClient::TrackingStarted(InInputState, bIsDraggingWidget, bNudge)
```

<a id="sym-808057"></a>

## FDisplayClusterLightCardEditorViewportClient::TrackingStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 797 · function

```
void FDisplayClusterLightCardEditorViewportClient::TrackingStopped()
```

AST · строки 797–827

```
799 Если (InputMode == EInputMode::DraggingActor)
801   Записывает в InputMode значение EInputMode::Idle
803   Перебор — for (const FDisplayClusterWeakStageActorPtr& ActorProxy : SelectedActors)
805     Объявляет — const FActorProxy* FoundProxy = ActorProxies.FindByKey(ActorProxy.AsActor());
806     Если (FoundProxy && FoundProxy->Proxy == ActorProxy)
808       Если (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(FoundProxy->LevelInstance.Get()))
810         Вызывает StageActor->UpdateEditorGizmos()
815   Записывает в DragWidgetOffset значение FVector::ZeroVector
816   Вызывает EndTransaction()
818   Если (SelectedActors.Num())
821     Вызывает Viewport->SetPreCaptureMousePosFromSlateCursor()
822     Вызывает GEditor->DisableDeltaModification(false)
826 Вызывает FEditorViewportClient::TrackingStopped()
```

<a id="sym-808058"></a>

## FDisplayClusterLightCardEditorViewportClient::CreateDrawnLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 829 · function

```
void FDisplayClusterLightCardEditorViewportClient::CreateDrawnLightCard(const TArray<FIntPoint> & MousePositions)
```

AST · строки 829–1086

```
831 Если (MousePositions.Num() < 3 || !Viewport)
833   Завершает вызов без значения
840 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags ).SetRealtimeUpdate(IsRealtime()));
846 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
847 Объявляет — const FVector ViewOrigin = View->ViewLocation;
848 Объявляет — const FVector OriginOffset = ProjectionMode == EDisplayClusterMeshProjectionType::UV ? ViewOrigin : FVector::ZeroVector;
850 Объявляет — TArray<FVector> MouseWorldDirections;
852 Объявляет — FVector ScreenOrigin;
853 Объявляет — FVector ScreenDirection;
854 Вызывает MouseWorldDirections.AddUninitialized(MousePositions.Num())
856 Цикл — for (int32 PointIdx = 0; PointIdx < MousePositions.Num(); ++PointIdx)
858   Вызывает ProjectionHelper->CalculateOriginAndDirectionFromPixelPosition(MousePositions[PointIdx], *View, OriginOffset, ScreenOrigin, ScreenDirection)
859   Записывает в MouseWorldDirections[PointIdx] значение ScreenDirection
866 Объявляет — FVector LightCardDirection;
869 Объявляет — double MinX = DBL_MAX;
870 Объявляет — double MinY = DBL_MAX;
871 Объявляет — double MinZ = DBL_MAX;
873 Объявляет — double MaxX = -DBL_MAX;
874 Объявляет — double MaxY = -DBL_MAX;
875 Объявляет — double MaxZ = -DBL_MAX;
877 Перебор — for (const FVector& MouseWorldDirection : MouseWorldDirections)
879   Объявляет — FVector MouseWorldPosition;
880   Объявляет — FVector MouseRelativeNormal;
882   Вызывает ProjectionHelper->CalculateNormalAndPositionInDirection(ViewOrigin, MouseWorldDirection, MouseWorldPosition, MouseRelativeNormal)
884   Записывает в MinX значение FMath::Min(MinX, MouseWorldPosition.X)
885   Записывает в MinY значение FMath::Min(MinY, MouseWorldPosition.Y)
886   Записывает в MinZ значение FMath::Min(MinZ, MouseWorldPosition.Z)
888   Записывает в MaxX значение FMath::Max(MaxX, MouseWorldPosition.X)
889   Записывает в MaxY значение FMath::Max(MaxY, MouseWorldPosition.Y)
890   Записывает в MaxZ значение FMath::Max(MaxZ, MouseWorldPosition.Z)
893 Объявляет — const FVector MouseWorldBoundsCenter( (MaxX + MinX) / 2, (MaxY + MinY) / 2, (MaxZ + MinZ) / 2 );
899 Записывает в LightCardDirection значение (MouseWorldBoundsCenter - ViewOrigin).GetSafeNormal()
901 Если (LightCardDirection == FVector::ZeroVector)
903   Вызывает UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Could not determine a LightCardDirection for the given polygon")
904   Завершает вызов без значения
912 Объявляет — FVector LightCardLocation;
913 Объявляет — FVector LightCardPlaneAxisX;
914 Объявляет — FVector LightCardPlaneAxisY;
915 Объявляет — FVector LightCardPlaneAxisZ;
918 Объявляет — FVector LightCardRelativeNormal;
920 Вызывает ProjectionHelper->CalculateNormalAndPositionInDirection(ViewOrigin, LightCardDirection, LightCardLocation, LightCardRelativeNormal)
922 Объявляет — const FMatrix RotEffector = FRotationMatrix::MakeFromX(-LightCardRelativeNormal);
923 Объявляет — const FMatrix RotArm = ProjectionMode != EDisplayClusterMeshProjectionType::UV ? FRotationMatrix::MakeFromX(LightCardDirection) : FMatrix::Identity;
924 Объявляет — const FRotator TotalRotator = (RotEffector * RotArm).Rotator();
926 Записывает в LightCardPlaneAxisX значение TotalRotator.RotateVector(-FVector::XAxisVector)
927 Записывает в LightCardPlaneAxisY значение TotalRotator.RotateVector(-FVector::YAxisVector)
928 Записывает в LightCardPlaneAxisZ значение TotalRotator.RotateVector( FVector::ZAxisVector)
935 Объявляет — TArray<FVector3d> ProjectedMousePositions;
936 Вызывает ProjectedMousePositions.Reserve(MouseWorldDirections.Num())
937 Объявляет — const FPlane LightCardPlane = FPlane(LightCardLocation, LightCardPlaneAxisX);
939 Цикл — for (int32 PointIdx = 0; PointIdx < MouseWorldDirections.Num(); ++PointIdx)
943   Если (FMath::IsNearlyZero(FVector::DotProduct(LightCardPlaneAxisX, MouseWorldDirections[PointIdx])))
945     Переходит к следующей итерации — continue;
948   Вызывает ProjectedMousePositions.Add(FMath::RayPlaneIntersection(ViewOrigin, MouseWorldDirections[PointIdx], LightCardPlane))
953 Объявляет — TArray<FVector2d> PointsInLightCardPlane;
954 Вызывает PointsInLightCardPlane.Reserve(ProjectedMousePositions.Num())
956 Перебор — for (const FVector& ProjectedMousePosition: ProjectedMousePositions)
958   Объявляет — const FVector ProjMousePosLocal = ProjectedMousePosition - LightCardLocation;
960   Вызывает PointsInLightCardPlane.Add(FVector2D( -FVector::DotProduct(ProjMousePosLocal, LightCardPlaneAxisY), FVector::DotProduct(ProjMousePosLocal, LightCardPlaneAxisZ)) )
969 Объявляет — double Spin = 0;
970 Объявляет — double LightCardWidth = 0;
971 Объявляет — double LightCardHeight = 0;
974 Объявляет — double Area = DBL_MAX;
975 Объявляет — double constexpr SpinStepSize = 15;
977 Цикл — for (double SpinTest = 0; SpinTest < 180; SpinTest += SpinStepSize)
979   Объявляет — double LightCardWidthTest = 0;
980   Объявляет — double LightCardHeightTest = 0;
982   Объявляет — const FRotator Rotator(0, -SpinTest, 0);
984   Перебор — for (const FVector2d& Point : PointsInLightCardPlane)
986     Объявляет — FVector RotatedPoint = Rotator.RotateVector(FVector(Point.X, Point.Y, 0));
988     Записывает в LightCardWidthTest значение FMath::Max(LightCardWidthTest, 2 * abs(RotatedPoint.X))
989     Записывает в LightCardHeightTest значение FMath::Max(LightCardHeightTest, 2 * abs(RotatedPoint.Y))
992   Объявляет — const double AreaTest = LightCardWidthTest * LightCardHeightTest;
994   Если (AreaTest < Area)
996     Записывает в Spin значение SpinTest
997     Записывает в Area значение AreaTest
998     Записывает в LightCardWidth значение LightCardWidthTest
999     Записывает в LightCardHeight значение LightCardHeightTest
1006 Объявляет — const FRotator Rotator(0, -Spin, 0);
1008 Перебор — for (FVector2d& Point : PointsInLightCardPlane)
1010   Объявляет — FVector RotatedPoint = Rotator.RotateVector(FVector(Point.X, Point.Y, 0));
1012   Записывает в Point.X значение RotatedPoint.X
1013   Записывает в Point.Y значение RotatedPoint.Y
1017 Если (FMath::IsNearlyZero(LightCardWidth) || FMath::IsNearlyZero(LightCardHeight))
1019   Вызывает UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Could not create new light card because one or more of its dimensions was zero.")
1020   Завершает вызов без значения
1025 Если (!LightCardEditorPtr.IsValid())
1027   Вызывает UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Could not create new light card because LightCardEditorPtr was not valid.")
1028   Завершает вызов без значения
1031 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewLightCard", "Add New Light Card"));
1033 Объявляет — ADisplayClusterLightCardActor* LightCard = LightCardEditorPtr.Pin()->SpawnActorAs<ADisplayClusterLightCardActor>(TEXT("LightCard"));
1034 Вызывает ProjectionHelper->VerifyAndFixActorOrigin(LightCard)
1036 Если (!LightCard)
1038   Вызывает UE_LOGF(DisplayClusterLightCardEditorLog, Warning, "Could not create new light card because AddNewLightCard failed.")
1039   Завершает вызов без значения
1042 Записывает в LightCard->Spin значение Spin
1046 Записывает в LightCard->Mask значение EDisplayClusterLightCardMask::Polygon
1048 Вызывает LightCard->Polygon.Empty(PointsInLightCardPlane.Num())
1050 Перебор — for (const FVector2d& PlanePoint : PointsInLightCardPlane)
1052   Вызывает LightCard->Polygon.Add(FVector2D( PlanePoint.X / LightCardWidth + 0.5, PlanePoint.Y / LightCardHeight + 0.5 ))
1058 Вызывает LightCard->UpdatePolygonTexture()
1059 Вызывает LightCard->UpdateLightCardMaterialInstance()
1064 Объявляет — constexpr double LightCardPlaneWidth = 100;
1065 Объявляет — constexpr double LightCardPlaneHeight = 100;
1067 Записывает в LightCard->Scale.X значение LightCardWidth / LightCardPlaneWidth
1068 Записывает в LightCard->Scale.Y значение LightCardHeight / LightCardPlaneHeight
1072 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
1074   Объявляет — const float UVProjectionPlaneSize = ADisplayClusterLightCardActor::UVPlaneDefaultSize;
1076   Объявляет — const FVector DesiredLocation = LightCardLocation - ViewOrigin;
1077   Объявляет — const FVector2D DesiredUVLocation = FVector2D(DesiredLocation.Y / UVProjectionPlaneSize + 0.5f, 0.5f - DesiredLocation.Z / UVProjectionPlaneSize);
1079   Записывает в LightCard->UVCoordinates значение DesiredUVLocation
1081 Иначе
1083   Объявляет — const FDisplayClusterLightCardEditorHelper::FSphericalCoordinates LightCardCoords(LightCardLocation - ViewOrigin);
1084   Вызывает MoveActorTo(LightCard, LightCardLocation - ViewOrigin)
```

<a id="sym-808059"></a>

## FDisplayClusterLightCardEditorViewportClient::CalculateFinalActorDistance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1088 · function

```
double FDisplayClusterLightCardEditorViewportClient::CalculateFinalActorDistance(double FlushDistance,double DesiredOffsetFromFlush) const
```

AST · строки 1088–1093

```
1090 Объявляет — double Distance = FMath::Min(FlushDistance, RootActorBoundingRadius) + DesiredOffsetFromFlush;
1092 Возвращает FMath::Max(Distance, 0)
```

<a id="sym-808060"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1095 · function

```
const FDisplayClusterLightCardEditorViewportClient::FActorProxy * FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance(AActor * InLevelInstance) const
```

AST · строки 1095–1107

```
1098 Если (InLevelInstance == nullptr)
1100   Возвращает nullptr
1103 Возвращает ActorProxies.FindByPredicate([InLevelInstance](const FActorProxy& Proxy) { return Proxy.LevelInstance.AsActor() == InLevelInstance; })
```

<a id="sym-808061"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance::__anond5dc93760202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1104 · function

```
FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance::__anond5dc93760202(const FActorProxy& Proxy)
```

Лямбда AST · строки 1104–1106

```
1103 Захват лямбды — [InLevelInstance]
1105 Возвращает Proxy.LevelInstance.AsActor() == InLevelInstance
```

<a id="sym-808062"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1109 · function

```
const FDisplayClusterLightCardEditorViewportClient::FActorProxy * FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor(AActor * InActor) const
```

AST · строки 1109–1120

```
1111 Если (InActor == nullptr)
1113   Возвращает nullptr
1116 Возвращает ActorProxies.FindByPredicate([InActor](const FActorProxy& Proxy) { return Proxy.LevelInstance.AsActor() == InActor || Proxy.Proxy.AsActor() == InActor; })
```

<a id="sym-808063"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor::__anond5dc93760302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1117 · function

```
FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor::__anond5dc93760302(const FActorProxy& Proxy)
```

Лямбда AST · строки 1117–1119

```
1116 Захват лямбды — [InActor]
1118 Возвращает Proxy.LevelInstance.AsActor() == InActor || Proxy.Proxy.AsActor() == InActor
```

<a id="sym-808064"></a>

## FDisplayClusterLightCardEditorViewportClient::CreateStageActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1122 · function

```
AActor * FDisplayClusterLightCardEditorViewportClient::CreateStageActorProxy(AActor * InLevelInstance)
```

AST · строки 1122–1203

```
1124 Если (!IsValid(InLevelInstance))
1127   Возвращает nullptr
1130 Объявляет — const FTransform RALevelTransformNoScale(RootActorLevelInstance->GetActorRotation(), RootActorLevelInstance->GetActorLocation(), FVector::OneVector);
1132 Объявляет — const UWorld* PreviewWorld = PreviewScene->GetWorld();
1133 Вызывает check(PreviewWorld)
1136 Объявляет — FObjectDuplicationParameters DupeActorParameters(InLevelInstance, PreviewWorld->GetCurrentLevel());
1137 Записывает в DupeActorParameters.FlagMask значение RF_AllFlags & ~(RF_ArchetypeObject | RF_Transactional)
1138 Записывает в DupeActorParameters.PortFlags значение PPF_DuplicateVerbatim
1140 Объявляет — AActor* ActorProxy = CastChecked<AActor>(StaticDuplicateObjectEx(DupeActorParameters));
1141 Вызывает ActorProxy->SetFlags(RF_Transient)
1142 Вызывает PreviewWorld->GetCurrentLevel()->AddLoadedActor(ActorProxy)
1144 Объявляет — const FTransform LCLevelRelativeToRALevel = ActorProxy->GetTransform().GetRelativeTransform(RALevelTransformNoScale);
1145 Вызывает ActorProxy->SetActorTransform(LCLevelRelativeToRALevel)
1147 Если (ADisplayClusterLightCardActor* LightCard = Cast<ADisplayClusterLightCardActor>(InLevelInstance))
1149   Объявляет — ADisplayClusterLightCardActor* LightCardProxy = CastChecked<ADisplayClusterLightCardActor>(ActorProxy);
1150   Записывает в LightCardProxy->PolygonMask значение LightCard->PolygonMask
1153   Если (const UStaticMesh* LightCardMesh = LightCardProxy->GetStaticMesh())
1157     Объявляет — const FString DefaultPlanePath = TEXT("/nDisplay/LightCard/SM_LightCardPlane.SM_LightCardPlane");
1158     Объявляет — const UStaticMesh* DefaultPlane = Cast<UStaticMesh>(FSoftObjectPath(DefaultPlanePath).TryLoad());
1160     Если (DefaultPlane == LightCardMesh)
1162       Объявляет — const FString LightCardPlanePath = TEXT("/nDisplay/LightCard/SM_LightCardPlaneSubdivided.SM_LightCardPlaneSubdivided");
1163       Если (UStaticMesh* LightCardPlaneMesh = Cast<UStaticMesh>(FSoftObjectPath(LightCardPlanePath).TryLoad()))
1165         Вызывает LightCardProxy->SetStaticMesh(LightCardPlaneMesh)
1170 Иначе
1173   Объявляет — TArray<UBillboardComponent*> BillboardComponents;
1174   Вызывает ActorProxy->GetComponents<UBillboardComponent>(BillboardComponents)
1176   Объявляет — FScopeLock Lock(&SpriteComponentCS);
1177   Вызывает BillboardComponentProxies.Append(BillboardComponents)
1182 Объявляет — TArray<UDisplayClusterLabelComponent*> LabelComponents;
1183 Вызывает ActorProxy->GetComponents<UDisplayClusterLabelComponent>(LabelComponents)
1185 Объявляет — FScopeLock Lock(&SpriteComponentCS);
1187 Перебор — for (UDisplayClusterLabelComponent* LabelComponent : LabelComponents)
1189   Объявляет — UWidgetComponent* WidgetComponent = LabelComponent->GetWidgetComponent();
1190   Вызывает WidgetComponent->SetTickWhenOffscreen(true)
1191   Вызывает WidgetComponentProxies.Add(WidgetComponent)
1195 Объявляет — FActorProxy ActorProxyStruct(InLevelInstance, ActorProxy);
1196 Вызывает ActorProxies.Add(ActorProxyStruct)
1197 Вызывает ProjectionHelper->VerifyAndFixActorOrigin(InLevelInstance)
1198 Вызывает ProjectionHelper->VerifyAndFixActorOrigin(ActorProxy)
1200 Вызывает UpdateProxyTransforms(ActorProxyStruct)
1202 Возвращает ActorProxy
```

<a id="sym-808065"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1205 · function

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms(const FActorProxy & InActorProxy)
```

AST · строки 1205–1225

```
1207 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms"), STAT_UpdateProxyTransforms, STATGROUP_NDisplayLightCardEditor)
1209 Если (RootActorLevelInstance.IsValid() && InActorProxy.LevelInstance.IsValid() && InActorProxy.Proxy.IsValid())
1211   Объявляет — const FTransform RALevelTransformNoScale(RootActorLevelInstance->GetActorRotation(), RootActorLevelInstance->GetActorLocation(), FVector::OneVector);
1212   Объявляет — const FTransform LCLevelRelativeToRALevel = InActorProxy.LevelInstance.AsActorChecked()->GetTransform().GetRelativeTransform(RALevelTransformNoScale);
1213   Вызывает InActorProxy.Proxy.AsActorChecked()->SetActorTransform(LCLevelRelativeToRALevel)
1217   Вызывает InActorProxy.Proxy.AsActorChecked()->SetActorScale3D(InActorProxy.LevelInstance.AsActorChecked()->GetActorScale3D())
1220   Вызывает InActorProxy.Proxy->SetPositionalParams(InActorProxy.LevelInstance->GetPositionalParams())
1223   Вызывает InActorProxy.Proxy->SetUVCoordinates(InActorProxy.LevelInstance->GetUVCoordinates())
```

<a id="sym-808066"></a>

## FDisplayClusterLightCardEditorViewportClient::OnSequencerTimeChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1227 · function

```
void FDisplayClusterLightCardEditorViewportClient::OnSequencerTimeChanged(TWeakPtr<ISequencer> InSequencer)
```

Передаёт управление UpdateProxyTransforms без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1227–1230

```
1229 Вызывает UpdateProxyTransforms()
```

<a id="sym-808067"></a>

## FDisplayClusterLightCardEditorViewportClient::ProcessClick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1232 · function

```
void FDisplayClusterLightCardEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 1232–1299

```
1235 Если (InputMode == EInputMode::DrawingLightCard)
1237   Вызывает FEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
1238   Завершает вызов без значения
1241 Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
1242 Объявляет — const bool bMultiSelect = Key == EKeys::LeftMouseButton && bIsCtrlKeyDown;
1243 Объявляет — const bool bIsRightClickSelection = Key == EKeys::RightMouseButton && !bIsCtrlKeyDown && !Viewport->KeyState(EKeys::LeftMouseButton);
1245 Если (HitProxy)
1247   Объявляет — const HHitProxy* HitProxyTest = Viewport->GetHitProxy(HitX, HitY);
1248   Если (!ensure(HitProxyTest == HitProxy))
1252     Завершает вызов без значения
1255   Если (HitProxy->IsA(HActor::StaticGetType()))
1257     Объявляет — HActor* ActorHitProxy = static_cast<HActor*>(HitProxy);
1260     Если (ActorHitProxy->Actor == RootActorProxy.Get() && ProjectionMode != EDisplayClusterMeshProjectionType::UV)
1262       Если (ActorHitProxy->PrimComponent && ActorHitProxy->PrimComponent->IsA<UStaticMeshComponent>())
1264         Объявляет — AActor* TracedActor = TraceScreenForActor(View, HitX, HitY);
1265         Вызывает SelectActor(TracedActor, bMultiSelect)
1268     Иначе
1268       Если (ActorProxies.Contains(ActorHitProxy->Actor) && UE::DisplayClusterLightCardEditorUtils::IsProxySelectable(ActorHitProxy->Actor))
1270         Вызывает SelectActor(ActorHitProxy->Actor, bMultiSelect)
1272       Иначе
1272         Если (!bMultiSelect)
1275           Если (!bIsRightClickSelection)
1277             Вызывает SelectActor(nullptr)
1282 Иначе
1285   Если (!bIsRightClickSelection)
1287     Вызывает SelectActor(nullptr)
1291 Вызывает PropagateActorSelection()
1293 Если (bIsRightClickSelection)
1295   Вызывает LightCardEditorViewportPtr.Pin()->SummonContextMenu()
1298 Вызывает FEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
```

<a id="sym-808068"></a>

## FDisplayClusterLightCardEditorViewportClient::BeginCameraMovement

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1301 · function

```
void FDisplayClusterLightCardEditorViewportClient::BeginCameraMovement(bool bHasMovement)
```

AST · строки 1301–1351

```
1307 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
1309   Объявляет — bool bIsLeftRightKeyPressed = false;
1310   Объявляет — bool bIsForwardBackKeyPressed = false;
1312   Цикл — for (uint32 Index = 0; Index < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++Index)
1314     Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(Index);
1315     Обновляет bIsForwardBackKeyPressed операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Forward->GetActiveChord(ChordIndex)->Key)
1316     Обновляет bIsForwardBackKeyPressed операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Backward->GetActiveChord(ChordIndex)->Key)
1318     Обновляет bIsLeftRightKeyPressed операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Left->GetActiveChord(ChordIndex)->Key)
1319     Обновляет bIsLeftRightKeyPressed операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Right->GetActiveChord(ChordIndex)->Key)
1322   Обновляет bIsForwardBackKeyPressed операцией |= с Viewport->KeyState(EKeys::Up)
1323   Обновляет bIsForwardBackKeyPressed операцией |= с Viewport->KeyState(EKeys::Down)
1324   Обновляет bIsLeftRightKeyPressed операцией |= с Viewport->KeyState(EKeys::Left)
1325   Обновляет bIsLeftRightKeyPressed операцией |= с Viewport->KeyState(EKeys::Right)
1329   Если (bIsForwardBackKeyPressed)
1331     Записывает в CameraUserImpulseData->MoveWorldUpDownImpulse значение CameraUserImpulseData->MoveForwardBackwardImpulse
1332     Записывает в CameraUserImpulseData->MoveForwardBackwardImpulse значение 0.0f
1334   Иначе
1334     Если (!bIsForwardBackKeyPressed && !bIsLeftRightKeyPressed)
1337       Записывает в CameraUserImpulseData->MoveForwardBackwardImpulse значение 0.0f
1338       Записывает в CameraUserImpulseData->MoveRightLeftImpulse значение 0.0f
1339       Записывает в CameraUserImpulseData->MoveWorldUpDownImpulse значение 0.0f
1340       Записывает в CameraUserImpulseData->MoveLocalUpDownImpulse значение 0.0f
1343 Иначе
1346   Записывает в CameraUserImpulseData->MoveForwardBackwardImpulse значение 0.0f
1347   Записывает в CameraUserImpulseData->MoveRightLeftImpulse значение 0.0f
1348   Записывает в CameraUserImpulseData->MoveWorldUpDownImpulse значение 0.0f
1349   Записывает в CameraUserImpulseData->MoveLocalUpDownImpulse значение 0.0f
```

<a id="sym-808069"></a>

## FDisplayClusterLightCardEditorViewportClient::GetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1353 · function

```
EMouseCursor::Type FDisplayClusterLightCardEditorViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 1353–1414

```
1355 Объявляет — EMouseCursor::Type MouseCursor = EMouseCursor::Default;
1357 Если (RequiredCursorVisibiltyAndAppearance.bOverrideAppearance && RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible)
1360   Записывает в MouseCursor значение RequiredCursorVisibiltyAndAppearance.RequiredCursor
1362 Иначе
1362   Если (!RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible)
1364     Записывает в MouseCursor значение EMouseCursor::None
1366   Иначе
1366     Если (InViewport->IsCursorVisible() && !bWidgetAxisControlledByDrag)
1368       Вызывает EditorWidget->SetHighlightedAxis(EAxisList::Type::None)
1370       Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(X,Y);
1371       Если (HitProxy)
1373         Вызывает TrySetShouldCheckHitProxy()
1375         Если (HitProxy->IsA(HActor::StaticGetType()))
1377           Объявляет — HActor* ActorHitProxy = static_cast<HActor*>(HitProxy);
1378           Если (ActorHitProxy->Actor == RootActorProxy.Get())
1380             Если (ActorHitProxy->PrimComponent && ActorHitProxy->PrimComponent->IsA<UStaticMeshComponent>())
1382               Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
1387               Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
1389               Если (const AActor* TracedActor = TraceScreenForActor(*View, X, Y))
1391                 Записывает в MouseCursor значение EMouseCursor::Crosshairs
1395           Иначе
1395             Если (ActorProxies.Contains(ActorHitProxy->Actor))
1397               Записывает в MouseCursor значение EMouseCursor::Crosshairs
1400         Иначе
1400           Если (HitProxy->IsA(HWidgetAxis::StaticGetType()))
1402             Объявляет — HWidgetAxis* AxisHitProxy = static_cast<HWidgetAxis*>(HitProxy);
1404             Записывает в MouseCursor значение AxisHitProxy->GetMouseCursor()
1405             Вызывает EditorWidget->SetHighlightedAxis(AxisHitProxy->Axis)
1410 Записывает в CachedMouseX значение X
1411 Записывает в CachedMouseY значение Y
1413 Возвращает MouseCursor
```

<a id="sym-808070"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyDropPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1416 · function

```
void FDisplayClusterLightCardEditorViewportClient::DestroyDropPreviewActors()
```

AST · строки 1416–1431

```
1418 Если (HasDropPreviewActors())
1420   Цикл — for (auto ActorIt = DropPreviewLightCards.CreateConstIterator(); ActorIt; ++ActorIt)
1422     Объявляет — AActor* PreviewActor = (*ActorIt).AsActor();
1423     Если (PreviewActor)
1425       Вызывает IDisplayClusterScenePreview::Get().RemoveActorFromRenderer(PreviewRendererId, PreviewActor)
1426       Вызывает GetWorld()->DestroyActor(PreviewActor)
1429   Вызывает DropPreviewLightCards.Empty()
```

<a id="sym-808071"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateDropPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1433 · function

```
bool FDisplayClusterLightCardEditorViewportClient::UpdateDropPreviewActors(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & bOutDroppedObjectsVisible,UActorFactory * FactoryToUse)
```

AST · строки 1433–1457

```
1436 Записывает в bOutDroppedObjectsVisible значение false
1437 Если (!HasDropPreviewActors())
1439   Возвращает false
1442 Записывает в bNeedsRedraw значение true
1444 Объявляет — const FIntPoint NewMousePos { MouseX, MouseY };
1446 Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : DropPreviewLightCards)
1448   Если (Actor.IsValid())
1450     Вызывает ProjectionHelper->VerifyAndFixActorOrigin(Actor)
1454 Вызывает MoveActorsToPixel(NewMousePos, DropPreviewLightCards)
1456 Возвращает true
```

<a id="sym-808072"></a>

## FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1459 · function

```
bool FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<AActor * > & OutNewActors,bool bOnlyDropOnTarget,bool bCreateDropPreview,bool bSelectActors,UActorFactory * FactoryToUse)
```

AST · строки 1459–1530

```
1463 Если (!LightCardEditorPtr.IsValid() || LightCardEditorPtr.Pin()->GetActiveRootActor() == nullptr)
1465   Возвращает false
1468 Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
1469 Вызывает check(PreviewWorld)
1471 Вызывает DestroyDropPreviewActors()
1473 Вызывает Viewport->InvalidateHitProxy()
1475 Объявляет — bool bSuccess = false;
1477 Если (bSelectActors)
1479   Вызывает SelectedActors.Empty()
1482 Объявляет — TArray<FDisplayClusterWeakStageActorPtr> CreatedLightCards;
1483 Вызывает CreatedLightCards.Reserve(DroppedObjects.Num())
1485 Вызывает SelectActor(nullptr)
1486 Вызывает PropagateActorSelection()
1488 Перебор — for (UObject* DroppedObject : DroppedObjects)
1490   Если (const UDisplayClusterLightCardTemplate* Template = Cast<UDisplayClusterLightCardTemplate>(DroppedObject))
1492     Объявляет — ADisplayClusterLightCardActor* LightCardActor = CastChecked<ADisplayClusterLightCardActor>(LightCardEditorPtr.Pin()->SpawnActor(Template, bCreateDropPreview ? PreviewWorld->GetCurrentLevel() : nullptr, bCreateDropPreview));
1496     Вызывает ProjectionHelper->VerifyAndFixActorOrigin(LightCardActor)
1498     Вызывает CreatedLightCards.Add(LightCardActor)
1500     Если (bCreateDropPreview)
1502       Вызывает DropPreviewLightCards.Add(LightCardActor)
1504       Вызывает LightCardActor->SetFlags(RF_Transient)
1505       Вызывает IDisplayClusterScenePreview::Get().AddActorToRenderer(PreviewRendererId, LightCardActor)
1507     Иначе
1509       Вызывает LightCardActor->UpdatePolygonTexture()
1510       Вызывает LightCardActor->UpdateLightCardMaterialInstance()
1511       Если (bSelectActors)
1513         Вызывает GetOnNextSceneRefresh().AddLambda([this, LightCardActor]() { // Select on next refresh so the persistent level and corresponding proxy has spawned. SelectActor(LightCardActor, true); PropagateActorSelection(); })
1522     Записывает в bSuccess значение true
1526 Объявляет — const FIntPoint NewMousePos { MouseX, MouseY };
1527 Вызывает MoveActorsToPixel(NewMousePos, CreatedLightCards)
1529 Возвращает bSuccess
```

<a id="sym-808073"></a>

## FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates::__anond5dc93760402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1514 · function

```
FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates::__anond5dc93760402()
```

Лямбда AST · строки 1514–1518

```
1513 Захват лямбды — [this, LightCardActor]
1516 Вызывает SelectActor(LightCardActor, true)
1517 Вызывает PropagateActorSelection()
```

<a id="sym-808074"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1532 · function

```
void FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor(ADisplayClusterRootActor * RootActor,bool bForce,EDisplayClusterLightCardEditorProxyType ProxyType,AActor * StageActor)
```

AST · строки 1532–1763

```
1536 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor"), STAT_UpdatePreviewActor, STATGROUP_NDisplayLightCardEditor)
1538 Вызывает check(IsInGameThread())
1540 Если (!StageActor && ((!bForce && RootActor == RootActorLevelInstance.GetEvenIfUnreachable()) || (ProxyTypesRefreshing.Contains(ProxyType) || ProxyTypesRefreshing.Contains(EDisplayClusterLightCardEditorProxyType::All))))
1543   Завершает вызов без значения
1546 Если (StageActor && ActorsRefreshing.Contains(StageActor))
1548   Завершает вызов без значения
1551 Если (StageActor)
1553   Вызывает ActorsRefreshing.Add(StageActor)
1555 Иначе
1557   Вызывает ProxyTypesRefreshing.Add(ProxyType)
1560 Объявляет — auto Finalize = [this, ProxyType, StageActor]() { Viewport->InvalidateHitProxy(); TrySetShouldCheckHitProxy(); if (!StageActor) { ProxyTypesRefreshing.Remove(ProxyType); } OnNextSceneRefreshDelegate.Broadcast(); OnNextSceneRefreshDelegate.Clear(); };
1574 Если (RootActor == nullptr)
1576   Вызывает DestroyProxies(ProxyType)
1577   Вызывает RootActorLevelInstance.Reset()
1579   Вызывает Finalize()
1581 Иначе
1583   Объявляет — const UWorld* PreviewWorld = PreviewScene->GetWorld();
1584   Вызывает check(PreviewWorld)
1586   Объявляет — const TWeakObjectPtr<ADisplayClusterRootActor> RootActorPtr (RootActor);
1587   Объявляет — const TWeakPtr<FDisplayClusterLightCardEditorViewportClient> WeakPtrThis = SharedThis(this);
1589   Объявляет — TWeakObjectPtr<AActor> StageActorWeakPtr(StageActor);
1592   Вызывает PreviewWorld->GetTimerManager().SetTimerForNextTick([=, this]() { DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActorImpl"), STAT_UpdatePreviewActorImpl, STATGROUP_NDisplayLightCardEditor); if (!WeakPtrThis.IsValid()) { return; } if (StageActorWeakPtr.IsValid()) { ActorsRefreshing.Remove(StageActorWeakPtr.Get()); DestroyProxy(StageActorWeakPtr.Get()); } else { DestroyProxies(ProxyType); } if (!RootActorPtr.IsValid()) { Finalize(); return; } RootActorLevelInstance = RootActorPtr; TArray<TObjectPtr<AActor>> ActorProxiesCreated; if (ProxyType == EDisplayClusterLightCardEditorProxyType::All || ProxyType == EDisplayClusterLightCardEditorProxyType::RootActor) { if (!RootActorProxy.IsValid()) { FObjectDuplicationParameters DupeActorParameters(RootActorPtr.Get(), PreviewWorld->GetCurrentLevel()); DupeActorParameters.FlagMask = RF_AllFlags & ~(RF_ArchetypeObject | RF_Transactional); // Keeps archetypes correct in config data. DupeActorParameters.PortFlags = PPF_DuplicateVerbatim; RootActorProxy = CastChecked<ADisplayClusterRootActor>(StaticDuplicateObjectEx(DupeActorParameters)); } // Use root actor from scene to render if (IDisplayClusterViewportManager* ViewportManager = RootActorProxy.IsValid() ? RootActorProxy->GetOrCreateViewportManager() : nullptr) { // Using DCRA from the scene for rendering ViewportManager->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, RootActorPtr.Get()); } PreviewWorld->GetCurrentLevel()->AddLoadedActor(RootActorProxy.Get()); // Draw the geometry map for the proxy stage actor immediately to avoid a race condition where the geometry map could render // before the actor location changes propagate to its component proxies, resulting in an inaccurate proxy geometry map RootActorProxy->GetStageGeometryComponent()->Invalidate(true); // Spawned actor will take the transform values from the template, so manually reset them to zero here RootActorProxy->SetActorLocation(FVector::ZeroVector); RootActorProxy->SetActorRotation(FRotator::ZeroRotator); ProjectionOriginComponent = FindProjectionOriginComponent(RootActorProxy.Get()); ProjectionHelper->SetLevelInstanceRootActor(*RootActorLevelInstance); ProjectionHelper->SetEditorViewportClient(AsShared()); //@Todo: In the case when RootActorProxy is not recreated each time it is changed: // the DCRA Copy cfg from RootActorLevelInstance to RootActorProxy every tick (do not recreate local DCRA) if (UDisplayClusterConfigurationData* ProxyConfig = RootActorProxy->GetConfigData()) { // Disable lightcards so that it doesn't try to update the ones in the level instance world.
					ProxyConfig->StageSettings.Lightcard.bEnable = false;
				}

				FBox BoundingBox = RootActorProxy->GetComponentsBoundingBox();
				RootActorBoundingRadius = FMath::Max(BoundingBox.Min.Length(), BoundingBox.Max.Length());

				// Set translucency sort priority of root actor proxy primitive components so that actors that are flush with screens are rendered on top of them
				RootActorProxy->ForEachComponent<UPrimitiveComponent>(false, [](UPrimitiveComponent* InPrimitiveComponent)
				{
					InPrimitiveComponent->SetTranslucentSortPriority(-10);
				});
			}

			// Use custom settings for root actor.
			FDisplayClusterRootActorPropertyOverrides PropertyOverrides;
			{
				PropertyOverrides.bPreviewICVFXFrustums = false;
				PropertyOverrides.bEnablePreviewTechvis = false;
				PropertyOverrides.bPreviewEnableOverlayMaterial = false;
				PropertyOverrides.bFreezePreviewRender = false;

				PropertyOverrides.bPreviewEnablePostProcess = true;
				PropertyOverrides.bPreviewEnable = true;

				// Can render a DCRA preview without the HoldoutComposite plugin.
				PropertyOverrides.bPreviewEnableHoldoutComposite = false;

				PropertyOverrides.PreviewSetttingsSource = EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor;
			}

			// Filter out any primitives hidden in game except screen components
			IDisplayClusterScenePreview::Get().SetRendererRootActor(PreviewRendererId, RootActorProxy.Get(), PropertyOverrides);

			if (ProxyType == EDisplayClusterLightCardEditorProxyType::All ||
				ProxyType == EDisplayClusterLightCardEditorProxyType::StageActor)
			{
				SelectActor(nullptr);

				if (LightCardEditorPtr.IsValid())
				{
					if (StageActorWeakPtr.IsValid())
					{
						if (AActor* ActorProxy = CreateStageActorProxy(StageActorWeakPtr.Get()))
						{
							ActorProxiesCreated.Add(ActorProxy);
						}
					}
					else
					{
						TArray<AActor*> ManagedActors = LightCardEditorPtr.Pin()->FindAllManagedActors();
						for (AActor* Actor : ManagedActors)
						{
							if (AActor* ActorProxy = CreateStageActorProxy(Actor))
							{
								ActorProxiesCreated.Add(ActorProxy);
							}
						}
					}
				}

				// Update the selected light card proxies to match the currently selected light cards in the light card list
				TArray<AActor*> CurrentlySelectedActors;
				if (LightCardEditorPtr.IsValid())
				{
					LightCardEditorPtr.Pin()->GetSelectedActors(CurrentlySelectedActors);
				}

				SelectActors(CurrentlySelectedActors);
			}

			// Make sure proxies are added to the renderer. Necessary for selections to render even if stage actors were not modified but root actor was updated
			for (const TObjectPtr<AActor>& ActorProxy : ActorProxiesCreated)
			{
				// Hack - CL 23230783 sets CCW meshes to hidden which causes problems with selection, so always add CCWs to the renderer.
				// Updating to include all stage actors now that CCRs are also supported.
				bool bIsStageActor = false;
				for (const UClass* Class = ActorProxy->GetClass(); Class && (UObject::StaticClass() != Class); Class = Class->GetSuperClass())
				{
					if (Class->ImplementsInterface(UDisplayClusterStageActor::StaticClass()))
					{
						bIsStageActor = true;
						break;
					}
				}
				
				IDisplayClusterScenePreview::Get().AddActorToRenderer(PreviewRendererId,
					ActorProxy, [this, ActorProxy, bIsStageActor](const UPrimitiveComponent* PrimitiveComponent)
				{
					// Always add the light card mesh component to the renderer's scene even if it is marked hidden in game, since UV light cards will purposefully // hide the light card mesh since it isn't supposed to exist in 3D space. The light card mesh will be appropriately filtered when the scene is // rendered based on the projection mode if (PrimitiveComponent->GetFName() == TEXT("LightCard") || bIsStageActor) { return true; } return !PrimitiveComponent->bHiddenInGame; }); } Finalize(); })
```

<a id="sym-808075"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1561 · function

```
FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760502()
```

Лямбда AST · строки 1561–1572

```
1560 Захват лямбды — [this, ProxyType, StageActor]
1562 Вызывает Viewport->InvalidateHitProxy()
1563 Вызывает TrySetShouldCheckHitProxy()
1565 Если (!StageActor)
1567   Вызывает ProxyTypesRefreshing.Remove(ProxyType)
1570 Вызывает OnNextSceneRefreshDelegate.Broadcast()
1571 Вызывает OnNextSceneRefreshDelegate.Clear()
```

<a id="sym-808076"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1593 · function

```
FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602()
```

Лямбда AST · строки 1593–1761

```
1592 Захват лямбды — [=, this]
1594 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActorImpl"), STAT_UpdatePreviewActorImpl, STATGROUP_NDisplayLightCardEditor)
1596 Если (!WeakPtrThis.IsValid())
1598   Завершает вызов без значения
1601 Если (StageActorWeakPtr.IsValid())
1603   Вызывает ActorsRefreshing.Remove(StageActorWeakPtr.Get())
1604   Вызывает DestroyProxy(StageActorWeakPtr.Get())
1606 Иначе
1608   Вызывает DestroyProxies(ProxyType)
1611 Если (!RootActorPtr.IsValid())
1613   Вызывает Finalize()
1614   Завершает вызов без значения
1617 Записывает в RootActorLevelInstance значение RootActorPtr
1619 Объявляет — TArray<TObjectPtr<AActor>> ActorProxiesCreated;
1621 Если (ProxyType == EDisplayClusterLightCardEditorProxyType::All || ProxyType == EDisplayClusterLightCardEditorProxyType::RootActor)
1624   Если (!RootActorProxy.IsValid())
1626     Объявляет — FObjectDuplicationParameters DupeActorParameters(RootActorPtr.Get(), PreviewWorld->GetCurrentLevel());
1627     Записывает в DupeActorParameters.FlagMask значение RF_AllFlags & ~(RF_ArchetypeObject | RF_Transactional)
1628     Записывает в DupeActorParameters.PortFlags значение PPF_DuplicateVerbatim
1630     Записывает в RootActorProxy значение CastChecked<ADisplayClusterRootActor>(StaticDuplicateObjectEx(DupeActorParameters))
1634   Если (IDisplayClusterViewportManager* ViewportManager = RootActorProxy.IsValid() ? RootActorProxy->GetOrCreateViewportManager() : nullptr)
1637     Вызывает ViewportManager->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, RootActorPtr.Get())
1640   Вызывает PreviewWorld->GetCurrentLevel()->AddLoadedActor(RootActorProxy.Get())
1644   Вызывает RootActorProxy->GetStageGeometryComponent()->Invalidate(true)
1647   Вызывает RootActorProxy->SetActorLocation(FVector::ZeroVector)
1648   Вызывает RootActorProxy->SetActorRotation(FRotator::ZeroRotator)
1650   Записывает в ProjectionOriginComponent значение FindProjectionOriginComponent(RootActorProxy.Get())
1652   Вызывает ProjectionHelper->SetLevelInstanceRootActor(*RootActorLevelInstance)
1653   Вызывает ProjectionHelper->SetEditorViewportClient(AsShared())
1657   Если (UDisplayClusterConfigurationData* ProxyConfig = RootActorProxy->GetConfigData())
1660     Записывает в ProxyConfig->StageSettings.Lightcard.bEnable значение false
1663   Объявляет — FBox BoundingBox = RootActorProxy->GetComponentsBoundingBox();
1664   Записывает в RootActorBoundingRadius значение FMath::Max(BoundingBox.Min.Length(), BoundingBox.Max.Length())
1667   Вызывает RootActorProxy->ForEachComponent<UPrimitiveComponent>(false, [](UPrimitiveComponent* InPrimitiveComponent) { InPrimitiveComponent->SetTranslucentSortPriority(-10); })
1674 Объявляет — FDisplayClusterRootActorPropertyOverrides PropertyOverrides;
1676 Записывает в PropertyOverrides.bPreviewICVFXFrustums значение false
1677 Записывает в PropertyOverrides.bEnablePreviewTechvis значение false
1678 Записывает в PropertyOverrides.bPreviewEnableOverlayMaterial значение false
1679 Записывает в PropertyOverrides.bFreezePreviewRender значение false
1681 Записывает в PropertyOverrides.bPreviewEnablePostProcess значение true
1682 Записывает в PropertyOverrides.bPreviewEnable значение true
1685 Записывает в PropertyOverrides.bPreviewEnableHoldoutComposite значение false
1687 Записывает в PropertyOverrides.PreviewSetttingsSource значение EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor
1691 Вызывает IDisplayClusterScenePreview::Get().SetRendererRootActor(PreviewRendererId, RootActorProxy.Get(), PropertyOverrides)
1693 Если (ProxyType == EDisplayClusterLightCardEditorProxyType::All || ProxyType == EDisplayClusterLightCardEditorProxyType::StageActor)
1696   Вызывает SelectActor(nullptr)
1698   Если (LightCardEditorPtr.IsValid())
1700     Если (StageActorWeakPtr.IsValid())
1702       Если (AActor* ActorProxy = CreateStageActorProxy(StageActorWeakPtr.Get()))
1704         Вызывает ActorProxiesCreated.Add(ActorProxy)
1707     Иначе
1709       Объявляет — TArray<AActor*> ManagedActors = LightCardEditorPtr.Pin()->FindAllManagedActors();
1710       Перебор — for (AActor* Actor : ManagedActors)
1712         Если (AActor* ActorProxy = CreateStageActorProxy(Actor))
1714           Вызывает ActorProxiesCreated.Add(ActorProxy)
1721   Объявляет — TArray<AActor*> CurrentlySelectedActors;
1722   Если (LightCardEditorPtr.IsValid())
1724     Вызывает LightCardEditorPtr.Pin()->GetSelectedActors(CurrentlySelectedActors)
1727   Вызывает SelectActors(CurrentlySelectedActors)
1731 Перебор — for (const TObjectPtr<AActor>& ActorProxy : ActorProxiesCreated)
1735   Объявляет — bool bIsStageActor = false;
1736   Цикл — for (const UClass* Class = ActorProxy->GetClass(); Class && (UObject::StaticClass() != Class); Class = Class->GetSuperClass())
1738     Если (Class->ImplementsInterface(UDisplayClusterStageActor::StaticClass()))
1740       Записывает в bIsStageActor значение true
1741       Выходит из ближайшего цикла или switch — break;
1745   Вызывает IDisplayClusterScenePreview::Get().AddActorToRenderer(PreviewRendererId, ActorProxy, [this, ActorProxy, bIsStageActor](const UPrimitiveComponent* PrimitiveComponent) { // Always add the light card mesh component to the renderer's scene even if it is marked hidden in game, since UV light cards will purposefully
					// hide the light card mesh since it isn't supposed to exist in 3D space. The light card mesh will be appropriately filtered when the scene is // rendered based on the projection mode if (PrimitiveComponent->GetFName() == TEXT("LightCard") || bIsStageActor) { return true; } return !PrimitiveComponent->bHiddenInGame; })
1760 Вызывает Finalize()
```

<a id="sym-808077"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602::__anond5dc93760702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1668 · function

```
FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602::__anond5dc93760702(UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 1668–1670

```
1667 Захват лямбды — []
1669 Вызывает InPrimitiveComponent->SetTranslucentSortPriority(-10)
```

<a id="sym-808078"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602::__anond5dc93760802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1747 · function

```
FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor::__anond5dc93760602::__anond5dc93760802(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 1747–1757

```
1746 Захват лямбды — [this, ActorProxy, bIsStageActor]
1751 Если (PrimitiveComponent->GetFName() == TEXT("LightCard") || bIsStageActor)
1753   Возвращает true
1756 Возвращает !PrimitiveComponent->bHiddenInGame
```

<a id="sym-808079"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1765 · function

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms()
```

AST · строки 1765–1780

```
1767 Если (RootActorLevelInstance.IsValid())
1769   Если (RootActorProxy.IsValid())
1772     Вызывает RootActorProxy->SetActorScale3D(RootActorLevelInstance->GetActorScale3D())
1775   Перебор — for (const FActorProxy& ActorProxy : ActorProxies)
1777     Вызывает UpdateProxyTransforms(ActorProxy)
```

<a id="sym-808080"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransformFromLevelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1782 · function

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransformFromLevelInstance(AActor * InLevelInstance)
```

AST · строки 1782–1788

```
1784 Если (const FActorProxy* ActorProxy = FindActorProxyFromLevelInstance(InLevelInstance))
1786   Вызывает UpdateProxyTransforms(*ActorProxy)
```

<a id="sym-808081"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1790 · function

```
void FDisplayClusterLightCardEditorViewportClient::DestroyProxies(EDisplayClusterLightCardEditorProxyType ProxyType)
```

AST · строки 1790–1848

```
1793 Объявляет — FScopeLock Lock(&SpriteComponentCS);
1796 Выбор ветви — switch (ProxyType)
1798   Ветка EDisplayClusterLightCardEditorProxyType::RootActor
1799     Если (RootActorProxy.IsValid())
1801       Вызывает IDisplayClusterScenePreview::Get().RemoveActorFromRenderer(PreviewRendererId, RootActorProxy.Get())
1803     Выходит из ближайшего цикла или switch — break;
1805   Ветка EDisplayClusterLightCardEditorProxyType::StageActor
1806     Перебор — for (const FActorProxy& ActorProxy : ActorProxies)
1808       Если (ActorProxy.Proxy.IsValid())
1810         Вызывает IDisplayClusterScenePreview::Get().RemoveActorFromRenderer(PreviewRendererId, ActorProxy.Proxy.AsActor())
1813     Выходит из ближайшего цикла или switch — break;
1815   Ветка EDisplayClusterLightCardEditorProxyType::All
1816   Ветка default
1817     Вызывает IDisplayClusterScenePreview::Get().ClearRendererScene(PreviewRendererId)
1818     Выходит из ближайшего цикла или switch — break;
1821 Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
1822 Вызывает check(PreviewWorld)
1824 Если (ProxyType == EDisplayClusterLightCardEditorProxyType::All || ProxyType == EDisplayClusterLightCardEditorProxyType::RootActor)
1827   Если (RootActorProxy.IsValid())
1829     Вызывает PreviewWorld->EditorDestroyActor(RootActorProxy.Get(), false)
1830     Вызывает RootActorProxy.Reset()
1834 Если (ProxyType == EDisplayClusterLightCardEditorProxyType::All || ProxyType == EDisplayClusterLightCardEditorProxyType::StageActor)
1837   Перебор — for (const FActorProxy& ActorProxy : ActorProxies)
1839     Если (ActorProxy.Proxy.IsValid())
1841       Вызывает PreviewWorld->EditorDestroyActor(ActorProxy.Proxy.AsActor(), false)
1845   Вызывает ActorProxies.Empty()
1846   Вызывает BillboardComponentProxies.Empty()
```

<a id="sym-808082"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1850 · function

```
void FDisplayClusterLightCardEditorViewportClient::DestroyProxy(AActor * Actor)
```

AST · строки 1850–1879

```
1852 Если (const FActorProxy* ActorProxy = FindActorProxyFromActor(Actor))
1854   Если (AActor* ActualProxy = ActorProxy->Proxy.AsActor())
1856     Вызывает ActorProxies.RemoveAll([ActualProxy](const FActorProxy& OtherProxy) { return OtherProxy == ActualProxy; })
1861     Объявляет — FScopeLock Lock(&SpriteComponentCS);
1863     Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
1864     Вызывает check(PreviewWorld)
1865     Вызывает IDisplayClusterScenePreview::Get().RemoveActorFromRenderer(PreviewRendererId, ActualProxy)
1866     Вызывает PreviewWorld->EditorDestroyActor(ActualProxy, false)
1868     Вызывает BillboardComponentProxies.RemoveAll([ActualProxy](const TWeakObjectPtr<UBillboardComponent>& BillboardComponent) { return !BillboardComponent.IsValid() || BillboardComponent->GetOwner() == ActualProxy; })
1873     Вызывает WidgetComponentProxies.RemoveAll([ActualProxy](const TWeakObjectPtr<UWidgetComponent>& WidgetComponent) { return !WidgetComponent.IsValid() || WidgetComponent->GetOwner() == ActualProxy; })
```

<a id="sym-808083"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1857 · function

```
FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760902(const FActorProxy& OtherProxy)
```

Лямбда AST · строки 1857–1859

```
1856 Захват лямбды — [ActualProxy]
1858 Возвращает OtherProxy == ActualProxy
```

<a id="sym-808084"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1869 · function

```
FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760a02(const TWeakObjectPtr<UBillboardComponent>& BillboardComponent)
```

Лямбда AST · строки 1869–1871

```
1868 Захват лямбды — [ActualProxy]
1870 Возвращает !BillboardComponent.IsValid() || BillboardComponent->GetOwner() == ActualProxy
```

<a id="sym-808085"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1874 · function

```
FDisplayClusterLightCardEditorViewportClient::DestroyProxy::__anond5dc93760b02(const TWeakObjectPtr<UWidgetComponent>& WidgetComponent)
```

Лямбда AST · строки 1874–1876

```
1873 Захват лямбды — [ActualProxy]
1875 Возвращает !WidgetComponent.IsValid() || WidgetComponent->GetOwner() == ActualProxy
```

<a id="sym-808086"></a>

## FDisplayClusterLightCardEditorViewportClient::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1881 · function

```
void FDisplayClusterLightCardEditorViewportClient::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

AST · строки 1881–1894

```
1883 Вызывает SelectActor(nullptr)
1884 Перебор — for (AActor* Actor : ActorsToSelect)
1886   Если (const FActorProxy* FoundProxy = ActorProxies.FindByKey(Actor))
1888     Если (FoundProxy->Proxy.IsValid())
1890       Вызывает SelectActor(FoundProxy->Proxy.AsActor(), true)
```

<a id="sym-808087"></a>

## FDisplayClusterLightCardEditorViewportClient::HasSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1896 · function

```
bool FDisplayClusterLightCardEditorViewportClient::HasSelection() const
```

AST · строки 1896–1899

```
1898 Возвращает SelectedActors.Num() > 0
```

<a id="sym-808088"></a>

## FDisplayClusterLightCardEditorViewportClient::SetEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1901 · function

```
void FDisplayClusterLightCardEditorViewportClient::SetEditorWidgetMode(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode)
```

AST · строки 1901–1910

```
1904 Если (InWidgetMode != FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate)
1906   Записывает в EditorWidgetCoordinateSystem значение FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical
1909 Вызывает EditorWidget->SetWidgetMode(InWidgetMode)
```

<a id="sym-808089"></a>

## FDisplayClusterLightCardEditorViewportClient::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1912 · function

```
void FDisplayClusterLightCardEditorViewportClient::SetProjectionMode(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType InViewportType)
```

AST · строки 1912–1942

```
1914 Вызывает SaveProjectionCameraTransform()
1916 Записывает в ProjectionMode значение InProjectionMode
1917 Записывает в RenderViewportType значение InViewportType
1919 Объявляет — UDisplayClusterLightCardEditorSettings* Settings = GetMutableDefault<UDisplayClusterLightCardEditorSettings>();
1921 Записывает в Settings->ProjectionMode значение ProjectionMode
1922 Записывает в Settings->RenderViewportType значение InViewportType
1923 Вызывает Settings->PostEditChange()
1924 Вызывает Settings->SaveConfig()
1926 Вызывает ProjectionHelper->SetProjectionMode(ProjectionMode)
1927 Вызывает ProjectionHelper->SetIsOrthographic(InViewportType != LVT_Perspective)
1929 Вызывает RestoreProjectionCameraTransform()
1931 Объявляет — const float WidgetScale = ProjectionMode == EDisplayClusterMeshProjectionType::Azimuthal ? 0.5f : 1.0f;
1932 Вызывает EditorWidget->SetWidgetScale(WidgetScale)
1934 Записывает в ProjectionOriginComponent значение FindProjectionOriginComponent(RootActorProxy.Get())
1936 Если (Viewport)
1938   Вызывает Viewport->InvalidateHitProxy()
1941 Вызывает TrySetShouldCheckHitProxy()
```

<a id="sym-808090"></a>

## FDisplayClusterLightCardEditorViewportClient::GetProjectionModeFOV

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1944 · function

```
float FDisplayClusterLightCardEditorViewportClient::GetProjectionModeFOV(EDisplayClusterMeshProjectionType InProjectionMode) const
```

AST · строки 1944–1958

```
1946 Объявляет — int32 ProjectionModeIndex = (int32)InProjectionMode;
1947 Если (ProjectionViewConfigurations.Num() > ProjectionModeIndex)
1949   Объявляет — const bool bIsOrthographic = RenderViewportType != ELevelViewportType::LVT_Perspective;
1950   Возвращает bIsOrthographic ? ProjectionViewConfigurations[ProjectionModeIndex].OrthographicFOV : ProjectionViewConfigurations[ProjectionModeIndex].PerspectiveFOV
1954 Иначе
1956   Возвращает ViewFOV
```

<a id="sym-808091"></a>

## FDisplayClusterLightCardEditorViewportClient::SetProjectionModeFOV

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1960 · function

```
void FDisplayClusterLightCardEditorViewportClient::SetProjectionModeFOV(EDisplayClusterMeshProjectionType InProjectionMode,float NewFOV)
```

AST · строки 1960–1982

```
1962 Объявляет — int32 ProjectionModeIndex = (int32)InProjectionMode;
1963 Если (ProjectionViewConfigurations.Num() > ProjectionModeIndex)
1965   Объявляет — const bool bIsOrthographic = RenderViewportType != ELevelViewportType::LVT_Perspective;
1966   Если (bIsOrthographic)
1968     Записывает в ProjectionViewConfigurations[ProjectionModeIndex].OrthographicFOV значение NewFOV
1970   Иначе
1972     Записывает в ProjectionViewConfigurations[ProjectionModeIndex].PerspectiveFOV значение NewFOV
1975 Иначе
1977   Записывает в ViewFOV значение NewFOV
1980 Вызывает Viewport->InvalidateHitProxy()
1981 Вызывает TrySetShouldCheckHitProxy()
```

<a id="sym-808092"></a>

## FDisplayClusterLightCardEditorViewportClient::ResetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 1984 · function

```
void FDisplayClusterLightCardEditorViewportClient::ResetCamera(bool bLocationOnly)
```

AST · строки 1984–2002

```
1986 Объявляет — FVector Location = FVector::ZeroVector;
1987 Если (ProjectionOriginComponent.IsValid())
1989   Записывает в Location значение ProjectionOriginComponent->GetComponentLocation()
1992 Вызывает SetViewLocation(Location)
1994 Если (bLocationOnly)
1996   Завершает вызов без значения
1999 Вызывает SetProjectionMode(GetProjectionMode(), GetRenderViewportType())
2001 Вызывает ResetProjectionViewConfigurations()
```

<a id="sym-808093"></a>

## FDisplayClusterLightCardEditorViewportClient::FrameSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2004 · function

```
void FDisplayClusterLightCardEditorViewportClient::FrameSelection()
```

AST · строки 2004–2103

```
2006 Объявляет — TArray<FVector> SelectionPositions;
2007 Объявляет — FVector AveragePosition = FVector::ZeroVector;
2009 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
2011   Объявляет — FVector2D AverageUVCoords = FVector2D::ZeroVector;
2013   Объявляет — const float UVPlaneSize = ADisplayClusterLightCardActor::UVPlaneDefaultSize;
2014   Объявляет — const float UVPlaneDistance = ADisplayClusterLightCardActor::UVPlaneDefaultDistance;
2016   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : SelectedActors)
2018     Если (Actor.IsValid() && Actor->IsUVActor())
2020       Объявляет — const FVector2D UVCoords = Actor->GetUVCoordinates();
2021       Объявляет — const FVector ProxyPosition = FVector(UVPlaneDistance, UVPlaneSize * (UVCoords.X - 0.5f), UVPlaneSize * (0.5f - UVCoords.Y));
2022       Обновляет AverageUVCoords операцией += с Actor->GetUVCoordinates()
2023       Вызывает SelectionPositions.Add(ProxyPosition)
2027   Если (SelectionPositions.Num())
2029     Обновляет AverageUVCoords операцией /= с SelectionPositions.Num()
2030     Записывает в AveragePosition значение FVector(UVPlaneDistance, UVPlaneSize *(AverageUVCoords.X - 0.5f), UVPlaneSize * (0.5f - AverageUVCoords.Y))
2032     Объявляет — const FVector ViewLocation = FVector(0.0f, AveragePosition.Y, AveragePosition.Z);
2033     Вызывает SetViewLocation(ViewLocation)
2036 Иначе
2038   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : SelectedActors)
2040     Если (Actor.IsValid() && !Actor->IsUVActor())
2042       Объявляет — const FVector ActorPosition = Actor->GetStageActorTransform().GetLocation() - GetViewLocation();
2043       Обновляет AveragePosition операцией += с ActorPosition
2044       Вызывает SelectionPositions.Add(ActorPosition)
2048   Если (SelectionPositions.Num())
2050     Обновляет AveragePosition операцией /= с SelectionPositions.Num()
2052     Вызывает SetViewRotation(AveragePosition.GetSafeNormal().ToOrientationRotator())
2056 Если (SelectionPositions.Num() > 1)
2060   Объявляет — float MaxTheta = 0;
2061   Если (RenderViewportType == ELevelViewportType::LVT_Perspective)
2064     Объявляет — const FVector NormalizedAveragePos = AveragePosition.GetSafeNormal();
2065     Перебор — for (const FVector& SelectionPosition : SelectionPositions)
2067       Объявляет — float Theta = FMath::RadiansToDegrees(FMath::Acos(SelectionPosition.GetSafeNormal() | NormalizedAveragePos));
2068       Записывает в MaxTheta значение FMath::Clamp(MaxTheta, Theta, 90.0f)
2071   Иначе
2076     Объявляет — const FMatrix ViewBasis = FRotationMatrix::MakeFromX(AveragePosition.GetSafeNormal());
2078     Объявляет — FBox FrameBounds(EForceInit::ForceInit);
2079     Перебор — for (const FVector& SelectionPosition : SelectionPositions)
2081       Объявляет — const FVector ViewPosition = ViewBasis.TransformVector(SelectionPosition);
2082       Обновляет FrameBounds операцией += с ViewPosition
2085     Объявляет — const FVector2D FrameSize(FrameBounds.GetSize().Y, FrameBounds.GetSize().Z);
2086     Объявляет — const FVector2D ViewportSize = Viewport->GetSizeXY();
2087     Объявляет — const float DPIScale = GetDPIScale();
2089     Объявляет — const float ThetaX = FMath::Atan(2 * DPIScale * FrameSize.X / ViewportSize.X);
2090     Объявляет — const float ThetaY = FMath::Atan(2 * DPIScale * FrameSize.Y / ViewportSize.Y);
2091     Записывает в MaxTheta значение FMath::RadiansToDegrees(FMath::Max(ThetaX, ThetaY))
2095   Объявляет — const float HalfFOV = 0.5f * GetProjectionModeFOV(ProjectionMode);
2096   Если (MaxTheta > HalfFOV)
2099     Объявляет — const float NewFOV = FMath::DivideAndRoundUp(2.0f * MaxTheta, FOVScrollIncrement) * FOVScrollIncrement;
2100     Вызывает SetProjectionModeFOV(ProjectionMode, FMath::Clamp(NewFOV, CameraController->GetConfig().MinimumAllowedFOV, CameraController->GetConfig().MaximumAllowedFOV))
```

<a id="sym-808094"></a>

## FDisplayClusterLightCardEditorViewportClient::CycleCoordinateSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2105 · function

```
void FDisplayClusterLightCardEditorViewportClient::CycleCoordinateSystem()
```

AST · строки 2105–2115

```
2107 Если (EditorWidgetCoordinateSystem == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian)
2109   Вызывает SetCoordinateSystem(FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical)
2111 Иначе
2113   Вызывает SetCoordinateSystem(FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian)
```

<a id="sym-808095"></a>

## FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2117 · function

```
void FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem(FDisplayClusterLightCardEditorHelper::ECoordinateSystem NewCoordinateSystem)
```

AST · строки 2117–2124

```
2120 Если (EditorWidget->GetWidgetMode() == FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate)
2122   Записывает в EditorWidgetCoordinateSystem значение NewCoordinateSystem
```

<a id="sym-808096"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveActorTo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2126 · function

```
void FDisplayClusterLightCardEditorViewportClient::MoveActorTo(const FDisplayClusterWeakStageActorPtr & Actor,const FDisplayClusterLightCardEditorHelper::FSphericalCoordinates & SphericalCoords) const
```

Передаёт управление ProjectionHelper->MoveActorsTo с аргументами { Actor }, SphericalCoords. Сам вызов записан как отдельная инструкция.

AST · строки 2126–2129

```
2128 Вызывает ProjectionHelper->MoveActorsTo({ Actor }, SphericalCoords)
```

<a id="sym-808097"></a>

## FDisplayClusterLightCardEditorViewportClient::CenterActorInView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2131 · function

```
void FDisplayClusterLightCardEditorViewportClient::CenterActorInView(const FDisplayClusterWeakStageActorPtr & Actor)
```

AST · строки 2131–2149

```
2133 Вызывает ProjectionHelper->VerifyAndFixActorOrigin(Actor)
2135 Если (Actor->IsUVActor())
2137   Вызывает Actor->SetUVCoordinates(FVector2D(0.5, 0.5))
2139 Иначе
2141   Вызывает MoveActorTo(Actor, FDisplayClusterLightCardEditorHelper::FSphericalCoordinates(GetViewRotation().RotateVector(FVector::ForwardVector)))
2145 Если (Actor->IsProxy())
2147   Вызывает PropagateActorTransform(Actor)
```

<a id="sym-808098"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2151 · function

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedActorsToPixel(const FIntPoint & PixelPos)
```

Передаёт управление MoveActorsToPixel с аргументами PixelPos, SelectedActors. Сам вызов записан как отдельная инструкция.

AST · строки 2151–2154

```
2153 Вызывает MoveActorsToPixel(PixelPos, SelectedActors)
```

<a id="sym-808099"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2156 · function

```
void FDisplayClusterLightCardEditorViewportClient::MoveActorsToPixel(const FIntPoint & PixelPos,const TArray<FDisplayClusterWeakStageActorPtr> & InActors)
```

AST · строки 2156–2179

```
2158 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()) );
2165 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
2167 Вызывает ProjectionHelper->MoveActorsToPixel(InActors, PixelPos, *View)
2170 Перебор — for (const FDisplayClusterWeakStageActorPtr& LightCard : InActors)
2172   Если (LightCard.IsValid() && ((LightCard->IsUVActor() && ProjectionMode == EDisplayClusterMeshProjectionType::UV) || (!LightCard->IsUVActor() && ProjectionMode != EDisplayClusterMeshProjectionType::UV)))
2176     Вызывает PropagateActorTransform(LightCard)
```

<a id="sym-808100"></a>

## FDisplayClusterLightCardEditorViewportClient::BeginTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2181 · function

```
void FDisplayClusterLightCardEditorViewportClient::BeginTransaction(const FText & Description)
```

Передаёт управление GEditor->BeginTransaction с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 2181–2184

```
2183 Вызывает GEditor->BeginTransaction(Description)
```

<a id="sym-808101"></a>

## FDisplayClusterLightCardEditorViewportClient::EndTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2186 · function

```
void FDisplayClusterLightCardEditorViewportClient::EndTransaction()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2186–2189

```
2188 Вызывает GEditor->EndTransaction()
```

<a id="sym-808102"></a>

## FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2191 · function

```
void FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents(TArray<UPrimitiveComponent * > & OutPrimitiveComponents)
```

AST · строки 2191–2197

```
2193 Вызывает RootActorProxy->ForEachComponent<UPrimitiveComponent>(true, [&](UPrimitiveComponent* PrimitiveComponent) { OutPrimitiveComponents.Add(PrimitiveComponent); })
```

<a id="sym-808103"></a>

## FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents::__anond5dc93760c02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2194 · function

```
FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents::__anond5dc93760c02(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 2194–2196

```
2193 Захват лямбды — [&]
2195 Вызывает OutPrimitiveComponents.Add(PrimitiveComponent)
```

<a id="sym-808104"></a>

## FDisplayClusterLightCardEditorViewportClient::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2199 · function

```
void FDisplayClusterLightCardEditorViewportClient::GetSceneViewInitOptions(FSceneViewInitOptions & OutViewInitOptions)
```

AST · строки 2199–2229

```
2201 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
2202 Объявляет — const FRotator& ViewRotation = ViewTransform.GetRotation();
2203 Объявляет — const FMatrix RotationMatrix = CalcViewRotationMatrix(ViewRotation);
2205 Объявляет — FSceneViewInitOptions ViewInitOptions;
2206 Вызывает ProjectionHelper->GetSceneViewInitOptions( ViewInitOptions, GetProjectionModeFOV(ProjectionMode), Viewport->GetSizeXY(), ViewTransform.GetLocation(), ViewTransform.GetRotation(), GetDefault<ULevelEditorViewportSettings>()->AspectRatioAxisConstraint, GetNearClipPlane(), &RotationMatrix, GetDPIScale() )
2218 Записывает в ViewInitOptions.SceneViewStateInterface значение ViewState.GetReference()
2219 Записывает в ViewInitOptions.ViewElementDrawer значение this
2221 Записывает в ViewInitOptions.BackgroundColor значение GetBackgroundColor()
2223 Операция — ViewInitOptions.EditorViewBitflag = (uint64)1 << ViewIndex, // send the bit for this view - each actor will check it's visibility bits against this ViewInitOptions.OverrideFarClippingPlaneDistance = GetFarClipPlaneOverride()
2226 Записывает в ViewInitOptions.CursorPos значение CurrentMousePos
2228 Записывает в OutViewInitOptions значение ViewInitOptions
```

<a id="sym-808105"></a>

## FDisplayClusterLightCardEditorViewportClient::GetNormalMapSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2231 · function

```
void FDisplayClusterLightCardEditorViewportClient::GetNormalMapSceneViewInitOptions(FIntPoint NormalMapSize,float NormalMapFOV,const FVector & ViewDirection,FSceneViewInitOptions & OutViewInitOptions)
```

AST · строки 2231–2283

```
2233 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
2235 Записывает в OutViewInitOptions.ViewLocation значение ProjectionOriginComponent.IsValid() ? ProjectionOriginComponent->GetComponentLocation() : FVector::ZeroVector
2236 Записывает в OutViewInitOptions.ViewRotation значение ViewDirection.Rotation()
2237 Записывает в OutViewInitOptions.ViewOrigin значение OutViewInitOptions.ViewLocation
2239 Вызывает OutViewInitOptions.SetViewRectangle(FIntRect(0, 0, NormalMapSize.X, NormalMapSize.Y))
2241 Объявляет — AWorldSettings* WorldSettings = nullptr;
2242 Если (GetScene() != nullptr && GetScene()->GetWorld() != nullptr)
2244   Записывает в WorldSettings значение GetScene()->GetWorld()->GetWorldSettings()
2247 Если (WorldSettings != nullptr)
2249   Записывает в OutViewInitOptions.WorldToMetersScale значение WorldSettings->WorldToMeters
2253 Записывает в OutViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(OutViewInitOptions.ViewRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
2259 Объявляет — const float MinZ = GetNearClipPlane();
2260 Объявляет — const float MaxZ = FMath::Max(RootActorBoundingRadius, MinZ);
2263 Объявляет — const float MatrixFOV = FMath::Max(0.001f, NormalMapFOV) * (float)PI / 360.0f;
2265 Объявляет — const float XAxisMultiplier = 1.0f;
2266 Объявляет — const float YAxisMultiplier = 1.0f;
2268 Записывает в OutViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ)
2276 Записывает в OutViewInitOptions.SceneViewStateInterface значение ViewState.GetReference()
2277 Записывает в OutViewInitOptions.ViewElementDrawer значение this
2279 Операция — OutViewInitOptions.EditorViewBitflag = (uint64)1 << ViewIndex, // send the bit for this view - each actor will check it's visibility bits against this OutViewInitOptions.FOV = NormalMapFOV
2282 Записывает в OutViewInitOptions.OverrideFarClippingPlaneDistance значение GetFarClipPlaneOverride()
```

<a id="sym-808106"></a>

## FDisplayClusterLightCardEditorViewportClient::FindViewportForPrimitiveComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2285 · function

```
UDisplayClusterConfigurationViewport * FDisplayClusterLightCardEditorViewportClient::FindViewportForPrimitiveComponent(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 2285–2335

```
2287 Если (RootActorProxy.IsValid())
2289   Объявляет — const FString PrimitiveComponentName = PrimitiveComponent->GetName();
2290   Объявляет — UDisplayClusterConfigurationData* Config = RootActorProxy->GetConfigData();
2295   Если (!Config || !Config->Cluster)
2297     Возвращает nullptr
2300   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodePair : Config->Cluster->Nodes)
2303     Если (NodePair.Key.IsEmpty() || !NodePair.Value)
2305       Переходит к следующей итерации — continue;
2308     Объявляет — const UDisplayClusterConfigurationClusterNode* Node = NodePair.Value;
2309     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportPair : Node->Viewports)
2312       Если (ViewportPair.Key.IsEmpty() || !ViewportPair.Value)
2314         Переходит к следующей итерации — continue;
2317       Объявляет — UDisplayClusterConfigurationViewport* CfgViewport = ViewportPair.Value;
2319       Объявляет — FString ComponentName;
2320       Если (CfgViewport->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase) && CfgViewport->ProjectionPolicy.Parameters.Contains(DisplayClusterProjectionStrings::cfg::mesh::Component))
2323         Записывает в ComponentName значение CfgViewport->ProjectionPolicy.Parameters[DisplayClusterProjectionStrings::cfg::mesh::Component]
2326       Если (ComponentName == PrimitiveComponentName)
2328         Возвращает CfgViewport
2334 Возвращает nullptr
```

<a id="sym-808107"></a>

## FDisplayClusterLightCardEditorViewportClient::FindProjectionOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2337 · function

```
USceneComponent * FDisplayClusterLightCardEditorViewportClient::FindProjectionOriginComponent(const ADisplayClusterRootActor * InRootActor) const
```

AST · строки 2337–2345

```
2339 Если (!InRootActor)
2341   Возвращает nullptr
2344 Возвращает InRootActor->GetCommonViewPoint()
```

<a id="sym-808108"></a>

## FDisplayClusterLightCardEditorViewportClient::IsActorSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2347 · function

```
bool FDisplayClusterLightCardEditorViewportClient::IsActorSelected(const AActor * Actor)
```

AST · строки 2347–2350

```
2349 Возвращает Actor->Implements<UDisplayClusterStageActor>() && SelectedActors.Contains(Actor)
```

<a id="sym-808109"></a>

## FDisplayClusterLightCardEditorViewportClient::SelectActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2352 · function

```
void FDisplayClusterLightCardEditorViewportClient::SelectActor(AActor * Actor,bool bAddToSelection)
```

AST · строки 2352–2381

```
2354 Объявляет — TArray<AActor*> UpdatedActors;
2356 Если (!bAddToSelection)
2358   Перебор — for (const FDisplayClusterWeakStageActorPtr& SelectedActor : SelectedActors)
2360     Если (SelectedActor.IsValid())
2362       Вызывает UpdatedActors.Add(SelectedActor.AsActor())
2366   Вызывает SelectedActors.Empty()
2367   Вызывает LastSelectedActor.Reset()
2370 Если (Actor)
2372   Вызывает SelectedActors.Add(Actor)
2373   Вызывает UpdatedActors.Add(Actor)
2374   Записывает в LastSelectedActor значение Actor
2377 Перебор — for (AActor* UpdatedActor : UpdatedActors)
2379   Вызывает UpdatedActor->PushSelectionToProxies()
```

<a id="sym-808110"></a>

## FDisplayClusterLightCardEditorViewportClient::PropagateActorSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2383 · function

```
void FDisplayClusterLightCardEditorViewportClient::PropagateActorSelection()
```

AST · строки 2383–2398

```
2385 Объявляет — TArray<AActor*> SelectedLevelInstances;
2386 Перебор — for (const FDisplayClusterWeakStageActorPtr& SelectedActor : SelectedActors)
2388   Если (const FActorProxy* FoundProxy = ActorProxies.FindByKey(SelectedActor.AsActor()))
2390     Если (FoundProxy->LevelInstance.IsValid())
2392       Вызывает SelectedLevelInstances.Add(FoundProxy->LevelInstance.AsActor())
2397 Вызывает LightCardEditorPtr.Pin()->SelectActors(SelectedLevelInstances)
```

<a id="sym-808111"></a>

## FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2400 · function

```
void FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform(const FDisplayClusterWeakStageActorPtr & ActorProxy)
```

AST · строки 2400–2527

```
2402 Объявляет — const FActorProxy* FoundProxy = ActorProxies.FindByKey(ActorProxy.AsActor());
2403 Если (FoundProxy && FoundProxy->Proxy == ActorProxy && FoundProxy->LevelInstance.IsValid())
2405   Объявляет — AActor* LevelInstance = FoundProxy->LevelInstance.AsActorChecked();
2406   Вызывает LevelInstance->Modify()
2408   Объявляет — IDisplayClusterStageActor* LevelInstanceStageActor = Cast<IDisplayClusterStageActor>(LevelInstance);
2409   Если (!ensure(LevelInstanceStageActor))
2411     Завершает вызов без значения
2414   Объявляет — IDisplayClusterStageActor::FPositionalPropertyArray ProxyPropertyPairs;
2415   Вызывает ActorProxy->GetPositionalProperties(ProxyPropertyPairs)
2417   Объявляет — IDisplayClusterStageActor::FPositionalPropertyArray LevelInstancePropertyPairs;
2418   Вызывает LevelInstanceStageActor->GetPositionalProperties(LevelInstancePropertyPairs)
2420   Если (!ensure(ProxyPropertyPairs.Num() == LevelInstancePropertyPairs.Num()))
2422     Завершает вызов без значения
2426   Объявляет — auto TryChangeProperty = [&]( const IDisplayClusterStageActor::FPropertyPair& ProxyPropertyPair, const IDisplayClusterStageActor::FPropertyPair& LevelInstancePropertyPair, TArray<const FProperty*>& InOutChangedProperties ) -> void { // Only change if values are different. FProperty* Property = ProxyPropertyPair.Value; if (!Property->Identical_InContainer(ProxyPropertyPair.Key, LevelInstancePropertyPair.Key)) { FEditPropertyChain PropertyChain; PropertyChain.AddTail(Property); PropertyChain.SetActivePropertyNode(Property); const FName PositionalParamsPropertyName = LevelInstanceStageActor->GetPositionalPropertiesMemberName(); if (!PositionalParamsPropertyName.IsNone()) { if (FProperty* MemberProperty = LevelInstance->GetClass()->FindPropertyByName(PositionalParamsPropertyName)) { PropertyChain.AddHead(MemberProperty); PropertyChain.SetActiveMemberPropertyNode(MemberProperty); } } // Required for sequencer to update property key frames FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(LevelInstance, PropertyChain); Property->CopyCompleteValue_InContainer(LevelInstancePropertyPair.Key, ProxyPropertyPair.Key); bHasCalledPostEditChangeProperty = true; FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet); FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(LevelInstance, PropertyChangedEvent); bHasCalledPostEditChangeProperty = false; InOutChangedProperties.Add(Property); } };
2468   Объявляет — const FRotator RALevelRotation = RootActorLevelInstance.IsValid() ? RootActorLevelInstance->GetActorRotation() : FRotator::ZeroRotator;
2469   Объявляет — const FVector RALevelLocation = RootActorLevelInstance.IsValid() ? RootActorLevelInstance->GetActorLocation() : FVector::ZeroVector;
2471   Объявляет — const FTransform RALevelTransformNoScale(RALevelRotation, RALevelLocation, FVector::OneVector);
2473   Объявляет — FTransform NewTransform = ActorProxy.AsActorChecked()->GetTransform() * RALevelTransformNoScale;
2475   Объявляет — FProperty* TransformProperty = LevelInstance->GetRootComponent() ? LevelInstance->GetRootComponent()->GetClass()->FindPropertyByName(USceneComponent::GetRelativeLocationPropertyName()) : nullptr;
2479   Объявляет — const bool bTransformChanged = !NewTransform.Equals(LevelInstance->GetActorTransform(), 0.f);
2481   Если (TransformProperty && bTransformChanged)
2483     Объявляет — FEditPropertyChain PropertyChain;
2484     Вызывает PropertyChain.AddTail(TransformProperty)
2485     Вызывает PropertyChain.SetActivePropertyNode(TransformProperty)
2487     Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(LevelInstance, PropertyChain)
2490   Вызывает LevelInstance->SetActorTransform(NewTransform)
2492   Если (TransformProperty && bTransformChanged)
2495     Записывает в bHasCalledPostEditChangeProperty значение true
2496     Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformProperty, EPropertyChangeType::ValueSet);
2497     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(LevelInstance, PropertyChangedEvent)
2498     Записывает в bHasCalledPostEditChangeProperty значение false
2501   Объявляет — TArray<const FProperty*> ChangedProperties;
2502   Вызывает ChangedProperties.Reserve(ProxyPropertyPairs.Num())
2504   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < ProxyPropertyPairs.Num(); ++PropertyIndex)
2506     Вызывает TryChangeProperty(ProxyPropertyPairs[PropertyIndex], LevelInstancePropertyPairs[PropertyIndex], ChangedProperties)
2510   Если (ChangedProperties.Num() > 0)
2512     Вызывает SnapshotTransactionBuffer(LevelInstance, MakeArrayView(ChangedProperties))
2516   Вызывает LevelInstance->PostEditMove(false)
2519   Если (InputMode != EInputMode::DraggingActor)
2521     Если (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(LevelInstance))
2523       Вызывает StageActor->UpdateEditorGizmos()
```

<a id="sym-808112"></a>

## FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform::__anond5dc93760d02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2431 · function

```
void FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform::__anond5dc93760d02( const IDisplayClusterStageActor::FPropertyPair& ProxyPropertyPair, const IDisplayClusterStageActor::FPropertyPair& LevelInstancePropertyPair, TArray<const FProperty*>& InOutChangedProperties )
```

Лямбда AST · строки 2431–2462

```
2426 Захват лямбды — [&]
2433 Объявляет — FProperty* Property = ProxyPropertyPair.Value;
2434 Если (!Property->Identical_InContainer(ProxyPropertyPair.Key, LevelInstancePropertyPair.Key))
2436   Объявляет — FEditPropertyChain PropertyChain;
2437   Вызывает PropertyChain.AddTail(Property)
2438   Вызывает PropertyChain.SetActivePropertyNode(Property)
2440   Объявляет — const FName PositionalParamsPropertyName = LevelInstanceStageActor->GetPositionalPropertiesMemberName();
2441   Если (!PositionalParamsPropertyName.IsNone())
2443     Если (FProperty* MemberProperty = LevelInstance->GetClass()->FindPropertyByName(PositionalParamsPropertyName))
2445       Вызывает PropertyChain.AddHead(MemberProperty)
2446       Вызывает PropertyChain.SetActiveMemberPropertyNode(MemberProperty)
2451   Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(LevelInstance, PropertyChain)
2453   Вызывает Property->CopyCompleteValue_InContainer(LevelInstancePropertyPair.Key, ProxyPropertyPair.Key)
2455   Записывает в bHasCalledPostEditChangeProperty значение true
2456   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
2457   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(LevelInstance, PropertyChangedEvent)
2458   Записывает в bHasCalledPostEditChangeProperty значение false
2460   Вызывает InOutChangedProperties.Add(Property)
```

<a id="sym-808113"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2529 · function

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

AST · строки 2529–2568

```
2531 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()) );
2538 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
2540 Объявляет — FIntPoint MousePos;
2541 Вызывает InViewport->GetMousePos(MousePos)
2544 Вызывает ProjectionHelper->DragActors(SelectedActors, MousePos, *View, EditorWidgetCoordinateSystem, DragWidgetOffset, CurrentAxis, LastSelectedActor)
2547 Перебор — for (const FDisplayClusterWeakStageActorPtr& SelectedActor : SelectedActors)
2549   Вызывает PropagateActorTransform(SelectedActor)
2552 Объявляет — FSceneViewInitOptions SceneViewInitOptions;
2553 Вызывает GetSceneViewInitOptions(SceneViewInitOptions)
2554 Объявляет — FViewMatrices ViewMatrices(SceneViewInitOptions);
2556 Объявляет — FVector LightCardProjectedLocation = ProjectWorldPosition(CachedEditorWidgetWorldTransform.GetTranslation(), ViewMatrices);
2557 Объявляет — FVector2D ScreenPercentage;
2559 Если (CVarICVFXPanelAutoPan.GetValueOnGameThread() && IsLocationCloseToEdge(LightCardProjectedLocation, InViewport, View, &ScreenPercentage))
2561   Записывает в DesiredLookAtSpeed значение FMath::Max(ScreenPercentage.X, ScreenPercentage.Y) * MaxDesiredLookAtSpeed
2562   Записывает в DesiredLookAtLocation значение LightCardProjectedLocation
2564 Иначе
2566   Вызывает DesiredLookAtLocation.Reset()
```

<a id="sym-808114"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedUVActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2570 · function

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedUVActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

AST · строки 2570–2590

```
2572 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
2578 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
2580 Объявляет — FIntPoint MousePos;
2581 Вызывает InViewport->GetMousePos(MousePos)
2583 Вызывает ProjectionHelper->DragUVActors(SelectedActors, MousePos, *View, DragWidgetOffset, CurrentAxis, LastSelectedActor)
2586 Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : SelectedActors)
2588   Вызывает PropagateActorTransform(Actor)
```

<a id="sym-808115"></a>

## FDisplayClusterLightCardEditorViewportClient::ScaleSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2592 · function

```
void FDisplayClusterLightCardEditorViewportClient::ScaleSelectedActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

AST · строки 2592–2603

```
2594 Если (LastSelectedActor.IsValid())
2596   Объявляет — const FVector2D DeltaScale = GetActorScaleDelta(InViewport, LastSelectedActor, CurrentAxis);
2597   Перебор — for (const FDisplayClusterWeakStageActorPtr& SelectedActor : SelectedActors)
2599     Вызывает SelectedActor->SetScale(SelectedActor->GetScale() + DeltaScale)
2600     Вызывает PropagateActorTransform(SelectedActor)
```

<a id="sym-808116"></a>

## FDisplayClusterLightCardEditorViewportClient::GetActorScaleDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2605 · function

```
FVector2D FDisplayClusterLightCardEditorViewportClient::GetActorScaleDelta(FViewport * InViewport,const FDisplayClusterWeakStageActorPtr & InActor,EAxisList::Type CurrentAxis)
```

AST · строки 2605–2676

```
2607 Если (InActor == nullptr)
2609   Возвращает FVector2D()
2612 Объявляет — FIntPoint MousePos;
2613 Вызывает InViewport->GetMousePos(MousePos)
2615 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
2620 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
2622 Объявляет — const FVector2D DragDir = MousePos - LastWidgetMousePos;
2624 Объявляет — const FVector WorldWidgetOrigin = CachedEditorWidgetWorldTransform.GetTranslation();
2625 Объявляет — const FVector WorldWidgetXAxis = CachedEditorWidgetWorldTransform.GetRotation().RotateVector(FVector::XAxisVector);
2626 Объявляет — const FVector WorldWidgetYAxis = CachedEditorWidgetWorldTransform.GetRotation().RotateVector(FVector::YAxisVector);
2628 Объявляет — FVector2D ScreenXAxis = FVector2D::ZeroVector;
2629 Объявляет — FVector2D ScreenYAxis = FVector2D::ZeroVector;
2631 Вызывает WorldToScreenDirection(*View, WorldWidgetOrigin, WorldWidgetXAxis, ScreenXAxis)
2632 Вызывает WorldToScreenDirection(*View, WorldWidgetOrigin, WorldWidgetYAxis, ScreenYAxis)
2634 Объявляет — FVector2D ScaleDir = FVector2D::ZeroVector;
2636 Если (CurrentAxis & EAxisList::Type::X)
2638   Обновляет ScaleDir операцией += с ScreenXAxis
2641 Если (CurrentAxis & EAxisList::Type::Y)
2643   Обновляет ScaleDir операцией += с ScreenYAxis
2646 Вызывает ScaleDir.Normalize()
2654 Объявляет — const bool bLocalSpace = true;
2655 Объявляет — const FVector LightCardSize3D = InActor->GetBoxBounds(bLocalSpace).GetSize();
2656 Объявляет — const FVector2D SizeToScale = FVector2D((CurrentAxis & EAxisList::X) * LightCardSize3D.Y, (CurrentAxis & EAxisList::Y) * LightCardSize3D.Z);
2657 Объявляет — const double DistanceFromCamera = FMath::Max(FVector::Dist(WorldWidgetOrigin, View->ViewMatrices.GetViewOrigin()), 1.0f);
2658 Объявляет — const double ScreenSize = RenderViewportType == LVT_Perspective ? View->ViewMatrices.GetScreenScale() * SizeToScale.Length() / DistanceFromCamera : SizeToScale.Length() * View->ViewMatrices.GetViewToClip().M[0][0] * View->UnscaledViewRect.Width();
2663 Объявляет — const double ScaleMagnitude = 2.0f * (ScaleDir | DragDir) / ScreenSize;
2665 Объявляет — FVector2D ScaleDelta = FVector2D((CurrentAxis & EAxisList::X) * ScaleMagnitude, (CurrentAxis & EAxisList::Y) * ScaleMagnitude);
2668 Если ((CurrentAxis & EAxisList::Type::X) && (CurrentAxis & EAxisList::Type::Y))
2671   Объявляет — FVector2D Scale = InActor->GetScale();
2672   Записывает в ScaleDelta.Y значение ScaleDelta.X * FMath::Abs(Scale.Y) / FMath::Max(0.001, FMath::Abs(Scale.X))
2675 Возвращает ScaleDelta
```

<a id="sym-808117"></a>

## FDisplayClusterLightCardEditorViewportClient::SpinSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2678 · function

```
void FDisplayClusterLightCardEditorViewportClient::SpinSelectedActors(FViewport * InViewport)
```

AST · строки 2678–2695

```
2680 Если (LastSelectedActor.IsValid())
2682   Объявляет — const double DeltaSpin = GetActorSpinDelta(InViewport);
2683   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : SelectedActors)
2685     Если (!Actor.IsValid())
2687       Переходит к следующей итерации — continue;
2690     Вызывает Actor->SetSpin(Actor->GetSpin() + DeltaSpin)
2692     Вызывает PropagateActorTransform(Actor)
```

<a id="sym-808118"></a>

## FDisplayClusterLightCardEditorViewportClient::GetActorSpinDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2697 · function

```
double FDisplayClusterLightCardEditorViewportClient::GetActorSpinDelta(FViewport * InViewport)
```

AST · строки 2697–2728

```
2699 Объявляет — FIntPoint MousePos;
2700 Вызывает InViewport->GetMousePos(MousePos)
2702 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
2707 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
2709 Объявляет — const FVector WorldWidgetOrigin = CachedEditorWidgetWorldTransform.GetTranslation();
2710 Объявляет — const FVector WorldWidgetXAxis = CachedEditorWidgetWorldTransform.GetRotation().RotateVector(FVector::XAxisVector);
2711 Объявляет — const FVector WorldWidgetYAxis = CachedEditorWidgetWorldTransform.GetRotation().RotateVector(FVector::YAxisVector);
2713 Объявляет — FVector2D ScreenOrigin = FVector2D::ZeroVector;
2714 Объявляет — FVector2D ScreenXAxis = FVector2D::ZeroVector;
2715 Объявляет — FVector2D ScreenYAxis = FVector2D::ZeroVector;
2717 Вызывает ProjectionHelper->WorldToPixel(*View, WorldWidgetOrigin, ScreenOrigin)
2718 Вызывает WorldToScreenDirection(*View, WorldWidgetOrigin, WorldWidgetXAxis, ScreenXAxis)
2719 Вызывает WorldToScreenDirection(*View, WorldWidgetOrigin, WorldWidgetYAxis, ScreenYAxis)
2721 Объявляет — FVector2D MousePosOffset = FVector2D(MousePos) - ScreenOrigin;
2722 Объявляет — FVector2D LastMousePosOffset = FVector2D(LastWidgetMousePos) - ScreenOrigin;
2724 Объявляет — double Theta = FMath::Atan2(MousePosOffset | ScreenYAxis, MousePosOffset | ScreenXAxis);
2725 Объявляет — double LastTheta = FMath::Atan2(LastMousePosOffset | ScreenYAxis, LastMousePosOffset | ScreenXAxis);
2727 Возвращает FMath::RadiansToDegrees(Theta - LastTheta)
```

<a id="sym-808119"></a>

## FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2730 · function

```
AActor * FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor(const FSceneView & View,int32 HitX,int32 HitY)
```

AST · строки 2730–2808

```
2732 Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
2733 Вызывает check(PreviewWorld)
2735 Объявляет — FVector Origin;
2736 Объявляет — FVector Direction;
2737 Вызывает ProjectionHelper->PixelToWorld(View, FIntPoint(HitX, HitY), Origin, Direction)
2739 Объявляет — const FVector CursorRayStart = Origin;
2740 Объявляет — const FVector CursorRayEnd = CursorRayStart + Direction * (RenderViewportType == LVT_Perspective ? HALF_WORLD_MAX : WORLD_MAX);
2742 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(LightCardTrace), true);
2744 Объявляет — const bool bInUVMode = ProjectionMode == EDisplayClusterMeshProjectionType::UV;
2745 Объявляет — auto IsValidActor = [&](AActor* InActor) { bool bValidForUV = true; if (const IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(InActor)) { // Ignore actors not supporting the current UV mode bValidForUV = (bInUVMode && StageActor->IsUVActor()) || (!bInUVMode && !StageActor->IsUVActor()); } return bValidForUV && UE::DisplayClusterLightCardEditorUtils::IsProxySelectable(InActor) && ActorProxies.Contains(InActor); };
2756 Объявляет — FHitResult ScreenHitResult;
2757 Если (PreviewWorld->LineTraceSingleByObjectType(ScreenHitResult, CursorRayStart, CursorRayEnd, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects), TraceParams))
2759   Если (AActor* HitActor = ScreenHitResult.GetActor())
2761     Если (RootActorProxy.Get() == HitActor && ScreenHitResult.Component.IsValid())
2763       Если (UDisplayClusterConfigurationViewport* CfgViewport = FindViewportForPrimitiveComponent(ScreenHitResult.Component.Get()))
2765         Объявляет — const FString ViewPointName = CfgViewport->Camera;
2766         Объявляет — UDisplayClusterCameraComponent* ViewPointComponent= nullptr;
2769         Если (ViewPointName.IsEmpty())
2771           Записывает в ViewPointComponent значение RootActorProxy->GetDefaultCamera()
2773         Иначе
2775           Записывает в ViewPointComponent значение RootActorProxy->GetComponentByName<UDisplayClusterCameraComponent>(ViewPointName)
2778         Если (ViewPointComponent)
2780           Объявляет — const FVector ViewPointRayStart = ViewPointComponent->GetComponentLocation();
2781           Объявляет — const FVector ViewPointRayEnd = ViewPointRayStart + (ScreenHitResult.Location - ViewPointRayStart) * HALF_WORLD_MAX;
2783           Объявляет — TArray<FHitResult> HitResults;
2784           Если (PreviewWorld->LineTraceMultiByObjectType(HitResults, ViewPointRayStart, ViewPointRayEnd, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects), TraceParams))
2786             Перебор — for (FHitResult& HitResult : HitResults)
2788               Если (AActor* HitStageActor = HitResult.GetActor())
2790                 Если (IsValidActor(HitStageActor))
2792                   Возвращает HitStageActor
2800     Иначе
2800       Если (IsValidActor(HitActor))
2802         Возвращает HitActor
2807 Возвращает nullptr
```

<a id="sym-808120"></a>

## FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor::__anond5dc93760e02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2746 · function

```
FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor::__anond5dc93760e02(AActor* InActor)
```

Лямбда AST · строки 2746–2754

```
2745 Захват лямбды — [&]
2747 Объявляет — bool bValidForUV = true;
2748 Если (const IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(InActor))
2751   Записывает в bValidForUV значение (bInUVMode && StageActor->IsUVActor()) || (!bInUVMode && !StageActor->IsUVActor())
2753 Возвращает bValidForUV && UE::DisplayClusterLightCardEditorUtils::IsProxySelectable(InActor) && ActorProxies.Contains(InActor)
```

<a id="sym-808121"></a>

## FDisplayClusterLightCardEditorViewportClient::ProjectWorldPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2810 · function

```
FVector FDisplayClusterLightCardEditorViewportClient::ProjectWorldPosition(const FVector & UnprojectedWorldPosition,const FViewMatrices & ViewMatrices) const
```

AST · строки 2810–2814

```
2812 Объявляет — FDisplayClusterMeshProjectionTransform Transform(ProjectionMode, ViewMatrices.GetWorldToView());
2813 Возвращает Transform.ProjectPosition(UnprojectedWorldPosition)
```

<a id="sym-808122"></a>

## FDisplayClusterLightCardEditorViewportClient::WorldToScreenDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2816 · function

```
bool FDisplayClusterLightCardEditorViewportClient::WorldToScreenDirection(const FSceneView & View,const FVector & WorldPos,const FVector & WorldDirection,FVector2D & OutScreenDir)
```

AST · строки 2816–2845

```
2818 Объявляет — FVector2D ScreenVectorStart = FVector2D::ZeroVector;
2819 Объявляет — FVector2D ScreenVectorEnd = FVector2D::ZeroVector;
2821 Если (ProjectionHelper->WorldToPixel(View, WorldPos, ScreenVectorStart) && ProjectionHelper->WorldToPixel(View, WorldPos + WorldDirection, ScreenVectorEnd))
2824   Записывает в OutScreenDir значение (ScreenVectorEnd - ScreenVectorStart).GetSafeNormal()
2825   Возвращает true
2827 Иначе
2830   Объявляет — const FMatrix InvViewMatrix = View.ViewMatrices.GetViewToWorld();
2831   Объявляет — const FVector ViewLocation = InvViewMatrix.GetOrigin();
2832   Объявляет — const FVector ViewDirection = InvViewMatrix.GetUnitAxis(EAxis::Z);
2833   Объявляет — const FVector Offset = ViewDirection * (FVector::DotProduct(ViewLocation - WorldPos, ViewDirection) + 100.0f);
2834   Объявляет — const FVector AdjustedWorldPos = WorldPos + Offset;
2836   Если (ProjectionHelper->WorldToPixel(View, AdjustedWorldPos, ScreenVectorStart) && ProjectionHelper->WorldToPixel(View, AdjustedWorldPos + WorldDirection, ScreenVectorEnd))
2839     Записывает в OutScreenDir значение -(ScreenVectorEnd - ScreenVectorStart).GetSafeNormal()
2840     Возвращает true
2844 Возвращает false
```

<a id="sym-808123"></a>

## FDisplayClusterLightCardEditorViewportClient::CalcEditorWidgetTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2847 · function

```
bool FDisplayClusterLightCardEditorViewportClient::CalcEditorWidgetTransform(FTransform & WidgetTransform)
```

AST · строки 2847–2903

```
2849 Если (!SelectedActors.Num())
2851   Возвращает false
2854 Если (!LastSelectedActor.IsValid())
2856   Возвращает false
2859 Объявляет — const FVector ActorPosition = LastSelectedActor->GetStageActorTransform(false).GetTranslation();
2861 Записывает в WidgetTransform значение FTransform(FRotator::ZeroRotator, ActorPosition, FVector::OneVector)
2863 Объявляет — FQuat WidgetOrientation;
2864 Если (EditorWidget->GetWidgetMode() == FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate)
2866   Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
2868     Записывает в WidgetOrientation значение FMatrix(FVector::YAxisVector, FVector::ZAxisVector, FVector::XAxisVector, FVector::ZeroVector).ToQuat()
2870   Иначе
2872     Если (EditorWidgetCoordinateSystem == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical)
2875       Объявляет — const FVector ProjectionOrigin = ProjectionOriginComponent.IsValid() ? ProjectionOriginComponent->GetComponentLocation() : FVector::ZeroVector;
2876       Объявляет — const FVector RadialVector = (ActorPosition - ProjectionOrigin).GetSafeNormal();
2877       Объявляет — const FVector AzimuthalVector = (FVector::ZAxisVector ^ RadialVector).GetSafeNormal();
2878       Объявляет — const FVector InclinationVector = RadialVector ^ AzimuthalVector;
2880       Записывает в WidgetOrientation значение FMatrix(AzimuthalVector, InclinationVector, RadialVector, FVector::ZeroVector).ToQuat()
2882     Иначе
2882       Если (EditorWidgetCoordinateSystem == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian)
2884         Записывает в WidgetOrientation значение FMatrix(FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector, FVector::ZeroVector).ToQuat()
2888 Иначе
2891   Объявляет — const FQuat LightCardOrientation = LastSelectedActor->GetStageActorTransform(false).GetRotation();
2892   Объявляет — const FVector Normal = LightCardOrientation.RotateVector(FVector::XAxisVector);
2893   Объявляет — const FVector Tangent = LightCardOrientation.RotateVector(FVector::YAxisVector);
2894   Объявляет — const FVector Binormal = LightCardOrientation.RotateVector(FVector::ZAxisVector);
2897   Записывает в WidgetOrientation значение FMatrix(-Tangent, Binormal, -Normal, FVector::ZeroVector).ToQuat()
2900 Вызывает WidgetTransform.SetRotation(WidgetOrientation)
2902 Возвращает true
```

<a id="sym-808124"></a>

## FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2905 · function

```
bool FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge(const FVector & InPosition,const FViewport * InViewport,const FSceneView * InView,FVector2D * OutPercentageToEdge)
```

AST · строки 2905–2963

```
2908 Если (InViewport == nullptr)
2910   Записывает в InViewport значение Viewport
2913 Вызывает check(InViewport)
2914 Объявляет — const FIntPoint ViewportSize = InViewport->GetSizeXY();
2916 Объявляет — FPlane Projection;
2917 Если (InView == nullptr)
2919   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
2925   Записывает в InView значение CalcSceneView(&ViewFamily)
2926   Записывает в Projection значение InView->Project(InPosition)
2930 Иначе
2932   Записывает в Projection значение InView->Project(InPosition)
2935 Если (Projection.W > 0)
2937   Объявляет — const float HighThreshold = 1.f - EdgePercentageLookAtThreshold;
2939   Объявляет — const int32 HalfX = 0.5f * Viewport->GetSizeXY().X;
2940   Объявляет — const int32 HalfY = 0.5f * Viewport->GetSizeXY().Y;
2941   Объявляет — const int32 XPos = HalfX + (HalfX * Projection.X);
2942   Объявляет — const int32 YPos = HalfY + (HalfY * (Projection.Y * -1));
2944   Объявляет — auto GetPercentToEdge = [&](int32 CurrentPos, int32 MaxPos) -> float { const float Center = static_cast<float>(MaxPos) / 2.f; const float RelativePosition = FMath::Abs(CurrentPos - Center); return RelativePosition / Center; };
2951   Объявляет — const float XPercent = GetPercentToEdge(XPos, ViewportSize.X);
2952   Объявляет — const float YPercent = GetPercentToEdge(YPos, ViewportSize.Y);
2954   Если (OutPercentageToEdge)
2956     Записывает в *OutPercentageToEdge значение FVector2D(XPercent, YPercent)
2959   Возвращает XPercent >= HighThreshold || YPercent >= HighThreshold
2962 Возвращает false
```

<a id="sym-808125"></a>

## FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge::__anond5dc93760f02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2945 · function

```
float FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge::__anond5dc93760f02(int32 CurrentPos, int32 MaxPos)
```

Лямбда AST · строки 2945–2949

```
2944 Захват лямбды — [&]
2946 Объявляет — const float Center = static_cast<float>(MaxPos) / 2.f;
2947 Объявляет — const float RelativePosition = FMath::Abs(CurrentPos - Center);
2948 Возвращает RelativePosition / Center
```

<a id="sym-808126"></a>

## FDisplayClusterLightCardEditorViewportClient::FixCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2965 · function

```
void FDisplayClusterLightCardEditorViewportClient::FixCameraTransform()
```

AST · строки 2965–2984

```
2967 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
2970   Вызывает SetViewRotation(FVector::ForwardVector.Rotation())
2973   Объявляет — const float PlaneSize = 0.5f * ADisplayClusterLightCardActor::UVPlaneDefaultSize;
2974   Объявляет — const FVector ViewLocation = GetViewTransform().GetLocation();
2975   Объявляет — const FVector ClampedLocation = FVector(0.0f, FMath::Clamp(ViewLocation.Y, -PlaneSize, PlaneSize), FMath::Clamp(ViewLocation.Z, -PlaneSize, PlaneSize));
2977   Вызывает SetViewLocation(ClampedLocation)
2979 Иначе
2982   Вызывает ResetCamera(/* bLocationOnly */ true)
```

<a id="sym-808127"></a>

## FDisplayClusterLightCardEditorViewportClient::SaveProjectionCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 2986 · function

```
void FDisplayClusterLightCardEditorViewportClient::SaveProjectionCameraTransform()
```

AST · строки 2986–3009

```
2988 Объявляет — int32 ProjectionModeIndex = (int32)ProjectionMode;
2989 Если (ProjectionViewConfigurations.Num() > ProjectionModeIndex)
2991   Объявляет — FViewportCameraTransform CameraTransform;
2992   Вызывает CameraTransform.SetRotation(GetViewRotation())
2994   Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
2996     Вызывает CameraTransform.SetLocation(GetViewLocation())
2999   Объявляет — const bool bIsOrthographic = RenderViewportType != ELevelViewportType::LVT_Perspective;
3000   Если (bIsOrthographic)
3002     Записывает в ProjectionViewConfigurations[ProjectionModeIndex].OrthographicTransform значение CameraTransform
3004   Иначе
3006     Записывает в ProjectionViewConfigurations[ProjectionModeIndex].PerspectiveTransform значение CameraTransform
```

<a id="sym-808128"></a>

## FDisplayClusterLightCardEditorViewportClient::RestoreProjectionCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3011 · function

```
void FDisplayClusterLightCardEditorViewportClient::RestoreProjectionCameraTransform()
```

AST · строки 3011–3028

```
3013 Объявляет — int32 ProjectionModeIndex = (int32)ProjectionMode;
3014 Если (ProjectionViewConfigurations.Num() > ProjectionModeIndex)
3016   Объявляет — const bool bIsOrthographic = RenderViewportType != ELevelViewportType::LVT_Perspective;
3017   Объявляет — const FViewportCameraTransform& CameraTransform = bIsOrthographic ? ProjectionViewConfigurations[ProjectionModeIndex].OrthographicTransform : ProjectionViewConfigurations[ProjectionModeIndex].PerspectiveTransform;
3021   Вызывает SetViewRotation(CameraTransform.GetRotation())
3023   Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
3025     Вызывает SetViewLocation(CameraTransform.GetLocation())
```

<a id="sym-808129"></a>

## FDisplayClusterLightCardEditorViewportClient::ResetProjectionViewConfigurations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3030 · function

```
void FDisplayClusterLightCardEditorViewportClient::ResetProjectionViewConfigurations()
```

AST · строки 3030–3051

```
3032 Объявляет — constexpr int32 MaxProjections = 3;
3033 Если (ProjectionViewConfigurations.Num() < MaxProjections)
3035   Вызывает ProjectionViewConfigurations.AddDefaulted(MaxProjections - ProjectionViewConfigurations.Num())
3038 Вызывает ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Linear)].PerspectiveTransform.SetRotation(FVector::ForwardVector.Rotation())
3039 Вызывает ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Linear)].OrthographicTransform.SetRotation(FVector::UpVector.Rotation())
3040 Записывает в ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Linear)].PerspectiveFOV значение 90.0f
3041 Записывает в ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Linear)].OrthographicFOV значение 90.0f
3043 Вызывает ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Azimuthal)].PerspectiveTransform.SetRotation(FVector::UpVector.Rotation())
3044 Записывает в ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::Azimuthal)].PerspectiveFOV значение 130.0f
3046 Вызывает ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::UV)].OrthographicTransform.SetRotation(FVector::ForwardVector.Rotation())
3047 Вызывает ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::UV)].OrthographicTransform.SetLocation(FVector::ZeroVector)
3048 Записывает в ProjectionViewConfigurations[static_cast<int32>(EDisplayClusterMeshProjectionType::UV)].OrthographicFOV значение 45.0f
3050 Вызывает RestoreProjectionCameraTransform()
```

<a id="sym-808130"></a>

## FDisplayClusterLightCardEditorViewportClient::TrySetShouldCheckHitProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3053 · function

```
void FDisplayClusterLightCardEditorViewportClient::TrySetShouldCheckHitProxy()
```

AST · строки 3053–3062

```
3055 Если (GetEditorViewportWidget().IsValid() && GetEditorViewportWidget()->GetSceneViewport().IsValid() && ((FRenderResource*)GetEditorViewportWidget()->GetSceneViewport().Get())->IsInitialized())
3060   Записывает в bShouldCheckHitProxy значение true
```

<a id="sym-808131"></a>

## FDisplayClusterLightCardEditorViewportClient::EnterDrawingLightCardMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3064 · function

```
void FDisplayClusterLightCardEditorViewportClient::EnterDrawingLightCardMode()
```

AST · строки 3064–3071

```
3066 Если (InputMode == EInputMode::Idle)
3068   Записывает в InputMode значение EInputMode::DrawingLightCard
3069   Вызывает SelectActor(nullptr)
```

<a id="sym-808132"></a>

## FDisplayClusterLightCardEditorViewportClient::ExitDrawingLightCardMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3073 · function

```
void FDisplayClusterLightCardEditorViewportClient::ExitDrawingLightCardMode()
```

AST · строки 3073–3080

```
3075 Если (InputMode == EInputMode::DrawingLightCard)
3077   Записывает в InputMode значение EInputMode::Idle
3078   Вызывает DrawnMousePositions.Empty()
```

<a id="sym-808133"></a>

## FDisplayClusterLightCardEditorViewportClient::FSpriteProxy::FromBillboard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.cpp, строка 3083 · function

```
FDisplayClusterLightCardEditorViewportClient::FSpriteProxy FDisplayClusterLightCardEditorViewportClient::FSpriteProxy::FromBillboard(const UBillboardComponent * InBillboardComponent)
```

AST · строки 3083–3098

```
3085 Вызывает check(InBillboardComponent)
3086 Возвращает FSpriteProxy{ InBillboardComponent->Sprite, InBillboardComponent->GetComponentLocation(), InBillboardComponent->U, InBillboardComponent->UL, InBillboardComponent->V, InBillboardComponent->VL, InBillboardComponent->ScreenSize, InBillboardComponent->GetComponentTransform().GetMaximumAxisScale() * InBillboardComponent->GetOwner()->SpriteScale * 0.25f, InBillboardComponent->OpacityMaskRefVal, static_cast<bool>(InBillboardComponent->bIsScreenSizeScaled) }
```

<a id="sym-808134"></a>

## FDisplayClusterLightCardEditorViewportClient::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 45 · prototype

```
FDisplayClusterLightCardEditorViewportClient::DECLARE_MULTICAST_DELEGATE(FOnNextSceneRefresh)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNextSceneRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-808135"></a>

## FDisplayClusterLightCardEditorViewportClient::FDisplayClusterLightCardEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 48 · prototype

```
FDisplayClusterLightCardEditorViewportClient::FDisplayClusterLightCardEditorViewportClient(FPreviewScene & InPreviewScene,const TWeakPtr<SDisplayClusterLightCardEditorViewport> & InEditorViewportWidget)
```

[Разбор связанной реализации](symbols-0809.md#sym-808046)

<a id="sym-808136"></a>

## FDisplayClusterLightCardEditorViewportClient::GetBackgroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 53 · prototype

```
FLinearColor FDisplayClusterLightCardEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808048)

Комментарий исходника

```
FEditorViewportClient
```

<a id="sym-808137"></a>

## FDisplayClusterLightCardEditorViewportClient::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 54 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0809.md#sym-808049)

<a id="sym-808138"></a>

## FDisplayClusterLightCardEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 55 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0809.md#sym-808050)

<a id="sym-808139"></a>

## FDisplayClusterLightCardEditorViewportClient::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 56 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0809.md#sym-808051)

<a id="sym-808140"></a>

## FDisplayClusterLightCardEditorViewportClient::CanSetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 57 · function

```
bool FDisplayClusterLightCardEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-808141"></a>

## FDisplayClusterLightCardEditorViewportClient::CanCycleWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 58 · function

```
bool FDisplayClusterLightCardEditorViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-808142"></a>

## FDisplayClusterLightCardEditorViewportClient::GetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 59 · function

```
UE::Widget::EWidgetMode FDisplayClusterLightCardEditorViewportClient::GetWidgetMode() const
```

AST · строки 59–59

```
59 Возвращает UE::Widget::WM_None
```

<a id="sym-808143"></a>

## FDisplayClusterLightCardEditorViewportClient::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 60 · prototype

```
FSceneView * FDisplayClusterLightCardEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0809.md#sym-808053)

<a id="sym-808144"></a>

## FDisplayClusterLightCardEditorViewportClient::IsLevelEditorClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 61 · function

```
bool FDisplayClusterLightCardEditorViewportClient::IsLevelEditorClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-808145"></a>

## FDisplayClusterLightCardEditorViewportClient::InputKey

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 62 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0809.md#sym-808054)

<a id="sym-808146"></a>

## FDisplayClusterLightCardEditorViewportClient::InputWidgetDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 63 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-0809.md#sym-808055)

<a id="sym-808147"></a>

## FDisplayClusterLightCardEditorViewportClient::TrackingStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 64 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

[Разбор связанной реализации](symbols-0809.md#sym-808056)

<a id="sym-808148"></a>

## FDisplayClusterLightCardEditorViewportClient::TrackingStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 65 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0809.md#sym-808057)

<a id="sym-808149"></a>

## FDisplayClusterLightCardEditorViewportClient::ProcessClick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 66 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0809.md#sym-808067)

<a id="sym-808150"></a>

## FDisplayClusterLightCardEditorViewportClient::BeginCameraMovement

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 67 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::BeginCameraMovement(bool bHasMovement)
```

[Разбор связанной реализации](symbols-0809.md#sym-808068)

<a id="sym-808151"></a>

## FDisplayClusterLightCardEditorViewportClient::GetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 68 · prototype

```
EMouseCursor::Type FDisplayClusterLightCardEditorViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0809.md#sym-808069)

<a id="sym-808152"></a>

## FDisplayClusterLightCardEditorViewportClient::GetViewportType

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 69 · function

```
ELevelViewportType FDisplayClusterLightCardEditorViewportClient::GetViewportType() const
```

AST · строки 69–69

```
69 Возвращает LVT_Perspective
```

<a id="sym-808153"></a>

## FDisplayClusterLightCardEditorViewportClient::HasDropPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 70 · function

```
bool FDisplayClusterLightCardEditorViewportClient::HasDropPreviewActors() const
```

AST · строки 70–70

```
70 Возвращает DropPreviewLightCards.Num() > 0
```

<a id="sym-808154"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyDropPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 71 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::DestroyDropPreviewActors()
```

[Разбор связанной реализации](symbols-0809.md#sym-808070)

<a id="sym-808155"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateDropPreviewActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 72 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::UpdateDropPreviewActors(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & bOutDroppedObjectsVisible,UActorFactory * FactoryToUse)
```

[Разбор связанной реализации](symbols-0809.md#sym-808071)

<a id="sym-808156"></a>

## FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 73 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<AActor * > & OutNewActors,bool bOnlyDropOnTarget,bool bCreateDropPreview,bool bSelectActors,UActorFactory * FactoryToUse)
```

[Разбор связанной реализации](symbols-0809.md#sym-808072)

<a id="sym-808157"></a>

## FDisplayClusterLightCardEditorViewportClient::GetOnNextSceneRefresh

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 77 · function

```
FOnNextSceneRefresh & FDisplayClusterLightCardEditorViewportClient::GetOnNextSceneRefresh()
```

Границы Ctags · строки 77–77

```
77 Возвращает OnNextSceneRefreshDelegate
```

<a id="sym-808158"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 87 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::UpdatePreviewActor(ADisplayClusterRootActor * RootActor,bool bForce=false,EDisplayClusterLightCardEditorProxyType ProxyType=EDisplayClusterLightCardEditorProxyType::All,AActor * StageActor=nullptr)
```

[Разбор связанной реализации](symbols-0809.md#sym-808074)

Комментарий исходника

```
Update the spawned preview actor from a root actor in the level

@param RootActor The new root actor to use. Accepts nullptr
@param bForce Force the update even if the RootActor hasn't changed
@param ProxyType The proxy type to destroy and update
@param StageActor Limit the update to a single stage actor
```

<a id="sym-808159"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 92 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms()
```

[Разбор связанной реализации](symbols-0809.md#sym-808079)

Комментарий исходника

```
Only update required transform values of proxies
```

<a id="sym-808160"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransformFromLevelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 95 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransformFromLevelInstance(AActor * InLevelInstance)
```

[Разбор связанной реализации](symbols-0809.md#sym-808080)

Комментарий исходника

```
Update transforms value for a proxy from a level instance
```

<a id="sym-808161"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 98 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::DestroyProxies(EDisplayClusterLightCardEditorProxyType ProxyType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808081)

Комментарий исходника

```
Remove proxies of the specified type
```

<a id="sym-808162"></a>

## FDisplayClusterLightCardEditorViewportClient::DestroyProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 101 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::DestroyProxy(AActor * Actor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808082)

Комментарий исходника

```
Remove a proxy that is or belongs to the given actor
```

<a id="sym-808163"></a>

## FDisplayClusterLightCardEditorViewportClient::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 104 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SelectActors(const TArray<AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-0809.md#sym-808086)

Комментарий исходника

```
Selects the actor proxies that correspond to the specified actors
```

<a id="sym-808164"></a>

## FDisplayClusterLightCardEditorViewportClient::HasSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 107 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::HasSelection() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808087)

Комментарий исходника

```
Gets whether any items are selected in the viewport
```

<a id="sym-808165"></a>

## FDisplayClusterLightCardEditorViewportClient::GetEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 109 · function

```
FDisplayClusterLightCardEditorWidget::EWidgetMode FDisplayClusterLightCardEditorViewportClient::GetEditorWidgetMode() const
```

Возвращает результат EditorWidget->GetWidgetMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает EditorWidget->GetWidgetMode()
```

<a id="sym-808166"></a>

## FDisplayClusterLightCardEditorViewportClient::SetEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 110 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SetEditorWidgetMode(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0809.md#sym-808088)

<a id="sym-808167"></a>

## FDisplayClusterLightCardEditorViewportClient::GetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 113 · function

```
EDisplayClusterMeshProjectionType FDisplayClusterLightCardEditorViewportClient::GetProjectionMode() const
```

AST · строки 113–113

```
113 Возвращает ProjectionMode
```

<a id="sym-808168"></a>

## FDisplayClusterLightCardEditorViewportClient::GetRenderViewportType

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 116 · function

```
ELevelViewportType FDisplayClusterLightCardEditorViewportClient::GetRenderViewportType() const
```

AST · строки 116–116

```
116 Возвращает RenderViewportType
```

<a id="sym-808169"></a>

## FDisplayClusterLightCardEditorViewportClient::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 119 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SetProjectionMode(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808089)

Комментарий исходника

```
Sets the projection mode and the render viewport type of the viewport
```

<a id="sym-808170"></a>

## FDisplayClusterLightCardEditorViewportClient::GetProjectionModeFOV

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 122 · prototype

```
float FDisplayClusterLightCardEditorViewportClient::GetProjectionModeFOV(EDisplayClusterMeshProjectionType InProjectionMode) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808090)

Комментарий исходника

```
Gets the field of view of the specified projection mode
```

<a id="sym-808171"></a>

## FDisplayClusterLightCardEditorViewportClient::SetProjectionModeFOV

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 125 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SetProjectionModeFOV(EDisplayClusterMeshProjectionType InProjectionMode,float NewFOV)
```

[Разбор связанной реализации](symbols-0809.md#sym-808091)

Комментарий исходника

```
Sets the field of view of the specified projection mode
```

<a id="sym-808172"></a>

## FDisplayClusterLightCardEditorViewportClient::ResetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 128 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::ResetCamera(bool bLocationOnly=false)
```

[Разбор связанной реализации](symbols-0809.md#sym-808092)

Комментарий исходника

```
Resets the camera to the initial rotation / position
```

<a id="sym-808173"></a>

## FDisplayClusterLightCardEditorViewportClient::FrameSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 131 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::FrameSelection()
```

[Разбор связанной реализации](symbols-0809.md#sym-808093)

Комментарий исходника

```
Frames the currently selected items in the viewport
```

<a id="sym-808174"></a>

## FDisplayClusterLightCardEditorViewportClient::CycleCoordinateSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 134 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::CycleCoordinateSystem()
```

[Разбор связанной реализации](symbols-0809.md#sym-808094)

Комментарий исходника

```
Cycles the editor widget's coordinate system between cartesian and spherical
```

<a id="sym-808175"></a>

## FDisplayClusterLightCardEditorViewportClient::GetCoordinateSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 137 · function

```
FDisplayClusterLightCardEditorHelper::ECoordinateSystem FDisplayClusterLightCardEditorViewportClient::GetCoordinateSystem() const
```

AST · строки 137–137

```
137 Возвращает EditorWidgetCoordinateSystem
```

<a id="sym-808176"></a>

## FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 140 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem(FDisplayClusterLightCardEditorHelper::ECoordinateSystem NewCoordinateSystem)
```

[Разбор связанной реализации](symbols-0809.md#sym-808095)

Комментарий исходника

```
Sets the editor widget's coordinate system to the specified coordinate system
```

<a id="sym-808177"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveActorTo

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 148 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::MoveActorTo(const FDisplayClusterWeakStageActorPtr & Actor,const FDisplayClusterLightCardEditorHelper::FSphericalCoordinates & SphericalCoords) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808096)

Комментарий исходника

```
Moves specified card to desired coordinates. Actual radius will be based on flush constraint and Actor's RadialOffset.

@param Actor The actor that we are moving
@param SphericalCoords specifies desired location of actor in spherical coordinates with respect to view point.
```

<a id="sym-808178"></a>

## FDisplayClusterLightCardEditorViewportClient::CenterActorInView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 151 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::CenterActorInView(const FDisplayClusterWeakStageActorPtr & Actor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808097)

Комментарий исходника

```
Places the given light card in the middle of the current viewport
```

<a id="sym-808179"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 154 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedActorsToPixel(const FIntPoint & PixelPos)
```

[Разбор связанной реализации](symbols-0809.md#sym-808098)

Комментарий исходника

```
Moves all selected light cards to the specified pixel position
```

<a id="sym-808180"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 157 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::MoveActorsToPixel(const FIntPoint & PixelPos,const TArray<FDisplayClusterWeakStageActorPtr> & InActors)
```

[Разбор связанной реализации](symbols-0809.md#sym-808099)

Комментарий исходника

```
Moves all given actors to the specified pixel position
```

<a id="sym-808181"></a>

## FDisplayClusterLightCardEditorViewportClient::GetInputMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 160 · function

```
EInputMode FDisplayClusterLightCardEditorViewportClient::GetInputMode()
```

AST · строки 160–160

```
160 Возвращает InputMode
```

<a id="sym-808182"></a>

## FDisplayClusterLightCardEditorViewportClient::EnterDrawingLightCardMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 163 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::EnterDrawingLightCardMode()
```

[Разбор связанной реализации](symbols-0809.md#sym-808131)

Комментарий исходника

```
Requests that we enter light card drawing input mode
```

<a id="sym-808183"></a>

## FDisplayClusterLightCardEditorViewportClient::ExitDrawingLightCardMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 166 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::ExitDrawingLightCardMode()
```

[Разбор связанной реализации](symbols-0809.md#sym-808132)

Комментарий исходника

```
Requests that we exit light card drawing input mode (and go back to idle/normal)
```

<a id="sym-808184"></a>

## FDisplayClusterLightCardEditorViewportClient::HasCalledPostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 169 · function

```
bool FDisplayClusterLightCardEditorViewportClient::HasCalledPostEditChangeProperty() const
```

AST · строки 169–169

```
169 Возвращает bHasCalledPostEditChangeProperty
```

<a id="sym-808185"></a>

## FDisplayClusterLightCardEditorViewportClient::BeginTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 173 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::BeginTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-0809.md#sym-808100)

Комментарий исходника

```
Initiates a transaction.
```

<a id="sym-808186"></a>

## FDisplayClusterLightCardEditorViewportClient::EndTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 176 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-0809.md#sym-808101)

Комментарий исходника

```
Ends the current transaction, if one exists.
```

<a id="sym-808187"></a>

## FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 179 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::GetScenePrimitiveComponents(TArray<UPrimitiveComponent * > & OutPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0809.md#sym-808102)

Комментарий исходника

```
Gets a list of all primitive components to be rendered in the scene
```

<a id="sym-808188"></a>

## FDisplayClusterLightCardEditorViewportClient::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 182 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::GetSceneViewInitOptions(FSceneViewInitOptions & OutViewInitOptions)
```

[Разбор связанной реализации](symbols-0809.md#sym-808104)

Комментарий исходника

```
Gets the scene view init options to use to create scene views for the preview scene
```

<a id="sym-808189"></a>

## FDisplayClusterLightCardEditorViewportClient::GetNormalMapSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 185 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::GetNormalMapSceneViewInitOptions(FIntPoint NormalMapSize,float NormalMapFOV,const FVector & ViewDirection,FSceneViewInitOptions & OutViewInitOptions)
```

[Разбор связанной реализации](symbols-0809.md#sym-808105)

Комментарий исходника

```
Gets the scene view init options to use when rendering the normal map cache
```

<a id="sym-808190"></a>

## FDisplayClusterLightCardEditorViewportClient::FindViewportForPrimitiveComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 188 · prototype

```
UDisplayClusterConfigurationViewport * FDisplayClusterLightCardEditorViewportClient::FindViewportForPrimitiveComponent(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808106)

Комментарий исходника

```
Gets the viewport that is attached to the specified primitive component
```

<a id="sym-808191"></a>

## FDisplayClusterLightCardEditorViewportClient::FindProjectionOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 191 · prototype

```
USceneComponent * FDisplayClusterLightCardEditorViewportClient::FindProjectionOriginComponent(const ADisplayClusterRootActor * InRootActor) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808107)

Комментарий исходника

```
Finds a suitable primitive component on the stage actor to use as a projection origin
```

<a id="sym-808192"></a>

## FDisplayClusterLightCardEditorViewportClient::IsActorSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 194 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::IsActorSelected(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808108)

Комментарий исходника

```
Callback to check if an actor is among the list of selected actors
```

<a id="sym-808193"></a>

## FDisplayClusterLightCardEditorViewportClient::SelectActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 197 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SelectActor(AActor * Actor,bool bAddToSelection=false)
```

[Разбор связанной реализации](symbols-0809.md#sym-808109)

Комментарий исходника

```
Adds the specified actor the the list of selected actors
```

<a id="sym-808194"></a>

## FDisplayClusterLightCardEditorViewportClient::PropagateActorSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 200 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::PropagateActorSelection()
```

[Разбор связанной реализации](symbols-0809.md#sym-808110)

Комментарий исходника

```
Notifies the light card editor of the currently selected actors so that it may update other UI components to match
```

<a id="sym-808195"></a>

## FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 203 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::PropagateActorTransform(const FDisplayClusterWeakStageActorPtr & ActorProxy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808111)

Комментарий исходника

```
Propagates the specified actor proxy's transform back to its level instance version
```

<a id="sym-808196"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 206 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

[Разбор связанной реализации](symbols-0809.md#sym-808113)

Комментарий исходника

```
Moves the currently selected actors
```

<a id="sym-808197"></a>

## FDisplayClusterLightCardEditorViewportClient::MoveSelectedUVActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 209 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::MoveSelectedUVActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

[Разбор связанной реализации](symbols-0809.md#sym-808114)

Комментарий исходника

```
Moves the currently selected UV actors
```

<a id="sym-808198"></a>

## FDisplayClusterLightCardEditorViewportClient::ScaleSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 212 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::ScaleSelectedActors(FViewport * InViewport,EAxisList::Type CurrentAxis)
```

[Разбор связанной реализации](symbols-0809.md#sym-808115)

Комментарий исходника

```
Scales the currently selected actors
```

<a id="sym-808199"></a>

## FDisplayClusterLightCardEditorViewportClient::GetActorScaleDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 215 · prototype

```
FVector2D FDisplayClusterLightCardEditorViewportClient::GetActorScaleDelta(FViewport * InViewport,const FDisplayClusterWeakStageActorPtr & InActor,EAxisList::Type CurrentAxis)
```

[Разбор связанной реализации](symbols-0809.md#sym-808116)

Комментарий исходника

```
Determines the appropriate scale delta needed to scale the actor
```

<a id="sym-808200"></a>

## FDisplayClusterLightCardEditorViewportClient::SpinSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 218 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SpinSelectedActors(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808117)

Комментарий исходника

```
Rotates the currently selected actors around the actor's normal axis
```

<a id="sym-808201"></a>

## FDisplayClusterLightCardEditorViewportClient::GetActorSpinDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 221 · prototype

```
double FDisplayClusterLightCardEditorViewportClient::GetActorSpinDelta(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808118)

Комментарий исходника

```
Determines the appropriate spin delta needed to rotate the light card
```

<a id="sym-808202"></a>

## FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 224 · prototype

```
AActor * FDisplayClusterLightCardEditorViewportClient::TraceScreenForActor(const FSceneView & View,int32 HitX,int32 HitY)
```

[Разбор связанной реализации](symbols-0809.md#sym-808119)

Комментарий исходника

```
Traces to find the actor corresponding to a click on a stage screen
```

<a id="sym-808203"></a>

## FDisplayClusterLightCardEditorViewportClient::ProjectWorldPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 227 · prototype

```
FVector FDisplayClusterLightCardEditorViewportClient::ProjectWorldPosition(const FVector & UnprojectedWorldPosition,const FViewMatrices & ViewMatrices) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808121)

Комментарий исходника

```
Projects the specified world position to the viewport's current projection space
```

<a id="sym-808204"></a>

## FDisplayClusterLightCardEditorViewportClient::WorldToScreenDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 230 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::WorldToScreenDirection(const FSceneView & View,const FVector & WorldPos,const FVector & WorldDirection,FVector2D & OutScreenDir)
```

[Разбор связанной реализации](symbols-0809.md#sym-808122)

Комментарий исходника

```
Converts a direction vector from world space to screen screen space, and returns true of the direction vector is on the screen
```

<a id="sym-808205"></a>

## FDisplayClusterLightCardEditorViewportClient::CalcEditorWidgetTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 233 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::CalcEditorWidgetTransform(FTransform & WidgetTransform)
```

[Разбор связанной реализации](symbols-0809.md#sym-808123)

Комментарий исходника

```
Calculates the world transform to render the editor widget with to align it with the selected actor
```

<a id="sym-808206"></a>

## FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 236 · prototype

```
bool FDisplayClusterLightCardEditorViewportClient::IsLocationCloseToEdge(const FVector & InPosition,const FViewport * InViewport=nullptr,const FSceneView * InView=nullptr,FVector2D * OutPercentageToEdge=nullptr)
```

[Разбор связанной реализации](symbols-0809.md#sym-808124)

Комментарий исходника

```
Checks if the location is approaching the edge of the view space
```

<a id="sym-808207"></a>

## FDisplayClusterLightCardEditorViewportClient::FixCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 239 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::FixCameraTransform()
```

[Разбор связанной реализации](symbols-0809.md#sym-808126)

Комментарий исходника

```
Called each tick to ensure the viewport camera is in the appropriate place based on the projection mode
```

<a id="sym-808208"></a>

## FDisplayClusterLightCardEditorViewportClient::SaveProjectionCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 242 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::SaveProjectionCameraTransform()
```

[Разбор связанной реализации](symbols-0809.md#sym-808127)

Комментарий исходника

```
Saves the current camera transform for the current projection mode
```

<a id="sym-808209"></a>

## FDisplayClusterLightCardEditorViewportClient::RestoreProjectionCameraTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 245 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::RestoreProjectionCameraTransform()
```

[Разбор связанной реализации](symbols-0809.md#sym-808128)

Комментарий исходника

```
Restores the saved camera transform for the current projection mode
```

<a id="sym-808210"></a>

## FDisplayClusterLightCardEditorViewportClient::ResetProjectionViewConfigurations

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 248 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::ResetProjectionViewConfigurations()
```

[Разбор связанной реализации](symbols-0809.md#sym-808129)

Комментарий исходника

```
Resets the stored view configurations to default values for each projection mode
```

<a id="sym-808211"></a>

## FDisplayClusterLightCardEditorViewportClient::TrySetShouldCheckHitProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 251 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::TrySetShouldCheckHitProxy()
```

[Разбор связанной реализации](symbols-0809.md#sym-808130)

Комментарий исходника

```
Attempt to set bShouldCheckHitProxy
```

<a id="sym-808212"></a>

## FDisplayClusterLightCardEditorViewportClient::CreateDrawnLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 254 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::CreateDrawnLightCard(const TArray<FIntPoint> & MousePositions)
```

[Разбор связанной реализации](symbols-0809.md#sym-808058)

Комментарий исходника

```
Creates a new light card using a polygon alpha mask as defined by the given mouse positions on the viewport
```

<a id="sym-808213"></a>

## FDisplayClusterLightCardEditorViewportClient::CalculateFinalActorDistance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 257 · prototype

```
double FDisplayClusterLightCardEditorViewportClient::CalculateFinalActorDistance(double FlushDistance,double DesiredOffsetFromFlush=0.) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808059)

Комментарий исходника

```
Calculates the final distance from the origin of an actor, given its flush distance and a desired offset
```

<a id="sym-808214"></a>

## FDisplayClusterLightCardEditorViewportClient::FActorProxy::FActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 264 · function

```
FDisplayClusterLightCardEditorViewportClient::FActorProxy::FActorProxy(const AActor * InLevelInstance,const AActor * InProxy)
```

AST · строки 264–268

```
265 Инициализирует — : LevelInstance(InLevelInstance) , Proxy(InProxy)
267 Пустое тело функции.
```

<a id="sym-808215"></a>

## FDisplayClusterLightCardEditorViewportClient::FActorProxy::operator ==

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 270 · function

```
bool FDisplayClusterLightCardEditorViewportClient::FActorProxy::operator ==(const AActor * Actor) const
```

AST · строки 270–270

```
270 Возвращает (LevelInstance.IsValid() && LevelInstance.AsActor() == Actor) || (Proxy.IsValid() && Proxy.AsActor() == Actor)
```

<a id="sym-808216"></a>

## FDisplayClusterLightCardEditorViewportClient::FSpriteProxy::FromBillboard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 288 · prototype

```
FSpriteProxy FDisplayClusterLightCardEditorViewportClient::FSpriteProxy::FromBillboard(const UBillboardComponent * InBillboardComponent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808133)

Комментарий исходника

```
Construct a sprite proxy from a billboard component
```

<a id="sym-808217"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 292 · prototype

```
const FActorProxy * FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromLevelInstance(AActor * InLevelInstance) const
```

Комментарий исходника

```
Find the actor proxy if it exists from a level instance
```

<a id="sym-808218"></a>

## FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 295 · prototype

```
const FActorProxy * FDisplayClusterLightCardEditorViewportClient::FindActorProxyFromActor(AActor * InActor) const
```

Комментарий исходника

```
Find the actor proxy from either the proxy itself or the actor the proxy belongs to
```

<a id="sym-808219"></a>

## FDisplayClusterLightCardEditorViewportClient::CreateStageActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 298 · prototype

```
AActor * FDisplayClusterLightCardEditorViewportClient::CreateStageActorProxy(AActor * InLevelInstance)
```

[Разбор связанной реализации](symbols-0809.md#sym-808064)

Комментарий исходника

```
Create a stage actor proxy
```

<a id="sym-808220"></a>

## FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 301 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::UpdateProxyTransforms(const FActorProxy & InActorProxy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808065)

Комментарий исходника

```
Update the transforms for the specific proxy
```

<a id="sym-808221"></a>

## FDisplayClusterLightCardEditorViewportClient::OnSequencerTimeChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorViewportClient.h, строка 304 · prototype

```
void FDisplayClusterLightCardEditorViewportClient::OnSequencerTimeChanged(TWeakPtr<class ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0809.md#sym-808066)

Комментарий исходника

```
When the time in a sequencer has changed
```

<a id="sym-808222"></a>

## FDisplayClusterLightCardEditorWidget::FDisplayClusterLightCardEditorWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 12 · function

```
FDisplayClusterLightCardEditorWidget::FDisplayClusterLightCardEditorWidget()
```

AST · строки 12–16

```
13 Инициализирует — : TranslateOriginTexture(LoadObject<UTexture2D>(nullptr, TEXT("/nDisplay/Icons/S_LightCardEditorWidgetTranslate"))) , ScaleOriginTexture(LoadObject<UTexture2D>(nullptr, TEXT("/nDisplay/Icons/S_LightCardEditorWidgetScale")))
15 Пустое тело функции.
```

<a id="sym-808223"></a>

## FDisplayClusterLightCardEditorWidget::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 18 · function

```
void FDisplayClusterLightCardEditorWidget::Tick(const FDisplayClusterLightCardEditorViewportClient * ViewportClient,float InDeltaSeconds)
```

AST · строки 18–22

```
21 Записывает в DPIScale значение ViewportClient->GetDPIScale()
```

<a id="sym-808224"></a>

## FDisplayClusterLightCardEditorWidget::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 24 · function

```
void FDisplayClusterLightCardEditorWidget::Draw(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient,FPrimitiveDrawInterface * PDI,bool bDrawZAxis)
```

AST · строки 24–52

```
26 Объявляет — const bool bIsOrthographic = ViewportClient->GetRenderViewportType() != LVT_Perspective;
28 Объявляет — const float SizeScalar = GetSizeScreenScalar(View, ViewportClient);
29 Объявляет — const float LengthScalar = GetLengthScreenScalar(View, ViewportClient, Transform.GetTranslation());
30 Объявляет — const float OrthoScalar = bIsOrthographic ? 1.0f / View->ViewMatrices.GetViewToClip().M[0][0] : 1.0f;
32 Если (WidgetMode == EWidgetMode::WM_RotateZ)
34   Вызывает DrawAxis(PDI, EAxisList::Type::Y, SizeScalar, LengthScalar, OrthoScalar)
35   Вызывает DrawCircle(PDI, EAxisList::Type::Z, SizeScalar, LengthScalar)
36   Вызывает DrawOrigin(PDI, LengthScalar, 1.f)
38 Иначе
40   Вызывает DrawAxis(PDI, EAxisList::Type::X, SizeScalar, LengthScalar, OrthoScalar)
41   Вызывает DrawAxis(PDI, EAxisList::Type::Y, SizeScalar, LengthScalar, OrthoScalar)
43   Если (bDrawZAxis)
45     Вызывает DrawAxis(PDI, EAxisList::Type::Z, SizeScalar, LengthScalar, OrthoScalar)
50   Вызывает DrawOrigin(PDI, LengthScalar, 1.0f)
```

<a id="sym-808225"></a>

## FDisplayClusterLightCardEditorWidget::DrawAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 54 · function

```
void FDisplayClusterLightCardEditorWidget::DrawAxis(FPrimitiveDrawInterface * PDI,EAxisList::Type Axis,float SizeScalar,float LengthScalar,float OrthoScalar)
```

AST · строки 54–75

```
56 Объявляет — const FVector Origin = Transform.GetTranslation();
58 Объявляет — const FVector GlobalAxis = GetGlobalAxis(Axis);
59 Объявляет — const FVector TransformedAxis = Transform.TransformVector(GlobalAxis);
60 Объявляет — const FLinearColor AxisColor = HighlightedAxis == Axis ? HighlightColor : GetAxisColor(Axis);
62 Вызывает PDI->SetHitProxy(new HWidgetAxis(Axis))
64 Объявляет — const FVector AxisStart = ProjectionTransform.ProjectPosition(Origin);
65 Объявляет — const FVector AxisEnd = ProjectionTransform.ProjectPosition(Origin + TransformedAxis * AxisLength * WidgetScale * LengthScalar);
67 Вызывает PDI->DrawLine(AxisStart, AxisEnd, AxisColor, ESceneDepthPriorityGroup::SDPG_Foreground, AxisThickness * SizeScalar, 0.0, true)
69 Если (WidgetMode == EWidgetMode::WM_Scale)
71   Вызывает PDI->DrawPoint(AxisEnd, AxisColor, AxisCapSize * SizeScalar * OrthoScalar, ESceneDepthPriorityGroup::SDPG_Foreground)
74 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-808226"></a>

## FDisplayClusterLightCardEditorWidget::DrawOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 77 · function

```
void FDisplayClusterLightCardEditorWidget::DrawOrigin(FPrimitiveDrawInterface * PDI,float SizeScalar,float OrthoScalar)
```

AST · строки 77–97

```
79 Объявляет — const FVector Origin = ProjectionTransform.ProjectPosition(Transform.GetTranslation());
80 Объявляет — const FLinearColor Color = HighlightedAxis == EAxisList::Type::XYZ ? HighlightColor : FLinearColor::White;
81 Объявляет — const float SpriteSize = OriginSize * SizeScalar * OrthoScalar;
83 Объявляет — UTexture* OriginTexture = WidgetMode == EWidgetMode::WM_Scale ? ScaleOriginTexture : TranslateOriginTexture;
84 Если (FTextureResource* Texture = OriginTexture->GetResource())
86   Вызывает PDI->SetHitProxy(new HWidgetAxis(EAxisList::Type::XYZ))
87   Вызывает PDI->DrawSprite(Origin, SpriteSize, SpriteSize, Texture, Color, ESceneDepthPriorityGroup::SDPG_Foreground, 0, Texture->GetSizeX(), 0, Texture->GetSizeY(), SE_BLEND_Masked)
95   Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-808227"></a>

## FDisplayClusterLightCardEditorWidget::DrawCircle

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 99 · function

```
void FDisplayClusterLightCardEditorWidget::DrawCircle(FPrimitiveDrawInterface * PDI,EAxisList::Type Axis,float SizeScalar,float LengthScalar)
```

AST · строки 99–128

```
101 Объявляет — const float ScaledRadius = CirlceRadius * LengthScalar;
102 Объявляет — const int32 NumSides = FMath::Clamp(ScaledRadius / 2, 24.0f, 100.0f);
103 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
105 Объявляет — const FVector Origin = Transform.GetTranslation();
107 Объявляет — const FVector GlobalAxis = GetGlobalAxis(Axis);
108 Объявляет — const FVector Normal = Transform.TransformVector(GlobalAxis);
109 Объявляет — const FVector X = GlobalAxis == FVector::ZAxisVector ? Transform.TransformVector(FVector::XAxisVector) : Transform.TransformVector(FVector::ZAxisVector);
110 Объявляет — const FVector Y = Normal ^ X;
112 Объявляет — EAxisList::Type RotationPlane = (EAxisList::Type)(EAxisList::Type::XYZ & ~Axis);
114 Объявляет — const FLinearColor CircleColor = HighlightedAxis == RotationPlane ? HighlightColor : GetAxisColor(Axis);
116 Вызывает PDI->SetHitProxy(new HWidgetAxis(RotationPlane))
118 Объявляет — FVector Vertex = ProjectionTransform.ProjectPosition(Origin + X * ScaledRadius);
119 Цикл — for (int32 Index = 0; Index < NumSides; ++Index)
121   Объявляет — FVector NextVertex = ProjectionTransform.ProjectPosition(Origin + (X * FMath::Cos(AngleDelta * (Index + 1)) + Y * FMath::Sin(AngleDelta * (Index + 1))) * ScaledRadius);
122   Вызывает PDI->DrawLine(Vertex, NextVertex, CircleColor, ESceneDepthPriorityGroup::SDPG_Foreground, CircleThickness * SizeScalar, 0.0f, true)
124   Записывает в Vertex значение NextVertex
127 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-808228"></a>

## FDisplayClusterLightCardEditorWidget::GetGlobalAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 130 · function

```
FVector FDisplayClusterLightCardEditorWidget::GetGlobalAxis(EAxisList::Type Axis) const
```

AST · строки 130–145

```
132 Выбор ветви — switch (Axis)
134   Ветка EAxisList::Type::X
135     Возвращает FVector::UnitX()
137   Ветка EAxisList::Type::Y
138     Возвращает FVector::UnitY()
140   Ветка EAxisList::Type::Z
141     Возвращает FVector::UnitZ()
144 Возвращает FVector::ZeroVector
```

<a id="sym-808229"></a>

## FDisplayClusterLightCardEditorWidget::GetAxisColor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 147 · function

```
FLinearColor FDisplayClusterLightCardEditorWidget::GetAxisColor(EAxisList::Type Axis) const
```

AST · строки 147–162

```
149 Выбор ветви — switch (Axis)
151   Ветка EAxisList::Type::X
152     Возвращает AxisColorX
154   Ветка EAxisList::Type::Y
155     Возвращает AxisColorY
157   Ветка EAxisList::Type::Z
158     Возвращает AxisColorZ
161 Возвращает FLinearColor::Transparent
```

<a id="sym-808230"></a>

## FDisplayClusterLightCardEditorWidget::GetLengthScreenScalar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 164 · function

```
float FDisplayClusterLightCardEditorWidget::GetLengthScreenScalar(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient,const FVector & Origin) const
```

AST · строки 164–187

```
176 Объявляет — const bool bIsOrthographic = ViewportClient->GetRenderViewportType() != LVT_Perspective;
177 Объявляет — const float ResolutionScale = View->UnconstrainedViewRect.Size().X / (DPIScale * ReferenceResolution);
179 Объявляет — const float DistanceFromView = FMath::Max(FVector::Dist(Origin, View->ViewMatrices.GetViewOrigin()), 1.f);
180 Объявляет — const FMatrix& ProjectionMatrix = View->ViewMatrices.GetViewToClip();
181 Объявляет — const float ProjectionScale = bIsOrthographic ? 1.0 / (View->ViewMatrices.GetScreenScale() * FMath::Abs(ProjectionMatrix.M[0][0])) : DistanceFromView / View->ViewMatrices.GetScreenScale();
185 Объявляет — const float FinalScalar = DPIScale * ResolutionScale * ProjectionScale;
186 Возвращает FinalScalar
```

<a id="sym-808231"></a>

## FDisplayClusterLightCardEditorWidget::GetSizeScreenScalar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.cpp, строка 189 · function

```
float FDisplayClusterLightCardEditorWidget::GetSizeScreenScalar(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient) const
```

AST · строки 189–208

```
200 Объявляет — const bool bIsOrthographic = ViewportClient->GetRenderViewportType() != LVT_Perspective;
201 Объявляет — const float ResolutionScale = View->UnconstrainedViewRect.Size().X / (DPIScale * ReferenceResolution);
203 Объявляет — const FMatrix& ProjectionMatrix = View->ViewMatrices.GetViewToClip();
204 Объявляет — const float ProjectionScale = !bIsOrthographic ? FMath::Abs(ProjectionMatrix.M[0][0]) : 1.0f;
206 Объявляет — const float FinalScalar = DPIScale * ResolutionScale / ProjectionScale;
207 Возвращает FinalScalar
```

<a id="sym-808232"></a>

## FDisplayClusterLightCardEditorWidget::FDisplayClusterLightCardEditorWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 53 · prototype

```
FDisplayClusterLightCardEditorWidget::FDisplayClusterLightCardEditorWidget()
```

[Разбор связанной реализации](symbols-0809.md#sym-808222)

<a id="sym-808233"></a>

## FDisplayClusterLightCardEditorWidget::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 56 · prototype

```
void FDisplayClusterLightCardEditorWidget::Tick(const FDisplayClusterLightCardEditorViewportClient * ViewportClient,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0809.md#sym-808223)

Комментарий исходника

```
Called from the game thread, allows the widget to perform any game thread specific actions
```

<a id="sym-808234"></a>

## FDisplayClusterLightCardEditorWidget::Draw

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 58 · prototype

```
void FDisplayClusterLightCardEditorWidget::Draw(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient,FPrimitiveDrawInterface * PDI,bool bDrawZAxis)
```

[Разбор связанной реализации](symbols-0809.md#sym-808224)

<a id="sym-808235"></a>

## FDisplayClusterLightCardEditorWidget::GetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 60 · function

```
EWidgetMode FDisplayClusterLightCardEditorWidget::GetWidgetMode() const
```

AST · строки 60–60

```
60 Возвращает WidgetMode
```

<a id="sym-808236"></a>

## FDisplayClusterLightCardEditorWidget::SetWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 61 · function

```
void FDisplayClusterLightCardEditorWidget::SetWidgetMode(EWidgetMode NewWidgetMode)
```

Выполняет присваивание WidgetMode из NewWidgetMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в WidgetMode значение NewWidgetMode
```

<a id="sym-808237"></a>

## FDisplayClusterLightCardEditorWidget::SetTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 63 · function

```
void FDisplayClusterLightCardEditorWidget::SetTransform(const FTransform & NewTransform)
```

AST · строки 63–63

```
63 Записывает в Transform значение FTransform(NewTransform)
```

<a id="sym-808238"></a>

## FDisplayClusterLightCardEditorWidget::SetProjectionTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 64 · function

```
void FDisplayClusterLightCardEditorWidget::SetProjectionTransform(const FDisplayClusterMeshProjectionTransform & NewProjectionTransform)
```

AST · строки 64–64

```
64 Записывает в ProjectionTransform значение FDisplayClusterMeshProjectionTransform(NewProjectionTransform)
```

<a id="sym-808239"></a>

## FDisplayClusterLightCardEditorWidget::SetHighlightedAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 65 · function

```
void FDisplayClusterLightCardEditorWidget::SetHighlightedAxis(EAxisList::Type InAxis)
```

Выполняет присваивание HighlightedAxis из InAxis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в HighlightedAxis значение InAxis
```

<a id="sym-808240"></a>

## FDisplayClusterLightCardEditorWidget::SetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 66 · function

```
void FDisplayClusterLightCardEditorWidget::SetWidgetScale(float InWidgetScale)
```

Выполняет присваивание WidgetScale из InWidgetScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в WidgetScale значение InWidgetScale
```

<a id="sym-808241"></a>

## FDisplayClusterLightCardEditorWidget::DrawAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 70 · prototype

```
void FDisplayClusterLightCardEditorWidget::DrawAxis(FPrimitiveDrawInterface * PDI,EAxisList::Type Axis,float SizeScalar,float LengthScalar,float OrthoScalar)
```

[Разбор связанной реализации](symbols-0809.md#sym-808225)

Комментарий исходника

```
Draws the specified axis to the PDI, sizing and coloring it appropriately
```

<a id="sym-808242"></a>

## FDisplayClusterLightCardEditorWidget::DrawOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 73 · prototype

```
void FDisplayClusterLightCardEditorWidget::DrawOrigin(FPrimitiveDrawInterface * PDI,float SizeScalar,float OrthoScalar)
```

[Разбор связанной реализации](symbols-0809.md#sym-808226)

Комментарий исходника

```
Draws the widget origin to the PDI, sizing and coloring it appropriately
```

<a id="sym-808243"></a>

## FDisplayClusterLightCardEditorWidget::DrawCircle

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 75 · prototype

```
void FDisplayClusterLightCardEditorWidget::DrawCircle(FPrimitiveDrawInterface * PDI,EAxisList::Type Axis,float SizeScalar,float LengthScalar)
```

[Разбор связанной реализации](symbols-0809.md#sym-808227)

<a id="sym-808244"></a>

## FDisplayClusterLightCardEditorWidget::GetGlobalAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 78 · prototype

```
FVector FDisplayClusterLightCardEditorWidget::GetGlobalAxis(EAxisList::Type Axis) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808228)

Комментарий исходника

```
Gets the axis vector in global coordinates for the specified axis
```

<a id="sym-808245"></a>

## FDisplayClusterLightCardEditorWidget::GetAxisColor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 81 · prototype

```
FLinearColor FDisplayClusterLightCardEditorWidget::GetAxisColor(EAxisList::Type Axis) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808229)

Комментарий исходника

```
Gets the color for the specified axis
```

<a id="sym-808246"></a>

## FDisplayClusterLightCardEditorWidget::GetLengthScreenScalar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 84 · prototype

```
float FDisplayClusterLightCardEditorWidget::GetLengthScreenScalar(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient,const FVector & Origin) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808230)

Комментарий исходника

```
Calculates a scalar to use to keep lengths and lines a fixed size on the screen regardless of DPI, viewport size, FOV, or distance from the view point.
```

<a id="sym-808247"></a>

## FDisplayClusterLightCardEditorWidget::GetSizeScreenScalar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightCardEditorWidget.h, строка 87 · prototype

```
float FDisplayClusterLightCardEditorWidget::GetSizeScreenScalar(const FSceneView * View,const FDisplayClusterLightCardEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808231)

Комментарий исходника

```
Calculates a scalar to use to keep sizes a fixed size on the screen regardless of DPI, viewport size, FOV, or distance from the view point.
```

<a id="sym-808248"></a>

## SDisplayClusterLightCardEditorViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 43 · function

```
SDisplayClusterLightCardEditorViewportToolBar::SLATE_BEGIN_ARGS(SDisplayClusterLightCardEditorViewportToolBar)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-808249"></a>

## SDisplayClusterLightCardEditorViewportToolBar::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 44 · function

```
SDisplayClusterLightCardEditorViewportToolBar::SLATE_ARGUMENT(TWeakPtr<SDisplayClusterLightCardEditorViewport>,EditorViewport)
```

Границы Ctags · строки 44–58

```
50 Записывает в EditorViewport значение InArgs._EditorViewport
52 Операция — this->ChildSlot [ BuildToolbar() ]
57 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-808250"></a>

## SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 61 · function

```
TSharedRef<SWidget> SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar()
```

AST · строки 61–185

```
63 Объявляет — const FName ToolbarName = FName("DisplayClusterLightCardEditor.ViewportToolbar");
67 Объявляет — UToolMenu* ToolbarMenu = nullptr;
69 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
71   Записывает в ToolbarMenu значение UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
73 Иначе
75   Записывает в ToolbarMenu значение UToolMenus::Get()->FindMenu(ToolbarName)
78 Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
82 Объявляет — FToolMenuSection& LeftSection = ToolbarMenu->FindOrAddSection("Left");
86 Вызывает LeftSection.AddEntry(CreateTransformsSubmenu())
89 Вызывает LeftSection.AddSeparator("CoordinateSystemSeparator")
92 Вызывает LeftSection.AddEntry(CreateCoordinateSystemSubMenuEntry())
97 Объявляет — FToolMenuSection& RightSection = ToolbarMenu->FindOrAddSection("Right");
98 Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
102 Объявляет — FToolMenuEntry UnfreezeAllEntry = FToolMenuEntry::InitMenuEntry( FName("UnfreezeAllViewports"), LOCTEXT("UnfreezeAllViewportsLabel", "Unfreeze All Viewports"), LOCTEXT("ViewportsFrozenWarningToolTip", "Outer viewports are frozen. Click to unfreeze them."), FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.ViewportsFrozen"), FUIAction( FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewportToolBar::UnfreezeAllViewports), FCanExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewportToolBar::AreViewportsFrozen) ), EUserInterfaceActionType::Button );
114 Записывает в UnfreezeAllEntry.ToolBarData.LabelOverride значение FText()
115 Записывает в UnfreezeAllEntry.Visibility значение [this]() -> bool { return AreViewportsFrozen(); }
117 Записывает в UnfreezeAllEntry.SubMenuData.Style.StyleSet значение &FDisplayClusterLightCardEditorStyle::Get()
118 Записывает в UnfreezeAllEntry.StyleNameOverride значение "ViewportToolbarWarning.Raised"
120 Вызывает RightSection.AddEntry(UnfreezeAllEntry)
125 Вызывает RightSection.AddSubMenu( "ProjectionView", TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuLabel)), LOCTEXT("ProjectionViewTooltip", "Select Projection/View Options"), FNewToolMenuDelegate::CreateSP(this, &SDisplayClusterLightCardEditorViewportToolBar::GenerateProjectionViewMenu), true /* bInOpenSubMenuOnClick */, TAttribute<FSlateIcon>::Create(TAttribute<FSlateIcon>::FGetter::CreateSP(this, &SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuIcon)) )
137 Вызывает RightSection.AddEntry(UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { FToolMenuSection& SubSection = InMenu->FindOrAddSection("ShowFlags", LOCTEXT("ShowFlagsSection", "Show Flags")); SubSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ToggleAllLabels, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.LabelSymbol")) ); SubSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ToggleIconVisibility, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.IconSymbol")) ); }) ))
161 Объявляет — FToolMenuEntry DrawEntry = FToolMenuEntry::InitWidget( FName("DrawLightCardWidget"), MakeDrawLightCardWidget(), LOCTEXT("DrawLC", "Draw Light Card"), false, /* bNoIndent */ false, /* bSearchable */ false, /* bNoPadding */ FText() );
171 Вызывает RightSection.AddEntry(DrawEntry)
177 Объявляет — FToolMenuContext Context;
179 Если (EditorViewport.IsValid())
181   Вызывает Context.AppendCommandList(EditorViewport.Pin()->GetCommandList())
184 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-808251"></a>

## SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar::__anoned4872f70102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 115 · function

```
bool SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar::__anoned4872f70102()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this]
115 Возвращает AreViewportsFrozen()
```

<a id="sym-808252"></a>

## SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar::__anoned4872f70202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 139 · function

```
SDisplayClusterLightCardEditorViewportToolBar::BuildToolbar::__anoned4872f70202(UToolMenu* InMenu)
```

Лямбда AST · строки 139–155

```
138 Захват лямбды — []
140 Объявляет — FToolMenuSection& SubSection = InMenu->FindOrAddSection("ShowFlags", LOCTEXT("ShowFlagsSection", "Show Flags"));
142 Вызывает SubSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ToggleAllLabels, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.LabelSymbol")) )
149 Вызывает SubSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ToggleIconVisibility, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.IconSymbol")) )
```

<a id="sym-808253"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateTransformsSubmenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 188 · function

```
FToolMenuEntry SDisplayClusterLightCardEditorViewportToolBar::CreateTransformsSubmenu()
```

AST · строки 188–226

```
190 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Transform", LOCTEXT("TransformsSubmenuLabel", "Transform"), LOCTEXT("TransformsSubmenuTooltip", "Viewport-related transforms tools"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { { FToolMenuSection& TransformToolsSection = Submenu->FindOrAddSection("TransformTools", LOCTEXT("TransformToolsLabel", "Transform Tools")); FToolMenuEntry TranslateMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().TranslateMode); TranslateMode.SetShowInToolbarTopLevel(true); TranslateMode.ToolBarData.StyleNameOverride = "ViewportToolbar.TransformTools"; TransformToolsSection.AddEntry(TranslateMode); FToolMenuEntry RotateMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().RotateMode); RotateMode.SetShowInToolbarTopLevel(true); RotateMode.ToolBarData.StyleNameOverride = "ViewportToolbar.TransformTools"; TransformToolsSection.AddEntry(RotateMode); FToolMenuEntry ScaleMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().ScaleMode); ScaleMode.SetShowInToolbarTopLevel(true); ScaleMode.ToolBarData.StyleNameOverride = "ViewportToolbar.TransformTools"; TransformToolsSection.AddEntry(ScaleMode); } } ) );
221 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.SelectMode")
222 Записывает в Entry.ToolBarData.LabelOverride значение FText()
223 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 1000
225 Возвращает Entry
```

<a id="sym-808254"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateTransformsSubmenu::__anoned4872f70302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 196 · function

```
void SDisplayClusterLightCardEditorViewportToolBar::CreateTransformsSubmenu::__anoned4872f70302(UToolMenu* Submenu)
```

Лямбда AST · строки 196–217

```
195 Захват лямбды — []
198 Объявляет — FToolMenuSection& TransformToolsSection = Submenu->FindOrAddSection("TransformTools", LOCTEXT("TransformToolsLabel", "Transform Tools"));
201 Объявляет — FToolMenuEntry TranslateMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().TranslateMode);
203 Вызывает TranslateMode.SetShowInToolbarTopLevel(true)
204 Записывает в TranslateMode.ToolBarData.StyleNameOverride значение "ViewportToolbar.TransformTools"
205 Вызывает TransformToolsSection.AddEntry(TranslateMode)
207 Объявляет — FToolMenuEntry RotateMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().RotateMode);
208 Вызывает RotateMode.SetShowInToolbarTopLevel(true)
209 Записывает в RotateMode.ToolBarData.StyleNameOverride значение "ViewportToolbar.TransformTools"
210 Вызывает TransformToolsSection.AddEntry(RotateMode)
212 Объявляет — FToolMenuEntry ScaleMode = FToolMenuEntry::InitMenuEntry(FEditorViewportCommands::Get().ScaleMode);
213 Вызывает ScaleMode.SetShowInToolbarTopLevel(true)
214 Записывает в ScaleMode.ToolBarData.StyleNameOverride значение "ViewportToolbar.TransformTools"
215 Вызывает TransformToolsSection.AddEntry(ScaleMode)
```

<a id="sym-808255"></a>

## SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 229 · function

```
TSharedRef<SWidget> SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget()
```

AST · строки 229–287

```
231 Объявляет — const TSharedPtr<const FUICommandList> Commands = EditorViewport.Pin()->GetCommandList();
232 Объявляет — const TSharedPtr<const FUICommandInfo> DrawCmd = FDisplayClusterLightCardEditorCommands::Get().DrawLightCard;
234 Возвращает SNew(SCheckBox) .Style(&FDisplayClusterLightCardEditorStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DisplayClusterLightCardEditor.DrawLightcardsToggleButton")) .Padding(FMargin(2)) .IsChecked_Lambda([Commands, DrawCmd]() -> ECheckBoxState { if (Commands.IsValid() && DrawCmd.IsValid()) { if (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd)) { return Action->GetCheckState(); } } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Commands, DrawCmd](ECheckBoxState) { if (Commands.IsValid() && DrawCmd.IsValid()) { if (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd)) { Action->Execute(); } } }) .ToolTipText(DrawCmd->GetDescription()) [ SNew(SBorder) .Padding(FMargin(4)) // Pad to make the icon not fully fill the button area. .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SBox) .WidthOverride(16) // Constrain the size to match the rest of the toolbar. .HeightOverride(16) [ SNew(SImage) .Image(FDisplayClusterLightCardEditorStyle::Get().GetBrush("DisplayClusterLightCardEditor.DrawPoly")) // Tint the icon according to its state. .ColorAndOpacity_Lambda([Commands, DrawCmd]() -> FSlateColor { if (Commands.IsValid() && DrawCmd.IsValid()) { if (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd)) { return Action->GetCheckState() == ECheckBoxState::Checked ? FSlateColor(FLinearColor::Black) : FSlateColor(FLinearColor::White); } } return FSlateColor(FLinearColor::White); }) ] ] ]
```

<a id="sym-808256"></a>

## SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 238 · function

```
ECheckBoxState SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70402()
```

Лямбда AST · строки 238–247

```
237 Захват лямбды — [Commands, DrawCmd]
239 Если (Commands.IsValid() && DrawCmd.IsValid())
241   Если (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd))
243     Возвращает Action->GetCheckState()
246 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-808257"></a>

## SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 249 · function

```
SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70502(ECheckBoxState)
```

Лямбда AST · строки 249–257

```
248 Захват лямбды — [Commands, DrawCmd]
250 Если (Commands.IsValid() && DrawCmd.IsValid())
252   Если (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd))
254     Вызывает Action->Execute()
```

<a id="sym-808258"></a>

## SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 272 · function

```
FSlateColor SDisplayClusterLightCardEditorViewportToolBar::MakeDrawLightCardWidget::__anoned4872f70602()
```

Лямбда AST · строки 272–283

```
271 Захват лямбды — [Commands, DrawCmd]
273 Если (Commands.IsValid() && DrawCmd.IsValid())
275   Если (const FUIAction* Action = Commands->GetActionForCommand(DrawCmd))
277     Возвращает Action->GetCheckState() == ECheckBoxState::Checked ? FSlateColor(FLinearColor::Black) : FSlateColor(FLinearColor::White)
282 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-808259"></a>

## SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 290 · function

```
FSlateIcon SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuIcon() const
```

AST · строки 290–318

```
292 Если (EditorViewport.IsValid())
294   Объявляет — TSharedRef<FDisplayClusterLightCardEditorViewportClient> ViewportClient = EditorViewport.Pin()->GetLightCardEditorViewportClient();
296   Выбор ветви — switch (ViewportClient->GetProjectionMode())
298     Ветка EDisplayClusterMeshProjectionType::Linear
299       Если (ViewportClient->GetRenderViewportType() == ELevelViewportType::LVT_Perspective)
301         Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Perspective")
303       Иначе
305         Возвращает FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.Orthographic")
308     Ветка EDisplayClusterMeshProjectionType::Azimuthal
309       Возвращает FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.Dome")
311     Ветка EDisplayClusterMeshProjectionType::UV
312       Возвращает FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.UV")
317 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Perspective")
```

<a id="sym-808260"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 321 · function

```
FToolMenuEntry SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry()
```

AST · строки 321–408

```
323 Объявляет — FToolMenuEntry CoordinateSystemSubmenu = FToolMenuEntry::InitSubMenu( "CoordinateSystem", LOCTEXT("CoordinateSystemLabel", "Coordinate System"), LOCTEXT("CoordinateSystemTooltip", "Select between coordinate systems"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubmenu) { FToolMenuSection& UnnamedSection = InSubmenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().SphericalCoordinateSystem); UnnamedSection.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().CartesianCoordinateSystem); } ) );
340 Объявляет — TWeakPtr<SDisplayClusterLightCardEditorViewportToolBar> WeakSelf = SharedThis(this);
341 Записывает в CoordinateSystemSubmenu.Icon значение TAttribute<FSlateIcon>::CreateLambda( [WeakSelf]() -> FSlateIcon { TSharedPtr<SDisplayClusterLightCardEditorViewportToolBar> PinnedSelf = WeakSelf.Pin(); if (PinnedSelf.IsValid() && PinnedSelf->EditorViewport.IsValid() && PinnedSelf->EditorViewport.Pin()->GetLightCardEditorViewportClient()->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian) { return FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("EditorViewport.RelativeCoordinateSystem_World")); } return FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Transform")); } )
360 Записывает в CoordinateSystemSubmenu.ToolTip значение TAttribute<FText>::CreateLambda( []() -> FText { const FInputChord& PrimaryChord = *FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem->GetActiveChord(EMultipleKeyBindingIndex::Primary); const FInputChord& SecondaryChord = *FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem->GetActiveChord(EMultipleKeyBindingIndex::Secondary); if (PrimaryChord.IsValidChord() && SecondaryChord.IsValidChord()) { FFormatNamedArguments Args; Args.Add(TEXT("PrimaryChord"), PrimaryChord.GetInputText()); Args.Add(TEXT("SecondaryChord"), SecondaryChord.GetInputText()); return FText::Format( LOCTEXT("CoordinateSystemTooltipWithBothChords", "Select between coordinate systems. \n{PrimaryChord} or {SecondaryChord} to cycle between them."), Args ); } else if (PrimaryChord.IsValidChord() || SecondaryChord.IsValidChord()) { FText ChordText = PrimaryChord.IsValidChord() ? PrimaryChord.GetInputText() : SecondaryChord.GetInputText(); return FText::Format( LOCTEXT("CoordinateSystemTooltipSingleChord", "Select between coordinate systems. \n{0} to cycle between them."), ChordText ); } return LOCTEXT("CoordinateSystemTooltipNoChords", "Select between coordinate systems"); } )
390 Объявляет — FToolUIAction CycleCoordSystemAction;
392 Записывает в CycleCoordSystemAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [](const FToolMenuContext& InContext) { if (const FUIAction* Action = InContext.GetActionForCommand(FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem)) { Action->Execute(); } } )
403 Записывает в CoordinateSystemSubmenu.ToolBarData.LabelOverride значение FText::GetEmpty()
404 Записывает в CoordinateSystemSubmenu.ToolBarData.ActionOverride значение CycleCoordSystemAction
405 Вызывает CoordinateSystemSubmenu.SetShowInToolbarTopLevel(true)
407 Возвращает CoordinateSystemSubmenu
```

<a id="sym-808261"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 329 · function

```
SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70702(UToolMenu* InSubmenu)
```

Лямбда AST · строки 329–334

```
328 Захват лямбды — []
330 Объявляет — FToolMenuSection& UnnamedSection = InSubmenu->FindOrAddSection(NAME_None);
332 Вызывает UnnamedSection.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().SphericalCoordinateSystem)
333 Вызывает UnnamedSection.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().CartesianCoordinateSystem)
```

<a id="sym-808262"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 343 · function

```
FSlateIcon SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70802()
```

Лямбда AST · строки 343–354

```
342 Захват лямбды — [WeakSelf]
344 Объявляет — TSharedPtr<SDisplayClusterLightCardEditorViewportToolBar> PinnedSelf = WeakSelf.Pin();
346 Если (PinnedSelf.IsValid() && PinnedSelf->EditorViewport.IsValid() && PinnedSelf->EditorViewport.Pin()->GetLightCardEditorViewportClient()->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian)
350   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("EditorViewport.RelativeCoordinateSystem_World"))
353 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Transform"))
```

<a id="sym-808263"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 362 · function

```
FText SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70902()
```

Лямбда AST · строки 362–385

```
361 Захват лямбды — []
363 Объявляет — const FInputChord& PrimaryChord = *FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem->GetActiveChord(EMultipleKeyBindingIndex::Primary);
364 Объявляет — const FInputChord& SecondaryChord = *FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem->GetActiveChord(EMultipleKeyBindingIndex::Secondary);
366 Если (PrimaryChord.IsValidChord() && SecondaryChord.IsValidChord())
368   Объявляет — FFormatNamedArguments Args;
369   Вызывает Args.Add(TEXT("PrimaryChord"), PrimaryChord.GetInputText())
370   Вызывает Args.Add(TEXT("SecondaryChord"), SecondaryChord.GetInputText())
371   Возвращает FText::Format( LOCTEXT("CoordinateSystemTooltipWithBothChords", "Select between coordinate systems. \n{PrimaryChord} or {SecondaryChord} to cycle between them."), Args )
376 Иначе
376   Если (PrimaryChord.IsValidChord() || SecondaryChord.IsValidChord())
378     Объявляет — FText ChordText = PrimaryChord.IsValidChord() ? PrimaryChord.GetInputText() : SecondaryChord.GetInputText();
379     Возвращает FText::Format( LOCTEXT("CoordinateSystemTooltipSingleChord", "Select between coordinate systems. \n{0} to cycle between them."), ChordText )
384 Возвращает LOCTEXT("CoordinateSystemTooltipNoChords", "Select between coordinate systems")
```

<a id="sym-808264"></a>

## SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 394 · function

```
SDisplayClusterLightCardEditorViewportToolBar::CreateCoordinateSystemSubMenuEntry::__anoned4872f70a02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 394–399

```
393 Захват лямбды — []
395 Если (const FUIAction* Action = InContext.GetActionForCommand(FDisplayClusterLightCardEditorCommands::Get().CycleEditorWidgetCoordinateSystem))
397   Вызывает Action->Execute()
```

<a id="sym-808265"></a>

## SDisplayClusterLightCardEditorViewportToolBar::GenerateProjectionViewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 411 · function

```
void SDisplayClusterLightCardEditorViewportToolBar::GenerateProjectionViewMenu(UToolMenu * InMenu)
```

AST · строки 411–508

```
415 Объявляет — FToolMenuSection& ProjectionSection = InMenu->AddSection("Projection", LOCTEXT("ProjectionMenuHeader", "Projection"));
418 Вызывает ProjectionSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().PerspectiveProjection, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Perspective") )
426 Вызывает ProjectionSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().OrthographicProjection, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.Orthographic") )
434 Вызывает ProjectionSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().AzimuthalProjection, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.Dome") )
442 Вызывает ProjectionSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().UVProjection, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDisplayClusterLightCardEditorStyle::Get().GetStyleSetName(), "DisplayClusterLightCardEditor.UV") )
452 Объявляет — FToolMenuSection& ViewSection = InMenu->AddSection("ViewOrientation", LOCTEXT("ViewOrientationMenuHeader", "View Orientation"));
454 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationTop, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Top")) )
461 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationBottom, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Bottom")) )
468 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationLeft, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Left")) )
475 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationRight, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Right")) )
482 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationFront, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Front")) )
489 Вызывает ViewSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ViewOrientationBack, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Back")) )
499 Объявляет — FToolMenuSection& OptionsSection = InMenu->AddSection("ViewOptions", LOCTEXT("ViewOptionsMenuHeader", "View Options"));
501 Вызывает OptionsSection.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().ResetCamera, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "StaticMeshEditor.ResetCamera") )
```

<a id="sym-808266"></a>

## SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuLabel

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 511 · function

```
FText SDisplayClusterLightCardEditorViewportToolBar::GetProjectionMenuLabel() const
```

AST · строки 511–537

```
513 Объявляет — FText Label = LOCTEXT("ProjectionMenuTitle_Default", "Projection");
515 Если (EditorViewport.IsValid())
517   Объявляет — TSharedRef<FDisplayClusterLightCardEditorViewportClient> ViewportClient = EditorViewport.Pin()->GetLightCardEditorViewportClient();
518   Выбор ветви — switch (ViewportClient->GetProjectionMode())
520     Ветка EDisplayClusterMeshProjectionType::Linear
521       Записывает в Label значение (ViewportClient->GetRenderViewportType() == ELevelViewportType::LVT_Perspective) ? LOCTEXT("ProjectionMenuTitle_Perspective", "Perspective") : LOCTEXT("ProjectionMenuTitle_Orthographic", "Orthographic")
524       Выходит из ближайшего цикла или switch — break;
526     Ветка EDisplayClusterMeshProjectionType::Azimuthal
527       Записывает в Label значение LOCTEXT("ProjectionMenuTitle_Azimuthal", "Dome")
528       Выходит из ближайшего цикла или switch — break;
530     Ветка EDisplayClusterMeshProjectionType::UV
531       Записывает в Label значение LOCTEXT("ProjectionMenuTitle_UV", "UV")
532       Выходит из ближайшего цикла или switch — break;
536 Возвращает Label
```

<a id="sym-808267"></a>

## SDisplayClusterLightCardEditorViewportToolBar::UnfreezeAllViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 539 · function

```
void SDisplayClusterLightCardEditorViewportToolBar::UnfreezeAllViewports()
```

AST · строки 539–550

```
541 Если (EditorViewport.IsValid())
543   Объявляет — const TWeakObjectPtr<ADisplayClusterRootActor> RootActor = EditorViewport.Pin()->GetRootActor();
544   Если (RootActor.IsValid())
546     Объявляет — FScopedTransaction Transaction(LOCTEXT("UnfreezeViewports", "Unfreeze viewports"));
547     Вызывает RootActor->SetFreezeOuterViewports(false)
```

<a id="sym-808268"></a>

## SDisplayClusterLightCardEditorViewportToolBar::AreViewportsFrozen

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 552 · function

```
bool SDisplayClusterLightCardEditorViewportToolBar::AreViewportsFrozen() const
```

AST · строки 552–567

```
554 Если (EditorViewport.IsValid())
556   Объявляет — const TWeakObjectPtr<ADisplayClusterRootActor> RootActor = EditorViewport.Pin()->GetRootActor();
557   Если (RootActor.IsValid())
559     Объявляет — const UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData();
560     Если (ConfigData && ConfigData->StageSettings.bFreezeRenderOuterViewports)
562       Возвращает true
566 Возвращает false
```

<a id="sym-808269"></a>

## SDisplayClusterLightCardEditorViewport::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 581 · function

```
void SDisplayClusterLightCardEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<FDisplayClusterLightCardEditor> InLightCardEditor,TSharedPtr<class FUICommandList> InCommandList)
```

AST · строки 581–595

```
583 Записывает в LightCardEditorPtr значение InLightCardEditor
585 Записывает в PreviewScene значение MakeShared<FPreviewScene>(FPreviewScene::ConstructionValues())
587 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
589 Если (InCommandList.IsValid())
591   Вызывает CommandList->Append(InCommandList.ToSharedRef())
594 Вызывает SetRootActor(LightCardEditorPtr.Pin()->GetActiveRootActor().Get())
```

<a id="sym-808270"></a>

## SDisplayClusterLightCardEditorViewport::~SDisplayClusterLightCardEditorViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 597 · function

```
SDisplayClusterLightCardEditorViewport::~SDisplayClusterLightCardEditorViewport()
```

AST · строки 597–609

```
599 Если (PreviewScene.IsValid())
601   Если (UWorld* PreviewWorld = PreviewScene->GetWorld())
603     Вызывает PreviewWorld->DestroyWorld(true)
604     Вызывает PreviewWorld->MarkObjectsPendingKill()
605     Вызывает PreviewWorld->MarkAsGarbage()
607   Вызывает PreviewScene.Reset()
```

<a id="sym-808271"></a>

## SDisplayClusterLightCardEditorViewport::GetViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 611 · function

```
TSharedRef<SEditorViewport> SDisplayClusterLightCardEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает SharedThis(this)
```

<a id="sym-808272"></a>

## SDisplayClusterLightCardEditorViewport::GetExtenders

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 616 · function

```
TSharedPtr<FExtender> SDisplayClusterLightCardEditorViewport::GetExtenders() const
```

AST · строки 616–620

```
618 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
619 Возвращает Result
```

<a id="sym-808273"></a>

## SDisplayClusterLightCardEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 622 · function

```
void SDisplayClusterLightCardEditorViewport::OnFloatingButtonClicked()
```

AST · строки 622–624

```
623 Пустое тело функции.
```

<a id="sym-808274"></a>

## SDisplayClusterLightCardEditorViewport::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 626 · function

```
FReply SDisplayClusterLightCardEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 626–633

```
628 Объявляет — const FVector2D MousePos = FSlateApplication::Get().GetCursorPos();
629 Объявляет — const float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(MousePos.X, MousePos.Y);
630 Записывает в PasteHerePos значение MyGeometry.AbsoluteToLocal(MousePos) * DPIScale
632 Возвращает SEditorViewport::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-808275"></a>

## SDisplayClusterLightCardEditorViewport::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 635 · function

```
void SDisplayClusterLightCardEditorViewport::SetRootActor(ADisplayClusterRootActor * NewRootActor)
```

AST · строки 635–641

```
637 Если (ViewportClient.IsValid())
639   Вызывает ViewportClient->UpdatePreviewActor(NewRootActor)
```

<a id="sym-808276"></a>

## SDisplayClusterLightCardEditorViewport::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 643 · function

```
TWeakObjectPtr<ADisplayClusterRootActor> SDisplayClusterLightCardEditorViewport::GetRootActor() const
```

AST · строки 643–650

```
645 Если (LightCardEditorPtr.IsValid())
647   Возвращает LightCardEditorPtr.Pin()->GetActiveRootActor()
649 Возвращает nullptr
```

<a id="sym-808277"></a>

## SDisplayClusterLightCardEditorViewport::SummonContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 652 · function

```
void SDisplayClusterLightCardEditorViewport::SummonContextMenu()
```

AST · строки 652–665

```
654 Объявляет — const FVector2D MousePos = FSlateApplication::Get().GetCursorPos();
655 Объявляет — const float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(MousePos.X, MousePos.Y);
656 Записывает в PasteHerePos значение GetTickSpaceGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos()) * DPIScale
658 Объявляет — TSharedRef<SWidget> MenuContents = MakeContextMenu();
659 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuContents, MousePos, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-808278"></a>

## SDisplayClusterLightCardEditorViewport::MakeEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 667 · function

```
TSharedRef<FEditorViewportClient> SDisplayClusterLightCardEditorViewport::MakeEditorViewportClient()
```

AST · строки 667–679

```
669 Вызывает check(PreviewScene.IsValid())
671 Записывает в ViewportClient значение MakeShareable(new FDisplayClusterLightCardEditorViewportClient(*PreviewScene.Get(), SharedThis(this)))
673 Если (LightCardEditorPtr.IsValid())
675   Вызывает ViewportClient->UpdatePreviewActor(LightCardEditorPtr.Pin()->GetActiveRootActor().Get())
678 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-808279"></a>

## SDisplayClusterLightCardEditorViewport::BuildViewportToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 681 · function

```
TSharedPtr<SWidget> SDisplayClusterLightCardEditorViewport::BuildViewportToolbar()
```

AST · строки 681–686

```
683 Возвращает SNew(SDisplayClusterLightCardEditorViewportToolBar) .EditorViewport(SharedThis(this)) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
```

<a id="sym-808280"></a>

## SDisplayClusterLightCardEditorViewport::PopulateViewportOverlays

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 688 · function

```
void SDisplayClusterLightCardEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

Передаёт управление SEditorViewport::PopulateViewportOverlays с аргументами Overlay. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
```

<a id="sym-808281"></a>

## SDisplayClusterLightCardEditorViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 693 · function

```
void SDisplayClusterLightCardEditorViewport::BindCommands()
```

AST · строки 693–855

```
695 Вызывает SEditorViewport::BindCommands()
698 Объявляет — const FEditorViewportCommands& Commands = FEditorViewportCommands::Get();
700 Вызывает CommandList->MapAction( Commands.TranslateMode, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Translate) )
707 Вызывает CommandList->MapAction( Commands.RotateMode, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_RotateZ), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_RotateZ) )
714 Вызывает CommandList->MapAction( Commands.ScaleMode, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Scale), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected, FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Scale) )
721 Вызывает CommandList->MapAction( Commands.CycleTransformGizmos, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::CycleEditorWidgetMode), FCanExecuteAction() )
727 Вызывает CommandList->UnmapAction(Commands.Top)
728 Вызывает CommandList->UnmapAction(Commands.Bottom)
729 Вызывает CommandList->UnmapAction(Commands.Left)
730 Вызывает CommandList->UnmapAction(Commands.Right)
731 Вызывает CommandList->UnmapAction(Commands.Front)
732 Вызывает CommandList->UnmapAction(Commands.Back)
733 Вызывает CommandList->UnmapAction(Commands.FocusViewportToSelection)
734 Вызывает CommandList->UnmapAction(Commands.FocusAllViewportsToSelection)
738 Объявляет — const FDisplayClusterLightCardEditorCommands& Commands = FDisplayClusterLightCardEditorCommands::Get();
740 Вызывает CommandList->MapAction( Commands.PerspectiveProjection, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetProjectionMode, EDisplayClusterMeshProjectionType::Linear, ELevelViewportType::LVT_Perspective), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected, EDisplayClusterMeshProjectionType::Linear, ELevelViewportType::LVT_Perspective) )
747 Вызывает CommandList->MapAction( Commands.OrthographicProjection, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetProjectionMode, EDisplayClusterMeshProjectionType::Linear, ELevelViewportType::LVT_OrthoFreelook), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected, EDisplayClusterMeshProjectionType::Linear, ELevelViewportType::LVT_OrthoFreelook) )
754 Вызывает CommandList->MapAction( Commands.AzimuthalProjection, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetProjectionMode, EDisplayClusterMeshProjectionType::Azimuthal, ELevelViewportType::LVT_Perspective), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected, EDisplayClusterMeshProjectionType::Azimuthal, ELevelViewportType::LVT_Perspective) )
761 Вызывает CommandList->MapAction( Commands.UVProjection, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetProjectionMode, EDisplayClusterMeshProjectionType::UV, ELevelViewportType::LVT_OrthoFreelook), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected, EDisplayClusterMeshProjectionType::UV, ELevelViewportType::LVT_OrthoFreelook) )
768 Вызывает CommandList->MapAction( Commands.ViewOrientationTop, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionTop) )
773 Вызывает CommandList->MapAction( Commands.ViewOrientationBottom, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionBottom) )
778 Вызывает CommandList->MapAction( Commands.ViewOrientationLeft, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionLeft) )
783 Вызывает CommandList->MapAction( Commands.ViewOrientationRight, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionRight) )
788 Вызывает CommandList->MapAction( Commands.ViewOrientationFront, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionFront) )
793 Вызывает CommandList->MapAction( Commands.ViewOrientationBack, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::SetViewDirection, ViewDirectionBack) )
798 Вызывает CommandList->MapAction( Commands.ResetCamera, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::ResetCamera, false) )
803 Вызывает CommandList->MapAction( Commands.FrameSelection, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::FrameSelection), FCanExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::HasSelection) )
809 Вызывает CommandList->MapAction( Commands.CycleEditorWidgetCoordinateSystem, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::CycleCoordinateSystem) )
814 Вызывает CommandList->MapAction( Commands.SphericalCoordinateSystem, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem, FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ViewportClient->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical; }) )
821 Вызывает CommandList->MapAction( Commands.CartesianCoordinateSystem, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterLightCardEditorViewportClient::SetCoordinateSystem, FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ViewportClient->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian; }) )
828 Вызывает CommandList->MapAction( FDisplayClusterLightCardEditorCommands::Get().DrawLightCard, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::DrawLightCard), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::IsDrawingLightCard) )
835 Вызывает CommandList->MapAction( Commands.PasteHere, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::PasteLightCardsHere), FCanExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::CanPasteLightCardsHere) )
841 Вызывает CommandList->MapAction( Commands.ToggleAllLabels, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::ToggleLabels), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::AreLabelsToggled) )
848 Вызывает CommandList->MapAction( Commands.ToggleIconVisibility, FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::ToggleIcons), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterLightCardEditorViewport::AreIconsToggled) )
```

<a id="sym-808282"></a>

## SDisplayClusterLightCardEditorViewport::BindCommands::__anoned4872f70b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 818 · function

```
SDisplayClusterLightCardEditorViewport::BindCommands::__anoned4872f70b02()
```

Лямбда AST · строки 818–818

```
818 Захват лямбды — [this]
818 Возвращает ViewportClient->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Spherical
```

<a id="sym-808283"></a>

## SDisplayClusterLightCardEditorViewport::BindCommands::__anoned4872f70c02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 825 · function

```
SDisplayClusterLightCardEditorViewport::BindCommands::__anoned4872f70c02()
```

Лямбда AST · строки 825–825

```
825 Захват лямбды — [this]
825 Возвращает ViewportClient->GetCoordinateSystem() == FDisplayClusterLightCardEditorHelper::ECoordinateSystem::Cartesian
```

<a id="sym-808284"></a>

## SDisplayClusterLightCardEditorViewport::OnDragOver

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 857 · function

```
FReply SDisplayClusterLightCardEditorViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 857–878

```
859 Объявляет — const TSharedPtr<FDisplayClusterLightCardTemplateDragDropOp> TemplateDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterLightCardTemplateDragDropOp>();
860 Если (TemplateDragDropOp.IsValid() && LightCardEditorPtr.IsValid() && LightCardEditorPtr.Pin()->GetActiveRootActor().IsValid() && TemplateDragDropOp->GetTemplate().IsValid())
863   Вызывает TemplateDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("TemplateDragDropOp_LightCardTemplate", "Spawn light card from template {0}"), FText::FromString(TemplateDragDropOp->GetTemplate()->GetName())))
866   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
867   Вызывает ViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
868   Объявляет — const FVector2D MousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()) * MyGeometry.Scale - ViewportOrigin;
870   Объявляет — const TArray<UObject*> DroppedObjects;
871   Объявляет — bool bDroppedObjectsVisible = true;
872   Вызывает ViewportClient->UpdateDropPreviewActors(MousePos.X, MousePos.Y, DroppedObjects, bDroppedObjectsVisible, nullptr)
874   Возвращает FReply::Handled()
877 Возвращает SEditorViewport::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-808285"></a>

## SDisplayClusterLightCardEditorViewport::OnDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 880 · function

```
void SDisplayClusterLightCardEditorViewport::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 880–906

```
882 Объявляет — const TSharedPtr<FDisplayClusterLightCardTemplateDragDropOp> TemplateDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterLightCardTemplateDragDropOp>();
883 Если (TemplateDragDropOp.IsValid() && LightCardEditorPtr.IsValid())
885   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
886   Вызывает ViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
888   Объявляет — const FVector2D MousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()) * MyGeometry.Scale - ViewportOrigin;
890   Объявляет — const TWeakObjectPtr<UDisplayClusterLightCardTemplate> LightCardTemplate = TemplateDragDropOp->GetTemplate();
892   Если (LightCardTemplate.IsValid())
894     Объявляет — const TArray<UObject*> DroppedObjects{ LightCardTemplate.Get() };
896     Объявляет — TArray<AActor*> TemporaryActors;
898     Объявляет — const bool bIsPreview = true;
899     Вызывает ViewportClient->DropObjectsAtCoordinates(MousePos.X, MousePos.Y, DroppedObjects, TemporaryActors, false, bIsPreview, false, nullptr)
901     Завершает вызов без значения
905 Вызывает SEditorViewport::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-808286"></a>

## SDisplayClusterLightCardEditorViewport::OnDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 908 · function

```
void SDisplayClusterLightCardEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 908–920

```
910 Вызывает ViewportClient->DestroyDropPreviewActors()
912 Объявляет — const TSharedPtr<FDisplayClusterLightCardTemplateDragDropOp> TemplateDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterLightCardTemplateDragDropOp>();
913 Если (TemplateDragDropOp.IsValid())
915   Вызывает TemplateDragDropOp->SetDropAsInvalid()
916   Завершает вызов без значения
919 Вызывает SEditorViewport::OnDragLeave(DragDropEvent)
```

<a id="sym-808287"></a>

## SDisplayClusterLightCardEditorViewport::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 922 · function

```
FReply SDisplayClusterLightCardEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 922–949

```
924 Объявляет — const TSharedPtr<FDisplayClusterLightCardTemplateDragDropOp> TemplateDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterLightCardTemplateDragDropOp>();
925 Если (TemplateDragDropOp.IsValid() && TemplateDragDropOp->CanBeDropped() && LightCardEditorPtr.IsValid())
927   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
928   Вызывает ViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
930   Объявляет — const FVector2D MousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()) * MyGeometry.Scale - ViewportOrigin;
932   Объявляет — const TWeakObjectPtr<UDisplayClusterLightCardTemplate> LightCardTemplate = TemplateDragDropOp->GetTemplate();
934   Если (LightCardTemplate.IsValid())
936     Объявляет — const TArray<UObject*> DroppedObjects{ LightCardTemplate.Get() };
938     Объявляет — TArray<AActor*> TemporaryActors;
939     Объявляет — const bool bSelectActor = true;
941     Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateLightCardFromTemplate", "Create Light Card from Template"));
942     Вызывает ViewportClient->DropObjectsAtCoordinates(MousePos.X, MousePos.Y, DroppedObjects, TemporaryActors, false, false, bSelectActor, nullptr)
944     Возвращает FReply::Handled()
948 Возвращает SEditorViewport::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-808288"></a>

## SDisplayClusterLightCardEditorViewport::MakeContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 951 · function

```
TSharedRef<SWidget> SDisplayClusterLightCardEditorViewport::MakeContextMenu()
```

AST · строки 951–987

```
953 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
954 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
956 Вызывает MenuBuilder.BeginSection("Actors", LOCTEXT("ActorsSection", "Actors"))
958 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PlaceActorsSubMenuLabel", "Place Actor"), LOCTEXT("PlaceActorsSubMenuToolTip", "Add new actors to the stage"), FNewMenuDelegate::CreateSP(this, &SDisplayClusterLightCardEditorViewport::MakePlaceActorsSubMenu) )
964 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().RemoveLightCard)
965 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().SaveLightCardTemplate)
967 Вызывает MenuBuilder.EndSection()
969 Вызывает MenuBuilder.BeginSection("View", LOCTEXT("ViewSection", "View"))
971 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().FrameSelection)
973 Вызывает MenuBuilder.EndSection()
975 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditSection", "Edit"))
977 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
978 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
979 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
980 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterLightCardEditorCommands::Get().PasteHere)
981 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
982 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
984 Вызывает MenuBuilder.EndSection()
986 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-808289"></a>

## SDisplayClusterLightCardEditorViewport::MakePlaceActorsSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 989 · function

```
void SDisplayClusterLightCardEditorViewport::MakePlaceActorsSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 989–1035

```
991 Объявляет — FSlateIcon LightCardIcon = FSlateIconFinder::FindIconForClass(ADisplayClusterLightCardActor::StaticClass());
992 Объявляет — FSlateIcon FlagIcon = FSlateIconFinder::FindIcon(TEXT("ClassIcon.DisplayClusterLightCardActor.Flag"));
993 Объявляет — FSlateIcon UVLightCardIcon = FSlateIconFinder::FindIcon(TEXT("ClassIcon.DisplayClusterLightCardActor.UVLightCard"));
995 Объявляет — bool bIsUVMode = false;
996 Если (ViewportClient.IsValid())
998   Записывает в bIsUVMode значение ViewportClient->GetProjectionMode() == EDisplayClusterMeshProjectionType::UV
1001 Вызывает MenuBuilder.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().AddNewFlag->GetLabel(), FDisplayClusterLightCardEditorCommands::Get().AddNewFlag->GetDescription(), FlagIcon, FUIAction(FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::AddFlagHere), FCanExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::CanPlaceActorHere)) )
1009 Вызывает MenuBuilder.AddMenuEntry( FDisplayClusterLightCardEditorCommands::Get().AddNewLightCard->GetLabel(), FDisplayClusterLightCardEditorCommands::Get().AddNewLightCard->GetDescription(), bIsUVMode ? UVLightCardIcon : LightCardIcon, FUIAction(FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::AddLightCardHere), FCanExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::CanPlaceActorHere)) )
1017 Объявляет — TSet<UClass*> StageActorClasses = UE::DisplayClusterLightCardEditorUtils::GetAllStageActorClasses();
1018 Перебор — for (UClass* Class : StageActorClasses)
1020   Если (Class == ADisplayClusterLightCardActor::StaticClass())
1022     Переходит к следующей итерации — continue;
1025   Объявляет — FText Label = Class->GetDisplayNameText();
1026   Объявляет — FSlateIcon StageActorIcon = FSlateIconFinder::FindIconForClass(Class);
1027   Вызывает MenuBuilder.AddMenuEntry( Label, LOCTEXT("AddStageActorHeader", "Add a stage actor to the scene"), StageActorIcon, FUIAction(FExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::AddStageActorHere, Class), FCanExecuteAction::CreateSP(this, &SDisplayClusterLightCardEditorViewport::CanPlaceActorHere, Class)) )
```

<a id="sym-808290"></a>

## SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1037 · function

```
void SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode)
```

AST · строки 1037–1043

```
1039 Если (ViewportClient.IsValid())
1041   Вызывает ViewportClient->SetEditorWidgetMode(InWidgetMode)
```

<a id="sym-808291"></a>

## SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1045 · function

```
bool SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode) const
```

AST · строки 1045–1053

```
1047 Если (ViewportClient.IsValid())
1049   Возвращает ViewportClient->GetEditorWidgetMode() == InWidgetMode
1052 Возвращает false
```

<a id="sym-808292"></a>

## SDisplayClusterLightCardEditorViewport::DrawLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1055 · function

```
void SDisplayClusterLightCardEditorViewport::DrawLightCard()
```

AST · строки 1055–1070

```
1057 Если (!ViewportClient.IsValid())
1059   Завершает вызов без значения
1062 Если (IsDrawingLightCard())
1064   Вызывает ViewportClient->ExitDrawingLightCardMode()
1066 Иначе
1068   Вызывает ViewportClient->EnterDrawingLightCardMode()
```

<a id="sym-808293"></a>

## SDisplayClusterLightCardEditorViewport::CycleEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1072 · function

```
void SDisplayClusterLightCardEditorViewport::CycleEditorWidgetMode()
```

AST · строки 1072–1077

```
1074 Объявляет — int32 WidgetModeAsInt = ViewportClient->GetEditorWidgetMode();
1075 Записывает в WidgetModeAsInt значение (WidgetModeAsInt + 1) % FDisplayClusterLightCardEditorWidget::EWidgetMode::WM_Max
1076 Вызывает SetEditorWidgetMode((FDisplayClusterLightCardEditorWidget::EWidgetMode)WidgetModeAsInt)
```

<a id="sym-808294"></a>

## SDisplayClusterLightCardEditorViewport::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1079 · function

```
void SDisplayClusterLightCardEditorViewport::SetProjectionMode(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType InViewportType)
```

AST · строки 1079–1085

```
1081 Если (ViewportClient.IsValid())
1083   Вызывает ViewportClient->SetProjectionMode(InProjectionMode, InViewportType)
```

<a id="sym-808295"></a>

## SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1087 · function

```
bool SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType ViewportType) const
```

AST · строки 1087–1095

```
1089 Если (ViewportClient.IsValid())
1091   Возвращает ViewportClient->GetProjectionMode() == InProjectionMode && ViewportClient->GetRenderViewportType() == ViewportType
1094 Возвращает false
```

<a id="sym-808296"></a>

## SDisplayClusterLightCardEditorViewport::SetViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1097 · function

```
void SDisplayClusterLightCardEditorViewport::SetViewDirection(FVector InViewDirection)
```

AST · строки 1097–1103

```
1099 Если (ViewportClient.IsValid())
1101   Вызывает ViewportClient->SetViewRotation(InViewDirection.Rotation())
```

<a id="sym-808297"></a>

## SDisplayClusterLightCardEditorViewport::IsDrawingLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1105 · function

```
bool SDisplayClusterLightCardEditorViewport::IsDrawingLightCard() const
```

AST · строки 1105–1113

```
1107 Если (ViewportClient.IsValid())
1109   Возвращает ViewportClient->GetInputMode() == FDisplayClusterLightCardEditorViewportClient::EInputMode::DrawingLightCard
1112 Возвращает false
```

<a id="sym-808298"></a>

## SDisplayClusterLightCardEditorViewport::PasteLightCardsHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1115 · function

```
void SDisplayClusterLightCardEditorViewport::PasteLightCardsHere()
```

AST · строки 1115–1140

```
1117 Если (LightCardEditorPtr.IsValid())
1119   Объявляет — const TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(LOCTEXT("PasteActorsHereTransactionMessage", "Paste Actors Here"));
1120   Объявляет — TArray<AActor*> PastedActors = LightCardEditorPtr.Pin()->PasteActors();
1121   Если (ViewportClient.IsValid() && PastedActors.Num() > 0)
1123     Вызывает AddActorHereTransactions.Add(Transaction)
1124     Вызывает ViewportClient->GetOnNextSceneRefresh().AddLambda([this, Transaction, PastedActors = MoveTemp(PastedActors)]() { TArray<FDisplayClusterWeakStageActorPtr> PastedStageActors; Algo::TransformIf(PastedActors, PastedStageActors, [](const AActor* InItem) { return IsValid(InItem); }, [](const AActor* InItem) -> FDisplayClusterWeakStageActorPtr { return InItem; }); ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), PastedStageActors); AddActorHereTransactions.Remove(Transaction); })
```

<a id="sym-808299"></a>

## SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1125 · function

```
SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02()
```

Лямбда AST · строки 1125–1137

```
1124 Захват лямбды — [this, Transaction, PastedActors = MoveTemp(PastedActors)]
1126 Объявляет — TArray<FDisplayClusterWeakStageActorPtr> PastedStageActors;
1127 Вызывает Algo::TransformIf(PastedActors, PastedStageActors, [](const AActor* InItem) { return IsValid(InItem); }, [](const AActor* InItem) -> FDisplayClusterWeakStageActorPtr { return InItem; })
1135 Вызывает ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), PastedStageActors)
1136 Вызывает AddActorHereTransactions.Remove(Transaction)
```

<a id="sym-808300"></a>

## SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02::__anoned4872f70e02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1128 · function

```
SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02::__anoned4872f70e02(const AActor* InItem)
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — []
1129 Возвращает IsValid(InItem)
```

<a id="sym-808301"></a>

## SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02::__anoned4872f70f02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1132 · function

```
FDisplayClusterWeakStageActorPtr SDisplayClusterLightCardEditorViewport::PasteLightCardsHere::__anoned4872f70d02::__anoned4872f70f02(const AActor* InItem)
```

Лямбда AST · строки 1132–1134

```
1131 Захват лямбды — []
1133 Возвращает InItem
```

<a id="sym-808302"></a>

## SDisplayClusterLightCardEditorViewport::CanPasteLightCardsHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1142 · function

```
bool SDisplayClusterLightCardEditorViewport::CanPasteLightCardsHere() const
```

AST · строки 1142–1150

```
1144 Если (LightCardEditorPtr.IsValid())
1146   Возвращает LightCardEditorPtr.Pin()->CanPasteActors()
1149 Возвращает false
```

<a id="sym-808303"></a>

## SDisplayClusterLightCardEditorViewport::AddLightCardHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1152 · function

```
void SDisplayClusterLightCardEditorViewport::AddLightCardHere()
```

AST · строки 1152–1168

```
1154 Если (LightCardEditorPtr.IsValid())
1156   Объявляет — const TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(LOCTEXT("AddLightCardHereTransactionMessage", "Add Light Card Here"));
1157   Объявляет — ADisplayClusterLightCardActor* NewLightCard = LightCardEditorPtr.Pin()->AddNewLightCard();
1158   Если (ViewportClient.IsValid() && NewLightCard)
1160     Вызывает AddActorHereTransactions.Add(Transaction)
1161     Вызывает ViewportClient->GetOnNextSceneRefresh().AddLambda([this, Transaction, NewLightCard]() { ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewLightCard }); AddActorHereTransactions.Remove(Transaction); })
```

<a id="sym-808304"></a>

## SDisplayClusterLightCardEditorViewport::AddLightCardHere::__anoned4872f71002

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1162 · function

```
SDisplayClusterLightCardEditorViewport::AddLightCardHere::__anoned4872f71002()
```

Лямбда AST · строки 1162–1165

```
1161 Захват лямбды — [this, Transaction, NewLightCard]
1163 Вызывает ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewLightCard })
1164 Вызывает AddActorHereTransactions.Remove(Transaction)
```

<a id="sym-808305"></a>

## SDisplayClusterLightCardEditorViewport::AddFlagHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1170 · function

```
void SDisplayClusterLightCardEditorViewport::AddFlagHere()
```

AST · строки 1170–1186

```
1172 Если (LightCardEditorPtr.IsValid())
1174   Объявляет — const TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(LOCTEXT("AddFlagHereTransactionMessage", "Add Flag Here"));
1175   Объявляет — ADisplayClusterLightCardActor* NewFlag = LightCardEditorPtr.Pin()->AddNewFlag();
1176   Если (ViewportClient.IsValid() && NewFlag)
1178     Вызывает AddActorHereTransactions.Add(Transaction)
1179     Вызывает ViewportClient->GetOnNextSceneRefresh().AddLambda([this, Transaction, NewFlag]() { ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewFlag }); AddActorHereTransactions.Remove(Transaction); })
```

<a id="sym-808306"></a>

## SDisplayClusterLightCardEditorViewport::AddFlagHere::__anoned4872f71102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1180 · function

```
SDisplayClusterLightCardEditorViewport::AddFlagHere::__anoned4872f71102()
```

Лямбда AST · строки 1180–1183

```
1179 Захват лямбды — [this, Transaction, NewFlag]
1181 Вызывает ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewFlag })
1182 Вызывает AddActorHereTransactions.Remove(Transaction)
```

<a id="sym-808307"></a>

## SDisplayClusterLightCardEditorViewport::AddStageActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1188 · function

```
void SDisplayClusterLightCardEditorViewport::AddStageActorHere(UClass * InClass)
```

AST · строки 1188–1204

```
1190 Если (LightCardEditorPtr.IsValid())
1192   Объявляет — const TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(LOCTEXT("AddStageActorHereTransactionMessage", "Add Stage Actor Here"));
1193   Объявляет — AActor* NewActor = LightCardEditorPtr.Pin()->AddNewDynamic(InClass);
1194   Если (ViewportClient.IsValid() && NewActor)
1196     Вызывает AddActorHereTransactions.Add(Transaction)
1197     Вызывает ViewportClient->GetOnNextSceneRefresh().AddLambda([this, Transaction, NewActor]() { ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewActor }); AddActorHereTransactions.Remove(Transaction); })
```

<a id="sym-808308"></a>

## SDisplayClusterLightCardEditorViewport::AddStageActorHere::__anoned4872f71202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1198 · function

```
SDisplayClusterLightCardEditorViewport::AddStageActorHere::__anoned4872f71202()
```

Лямбда AST · строки 1198–1201

```
1197 Захват лямбды — [this, Transaction, NewActor]
1199 Вызывает ViewportClient->MoveActorsToPixel(FIntPoint(PasteHerePos.X, PasteHerePos.Y), { NewActor })
1200 Вызывает AddActorHereTransactions.Remove(Transaction)
```

<a id="sym-808309"></a>

## SDisplayClusterLightCardEditorViewport::CanPlaceActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1206 · function

```
bool SDisplayClusterLightCardEditorViewport::CanPlaceActorHere() const
```

Возвращает результат CanPlaceActorHere с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1209

```
1208 Возвращает CanPlaceActorHere(nullptr)
```

<a id="sym-808310"></a>

## SDisplayClusterLightCardEditorViewport::CanPlaceActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1211 · function

```
bool SDisplayClusterLightCardEditorViewport::CanPlaceActorHere(UClass * Class) const
```

AST · строки 1211–1214

```
1213 Возвращает LightCardEditorPtr.IsValid() && LightCardEditorPtr.Pin()->CanAddNewActor(Class)
```

<a id="sym-808311"></a>

## SDisplayClusterLightCardEditorViewport::ToggleLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1216 · function

```
void SDisplayClusterLightCardEditorViewport::ToggleLabels()
```

AST · строки 1216–1222

```
1218 Если (LightCardEditorPtr.IsValid())
1220   Возвращает LightCardEditorPtr.Pin()->ToggleLightCardLabels()
```

<a id="sym-808312"></a>

## SDisplayClusterLightCardEditorViewport::AreLabelsToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1224 · function

```
bool SDisplayClusterLightCardEditorViewport::AreLabelsToggled() const
```

AST · строки 1224–1227

```
1226 Возвращает LightCardEditorPtr.IsValid() && LightCardEditorPtr.Pin()->ShouldShowLightCardLabels()
```

<a id="sym-808313"></a>

## SDisplayClusterLightCardEditorViewport::ToggleIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1229 · function

```
void SDisplayClusterLightCardEditorViewport::ToggleIcons()
```

AST · строки 1229–1235

```
1231 Если (LightCardEditorPtr.IsValid())
1233   Вызывает LightCardEditorPtr.Pin()->ShowIcons(!AreIconsToggled())
```

<a id="sym-808314"></a>

## SDisplayClusterLightCardEditorViewport::AreIconsToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.cpp, строка 1237 · function

```
bool SDisplayClusterLightCardEditorViewport::AreIconsToggled() const
```

AST · строки 1237–1240

```
1239 Возвращает LightCardEditorPtr.IsValid() && LightCardEditorPtr.Pin()->ShouldShowIcons()
```

<a id="sym-808315"></a>

## SDisplayClusterLightCardEditorViewport::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 32 · function

```
SDisplayClusterLightCardEditorViewport::SLATE_BEGIN_ARGS(SDisplayClusterLightCardEditorViewport)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-808316"></a>

## SDisplayClusterLightCardEditorViewport::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 33 · prototype

```
SDisplayClusterLightCardEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-808317"></a>

## SDisplayClusterLightCardEditorViewport::~SDisplayClusterLightCardEditorViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 36 · prototype

```
SDisplayClusterLightCardEditorViewport::~SDisplayClusterLightCardEditorViewport()
```

[Разбор связанной реализации](symbols-0809.md#sym-808270)

<a id="sym-808318"></a>

## SDisplayClusterLightCardEditorViewport::GetViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 39 · prototype

```
TSharedRef<SEditorViewport> SDisplayClusterLightCardEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0809.md#sym-808271)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider
```

<a id="sym-808319"></a>

## SDisplayClusterLightCardEditorViewport::GetExtenders

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 40 · prototype

```
TSharedPtr<FExtender> SDisplayClusterLightCardEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808272)

<a id="sym-808320"></a>

## SDisplayClusterLightCardEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 41 · prototype

```
void SDisplayClusterLightCardEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0809.md#sym-808273)

<a id="sym-808321"></a>

## SDisplayClusterLightCardEditorViewport::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 45 · prototype

```
FReply SDisplayClusterLightCardEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808274)

Комментарий исходника

```
SWidget interface
```

<a id="sym-808322"></a>

## SDisplayClusterLightCardEditorViewport::GetLightCardEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 48 · function

```
TWeakPtr<FDisplayClusterLightCardEditor> SDisplayClusterLightCardEditorViewport::GetLightCardEditor()
```

AST · строки 48–48

```
48 Возвращает LightCardEditorPtr
```

<a id="sym-808323"></a>

## SDisplayClusterLightCardEditorViewport::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 50 · prototype

```
void SDisplayClusterLightCardEditorViewport::SetRootActor(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808275)

<a id="sym-808324"></a>

## SDisplayClusterLightCardEditorViewport::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 53 · prototype

```
TWeakObjectPtr<ADisplayClusterRootActor> SDisplayClusterLightCardEditorViewport::GetRootActor() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808276)

Комментарий исходника

```
Return the active root actor for this viewport.
```

<a id="sym-808325"></a>

## SDisplayClusterLightCardEditorViewport::GetLightCardEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 55 · function

```
TSharedRef<FDisplayClusterLightCardEditorViewportClient> SDisplayClusterLightCardEditorViewport::GetLightCardEditorViewportClient() const
```

Возвращает результат ViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-808326"></a>

## SDisplayClusterLightCardEditorViewport::SummonContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 58 · prototype

```
void SDisplayClusterLightCardEditorViewport::SummonContextMenu()
```

[Разбор связанной реализации](symbols-0809.md#sym-808277)

Комментарий исходника

```
Summons the context menu within this viewport at the mouse's current position
```

<a id="sym-808327"></a>

## SDisplayClusterLightCardEditorViewport::MakeEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 62 · prototype

```
TSharedRef<FEditorViewportClient> SDisplayClusterLightCardEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0809.md#sym-808278)

Комментарий исходника

```
SEditorViewport
```

<a id="sym-808328"></a>

## SDisplayClusterLightCardEditorViewport::BuildViewportToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 63 · prototype

```
TSharedPtr<SWidget> SDisplayClusterLightCardEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0809.md#sym-808279)

<a id="sym-808329"></a>

## SDisplayClusterLightCardEditorViewport::PopulateViewportOverlays

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 64 · prototype

```
void SDisplayClusterLightCardEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0809.md#sym-808280)

<a id="sym-808330"></a>

## SDisplayClusterLightCardEditorViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 65 · prototype

```
void SDisplayClusterLightCardEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0809.md#sym-808281)

<a id="sym-808331"></a>

## SDisplayClusterLightCardEditorViewport::OnDragOver

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 66 · prototype

```
FReply SDisplayClusterLightCardEditorViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808284)

<a id="sym-808332"></a>

## SDisplayClusterLightCardEditorViewport::OnDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 67 · prototype

```
void SDisplayClusterLightCardEditorViewport::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808285)

<a id="sym-808333"></a>

## SDisplayClusterLightCardEditorViewport::OnDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 68 · prototype

```
void SDisplayClusterLightCardEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808286)

<a id="sym-808334"></a>

## SDisplayClusterLightCardEditorViewport::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 69 · prototype

```
FReply SDisplayClusterLightCardEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808287)

<a id="sym-808335"></a>

## SDisplayClusterLightCardEditorViewport::MakeContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 73 · prototype

```
TSharedRef<SWidget> SDisplayClusterLightCardEditorViewport::MakeContextMenu()
```

[Разбор связанной реализации](symbols-0809.md#sym-808288)

Комментарий исходника

```
Create the popup context menu
```

<a id="sym-808336"></a>

## SDisplayClusterLightCardEditorViewport::MakePlaceActorsSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 76 · prototype

```
void SDisplayClusterLightCardEditorViewport::MakePlaceActorsSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0809.md#sym-808289)

Комментарий исходника

```
Create the submenu for placing actors
```

<a id="sym-808337"></a>

## SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 79 · prototype

```
void SDisplayClusterLightCardEditorViewport::SetEditorWidgetMode(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0809.md#sym-808290)

Комментарий исходника

```
Sets the widget mode for the editor viewport to the specified mode
```

<a id="sym-808338"></a>

## SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 82 · prototype

```
bool SDisplayClusterLightCardEditorViewport::IsEditorWidgetModeSelected(FDisplayClusterLightCardEditorWidget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808291)

Комментарий исходника

```
Returns true if the widget mode of the editor viewport matches the specified mode
```

<a id="sym-808339"></a>

## SDisplayClusterLightCardEditorViewport::CycleEditorWidgetMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 85 · prototype

```
void SDisplayClusterLightCardEditorViewport::CycleEditorWidgetMode()
```

[Разбор связанной реализации](symbols-0809.md#sym-808293)

Комментарий исходника

```
Cycles the widget mode of the editor viewport
```

<a id="sym-808340"></a>

## SDisplayClusterLightCardEditorViewport::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 88 · prototype

```
void SDisplayClusterLightCardEditorViewport::SetProjectionMode(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808294)

Комментарий исходника

```
Sets the projection mode and viewport type of the editor viewport
```

<a id="sym-808341"></a>

## SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 91 · prototype

```
bool SDisplayClusterLightCardEditorViewport::IsProjectionModeSelected(EDisplayClusterMeshProjectionType InProjectionMode,ELevelViewportType InViewportType) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808295)

Комментарий исходника

```
Returns true if the editor viewport's projection mode and viewport type match the specified parameters
```

<a id="sym-808342"></a>

## SDisplayClusterLightCardEditorViewport::SetViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 94 · prototype

```
void SDisplayClusterLightCardEditorViewport::SetViewDirection(FVector InViewDirection)
```

[Разбор связанной реализации](symbols-0809.md#sym-808296)

Комментарий исходника

```
Sets the direction of the editor viewport
```

<a id="sym-808343"></a>

## SDisplayClusterLightCardEditorViewport::DrawLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 97 · prototype

```
void SDisplayClusterLightCardEditorViewport::DrawLightCard()
```

[Разбор связанной реализации](symbols-0809.md#sym-808292)

Комментарий исходника

```
Handles the Draw LC button being pressed.
```

<a id="sym-808344"></a>

## SDisplayClusterLightCardEditorViewport::IsDrawingLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 100 · prototype

```
bool SDisplayClusterLightCardEditorViewport::IsDrawingLightCard() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808297)

Комментарий исходника

```
Returns true if we are in light card drawing mode
```

<a id="sym-808345"></a>

## SDisplayClusterLightCardEditorViewport::PasteLightCardsHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 103 · prototype

```
void SDisplayClusterLightCardEditorViewport::PasteLightCardsHere()
```

[Разбор связанной реализации](symbols-0809.md#sym-808298)

Комментарий исходника

```
Pastes any light cards in the clipboard and moves them to the cached mouse position
```

<a id="sym-808346"></a>

## SDisplayClusterLightCardEditorViewport::CanPasteLightCardsHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 106 · prototype

```
bool SDisplayClusterLightCardEditorViewport::CanPasteLightCardsHere() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808302)

Комментарий исходника

```
Determines if there are any light cards in the clipboard that can be pasted
```

<a id="sym-808347"></a>

## SDisplayClusterLightCardEditorViewport::AddLightCardHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 109 · prototype

```
void SDisplayClusterLightCardEditorViewport::AddLightCardHere()
```

[Разбор связанной реализации](symbols-0809.md#sym-808303)

Комментарий исходника

```
Adds a new light card and moves it to the cached mouse position
```

<a id="sym-808348"></a>

## SDisplayClusterLightCardEditorViewport::AddFlagHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 112 · prototype

```
void SDisplayClusterLightCardEditorViewport::AddFlagHere()
```

[Разбор связанной реализации](symbols-0809.md#sym-808305)

Комментарий исходника

```
Adds a new flag and moves it to the cached mouse position
```

<a id="sym-808349"></a>

## SDisplayClusterLightCardEditorViewport::AddStageActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 115 · prototype

```
void SDisplayClusterLightCardEditorViewport::AddStageActorHere(UClass * InClass)
```

[Разбор связанной реализации](symbols-0809.md#sym-808307)

Комментарий исходника

```
Adds a new stage actor of the specified class and moves it to the cached mouse position
```

<a id="sym-808350"></a>

## SDisplayClusterLightCardEditorViewport::CanPlaceActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 118 · prototype

```
bool SDisplayClusterLightCardEditorViewport::CanPlaceActorHere() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808309)

Комментарий исходника

```
If placing actors is allowed
```

<a id="sym-808351"></a>

## SDisplayClusterLightCardEditorViewport::CanPlaceActorHere

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 119 · prototype

```
bool SDisplayClusterLightCardEditorViewport::CanPlaceActorHere(UClass * Class) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808310)

<a id="sym-808352"></a>

## SDisplayClusterLightCardEditorViewport::ToggleLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 122 · prototype

```
void SDisplayClusterLightCardEditorViewport::ToggleLabels()
```

[Разбор связанной реализации](symbols-0809.md#sym-808311)

Комментарий исходника

```
Toggles light card labels on or off
```

<a id="sym-808353"></a>

## SDisplayClusterLightCardEditorViewport::AreLabelsToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 125 · prototype

```
bool SDisplayClusterLightCardEditorViewport::AreLabelsToggled() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808312)

Комментарий исходника

```
If light card labels are currently toggled
```

<a id="sym-808354"></a>

## SDisplayClusterLightCardEditorViewport::ToggleIcons

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 128 · prototype

```
void SDisplayClusterLightCardEditorViewport::ToggleIcons()
```

[Разбор связанной реализации](symbols-0809.md#sym-808313)

Комментарий исходника

```
Toggles all icons on or off
```

<a id="sym-808355"></a>

## SDisplayClusterLightCardEditorViewport::AreIconsToggled

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Private/Viewport/DisplayClusterLightcardEditorViewport.h, строка 131 · prototype

```
bool SDisplayClusterLightCardEditorViewport::AreIconsToggled() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808314)

Комментарий исходника

```
If icons are currently toggled
```

<a id="sym-808356"></a>

## IDisplayClusterLightCardEditor::~IDisplayClusterLightCardEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Public/IDisplayClusterLightCardEditor.h, строка 21 · prototype

```
IDisplayClusterLightCardEditor::~IDisplayClusterLightCardEditor()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808357"></a>

## IDisplayClusterLightCardEditor::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Public/IDisplayClusterLightCardEditor.h, строка 29 · function

```
IDisplayClusterLightCardEditor & IDisplayClusterLightCardEditor::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterLightCardEditor>(ModuleName)
```

<a id="sym-808358"></a>

## IDisplayClusterLightCardEditor::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Public/IDisplayClusterLightCardEditor.h, строка 39 · function

```
bool IDisplayClusterLightCardEditor::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-808359"></a>

## IDisplayClusterLightCardEditor::ShowLabels

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Public/IDisplayClusterLightCardEditor.h, строка 54 · prototype

```
void IDisplayClusterLightCardEditor::ShowLabels(const FLabelArgs & InArgs)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808360"></a>

## IDisplayClusterLightCardEditor::GetDefaultLightCardTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/Public/IDisplayClusterLightCardEditor.h, строка 59 · prototype

```
UDisplayClusterStageActorTemplate * IDisplayClusterLightCardEditor::GetDefaultLightCardTemplate() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808361"></a>

## FDisplayClusterLightCardEditorShadersModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterLightCardEditorShadersModule.cpp, строка 11 · function

```
void FDisplayClusterLightCardEditorShadersModule::StartupModule()
```

AST · строки 11–18

```
13 Если (!AllShaderSourceDirectoryMappings().Contains(NDISPLAY_SHADERS_MAP))
15   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("nDisplay"))->GetBaseDir(), TEXT("Shaders"));
16   Вызывает AddShaderSourceDirectoryMapping(NDISPLAY_SHADERS_MAP, PluginShaderDir)
```

<a id="sym-808362"></a>

## FDisplayClusterLightCardEditorShadersModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterLightCardEditorShadersModule.cpp, строка 20 · function

```
void FDisplayClusterLightCardEditorShadersModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-808363"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterLightCardEditorShadersModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterLightCardEditorShadersModule,DisplayClusterLightCardEditorShaders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-808364"></a>

## FDisplayClusterLightCardEditorShadersModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterLightCardEditorShadersModule.h, строка 16 · prototype

```
void FDisplayClusterLightCardEditorShadersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0809.md#sym-808361)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-808365"></a>

## FDisplayClusterLightCardEditorShadersModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterLightCardEditorShadersModule.h, строка 17 · prototype

```
void FDisplayClusterLightCardEditorShadersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0809.md#sym-808362)

<a id="sym-808366"></a>

## UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 32 · function

```
bool UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(const UPrimitiveComponent * InPrimitiveComponent,const FSceneView * InView)
```

AST · строки 32–53

```
34 Объявляет — const FSceneViewFamily* ViewFamily = InView ? InView->Family : nullptr;
35 Если (const FSceneInterface* SceneInterface = ViewFamily ? ViewFamily->Scene : nullptr)
38   Если (FPrimitiveSceneInfo* PrimitiveSceneInfo = SceneInterface->GetPrimitiveSceneInfo(InPrimitiveComponent->GetPrimitiveSceneId()))
42     Если (PrimitiveSceneInfo->Proxy == InPrimitiveComponent->GetSceneProxy())
44       Возвращает true
49   Возвращает false
52 Возвращает true
```

<a id="sym-808367"></a>

## FMeshProjectionPassProcessorBase::FMeshProjectionPassProcessorBase

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 84 · function

```
FMeshProjectionPassProcessorBase::FMeshProjectionPassProcessorBase(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext,const FDisplayClusterMeshProjectionRenderSettings & InRenderSettings)
```

AST · строки 84–95

```
88 Инициализирует — : FMeshPassProcessor(EMeshPass::Num, InScene, GMaxRHIFeatureLevel, InView, InDrawListContext) , ProjectionTypeSettings(InRenderSettings.ProjectionTypeSettings) , NormalCorrectionMatrix(InRenderSettings.NormalCorrectionMatrix) , StencilValue(0)
93 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<>::GetRHI())
94 Вызывает DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
```

<a id="sym-808368"></a>

## FMeshProjectionPassProcessorBase::AddMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 97 · function

```
void FMeshProjectionPassProcessorBase::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 97–153

```
99 Объявляет — const FMaterial* Material;
100 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy;
101 Вызывает GetMeshBatchMaterial(MeshBatch, Material, MaterialRenderProxy)
103 Вызывает check(Material)
104 Вызывает check(MaterialRenderProxy)
106 Если (!CanDrawMeshBatch(MeshBatch, PrimitiveSceneProxy, Material))
108   Завершает вызов без значения
111 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
113 Объявляет — TMeshProcessorShaders<VertexType, PixelType> PassShaders;
115 Объявляет — FMaterialShaderTypes ShaderTypes;
116 Вызывает ShaderTypes.AddShaderType<VertexType>()
117 Вызывает ShaderTypes.AddShaderType<PixelType>()
119 Объявляет — FMaterialShaders Shaders;
120 Если (!Material->TryGetShaders(ShaderTypes, VertexFactory->GetType(), Shaders))
122   Завершает вызов без значения
125 Если (!Shaders.TryGetVertexShader(PassShaders.VertexShader) || !Shaders.TryGetPixelShader(PassShaders.PixelShader))
128   Завершает вызов без значения
131 Объявляет — FMeshDrawingPolicyOverrideSettings OverrideSettings = GetMeshOverrideSettings(MeshBatch);
132 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
133 Объявляет — ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(*Material, OverrideSettings);
135 Объявляет — ShaderElementDataType ShaderElementData = CreateShaderElementData(MeshBatch, PrimitiveSceneProxy, StaticMeshId);
136 Объявляет — FMeshDrawCommandSortKey SortKey = CreateMeshSortKey(MeshBatch, PrimitiveSceneProxy, *Material, PassShaders.VertexShader.GetShader(), PassShaders.PixelShader.GetShader());
138 Вызывает DrawRenderState.SetStencilRef(StencilValue)
140 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, DrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
```

<a id="sym-808369"></a>

## FMeshProjectionPassProcessorBase::SetStencilValue

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 155 · function

```
void FMeshProjectionPassProcessorBase::SetStencilValue(uint32 InStencilValue)
```

Выполняет присваивание StencilValue из InStencilValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в StencilValue значение InStencilValue
```

<a id="sym-808370"></a>

## FMeshProjectionPassProcessorBase::CanDrawMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 161 · function

```
bool FMeshProjectionPassProcessorBase::CanDrawMeshBatch(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial * Material)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-808371"></a>

## FMeshProjectionPassProcessorBase::GetMeshBatchMaterial

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 166 · function

```
void FMeshProjectionPassProcessorBase::GetMeshBatchMaterial(const FMeshBatch & RESTRICT MeshBatch,const FMaterial * & OutMaterial,const FMaterialRenderProxy * & OutMaterialRenderProxy)
```

AST · строки 166–171

```
168 Объявляет — const FMaterialRenderProxy* FallbackMaterialRenderProxy = nullptr;
169 Записывает в OutMaterial значение &MeshBatch.MaterialRenderProxy->GetMaterialWithFallback(FeatureLevel, FallbackMaterialRenderProxy)
170 Записывает в OutMaterialRenderProxy значение FallbackMaterialRenderProxy ? FallbackMaterialRenderProxy : MeshBatch.MaterialRenderProxy
```

<a id="sym-808372"></a>

## FMeshProjectionPassProcessorBase::GetMeshOverrideSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 173 · function

```
FMeshPassProcessor::FMeshDrawingPolicyOverrideSettings FMeshProjectionPassProcessorBase::GetMeshOverrideSettings(const FMeshBatch & RESTRICT MeshBatch)
```

Возвращает результат ComputeMeshOverrideSettings с аргументами MeshBatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает ComputeMeshOverrideSettings(MeshBatch)
```

<a id="sym-808373"></a>

## FMeshProjectionPassProcessorBase::CreateShaderElementData

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 178 · function

```
ShaderElementDataType FMeshProjectionPassProcessorBase::CreateShaderElementData(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 178–186

```
180 Объявляет — ShaderElementDataType ShaderElementData;
181 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
182 Записывает в ShaderElementData.ProjectionTypeSettings значение ProjectionTypeSettings
183 Записывает в ShaderElementData.NormalCorrectionMatrix значение NormalCorrectionMatrix
185 Возвращает ShaderElementData
```

<a id="sym-808374"></a>

## FMeshProjectionPassProcessorBase::CreateMeshSortKey

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 188 · function

```
FMeshDrawCommandSortKey FMeshProjectionPassProcessorBase::CreateMeshSortKey(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial & Material,const FMeshMaterialShader * VertexShader,const FMeshMaterialShader * PixelShader)
```

Возвращает результат CalculateMeshStaticSortKey с аргументами VertexShader, PixelShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–195

```
194 Возвращает CalculateMeshStaticSortKey(VertexShader, PixelShader)
```

<a id="sym-808375"></a>

## FMeshProjectionVS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 212 · prototype

```
FMeshProjectionVS::DECLARE_SHADER_TYPE(FMeshProjectionVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-808376"></a>

## FMeshProjectionVS::FMeshProjectionVS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 214 · function

```
FMeshProjectionVS::FMeshProjectionVS()
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-808377"></a>

## FMeshProjectionVS::FMeshProjectionVS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 215 · function

```
FMeshProjectionVS::FMeshProjectionVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 215–223

```
216 Инициализирует — : FMeshMaterialShader(Initializer)
218 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
219 Вызывает UVProjectionIndex.Bind(Initializer.ParameterMap, TEXT("ProjectionParameters_UVProjectionIndex"), SPF_Optional)
220 Вызывает UVProjectionPlaneSize.Bind(Initializer.ParameterMap, TEXT("ProjectionParameters_UVProjectionPlaneSize"), SPF_Optional)
221 Вызывает UVProjectionPlaneDistance.Bind(Initializer.ParameterMap, TEXT("ProjectionParameters_UVProjectionPlaneDistance"), SPF_Optional)
222 Вызывает UVProjectionPlaneOffset.Bind(Initializer.ParameterMap, TEXT("ProjectionParameters_UVProjectionPlaneOffset"), SPF_Optional)
```

<a id="sym-808378"></a>

## FMeshProjectionVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 225 · function

```
bool FMeshProjectionVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 225–228

```
227 Возвращает Parameters.VertexFactoryType == FindVertexFactoryType(TEXT("FLocalVertexFactory"))
```

<a id="sym-808379"></a>

## FMeshProjectionVS::GetShaderBindings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 230 · function

```
void FMeshProjectionVS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshProjectionShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 230–245

```
239 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
241 Вызывает ShaderBindings.Add(UVProjectionIndex, ShaderElementData.ProjectionTypeSettings.UVProjectionIndex)
242 Вызывает ShaderBindings.Add(UVProjectionPlaneSize, ShaderElementData.ProjectionTypeSettings.UVProjectionPlaneSize)
243 Вызывает ShaderBindings.Add(UVProjectionPlaneDistance, ShaderElementData.ProjectionTypeSettings.UVProjectionPlaneDistance)
244 Вызывает ShaderBindings.Add(UVProjectionPlaneOffset, FVector3f(ShaderElementData.ProjectionTypeSettings.UVProjectionPlaneOffset))
```

<a id="sym-808380"></a>

## FMeshProjectionVS::LAYOUT_FIELD

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 248 · prototype

```
FMeshProjectionVS::LAYOUT_FIELD(FShaderParameter,UVProjectionIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-808381"></a>

## FMeshProjectionVS::LAYOUT_FIELD

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 249 · prototype

```
FMeshProjectionVS::LAYOUT_FIELD(FShaderParameter,UVProjectionPlaneSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-808382"></a>

## FMeshProjectionVS::LAYOUT_FIELD

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 250 · prototype

```
FMeshProjectionVS::LAYOUT_FIELD(FShaderParameter,UVProjectionPlaneDistance)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-808383"></a>

## FMeshProjectionVS::LAYOUT_FIELD

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 251 · prototype

```
FMeshProjectionVS::LAYOUT_FIELD(FShaderParameter,UVProjectionPlaneOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-808384"></a>

## FMeshProjectionPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 266 · prototype

```
FMeshProjectionPS::DECLARE_SHADER_TYPE(FMeshProjectionPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-808385"></a>

## FMeshProjectionPS::FMeshProjectionPS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 268 · function

```
FMeshProjectionPS::FMeshProjectionPS()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-808386"></a>

## FMeshProjectionPS::FMeshProjectionPS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 269 · function

```
FMeshProjectionPS::FMeshProjectionPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 269–274

```
270 Инициализирует — : FMeshMaterialShader(Initializer)
272 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
273 Вызывает NormalCorrectionMatrix.Bind(Initializer.ParameterMap, TEXT("NormalCorrectionMatrix"), SPF_Optional)
```

<a id="sym-808387"></a>

## FMeshProjectionPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 276 · function

```
bool FMeshProjectionPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 276–279

```
278 Возвращает Parameters.VertexFactoryType == FindVertexFactoryType(TEXT("FLocalVertexFactory"))
```

<a id="sym-808388"></a>

## FMeshProjectionPS::GetShaderBindings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 281 · function

```
void FMeshProjectionPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshProjectionShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 281–293

```
290 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
292 Вызывает ShaderBindings.Add(NormalCorrectionMatrix, ShaderElementData.NormalCorrectionMatrix)
```

<a id="sym-808389"></a>

## FMeshProjectionPS::LAYOUT_FIELD

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 296 · prototype

```
FMeshProjectionPS::LAYOUT_FIELD(FShaderParameter,NormalCorrectionMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-808390"></a>

## CreateProjectionPassParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 305 · function

```
FMeshProjectionPassParameters * CreateProjectionPassParameters(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 305–313

```
307 Объявляет — FMeshProjectionPassParameters* PassParameters = GraphBuilder.AllocParameters<FMeshProjectionPassParameters>();
308 Записывает в PassParameters->View значение View->ViewUniformBuffer
309 Записывает в PassParameters->Scene значение GetSceneUniformBufferRef(GraphBuilder, *View)
310 Записывает в PassParameters->InstanceCulling значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
312 Возвращает PassParameters
```

<a id="sym-808391"></a>

## FMeshProjectionPassProcessor::FMeshProjectionPassProcessor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 321 · function

```
FMeshProjectionPassProcessor::FMeshProjectionPassProcessor(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext,const FDisplayClusterMeshProjectionRenderSettings & InRenderSettings,bool bIsTranslucencyPass=false)
```

AST · строки 321–340

```
326 Инициализирует — : Super(InScene, InView, InDrawListContext, InRenderSettings) , bTranslucencyPass(bIsTranslucencyPass) , bIgnoreTranslucency(false)
330 Если (bTranslucencyPass)
332   Вызывает this->DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
333   Вызывает this->DrawRenderState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI())
335 Иначе
337   Вызывает this->DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual, true, CF_Always, SO_Keep, SO_Keep, SO_Replace>::GetRHI())
338   Вызывает this->DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA>::GetRHI())
```

<a id="sym-808392"></a>

## FMeshProjectionPassProcessor::SetIgnoreTranslucency

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 342 · function

```
void FMeshProjectionPassProcessor::SetIgnoreTranslucency(bool bInIgnoreTranslucency)
```

Выполняет присваивание bIgnoreTranslucency из bInIgnoreTranslucency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в bIgnoreTranslucency значение bInIgnoreTranslucency
```

<a id="sym-808393"></a>

## FMeshProjectionPassProcessor::CanDrawMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 348 · function

```
bool FMeshProjectionPassProcessor::CanDrawMeshBatch(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial * Material)
```

AST · строки 348–360

```
350 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(*Material);
352 Если (bTranslucencyPass)
354   Возвращает bIsTranslucent
356 Иначе
358   Возвращает bIgnoreTranslucency || !bIsTranslucent
```

<a id="sym-808394"></a>

## FMeshProjectionPassProcessor::GetMeshOverrideSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 362 · function

```
FMeshPassProcessor::FMeshDrawingPolicyOverrideSettings FMeshProjectionPassProcessor::GetMeshOverrideSettings(const FMeshBatch & RESTRICT MeshBatch)
```

AST · строки 362–373

```
364 Объявляет — FMeshPassProcessor::FMeshDrawingPolicyOverrideSettings OverrideSettings = FMeshPassProcessor::ComputeMeshOverrideSettings(MeshBatch);
367 Если (ProjectionType == EDisplayClusterMeshProjectionType::UV)
369   Обновляет OverrideSettings.MeshOverrideFlags операцией |= с EDrawingPolicyOverrideFlags::TwoSided
372 Возвращает OverrideSettings
```

<a id="sym-808395"></a>

## FMeshProjectionPassProcessor::CreateMeshSortKey

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 375 · function

```
FMeshDrawCommandSortKey FMeshProjectionPassProcessor::CreateMeshSortKey(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial & Material,const FMeshMaterialShader * VertexShader,const FMeshMaterialShader * PixelShader)
```

AST · строки 375–412

```
381 Объявляет — FMeshDrawCommandSortKey SortKey = FMeshDrawCommandSortKey::Default;
383 Если (bTranslucencyPass)
385   Объявляет — uint16 SortKeyPriority = 0;
386   Объявляет — float Distance = 0.0f;
388   Если (PrimitiveSceneProxy)
390     Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo();
391     Записывает в SortKeyPriority значение (uint16)((int32)PrimitiveSceneInfo->Proxy->GetTranslucencySortPriority() - (int32)SHRT_MIN)
394     Объявляет — const float DistanceOffset = PrimitiveSceneInfo->Proxy->GetTranslucencySortDistanceOffset();
395     Объявляет — const FVector BoundsOrigin = PrimitiveSceneProxy->GetBounds().Origin;
396     Объявляет — const FVector ViewOrigin = this->ViewIfDynamicMeshCommand->ViewMatrices.GetViewOrigin();
397     Записывает в Distance значение (BoundsOrigin - ViewOrigin).Size() + DistanceOffset
400   Записывает в SortKey.Translucent.MeshIdInPrimitive значение MeshBatch.MeshIdInPrimitive
401   Записывает в SortKey.Translucent.Priority значение SortKeyPriority
402   Записывает в SortKey.Translucent.Distance значение (uint32)~BitInvertIfNegativeFloat(*(uint32*)&Distance)
404 Иначе
406   Записывает в SortKey.BasePass.VertexShaderHash значение (VertexShader ? VertexShader->GetSortKey() : 0) & 0xFFFF
407   Записывает в SortKey.BasePass.PixelShaderHash значение PixelShader ? PixelShader->GetSortKey() : 0
408   Записывает в SortKey.BasePass.Masked значение IsMaskedBlendMode(Material) ? 1 : 0
411 Возвращает SortKey
```

<a id="sym-808396"></a>

## FMeshProjectionPassProcessor::BitInvertIfNegativeFloat

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 416 · function

```
uint32 FMeshProjectionPassProcessor::BitInvertIfNegativeFloat(uint32 FloatBit)
```

AST · строки 416–420

```
418 Объявляет — unsigned Mask = -int32(FloatBit >> 31) | 0x80000000;
419 Возвращает FloatBit ^ Mask
```

<a id="sym-808397"></a>

## FMeshProjectionHitProxyPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 439 · prototype

```
FMeshProjectionHitProxyPS::DECLARE_SHADER_TYPE(FMeshProjectionHitProxyPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-808398"></a>

## FMeshProjectionHitProxyPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 442 · function

```
bool FMeshProjectionHitProxyPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 442–452

```
445 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) // and only compile for default materials or materials that are masked. && ( Parameters.MaterialParameters.bIsSpecialEngineMaterial || !Parameters.MaterialParameters.bWritesEveryPixel || Parameters.MaterialParameters.bMaterialMayModifyMeshPosition || Parameters.MaterialParameters.bIsTwoSided)
```

<a id="sym-808399"></a>

## FMeshProjectionHitProxyPS::FMeshProjectionHitProxyPS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 454 · function

```
FMeshProjectionHitProxyPS::FMeshProjectionHitProxyPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 454–458

```
454 Инициализирует — : FMeshMaterialShader(Initializer)
457 Вызывает HitProxyId.Bind(Initializer.ParameterMap, TEXT("HitProxyId"), SPF_Optional)
```

<a id="sym-808400"></a>

## FMeshProjectionHitProxyPS::FMeshProjectionHitProxyPS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 460 · function

```
FMeshProjectionHitProxyPS::FMeshProjectionHitProxyPS()
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-808401"></a>

## FMeshProjectionHitProxyPS::GetShaderBindings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 462 · function

```
void FMeshProjectionHitProxyPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshProjectionHitProxyShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 462–474

```
471 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
473 Вызывает ShaderBindings.Add(HitProxyId, ShaderElementData.BatchHitProxyId.GetColor().ReinterpretAsLinear())
```

<a id="sym-808402"></a>

## FMeshProjectionHitProxyPassProcessor::FMeshProjectionHitProxyPassProcessor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 488 · function

```
FMeshProjectionHitProxyPassProcessor::FMeshProjectionHitProxyPassProcessor(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext,const FDisplayClusterMeshProjectionRenderSettings & InRenderSettings)
```

AST · строки 488–494

```
492 Инициализирует — : Super(InScene, InView, InDrawListContext, InRenderSettings)
493 Пустое тело функции.
```

<a id="sym-808403"></a>

## FMeshProjectionHitProxyPassProcessor::CanDrawMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 497 · function

```
bool FMeshProjectionHitProxyPassProcessor::CanDrawMeshBatch(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial * Material)
```

AST · строки 497–506

```
499 Объявляет — const bool bDrawMeshBatch = MeshBatch.bUseForMaterial && MeshBatch.BatchHitProxyId != FHitProxyId::InvisibleHitProxyId && MeshBatch.bSelectable && PrimitiveSceneProxy && PrimitiveSceneProxy->IsSelectable();
505 Возвращает bDrawMeshBatch
```

<a id="sym-808404"></a>

## FMeshProjectionHitProxyPassProcessor::GetMeshBatchMaterial

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 508 · function

```
void FMeshProjectionHitProxyPassProcessor::GetMeshBatchMaterial(const FMeshBatch & RESTRICT MeshBatch,const FMaterial * & OutMaterial,const FMaterialRenderProxy * & OutMaterialRenderProxy)
```

AST · строки 508–526

```
510 Записывает в OutMaterialRenderProxy значение MeshBatch.MaterialRenderProxy
511 Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
512 Если (OutMaterial && OutMaterial->GetRenderingThreadShaderMap())
514   Если (OutMaterial->WritesEveryPixel() && !OutMaterial->IsTwoSided() && !OutMaterial->MaterialModifiesMeshPosition_RenderThread())
517     Записывает в OutMaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
518     Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
521 Иначе
523   Записывает в OutMaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
524   Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
```

<a id="sym-808405"></a>

## FMeshProjectionHitProxyPassProcessor::CreateShaderElementData

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 528 · function

```
FMeshProjectionHitProxyShaderElementData FMeshProjectionHitProxyPassProcessor::CreateShaderElementData(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 528–536

```
530 Объявляет — FMeshProjectionHitProxyShaderElementData ShaderElementData;
531 Вызывает ShaderElementData.InitializeMeshMaterialData(this->ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
532 Записывает в ShaderElementData.ProjectionTypeSettings значение this->ProjectionTypeSettings
533 Записывает в ShaderElementData.BatchHitProxyId значение MeshBatch.BatchHitProxyId
535 Возвращает ShaderElementData
```

<a id="sym-808406"></a>

## FMeshProjectionNormalsCreateRWTexturesCS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 545 · prototype

```
FMeshProjectionNormalsCreateRWTexturesCS::DECLARE_GLOBAL_SHADER(FMeshProjectionNormalsCreateRWTexturesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-808407"></a>

## FMeshProjectionNormalsCreateRWTexturesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 546 · prototype

```
FMeshProjectionNormalsCreateRWTexturesCS::SHADER_USE_PARAMETER_STRUCT(FMeshProjectionNormalsCreateRWTexturesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-808408"></a>

## FMeshProjectionNormalsCreateRWTexturesCS::SHADER_PARAMETER_STRUCT_REF

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 549 · function

```
FParameters, FMeshProjectionNormalsCreateRWTexturesCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 549–563

```
562 Возвращает true
```

<a id="sym-808409"></a>

## FMeshProjectionNormalsCreateRWTexturesCS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 565 · function

```
void FMeshProjectionNormalsCreateRWTexturesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 565–569

```
567 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
568 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-808410"></a>

## FMeshProjectionNormalsFilterCS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 608 · prototype

```
FMeshProjectionNormalsFilterCS::DECLARE_GLOBAL_SHADER(FMeshProjectionNormalsFilterCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-808411"></a>

## FMeshProjectionNormalsFilterCS::FMeshProjectionNormalsFilterCS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 610 · function

```
FMeshProjectionNormalsFilterCS::FMeshProjectionNormalsFilterCS()
```

AST · строки 610–610

```
610 Пустое тело функции.
```

<a id="sym-808412"></a>

## FMeshProjectionNormalsFilterCS::FMeshProjectionNormalsFilterCS

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 611 · function

```
FMeshProjectionNormalsFilterCS::FMeshProjectionNormalsFilterCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 611–615

```
612 Инициализирует — : FGlobalShader(Initializer)
614 Вызывает BindForLegacyShaderParameters<FParameters>(this, Initializer.PermutationId, Initializer.ParameterMap, true)
```

<a id="sym-808413"></a>

## FMeshProjectionNormalsFilterCS::GetRootParametersMetadata

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 617 · function

```
const FShaderParametersMetadata * FMeshProjectionNormalsFilterCS::GetRootParametersMetadata()
```

Возвращает результат FParameters::FTypeInfo::GetStructMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–617

```
617 Возвращает FParameters::FTypeInfo::GetStructMetadata()
```

<a id="sym-808414"></a>

## FMeshProjectionNormalsFilterCS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 619 · function

```
bool FMeshProjectionNormalsFilterCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 619–622

```
621 Возвращает true
```

<a id="sym-808415"></a>

## FMeshProjectionNormalsFilterCS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 624 · function

```
void FMeshProjectionNormalsFilterCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 624–628

```
626 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
627 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-808416"></a>

## FMeshProjectionNormalsOutputPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 642 · prototype

```
FMeshProjectionNormalsOutputPS::DECLARE_GLOBAL_SHADER(FMeshProjectionNormalsOutputPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-808417"></a>

## FMeshProjectionNormalsOutputPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 643 · prototype

```
FMeshProjectionNormalsOutputPS::SHADER_USE_PARAMETER_STRUCT(FMeshProjectionNormalsOutputPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-808418"></a>

## FMeshProjectionNormalsOutputPS::SHADER_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 646 · function

```
FParameters, FMeshProjectionNormalsOutputPS::SHADER_PARAMETER_STRUCT(FScreenPassTextureViewportParameters,Input)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 646–655

```
654 Возвращает true
```

<a id="sym-808419"></a>

## FMeshProjectionNormalsOutputPS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 657 · function

```
void FMeshProjectionNormalsOutputPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 657–661

```
659 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
660 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-808420"></a>

## FMeshProjectionSelectionOutlinePS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 672 · prototype

```
FMeshProjectionSelectionOutlinePS::DECLARE_GLOBAL_SHADER(FMeshProjectionSelectionOutlinePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-808421"></a>

## FMeshProjectionSelectionOutlinePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 673 · prototype

```
FMeshProjectionSelectionOutlinePS::SHADER_USE_PARAMETER_STRUCT(FMeshProjectionSelectionOutlinePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-808422"></a>

## FMeshProjectionSelectionOutlinePS::SHADER_PARAMETER_STRUCT_REF

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 676 · function

```
FParameters, FMeshProjectionSelectionOutlinePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Возвращает результат EnumHasAllFlags с аргументами Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 676–694

```
693 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-808423"></a>

## FMeshProjectionSelectionPassProcessor::FMeshProjectionSelectionPassProcessor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 705 · function

```
FMeshProjectionSelectionPassProcessor::FMeshProjectionSelectionPassProcessor(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext,const FDisplayClusterMeshProjectionRenderSettings & InRenderSettings)
```

AST · строки 705–715

```
709 Инициализирует — : Super(InScene, InView, InDrawListContext, InRenderSettings)
711 Вызывает this->DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual, true, CF_Always, SO_Keep, SO_Keep, SO_Replace>::GetRHI())
712 Вызывает this->DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI())
714 Записывает в this->StencilValue значение 1
```

<a id="sym-808424"></a>

## FMeshProjectionSelectionPassProcessor::CanDrawMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 718 · function

```
bool FMeshProjectionSelectionPassProcessor::CanDrawMeshBatch(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial * Material)
```

AST · строки 718–727

```
720 Объявляет — const bool bDrawMeshBatch = MeshBatch.bUseForMaterial && MeshBatch.bUseSelectionOutline && PrimitiveSceneProxy && PrimitiveSceneProxy->WantsSelectionOutline() && (PrimitiveSceneProxy->IsSelected() || PrimitiveSceneProxy->IsHovered());
726 Возвращает bDrawMeshBatch
```

<a id="sym-808425"></a>

## FMeshProjectionSelectionPassProcessor::GetMeshBatchMaterial

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 729 · function

```
void FMeshProjectionSelectionPassProcessor::GetMeshBatchMaterial(const FMeshBatch & RESTRICT MeshBatch,const FMaterial * & OutMaterial,const FMaterialRenderProxy * & OutMaterialRenderProxy)
```

AST · строки 729–747

```
731 Записывает в OutMaterialRenderProxy значение MeshBatch.MaterialRenderProxy
732 Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
733 Если (OutMaterial && OutMaterial->GetRenderingThreadShaderMap())
735   Если (OutMaterial->WritesEveryPixel() && !OutMaterial->IsTwoSided() && !OutMaterial->MaterialModifiesMeshPosition_RenderThread())
738     Записывает в OutMaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
739     Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
742 Иначе
744   Записывает в OutMaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
745   Записывает в OutMaterial значение OutMaterialRenderProxy->GetMaterialNoFallback(this->FeatureLevel)
```

<a id="sym-808426"></a>

## FMeshProjectionSelectionPassProcessor::GetMeshOverrideSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 749 · function

```
FMeshPassProcessor::FMeshDrawingPolicyOverrideSettings FMeshProjectionSelectionPassProcessor::GetMeshOverrideSettings(const FMeshBatch & RESTRICT MeshBatch)
```

AST · строки 749–755

```
751 Объявляет — FMeshPassProcessor::FMeshDrawingPolicyOverrideSettings OverrideSettings = FMeshPassProcessor::ComputeMeshOverrideSettings(MeshBatch);
752 Обновляет OverrideSettings.MeshOverrideFlags операцией |= с EDrawingPolicyOverrideFlags::TwoSided
754 Возвращает OverrideSettings
```

<a id="sym-808427"></a>

## FMeshProjectionElementCollector::FMeshProjectionElementCollector

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 765 · function

```
FMeshProjectionElementCollector::FMeshProjectionElementCollector(FHitProxyConsumer * InHitProxyConsumer)
```

AST · строки 765–768

```
766 Инициализирует — : FSimpleElementCollector() , HitProxyConsumer(InHitProxyConsumer)
768 Пустое тело функции.
```

<a id="sym-808428"></a>

## FMeshProjectionElementCollector::SetHitProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 770 · function

```
void FMeshProjectionElementCollector::SetHitProxy(HHitProxy * HitProxy)
```

AST · строки 770–778

```
772 Вызывает FSimpleElementCollector::SetHitProxy(HitProxy)
774 Если (HitProxyConsumer && HitProxy)
776   Вызывает HitProxyConsumer->AddHitProxy(HitProxy)
```

<a id="sym-808429"></a>

## FDisplayClusterMeshProjectionPrimitiveFilter::ShouldRenderPrimitive

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 784 · function

```
bool FDisplayClusterMeshProjectionPrimitiveFilter::ShouldRenderPrimitive(const UPrimitiveComponent * InPrimitiveComponent) const
```

AST · строки 784–792

```
786 Если (ShouldRenderPrimitiveDelegate.IsBound())
788   Возвращает ShouldRenderPrimitiveDelegate.Execute(InPrimitiveComponent)
791 Возвращает true
```

<a id="sym-808430"></a>

## FDisplayClusterMeshProjectionPrimitiveFilter::ShouldApplyProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 794 · function

```
bool FDisplayClusterMeshProjectionPrimitiveFilter::ShouldApplyProjection(const UPrimitiveComponent * InPrimitiveComponent) const
```

AST · строки 794–802

```
796 Если (ShouldApplyProjectionDelegate.IsBound())
798   Возвращает ShouldApplyProjectionDelegate.Execute(InPrimitiveComponent)
801 Возвращает true
```

<a id="sym-808431"></a>

## FDisplayClusterMeshProjectionTransform::ProjectPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 804 · function

```
FVector FDisplayClusterMeshProjectionTransform::ProjectPosition(const FVector & WorldPosition) const
```

AST · строки 804–816

```
806 Объявляет — FVector ProjectedPosition(WorldPosition);
808 Если (Projection != EDisplayClusterMeshProjectionType::Linear)
810   Объявляет — const FVector ViewPos = ViewMatrix.TransformPosition(WorldPosition);
811   Объявляет — const FVector ProjectedViewPos = FDisplayClusterMeshProjectionRenderer::ProjectViewPosition(ViewPos, Projection);
812   Записывает в ProjectedPosition значение InvViewMatrix.TransformPosition(ProjectedViewPos)
815 Возвращает ProjectedPosition
```

<a id="sym-808432"></a>

## FDisplayClusterMeshProjectionTransform::UnprojectPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 818 · function

```
FVector FDisplayClusterMeshProjectionTransform::UnprojectPosition(const FVector & ProjectedPosition) const
```

AST · строки 818–830

```
820 Объявляет — FVector UnprojectedPosition(ProjectedPosition);
822 Если (Projection != EDisplayClusterMeshProjectionType::Linear)
824   Объявляет — const FVector ViewPos = ViewMatrix.TransformPosition(ProjectedPosition);
825   Объявляет — const FVector ProjectedViewPos = FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition(ViewPos, Projection);
826   Записывает в UnprojectedPosition значение InvViewMatrix.TransformPosition(ProjectedViewPos)
829 Возвращает UnprojectedPosition
```

<a id="sym-808433"></a>

## FDisplayClusterMeshProjectionRenderer::~FDisplayClusterMeshProjectionRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 832 · function

```
FDisplayClusterMeshProjectionRenderer::~FDisplayClusterMeshProjectionRenderer()
```

AST · строки 832–849

```
834 Ветка препроцессора — #if WITH_EDITOR
835   Перебор — for (TWeakObjectPtr<UPrimitiveComponent> PrimitiveComponent : PrimitiveComponents)
837     Если (!PrimitiveComponent.IsValid())
839       Переходит к следующей итерации — continue;
843     Если (PrimitiveComponent->SelectionOverrideDelegate.IsBoundToObject(this))
845       Вызывает PrimitiveComponent->SelectionOverrideDelegate.Unbind()
```

<a id="sym-808434"></a>

## FDisplayClusterMeshProjectionRenderer::ProjectViewPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 851 · function

```
FVector FDisplayClusterMeshProjectionRenderer::ProjectViewPosition(const FVector & ViewPosition,EDisplayClusterMeshProjectionType ProjectionType)
```

AST · строки 851–866

```
853 Объявляет — FVector ProjectedViewPosition(ViewPosition);
855 Если (ProjectionType == EDisplayClusterMeshProjectionType::Azimuthal)
857   Объявляет — const float Rho = ViewPosition.Length();
858   Объявляет — const FVector UnitViewPos = ViewPosition.GetSafeNormal();
859   Объявляет — const FVector2D PolarCoords = FVector2D(FMath::Acos(UnitViewPos.Z), FMath::Atan2(UnitViewPos.Y, UnitViewPos.X));
860   Объявляет — const FVector PlanePos = FVector(PolarCoords.X * FMath::Cos(PolarCoords.Y), PolarCoords.X * FMath::Sin(PolarCoords.Y), 1);
862   Записывает в ProjectedViewPosition значение PlanePos.GetSafeNormal() * Rho
865 Возвращает ProjectedViewPosition
```

<a id="sym-808435"></a>

## FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 868 · function

```
FVector FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition(const FVector & ProjectedViewPosition,EDisplayClusterMeshProjectionType ProjectionType)
```

AST · строки 868–883

```
870 Объявляет — FVector ViewPosition(ProjectedViewPosition);
872 Если (ProjectionType == EDisplayClusterMeshProjectionType::Azimuthal)
874   Объявляет — const float Rho = ProjectedViewPosition.Length();
875   Объявляет — const FVector UnitViewPos = ProjectedViewPosition.GetSafeNormal();
877   Объявляет — const FVector PlanePos = UnitViewPos / UnitViewPos.Z;
878   Объявляет — const FVector2D PolarCoords = FVector2D(FMath::Sqrt(PlanePos.X * PlanePos.X + PlanePos.Y * PlanePos.Y), FMath::Atan2(PlanePos.Y, PlanePos.X));
879   Записывает в ViewPosition значение FVector(FMath::Sin(PolarCoords.X) * FMath::Cos(PolarCoords.Y), FMath::Sin(PolarCoords.X) * FMath::Sin(PolarCoords.Y), FMath::Cos(PolarCoords.X)) * Rho
882 Возвращает ViewPosition
```

<a id="sym-808436"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 885 · function

```
void FDisplayClusterMeshProjectionRenderer::AddActor(AActor * Actor)
```

AST · строки 885–891

```
887 Вызывает AddActor(Actor, [](const UPrimitiveComponent* PrimitiveComponent) { return !PrimitiveComponent->bHiddenInGame; })
```

<a id="sym-808437"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor::__anon10daf5ba0102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 888 · function

```
FDisplayClusterMeshProjectionRenderer::AddActor::__anon10daf5ba0102(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 888–890

```
887 Захват лямбды — []
889 Возвращает !PrimitiveComponent->bHiddenInGame
```

<a id="sym-808438"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 893 · function

```
void FDisplayClusterMeshProjectionRenderer::AddActor(AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter)
```

AST · строки 893–911

```
895 Вызывает Actor->ForEachComponent<UPrimitiveComponent>(true, [&](UPrimitiveComponent* PrimitiveComponent) { if (PrimitiveFilter(PrimitiveComponent)) { PrimitiveComponents.Add(PrimitiveComponent); #if WITH_EDITOR // If the ActorSelectedDelegate is bound, that indicates that the renderer will handle rendering the selection outline itself, and the component's selection override delegate
			// can be rebound; otherwise, don't touch the delegate as it may be being used by an editor viewport (such as the nDisplay config editor) if (ActorSelectedDelegate.IsBound()) { PrimitiveComponent->SelectionOverrideDelegate = UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected); } #endif } })
```

<a id="sym-808439"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor::__anon10daf5ba0202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 896 · function

```
FDisplayClusterMeshProjectionRenderer::AddActor::__anon10daf5ba0202(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 896–910

```
895 Захват лямбды — [&]
897 Если (PrimitiveFilter(PrimitiveComponent))
899   Вызывает PrimitiveComponents.Add(PrimitiveComponent)
901   Ветка препроцессора — #if WITH_EDITOR
904     Если (ActorSelectedDelegate.IsBound())
906       Записывает в PrimitiveComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected)
```

<a id="sym-808440"></a>

## FDisplayClusterMeshProjectionRenderer::RemoveActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 913 · function

```
void FDisplayClusterMeshProjectionRenderer::RemoveActor(AActor * Actor)
```

AST · строки 913–931

```
915 Объявляет — TArray<TWeakObjectPtr<UPrimitiveComponent>> ComponentsToRemove = PrimitiveComponents.FilterByPredicate([Actor](const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponent) { return !PrimitiveComponent.IsValid() || PrimitiveComponent->GetOwner() == Actor; });
920 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponent : ComponentsToRemove)
922   Ветка препроцессора — #if WITH_EDITOR
923     Если (PrimitiveComponent.IsValid() && PrimitiveComponent->SelectionOverrideDelegate.IsBoundToObject(this))
925       Вызывает PrimitiveComponent->SelectionOverrideDelegate.Unbind()
929   Вызывает PrimitiveComponents.Remove(PrimitiveComponent)
```

<a id="sym-808441"></a>

## FDisplayClusterMeshProjectionRenderer::RemoveActor::__anon10daf5ba0302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 916 · function

```
FDisplayClusterMeshProjectionRenderer::RemoveActor::__anon10daf5ba0302(const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponent)
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — [Actor]
917 Возвращает !PrimitiveComponent.IsValid() || PrimitiveComponent->GetOwner() == Actor
```

<a id="sym-808442"></a>

## FDisplayClusterMeshProjectionRenderer::ClearScene

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 933 · function

```
void FDisplayClusterMeshProjectionRenderer::ClearScene()
```

AST · строки 933–946

```
935 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponent : PrimitiveComponents)
937   Ветка препроцессора — #if WITH_EDITOR
938     Если (PrimitiveComponent.IsValid() && PrimitiveComponent->SelectionOverrideDelegate.IsBoundToObject(this))
940       Вызывает PrimitiveComponent->SelectionOverrideDelegate.Unbind()
945 Вызывает PrimitiveComponents.Empty()
```

<a id="sym-808443"></a>

## FDisplayClusterMeshProjectionRenderer::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 948 · function

```
void FDisplayClusterMeshProjectionRenderer::Render(FCanvas * Canvas,FSceneInterface * Scene,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 948–1018

```
950 Вызывает Canvas->Flush_GameThread()
951 Объявляет — FRenderTarget* RenderTarget = Canvas->GetRenderTarget();
952 Объявляет — const bool bIsHitTesting = Canvas->IsHitTesting();
953 Объявляет — FHitProxyConsumer* HitProxyConsumer = Canvas->GetHitProxyConsumer();
955 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
957 Вызывает ENQUEUE_RENDER_COMMAND(FDrawProjectedMeshes)( [RenderTarget, Scene, RenderSettings, bIsHitTesting, HitProxyConsumer, this](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( RenderTarget, Scene, RenderSettings.EngineShowFlags) .SetTime(FGameTime::GetTimeSinceAppStart())); if (Scene) { Scene->IncrementFrameNumber(); ViewFamily.FrameNumber = Scene->GetFrameNumber(); } else { ViewFamily.FrameNumber = GFrameNumber; } ViewFamily.EngineShowFlags.SetHitProxies(bIsHitTesting); FScenePrimitiveRenderingContextScopeHelper ScenePrimitiveRenderingContextScopeHelper(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily)); FSceneViewInitOptions NewInitOptions(RenderSettings.ViewInitOptions); NewInitOptions.ViewFamily = &ViewFamily; GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &NewInitOptions); const FSceneView* View = ViewFamily.Views[0]; FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("ViewRenderTarget"))); FRenderTargetBinding OutputRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad); FMeshProjectionElementCollector ElementCollector(HitProxyConsumer); switch (RenderSettings.RenderType) { case EDisplayClusterMeshProjectionOutput::Color: if (ViewFamily.EngineShowFlags.HitProxies) { RenderHitProxyOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding, HitProxyConsumer); } else { RenderColorOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding); } if (RenderSimpleElementsDelegate.IsBound()) { RenderSimpleElementsDelegate.Execute(View, &ElementCollector); AddSimpleElementPass(GraphBuilder, View, OutputRenderTargetBinding, ElementCollector); } break; case EDisplayClusterMeshProjectionOutput::Normals: RenderNormalsOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding); break; } GraphBuilder.Execute(); })
```

<a id="sym-808444"></a>

## FDisplayClusterMeshProjectionRenderer::Render::__anon10daf5ba0402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 959 · function

```
FDisplayClusterMeshProjectionRenderer::Render::__anon10daf5ba0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 959–1017

```
958 Захват лямбды — [RenderTarget, Scene, RenderSettings, bIsHitTesting, HitProxyConsumer, this]
960 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
962 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( RenderTarget, Scene, RenderSettings.EngineShowFlags) .SetTime(FGameTime::GetTimeSinceAppStart()));
968 Если (Scene)
970   Вызывает Scene->IncrementFrameNumber()
971   Записывает в ViewFamily.FrameNumber значение Scene->GetFrameNumber()
973 Иначе
975   Записывает в ViewFamily.FrameNumber значение GFrameNumber
978 Вызывает ViewFamily.EngineShowFlags.SetHitProxies(bIsHitTesting)
980 Объявляет — FScenePrimitiveRenderingContextScopeHelper ScenePrimitiveRenderingContextScopeHelper(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily));
982 Объявляет — FSceneViewInitOptions NewInitOptions(RenderSettings.ViewInitOptions);
983 Записывает в NewInitOptions.ViewFamily значение &ViewFamily
985 Вызывает GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &NewInitOptions)
986 Объявляет — const FSceneView* View = ViewFamily.Views[0];
988 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("ViewRenderTarget")));
989 Объявляет — FRenderTargetBinding OutputRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad);
990 Объявляет — FMeshProjectionElementCollector ElementCollector(HitProxyConsumer);
992 Выбор ветви — switch (RenderSettings.RenderType)
994   Ветка EDisplayClusterMeshProjectionOutput::Color
995     Если (ViewFamily.EngineShowFlags.HitProxies)
997       Вызывает RenderHitProxyOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding, HitProxyConsumer)
999     Иначе
1001       Вызывает RenderColorOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding)
1004     Если (RenderSimpleElementsDelegate.IsBound())
1006       Вызывает RenderSimpleElementsDelegate.Execute(View, &ElementCollector)
1007       Вызывает AddSimpleElementPass(GraphBuilder, View, OutputRenderTargetBinding, ElementCollector)
1009     Выходит из ближайшего цикла или switch — break;
1011   Ветка EDisplayClusterMeshProjectionOutput::Normals
1012     Вызывает RenderNormalsOutput(GraphBuilder, View, RenderSettings, OutputRenderTargetBinding)
1013     Выходит из ближайшего цикла или switch — break;
1016 Вызывает GraphBuilder.Execute()
```

<a id="sym-808445"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1020 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderColorOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

AST с фрагментами · строки 1020–1090

```
1025 Объявляет — FRDGTextureRef ColorTexture = GraphBuilder.CreateTexture(OutputRenderTargetBinding.GetTexture()->Desc, TEXT("DisplayClusterMeshProjection.ColorTexture"));
1027 Объявляет — const FRDGTextureDesc DepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1028 Объявляет — FRDGTextureRef DepthTexture = GraphBuilder.CreateTexture(DepthDesc, TEXT("DisplayClusterMeshProjection.DepthTexture"));
1030 Объявляет — FRenderTargetBinding ColorRenderTargetBinding(ColorTexture, ERenderTargetLoadAction::EClear);
1031 Объявляет — FDepthStencilBinding DepthStencilBinding(DepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1033 Вызывает AddBaseRenderPass(GraphBuilder, View, RenderSettings, ColorRenderTargetBinding, DepthStencilBinding)
1035 Вызывает ColorRenderTargetBinding.SetLoadAction(ERenderTargetLoadAction::ELoad)
1036 Вызывает DepthStencilBinding.SetDepthLoadAction(ERenderTargetLoadAction::ELoad)
1038 Вызывает AddTranslucencyRenderPass(GraphBuilder, View, RenderSettings, ColorRenderTargetBinding, DepthStencilBinding)
1040 Ветка препроцессора — #if WITH_EDITOR
1041   Если (RenderSettings.EngineShowFlags.SelectionOutline)
1043     Объявляет — const FRDGTextureDesc SelectionDepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1044     Объявляет — FRDGTextureRef SelectionDepthTexture = GraphBuilder.CreateTexture(SelectionDepthDesc, TEXT("DisplayClusterMeshProjection.SelectionDepthTexture"));
1045     Объявляет — FDepthStencilBinding SelectionDepthStencilBinding(SelectionDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1047     Вызывает AddSelectionDepthRenderPass(GraphBuilder, View, RenderSettings, SelectionDepthStencilBinding)
1048     Вызывает AddSelectionOutlineScreenPass(GraphBuilder, View, OutputRenderTargetBinding, ColorTexture, DepthTexture, SelectionDepthTexture)
1050   Фрагмент с неоднозначным синтаксисом — else
1054 Объявляет — FCopyRectPS::FParameters* ScreenPassParameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
1055 Записывает в ScreenPassParameters->InputTexture значение ColorTexture
1056 Записывает в ScreenPassParameters->InputSampler значение TStaticSamplerState<>::GetRHI()
1057 Записывает в ScreenPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1059 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(View->FeatureLevel);
1060 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
1061 Объявляет — TShaderMapRef<FCopyRectPS> CopyPixelShader(GlobalShaderMap);
1062 Если (!ScreenPassVS.IsValid() || !CopyPixelShader.IsValid())
1065   Завершает вызов без значения
1068 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
1069 Объявляет — const FScreenPassTextureViewport RegionViewport(OutputRenderTargetBinding.GetTexture());
1071 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::CopyColorTexture"), ScreenPassParameters, ERDGPassFlags::Raster, [View, ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); }); })
```

<a id="sym-808446"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutput::__anon10daf5ba0502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1076 · function

```
FDisplayClusterMeshProjectionRenderer::RenderColorOutput::__anon10daf5ba0502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1076–1088

```
1075 Захват лямбды — [View, ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState]
1077 Вызывает DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); })
```

<a id="sym-808447"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutput::__anon10daf5ba0502::__anon10daf5ba0602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1085 · function

```
FDisplayClusterMeshProjectionRenderer::RenderColorOutput::__anon10daf5ba0502::__anon10daf5ba0602(FRHICommandList&)
```

Лямбда AST · строки 1085–1087

```
1084 Захват лямбды — [&]
1086 Вызывает SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters)
```

<a id="sym-808448"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1092 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FHitProxyConsumer * HitProxyConsumer)
```

AST · строки 1092–1147

```
1098 Объявляет — FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_B8G8R8A8, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource));
1099 Объявляет — FRDGTextureRef HitProxyTexture = GraphBuilder.CreateTexture(Desc, TEXT("DisplayClusterMeshProjection.HitProxyTexture"));
1101 Объявляет — const FRDGTextureDesc DepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1102 Объявляет — FRDGTextureRef HitProxyDepthTexture = GraphBuilder.CreateTexture(DepthDesc, TEXT("DisplayClusterMeshProjection.HitProxyDepthTexture"));
1104 Объявляет — FRenderTargetBinding HitProxyRenderTargetBinding(HitProxyTexture, ERenderTargetLoadAction::EClear);
1105 Объявляет — FDepthStencilBinding HitProxyDepthStencilBinding(HitProxyDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1107 Вызывает AddHitProxyRenderPass(GraphBuilder, View, RenderSettings, HitProxyRenderTargetBinding, HitProxyDepthStencilBinding)
1111 Объявляет — FCopyRectPS::FParameters* ScreenPassParameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
1112 Записывает в ScreenPassParameters->InputTexture значение HitProxyTexture
1113 Записывает в ScreenPassParameters->InputSampler значение TStaticSamplerState<>::GetRHI()
1114 Записывает в ScreenPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1116 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(View->FeatureLevel);
1117 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
1118 Объявляет — TShaderMapRef<FCopyRectPS> CopyPixelShader(GlobalShaderMap);
1119 Если (!ScreenPassVS.IsValid() || !CopyPixelShader.IsValid())
1122   Завершает вызов без значения
1125 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
1126 Объявляет — const FScreenPassTextureViewport RegionViewport(OutputRenderTargetBinding.GetTexture());
1128 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::CopyHitProxyTexture"), ScreenPassParameters, ERDGPassFlags::Raster, [View, ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); }); })
```

<a id="sym-808449"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput::__anon10daf5ba0702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1133 · function

```
FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput::__anon10daf5ba0702(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1133–1145

```
1132 Захват лямбды — [View, ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState]
1134 Вызывает DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); })
```

<a id="sym-808450"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput::__anon10daf5ba0702::__anon10daf5ba0802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1142 · function

```
FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput::__anon10daf5ba0702::__anon10daf5ba0802(FRHICommandList&)
```

Лямбда AST · строки 1142–1144

```
1141 Захват лямбды — [&]
1143 Вызывает SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters)
```

<a id="sym-808451"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormalsOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1149 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderNormalsOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

AST · строки 1149–1165

```
1154 Объявляет — const FRDGTextureDesc NormalsDesc(FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, OutputRenderTargetBinding.GetTexture()->Desc.Format, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource));
1155 Объявляет — FRDGTextureRef NormalsTexture = GraphBuilder.CreateTexture(NormalsDesc, TEXT("DisplayClusterMeshProjection.NormalsTexture"));
1157 Объявляет — const FRDGTextureDesc DepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1158 Объявляет — FRDGTextureRef NormalsDepthTexture = GraphBuilder.CreateTexture(DepthDesc, TEXT("DisplayClusterMeshProjection.NormalsDepthTexture"));
1160 Объявляет — FRenderTargetBinding NormalsRenderTargetBinding(NormalsTexture, ERenderTargetLoadAction::EClear);
1161 Объявляет — FDepthStencilBinding NormalsDepthStencilBinding(NormalsDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1163 Вызывает AddNormalsRenderPass(GraphBuilder, View, RenderSettings, NormalsRenderTargetBinding, NormalsDepthStencilBinding)
1164 Вызывает AddNormalsFilterPass(GraphBuilder, View, OutputRenderTargetBinding, NormalsTexture, NormalsDepthTexture, RenderSettings.NormalCorrectionMatrix)
```

<a id="sym-808452"></a>

## FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1179 · function

```
void FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

AST · строки 1179–1199

```
1185 Объявляет — FMeshProjectionPassParameters* MeshPassParameters = CreateProjectionPassParameters(GraphBuilder, View, RenderSettings);
1186 Записывает в MeshPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1187 Записывает в MeshPassParameters->RenderTargets.DepthStencil значение OutputDepthStencilBinding
1189 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MeshProjectionRenderer::Base"), MeshPassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &RenderSettings, this](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); SWITCH_ON_PROJECTION_TYPE(RenderPrimitives_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings, false); })
```

<a id="sym-808453"></a>

## FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass::__anon10daf5ba0902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1193 · function

```
FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass::__anon10daf5ba0902(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1193–1198

```
1192 Захват лямбды — [View, &RenderSettings, this]
1194 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1195 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1197 Вызывает SWITCH_ON_PROJECTION_TYPE(RenderPrimitives_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings, false)
```

<a id="sym-808454"></a>

## FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1201 · function

```
void FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

AST · строки 1201–1221

```
1207 Объявляет — FMeshProjectionPassParameters* MeshPassParameters = CreateProjectionPassParameters(GraphBuilder, View, RenderSettings);
1208 Записывает в MeshPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1209 Записывает в MeshPassParameters->RenderTargets.DepthStencil значение OutputDepthStencilBinding
1211 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MeshProjectionRenderer::Translucency"), MeshPassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &RenderSettings, this](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); SWITCH_ON_PROJECTION_TYPE(RenderPrimitives_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings, true); })
```

<a id="sym-808455"></a>

## FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass::__anon10daf5ba0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1215 · function

```
FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass::__anon10daf5ba0a02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1215–1220

```
1214 Захват лямбды — [View, &RenderSettings, this]
1216 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1217 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1219 Вызывает SWITCH_ON_PROJECTION_TYPE(RenderPrimitives_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings, true)
```

<a id="sym-808456"></a>

## FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1223 · function

```
void FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

AST · строки 1223–1243

```
1229 Объявляет — FMeshProjectionPassParameters* MeshPassParameters = CreateProjectionPassParameters(GraphBuilder, View, RenderSettings);
1230 Записывает в MeshPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1231 Записывает в MeshPassParameters->RenderTargets.DepthStencil значение OutputDepthStencilBinding
1233 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MeshProjectionRenderer::HitProxies"), MeshPassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &RenderSettings, this](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); SWITCH_ON_PROJECTION_TYPE(RenderHitProxies_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings); })
```

<a id="sym-808457"></a>

## FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass::__anon10daf5ba0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1237 · function

```
FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass::__anon10daf5ba0b02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1237–1242

```
1236 Захват лямбды — [View, &RenderSettings, this]
1238 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1239 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1241 Вызывает SWITCH_ON_PROJECTION_TYPE(RenderHitProxies_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings)
```

<a id="sym-808458"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1245 · function

```
void FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

AST · строки 1245–1265

```
1251 Объявляет — FMeshProjectionPassParameters* MeshPassParameters = CreateProjectionPassParameters(GraphBuilder, View, RenderSettings);
1252 Записывает в MeshPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1253 Записывает в MeshPassParameters->RenderTargets.DepthStencil значение OutputDepthStencilBinding
1255 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MeshProjectionRenderer::Normals"), MeshPassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &RenderSettings, this](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); SWITCH_ON_PROJECTION_TYPE(RenderNormals_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings); })
```

<a id="sym-808459"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass::__anon10daf5ba0c02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1259 · function

```
FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass::__anon10daf5ba0c02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1259–1264

```
1258 Захват лямбды — [View, &RenderSettings, this]
1260 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1261 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1263 Вызывает SWITCH_ON_PROJECTION_TYPE(RenderNormals_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings)
```

<a id="sym-808460"></a>

## GaussianSpatialFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1267 · function

```
void GaussianSpatialFilter(float Sigma,TArray<float> & OutKernel)
```

AST · строки 1267–1290

```
1269 Объявляет — constexpr uint32 KernelSize = FILTER_KERNEL_SIZE;
1270 Объявляет — constexpr uint32 KernelRadius = (KernelSize - 1) / 2;
1272 Вызывает OutKernel.Init(0.0, KernelSize)
1274 Объявляет — const float InvSigma = 1.f / Sigma;
1276 Объявляет — float Sum = 0.0f;
1277 Цикл — for (int Index = 0; Index < KernelSize; ++Index)
1279   Объявляет — int32 X = Index - KernelRadius;
1281   Записывает в OutKernel[Index] значение 0.39894 * FMath::Exp(-0.5f * (X * X) * InvSigma * InvSigma) * InvSigma
1282   Обновляет Sum операцией += с OutKernel[Index]
1286 Цикл — for (int Index = 0; Index < KernelSize; ++Index)
1288   Обновляет OutKernel[Index] операцией /= с Sum
```

<a id="sym-808461"></a>

## FTextureUAVWithIntermediate::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1301 · function

```
void FTextureUAVWithIntermediate::CreateTexture(FRDGBuilder & GraphBuilder,const FRDGTextureDesc & TextureDesc,const TCHAR * PrimaryTextureName,const TCHAR * IntermediateTextureName)
```

AST · строки 1301–1305

```
1303 Записывает в PrimaryTexture значение GraphBuilder.CreateTexture(TextureDesc, PrimaryTextureName)
1304 Записывает в IntermediateTexture значение GraphBuilder.CreateTexture(TextureDesc, IntermediateTextureName)
```

<a id="sym-808462"></a>

## FTextureUAVWithIntermediate::CreateUAV

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1307 · function

```
void FTextureUAVWithIntermediate::CreateUAV(FRDGBuilder & GraphBuilder)
```

AST · строки 1307–1311

```
1309 Записывает в PrimaryUAV значение GraphBuilder.CreateUAV(PrimaryTexture)
1310 Записывает в IntermediateUAV значение GraphBuilder.CreateUAV(IntermediateTexture)
```

<a id="sym-808463"></a>

## AddSeparableFilterPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1318 · function

```
void AddSeparableFilterPass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * GlobalShaderMap,const FSceneView * View,FRDGTexture * SceneDepth,const FTextureUAVWithIntermediate & InColorTextures,const FTextureUAVWithIntermediate & InDepthTextures,const FTextureUAVWithIntermediate & InStencilTextures,const FTextureUAVWithIntermediate & InFinalStencilTextures,bool bCopyToFinalStencil=false)
```

AST · строки 1318–1400

```
1328 Объявляет — TArray<float> SpatialKernel;
1329 Объявляет — TArray<float> InteriorSpatialKernel;
1331 Вызывает GaussianSpatialFilter(100.0f, SpatialKernel)
1332 Вызывает GaussianSpatialFilter(1.0f, InteriorSpatialKernel)
1334 Объявляет — const FScreenPassTextureViewport InputViewport(InColorTextures.PrimaryUAV->Desc.Texture);
1336 Объявляет — FMeshProjectionNormalsFilterParameters* HorizontalPassParameters = GraphBuilder.AllocParameters<FMeshProjectionNormalsFilterParameters>();
1337 Записывает в HorizontalPassParameters->View значение View->ViewUniformBuffer
1338 Записывает в HorizontalPassParameters->Input значение GetScreenPassTextureViewportParameters(InputViewport)
1339 Записывает в HorizontalPassParameters->SceneStencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SceneDepth, PF_X24_G8))
1340 Записывает в HorizontalPassParameters->RWColorIn значение InColorTextures.PrimaryUAV
1341 Записывает в HorizontalPassParameters->RWColorOut значение InColorTextures.IntermediateUAV
1342 Записывает в HorizontalPassParameters->RWDepthIn значение InDepthTextures.PrimaryUAV
1343 Записывает в HorizontalPassParameters->RWDepthOut значение InDepthTextures.IntermediateUAV
1344 Записывает в HorizontalPassParameters->RWStencilIn значение InStencilTextures.PrimaryUAV
1345 Записывает в HorizontalPassParameters->RWStencilOut значение InStencilTextures.IntermediateUAV
1346 Записывает в HorizontalPassParameters->RWBlurStencilIn значение InFinalStencilTextures.PrimaryUAV
1347 Записывает в HorizontalPassParameters->RWBlurStencilOut значение InFinalStencilTextures.IntermediateUAV
1348 Записывает в HorizontalPassParameters->SampleDirection значение FVector2f(1.0f, 0.0f)
1349 Записывает в HorizontalPassParameters->SampleOffsetScale значение FVector2f(1.f)
1350 Записывает в HorizontalPassParameters->bCopyToBlurStencil значение bCopyToFinalStencil
1352 Цикл — for (int Index = 0; Index < FILTER_KERNEL_SIZE; ++Index)
1354   Записывает в GET_SCALAR_ARRAY_ELEMENT(HorizontalPassParameters->SpatialKernel, Index) значение SpatialKernel[Index]
1355   Записывает в GET_SCALAR_ARRAY_ELEMENT(HorizontalPassParameters->InteriorSpatialKernel, Index) значение InteriorSpatialKernel[Index]
1358 Объявляет — TShaderMapRef<FMeshProjectionNormalsFilterCS<FilterType>> ComputeShader(GlobalShaderMap);
1359 Если (!ComputeShader.IsValid())
1362   Завершает вызов без значения
1365 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MeshProjectionRenderer::NormalsFilterHorizontal"), ComputeShader, HorizontalPassParameters, FComputeShaderUtils::GetGroupCount(InputViewport.Extent, FIntPoint(8, 8)))
1372 Объявляет — FMeshProjectionNormalsFilterParameters* VerticalPassParameters = GraphBuilder.AllocParameters<FMeshProjectionNormalsFilterParameters>();
1373 Записывает в VerticalPassParameters->View значение View->ViewUniformBuffer
1374 Записывает в VerticalPassParameters->Input значение GetScreenPassTextureViewportParameters(InputViewport)
1375 Записывает в VerticalPassParameters->SceneStencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SceneDepth, PF_X24_G8))
1376 Записывает в VerticalPassParameters->RWColorIn значение InColorTextures.IntermediateUAV
1377 Записывает в VerticalPassParameters->RWColorOut значение InColorTextures.PrimaryUAV
1378 Записывает в VerticalPassParameters->RWDepthIn значение InDepthTextures.IntermediateUAV
1379 Записывает в VerticalPassParameters->RWDepthOut значение InDepthTextures.PrimaryUAV
1380 Записывает в VerticalPassParameters->RWStencilIn значение InStencilTextures.IntermediateUAV
1381 Записывает в VerticalPassParameters->RWStencilOut значение InStencilTextures.PrimaryUAV
1382 Записывает в VerticalPassParameters->RWBlurStencilIn значение InFinalStencilTextures.IntermediateUAV
1383 Записывает в VerticalPassParameters->RWBlurStencilOut значение InFinalStencilTextures.PrimaryUAV
1384 Записывает в VerticalPassParameters->SampleDirection значение FVector2f(0.0f, 1.0f)
1385 Записывает в VerticalPassParameters->SampleOffsetScale значение FVector2f(1.f)
1386 Записывает в VerticalPassParameters->bCopyToBlurStencil значение bCopyToFinalStencil
1388 Цикл — for (int Index = 0; Index < FILTER_KERNEL_SIZE; ++Index)
1390   Записывает в GET_SCALAR_ARRAY_ELEMENT(VerticalPassParameters->SpatialKernel, Index) значение SpatialKernel[Index]
1391   Записывает в GET_SCALAR_ARRAY_ELEMENT(VerticalPassParameters->InteriorSpatialKernel, Index) значение InteriorSpatialKernel[Index]
1394 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MeshProjectionRenderer::NormalsFilterVertical"), ComputeShader, VerticalPassParameters, FComputeShaderUtils::GetGroupCount(InputViewport.Extent, FIntPoint(8, 8)))
```

<a id="sym-808464"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1402 · function

```
void FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FRDGTexture * SceneColor,FRDGTexture * SceneDepth,const FMatrix44f & NormalCorrectionMatrix)
```

AST · строки 1402–1531

```
1419 Объявляет — const FRDGTextureDesc RWColorDesc(FRDGTextureDesc::Create2D(SceneColor->Desc.Extent, PF_B8G8R8A8, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_UAV));
1420 Объявляет — FTextureUAVWithIntermediate RWColor;
1421 Вызывает RWColor.CreateTexture(GraphBuilder, RWColorDesc, TEXTURE_NAME_PAIR(NormalsRWTexture))
1422 Вызывает RWColor.CreateUAV(GraphBuilder)
1424 Объявляет — const FRDGTextureDesc RWDepthDesc = FRDGTextureDesc::Create2D(SceneDepth->Desc.Extent, PF_G16, FClearValueBinding::White, TexCreate_UAV | TexCreate_ShaderResource);
1425 Объявляет — FTextureUAVWithIntermediate RWDepth;
1426 Вызывает RWDepth.CreateTexture(GraphBuilder, RWDepthDesc, TEXTURE_NAME_PAIR(NormalsRWDepth))
1427 Вызывает RWDepth.CreateUAV(GraphBuilder)
1429 Объявляет — const FRDGTextureDesc RWStencilDesc = FRDGTextureDesc::Create2D(SceneDepth->Desc.Extent, PF_R32_UINT, FClearValueBinding::Black, TexCreate_UAV | TexCreate_ShaderResource);
1430 Объявляет — FTextureUAVWithIntermediate RWStencil;
1431 Вызывает RWStencil.CreateTexture(GraphBuilder, RWStencilDesc, TEXTURE_NAME_PAIR(NormalsRWStencil))
1432 Вызывает RWStencil.CreateUAV(GraphBuilder)
1434 Объявляет — FTextureUAVWithIntermediate RWBlurStencil;
1435 Вызывает RWBlurStencil.CreateTexture(GraphBuilder, RWStencilDesc, TEXTURE_NAME_PAIR(NormalsRWBlurStencil))
1436 Вызывает RWBlurStencil.CreateUAV(GraphBuilder)
1438 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(View->FeatureLevel);
1442 Объявляет — FMeshProjectionNormalsCreateRWTexturesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FMeshProjectionNormalsCreateRWTexturesCS::FParameters>();
1443 Записывает в PassParameters->View значение View->ViewUniformBuffer
1444 Записывает в PassParameters->SceneColor значение SceneColor
1445 Записывает в PassParameters->SceneDepth значение SceneDepth
1446 Записывает в PassParameters->SceneStencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SceneDepth, PF_X24_G8))
1447 Записывает в PassParameters->RWColorOut значение RWColor.PrimaryUAV
1448 Записывает в PassParameters->RWDepthOut значение RWDepth.PrimaryUAV
1449 Записывает в PassParameters->RWStencilOut значение RWStencil.PrimaryUAV
1450 Записывает в PassParameters->RWBlurStencilOut значение RWBlurStencil.PrimaryUAV
1451 Записывает в PassParameters->NormalCorrectionMatrix значение NormalCorrectionMatrix
1453 Объявляет — TShaderMapRef<FMeshProjectionNormalsCreateRWTexturesCS> ComputeShader(GlobalShaderMap);
1454 Если (!ComputeShader.IsValid())
1457   Завершает вызов без значения
1460 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MeshProjectionRenderer::CreateRWTextures"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(SceneColor->Desc.Extent, FIntPoint(8, 8)))
1468 Объявляет — static constexpr int32 DepthDilatePasses = 1;
1469 Объявляет — static constexpr int32 DilatePasses = 8;
1470 Объявляет — static constexpr int32 BlurPasses = 32;
1473 Цикл — for (int32 Index = 0; Index < DepthDilatePasses; Index++)
1475   Вызывает AddSeparableFilterPass<EMeshProjectionFilterType::DepthDilate>(GraphBuilder, GlobalShaderMap, View, SceneDepth, RWColor, RWDepth, RWStencil, RWBlurStencil)
1478 Цикл — for (int32 Index = 0; Index < DilatePasses; ++Index)
1482   Объявляет — const bool bCopyToBlurStencil = Index == 1;
1483   Вызывает AddSeparableFilterPass<EMeshProjectionFilterType::Dilate>(GraphBuilder, GlobalShaderMap, View, SceneDepth, RWColor, RWDepth, RWStencil, RWBlurStencil, bCopyToBlurStencil)
1486 Цикл — for (int32 Index = 0; Index < BlurPasses; Index++)
1488   Вызывает AddSeparableFilterPass<EMeshProjectionFilterType::Blur>(GraphBuilder, GlobalShaderMap, View, SceneDepth, RWColor, RWDepth, RWStencil, RWBlurStencil)
1493 Объявляет — const FScreenPassTextureViewport InputViewport(RWColor.PrimaryTexture);
1494 Объявляет — const FScreenPassTextureViewport OutputViewport(OutputRenderTargetBinding.GetTexture());
1496 Объявляет — FMeshProjectionNormalsOutputPS::FParameters* ScreenPassParameters = GraphBuilder.AllocParameters<FMeshProjectionNormalsOutputPS::FParameters>();
1497 Записывает в ScreenPassParameters->Input значение GetScreenPassTextureViewportParameters(InputViewport)
1498 Записывает в ScreenPassParameters->RWColorIn значение RWColor.PrimaryUAV
1499 Записывает в ScreenPassParameters->RWDepthIn значение RWDepth.PrimaryUAV
1500 Записывает в ScreenPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1502 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
1503 Объявляет — TShaderMapRef<FMeshProjectionNormalsOutputPS> OutputNormalsPS(GlobalShaderMap);
1504 Если (!ScreenPassVS.IsValid() || !OutputNormalsPS.IsValid())
1507   Завершает вызов без значения
1510 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
1512 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::OutputNormals"), ScreenPassParameters, ERDGPassFlags::Raster, [View, ScreenPassVS, OutputNormalsPS, InputViewport, OutputViewport, ScreenPassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, *View, InputViewport, OutputViewport, FScreenPassPipelineState(ScreenPassVS, OutputNormalsPS, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, OutputNormalsPS, OutputNormalsPS.GetPixelShader(), *ScreenPassParameters); }); })
```

<a id="sym-808465"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass::__anon10daf5ba0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1517 · function

```
FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass::__anon10daf5ba0d02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1517–1529

```
1516 Захват лямбды — [View, ScreenPassVS, OutputNormalsPS, InputViewport, OutputViewport, ScreenPassParameters, DefaultBlendState]
1518 Вызывает DrawScreenPass( RHICmdList, *View, InputViewport, OutputViewport, FScreenPassPipelineState(ScreenPassVS, OutputNormalsPS, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, OutputNormalsPS, OutputNormalsPS.GetPixelShader(), *ScreenPassParameters); })
```

<a id="sym-808466"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass::__anon10daf5ba0d02::__anon10daf5ba0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1526 · function

```
FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass::__anon10daf5ba0d02::__anon10daf5ba0e02(FRHICommandList&)
```

Лямбда AST · строки 1526–1528

```
1525 Захват лямбды — [&]
1527 Вызывает SetShaderParameters(RHICmdList, OutputNormalsPS, OutputNormalsPS.GetPixelShader(), *ScreenPassParameters)
```

<a id="sym-808467"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1534 · function

```
void FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FDepthStencilBinding & OutputDepthStencilBinding)
```

AST · строки 1534–1552

```
1539 Объявляет — FMeshProjectionPassParameters* SelectionPassParameters = CreateProjectionPassParameters(GraphBuilder, View, RenderSettings);
1540 Записывает в SelectionPassParameters->RenderTargets.DepthStencil значение OutputDepthStencilBinding
1542 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("MeshProjectionRenderer::SelectionDepth"), SelectionPassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &RenderSettings, this](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); SWITCH_ON_PROJECTION_TYPE(RenderSelection_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings); })
```

<a id="sym-808468"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass::__anon10daf5ba0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1546 · function

```
FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass::__anon10daf5ba0f02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1546–1551

```
1545 Захват лямбды — [View, &RenderSettings, this]
1547 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1548 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1550 Вызывает SWITCH_ON_PROJECTION_TYPE(RenderSelection_RenderThread, RenderSettings.ProjectionType, View, RHICmdList, RenderSettings)
```

<a id="sym-808469"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1554 · function

```
void FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FRDGTexture * SceneColor,FRDGTexture * SceneDepth,FRDGTexture * SelectionDepth)
```

AST · строки 1554–1611

```
1561 Объявляет — const FScreenPassTextureViewport OutputViewport(OutputRenderTargetBinding.GetTexture());
1562 Объявляет — const FScreenPassTextureViewport ColorViewport(SceneColor);
1563 Объявляет — const FScreenPassTextureViewport DepthViewport(SceneDepth);
1565 Объявляет — FRHISamplerState* PointClampSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
1567 Объявляет — FMeshProjectionSelectionOutlinePS::FParameters* ScreenPassParameters = GraphBuilder.AllocParameters<FMeshProjectionSelectionOutlinePS::FParameters>();
1568 Записывает в ScreenPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1569 Записывает в ScreenPassParameters->View значение View->ViewUniformBuffer
1570 Записывает в ScreenPassParameters->Color значение GetScreenPassTextureViewportParameters(ColorViewport)
1571 Записывает в ScreenPassParameters->Depth значение GetScreenPassTextureViewportParameters(DepthViewport)
1572 Записывает в ScreenPassParameters->ColorTexture значение SceneColor
1573 Записывает в ScreenPassParameters->ColorSampler значение PointClampSampler
1574 Записывает в ScreenPassParameters->DepthTexture значение SceneDepth
1575 Записывает в ScreenPassParameters->DepthSampler значение PointClampSampler
1576 Записывает в ScreenPassParameters->EditorPrimitivesDepth значение SelectionDepth
1577 Записывает в ScreenPassParameters->EditorPrimitivesStencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SelectionDepth, PF_X24_G8))
1578 Записывает в ScreenPassParameters->OutlineColor значение FVector3f(View->SelectionOutlineColor)
1579 Записывает в ScreenPassParameters->SelectionHighlightIntensity значение GEngine->SelectionHighlightIntensity
1581 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(View->FeatureLevel);
1583 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
1584 Объявляет — TShaderMapRef<FMeshProjectionSelectionOutlinePS> SelectionOutlinePS(GlobalShaderMap);
1585 Если (!ScreenPassVS.IsValid() || !SelectionOutlinePS.IsValid())
1588   Завершает вызов без значения
1591 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
1593 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::SelectionScreen"), ScreenPassParameters, ERDGPassFlags::Raster, [View, ScreenPassVS, SelectionOutlinePS, OutputViewport, ScreenPassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, *View, OutputViewport, OutputViewport, FScreenPassPipelineState(ScreenPassVS, SelectionOutlinePS, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, SelectionOutlinePS, SelectionOutlinePS.GetPixelShader(), *ScreenPassParameters); }); })
```

<a id="sym-808470"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass::__anon10daf5ba1002

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1598 · function

```
FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass::__anon10daf5ba1002(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1598–1610

```
1597 Захват лямбды — [View, ScreenPassVS, SelectionOutlinePS, OutputViewport, ScreenPassParameters, DefaultBlendState]
1599 Вызывает DrawScreenPass( RHICmdList, *View, OutputViewport, OutputViewport, FScreenPassPipelineState(ScreenPassVS, SelectionOutlinePS, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, SelectionOutlinePS, SelectionOutlinePS.GetPixelShader(), *ScreenPassParameters); })
```

<a id="sym-808471"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass::__anon10daf5ba1002::__anon10daf5ba1102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1607 · function

```
FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass::__anon10daf5ba1002::__anon10daf5ba1102(FRHICommandList&)
```

Лямбда AST · строки 1607–1609

```
1606 Захват лямбды — [&]
1608 Вызывает SetShaderParameters(RHICmdList, SelectionOutlinePS, SelectionOutlinePS.GetPixelShader(), *ScreenPassParameters)
```

<a id="sym-808472"></a>

## FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1614 · function

```
void FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FSimpleElementCollector & ElementCollector)
```

AST · строки 1614–1642

```
1619 Объявляет — FMeshProjectionPassParameters* PassParameters = GraphBuilder.AllocParameters<FMeshProjectionPassParameters>();
1620 Записывает в PassParameters->View значение View->ViewUniformBuffer
1621 Записывает в PassParameters->InstanceCulling значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
1622 Записывает в PassParameters->RenderTargets[0] значение OutputRenderTargetBinding
1624 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::SimpleElements"), PassParameters, ERDGPassFlags::Raster, [this, View, &ElementCollector](FRHICommandListImmediate& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); FMeshPassProcessorRenderState DrawRenderState; DrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthRead_StencilWrite); DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA>::GetRHI()); DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()); ElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, *View, EBlendModeFilter::OpaqueAndMasked, ESceneDepthPriorityGroup::SDPG_World); ElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, *View, EBlendModeFilter::OpaqueAndMasked, ESceneDepthPriorityGroup::SDPG_Foreground); } )
```

<a id="sym-808473"></a>

## FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass::__anon10daf5ba1202

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1629 · function

```
FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass::__anon10daf5ba1202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1629–1640

```
1628 Захват лямбды — [this, View, &ElementCollector]
1630 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
1631 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1633 Объявляет — FMeshPassProcessorRenderState DrawRenderState;
1634 Вызывает DrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthRead_StencilWrite)
1635 Вызывает DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA>::GetRHI())
1636 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
1638 Вызывает ElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, *View, EBlendModeFilter::OpaqueAndMasked, ESceneDepthPriorityGroup::SDPG_World)
1639 Вызывает ElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, *View, EBlendModeFilter::OpaqueAndMasked, ESceneDepthPriorityGroup::SDPG_Foreground)
```

<a id="sym-808474"></a>

## FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1645 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,bool bTranslucencyPass)
```

AST · строки 1645–1692

```
1650 Вызывает DrawDynamicMeshPass(*View, RHICmdList, [View, &RenderSettings, bTranslucencyPass, this](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { TArray<FSceneProxyElement> PrimitiveSceneProxies; GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); }); if (PrimitiveSceneProxies.IsEmpty()) { // Skip if there is nothing to render. return; } FMeshProjectionPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings, bTranslucencyPass); FMeshProjectionPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings, bTranslucencyPass); for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies) { FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy; if (PrimitiveProxy == nullptr || PrimitiveProxy->GetPrimitiveSceneInfo() == nullptr) { continue; } if (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; if (PrimitiveProxyElement.bApplyProjection) { ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } else { LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } } } })
```

<a id="sym-808475"></a>

## FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread::__anon10daf5ba1302

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1651 · function

```
FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread::__anon10daf5ba1302(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1651–1691

```
1650 Захват лямбды — [View, &RenderSettings, bTranslucencyPass, this]
1652 Объявляет — TArray<FSceneProxyElement> PrimitiveSceneProxies;
1653 Вызывает GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); })
1658 Если (PrimitiveSceneProxies.IsEmpty())
1661   Завершает вызов без значения
1664 Объявляет — FMeshProjectionPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings, bTranslucencyPass);
1665 Объявляет — FMeshProjectionPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings, bTranslucencyPass);
1667 Перебор — for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies)
1669   Объявляет — FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy;
1670   Если (PrimitiveProxy == nullptr || PrimitiveProxy->GetPrimitiveSceneInfo() == nullptr)
1672     Переходит к следующей итерации — continue;
1675   Если (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1))
1677     Вызывает MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
1679     Объявляет — const uint64 BatchElementMask = ~0ull;
1681     Если (PrimitiveProxyElement.bApplyProjection)
1683       Вызывает ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
1685     Иначе
1687       Вызывает LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
```

<a id="sym-808476"></a>

## FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread::__anon10daf5ba1302::__anon10daf5ba1402

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1654 · function

```
FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread::__anon10daf5ba1302::__anon10daf5ba1402(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 1654–1656

```
1653 Захват лямбды — [View]
1655 Возвращает UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View)
```

<a id="sym-808477"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1695 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 1695–1736

```
1699 Вызывает DrawDynamicMeshPass(*View, RHICmdList, [View, &RenderSettings, this](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { TArray<FSceneProxyElement> PrimitiveSceneProxies; GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); }); if (PrimitiveSceneProxies.IsEmpty()) { // Skip if there is nothing to render. return; } FMeshProjectionHitProxyPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); FMeshProjectionHitProxyPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies) { FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy; if (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; if (PrimitiveProxyElement.bApplyProjection) { ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } else { LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } } } })
```

<a id="sym-808478"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread::__anon10daf5ba1502

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1700 · function

```
FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread::__anon10daf5ba1502(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1700–1735

```
1699 Захват лямбды — [View, &RenderSettings, this]
1701 Объявляет — TArray<FSceneProxyElement> PrimitiveSceneProxies;
1702 Вызывает GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); })
1707 Если (PrimitiveSceneProxies.IsEmpty())
1710   Завершает вызов без значения
1713 Объявляет — FMeshProjectionHitProxyPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1714 Объявляет — FMeshProjectionHitProxyPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1716 Перебор — for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies)
1718   Объявляет — FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy;
1719   Если (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1))
1721     Вызывает MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
1723     Объявляет — const uint64 BatchElementMask = ~0ull;
1725     Если (PrimitiveProxyElement.bApplyProjection)
1727       Вызывает ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
1729     Иначе
1731       Вызывает LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
```

<a id="sym-808479"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread::__anon10daf5ba1502::__anon10daf5ba1602

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1703 · function

```
FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread::__anon10daf5ba1502::__anon10daf5ba1602(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 1703–1705

```
1702 Захват лямбды — [View]
1704 Возвращает UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View)
```

<a id="sym-808480"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1739 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 1739–1785

```
1743 Вызывает DrawDynamicMeshPass(*View, RHICmdList, [View, &RenderSettings, this](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { TArray<FSceneProxyElement> PrimitiveSceneProxies; GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); }); if (PrimitiveSceneProxies.IsEmpty()) { // Skip if there is nothing to render. return; } FMeshProjectionPassProcessor<ProjectionType, EDisplayClusterMeshProjectionOutput::Normals> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); ProjectionMeshProcessor.SetStencilValue(1); ProjectionMeshProcessor.SetIgnoreTranslucency(true); FMeshProjectionPassProcessor<EDisplayClusterMeshProjectionType::Linear, EDisplayClusterMeshProjectionOutput::Normals> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); LinearMeshProcessor.SetStencilValue(1); LinearMeshProcessor.SetIgnoreTranslucency(true); for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies) { FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy; if (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; if (PrimitiveProxyElement.bApplyProjection) { ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } else { LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } } } })
```

<a id="sym-808481"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread::__anon10daf5ba1702

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1744 · function

```
FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread::__anon10daf5ba1702(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1744–1784

```
1743 Захват лямбды — [View, &RenderSettings, this]
1745 Объявляет — TArray<FSceneProxyElement> PrimitiveSceneProxies;
1746 Вызывает GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { return UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View); })
1751 Если (PrimitiveSceneProxies.IsEmpty())
1754   Завершает вызов без значения
1757 Объявляет — FMeshProjectionPassProcessor<ProjectionType, EDisplayClusterMeshProjectionOutput::Normals> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1758 Вызывает ProjectionMeshProcessor.SetStencilValue(1)
1759 Вызывает ProjectionMeshProcessor.SetIgnoreTranslucency(true)
1761 Объявляет — FMeshProjectionPassProcessor<EDisplayClusterMeshProjectionType::Linear, EDisplayClusterMeshProjectionOutput::Normals> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1762 Вызывает LinearMeshProcessor.SetStencilValue(1)
1763 Вызывает LinearMeshProcessor.SetIgnoreTranslucency(true)
1765 Перебор — for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies)
1767   Объявляет — FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy;
1768   Если (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1))
1770     Вызывает MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
1772     Объявляет — const uint64 BatchElementMask = ~0ull;
1774     Если (PrimitiveProxyElement.bApplyProjection)
1776       Вызывает ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
1778     Иначе
1780       Вызывает LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
```

<a id="sym-808482"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread::__anon10daf5ba1702::__anon10daf5ba1802

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1747 · function

```
FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread::__anon10daf5ba1702::__anon10daf5ba1802(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 1747–1749

```
1746 Захват лямбды — [View]
1748 Возвращает UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View)
```

<a id="sym-808483"></a>

## FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1789 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 1789–1835

```
1793 Вызывает DrawDynamicMeshPass(*View, RHICmdList, [View, &RenderSettings, this](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { TArray<FSceneProxyElement> PrimitiveSceneProxies; GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { if (!UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View)) { return false; } return InPrimitiveComponent->SceneProxy->IsSelected(); }); if (PrimitiveSceneProxies.IsEmpty()) { // Skip if there is nothing to render. return; } FMeshProjectionSelectionPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); FMeshProjectionSelectionPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings); for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies) { FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy; if (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; if (PrimitiveProxyElement.bApplyProjection) { ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } else { LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy); } } } })
```

<a id="sym-808484"></a>

## FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread::__anon10daf5ba1902

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1794 · function

```
FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread::__anon10daf5ba1902(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1794–1834

```
1793 Захват лямбды — [View, &RenderSettings, this]
1795 Объявляет — TArray<FSceneProxyElement> PrimitiveSceneProxies;
1796 Вызывает GetSceneProxies(PrimitiveSceneProxies, RenderSettings, [View](const UPrimitiveComponent* InPrimitiveComponent) { if (!UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View)) { return false; } return InPrimitiveComponent->SceneProxy->IsSelected(); })
1806 Если (PrimitiveSceneProxies.IsEmpty())
1809   Завершает вызов без значения
1812 Объявляет — FMeshProjectionSelectionPassProcessor<ProjectionType> ProjectionMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1813 Объявляет — FMeshProjectionSelectionPassProcessor<EDisplayClusterMeshProjectionType::Linear> LinearMeshProcessor(nullptr, View, DynamicMeshPassContext, RenderSettings);
1815 Перебор — for (const FSceneProxyElement& PrimitiveProxyElement : PrimitiveSceneProxies)
1817   Объявляет — FPrimitiveSceneProxy* PrimitiveProxy = PrimitiveProxyElement.PrimitiveSceneProxy;
1818   Если (const FMeshBatch* MeshBatch = PrimitiveProxy->GetPrimitiveSceneInfo()->GetMeshBatch(PrimitiveProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1))
1820     Вызывает MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
1822     Объявляет — const uint64 BatchElementMask = ~0ull;
1824     Если (PrimitiveProxyElement.bApplyProjection)
1826       Вызывает ProjectionMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
1828     Иначе
1830       Вызывает LinearMeshProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, PrimitiveProxy)
```

<a id="sym-808485"></a>

## FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread::__anon10daf5ba1902::__anon10daf5ba1a02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1797 · function

```
FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread::__anon10daf5ba1902::__anon10daf5ba1a02(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 1797–1804

```
1796 Захват лямбды — [View]
1798 Если (!UE::DisplayClusterMeshProjectionRenderer::ShouldRenderPrimitiveComponentForView(InPrimitiveComponent, View))
1800   Возвращает false
1803 Возвращает InPrimitiveComponent->SceneProxy->IsSelected()
```

<a id="sym-808486"></a>

## FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1838 · function

```
bool FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected(const UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 1838–1846

```
1840 Если (ActorSelectedDelegate.IsBound())
1842   Возвращает ActorSelectedDelegate.Execute(InPrimitiveComponent->GetOwner())
1845 Возвращает false
```

<a id="sym-808487"></a>

## FDisplayClusterMeshProjectionRenderer::GetSceneProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1848 · function

```
void FDisplayClusterMeshProjectionRenderer::GetSceneProxies(TArray<FSceneProxyElement> & OutSceneProxyElements,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const TFunctionRef<bool (const UPrimitiveComponent *)> PrimitiveFilter)
```

AST · строки 1848–1866

```
1852 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponent : PrimitiveComponents)
1854   Если (PrimitiveComponent.IsValid() && PrimitiveComponent->SceneProxy && !PrimitiveComponent->bVisibleInSceneCaptureOnly)
1856     Если (PrimitiveFilter(PrimitiveComponent.Get()) && RenderSettings.PrimitiveFilter.ShouldRenderPrimitive(PrimitiveComponent.Get()))
1858       Объявляет — FSceneProxyElement SceneProxyElement;
1859       Записывает в SceneProxyElement.PrimitiveSceneProxy значение PrimitiveComponent->SceneProxy
1860       Записывает в SceneProxyElement.bApplyProjection значение RenderSettings.PrimitiveFilter.ShouldApplyProjection(PrimitiveComponent.Get())
1862       Вызывает OutSceneProxyElements.Add(SceneProxyElement)
```

<a id="sym-808488"></a>

## FDisplayClusterMeshProjectionRenderer::RenderScenes

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1868 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderScenes(FCanvas * Canvas,const TArray<FSceneInterface * > & InScenes,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

AST · строки 1868–1955

```
1870 Вызывает Canvas->Flush_GameThread()
1874 Объявляет — FRenderTarget* RenderTarget = Canvas->GetRenderTarget();
1875 Объявляет — const bool bIsHitTesting = Canvas->IsHitTesting();
1876 Объявляет — FHitProxyConsumer* HitProxyConsumer = Canvas->GetHitProxyConsumer();
1878 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
1880 Вызывает ENQUEUE_RENDER_COMMAND(FDrawProjectedMeshes)( [RenderTarget, Scenes = MoveTempIfPossible(InScenes), RenderSettings, bIsHitTesting, HitProxyConsumer, this](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); TArray<TSharedRef<FSceneViewFamilyContext>> ViewFamilies; TArray<TSharedRef<FScenePrimitiveRenderingContextScopeHelper>> ScopeHelpers; TArray<const FSceneView*> SceneViews; if (Scenes.Num() > 0) { // Initial fix to a crash due to the GraphBuilder's FRDGBlackboard getting two instances of the same struct types.
				// Only the first scene (PreviewWorld->Scene) will be rendered, which implies that the light cards / stage actors 
				// won't be visible outside the stage meshes. This code might need to be updated to that composites. FSceneInterface* Scene = Scenes[0]; ViewFamilies.Add( MakeShared<FSceneViewFamilyContext>(FSceneViewFamily::ConstructionValues( RenderTarget, Scene, RenderSettings.EngineShowFlags) .SetTime(FGameTime::GetTimeSinceAppStart())) ); FSceneViewFamilyContext& ViewFamily = ViewFamilies.Last().Get(); if (Scene) { Scene->IncrementFrameNumber(); ViewFamily.FrameNumber = Scene->GetFrameNumber(); } else { ViewFamily.FrameNumber = GFrameNumber; } ViewFamily.EngineShowFlags.SetHitProxies(bIsHitTesting); ScopeHelpers.Add(MakeShared<FScenePrimitiveRenderingContextScopeHelper>(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily))); FSceneViewInitOptions NewInitOptions(RenderSettings.ViewInitOptions); NewInitOptions.ViewFamily = &ViewFamily; GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &NewInitOptions); SceneViews.Add(ViewFamily.Views[0]); } FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("ViewRenderTarget"))); FRenderTargetBinding OutputRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad); FMeshProjectionElementCollector ElementCollector(HitProxyConsumer); switch (RenderSettings.RenderType) { case EDisplayClusterMeshProjectionOutput::Color: if (ViewFamilies[0]->EngineShowFlags.HitProxies) { RenderHitProxyOutput(GraphBuilder, SceneViews[0], RenderSettings, OutputRenderTargetBinding, HitProxyConsumer); } else { RenderColorOutputs(GraphBuilder, SceneViews, RenderSettings, OutputRenderTargetBinding); } if (RenderSimpleElementsDelegate.IsBound()) { RenderSimpleElementsDelegate.Execute(SceneViews[0], &ElementCollector); AddSimpleElementPass(GraphBuilder, SceneViews[0], OutputRenderTargetBinding, ElementCollector); } break; case EDisplayClusterMeshProjectionOutput::Normals: RenderNormalsOutput(GraphBuilder, SceneViews[0], RenderSettings, OutputRenderTargetBinding); break; } GraphBuilder.Execute(); })
```

<a id="sym-808489"></a>

## FDisplayClusterMeshProjectionRenderer::RenderScenes::__anon10daf5ba1b02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1882 · function

```
FDisplayClusterMeshProjectionRenderer::RenderScenes::__anon10daf5ba1b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1882–1954

```
1881 Захват лямбды — [RenderTarget, Scenes = MoveTempIfPossible(InScenes), RenderSettings, bIsHitTesting, HitProxyConsumer, this]
1883 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
1885 Объявляет — TArray<TSharedRef<FSceneViewFamilyContext>> ViewFamilies;
1886 Объявляет — TArray<TSharedRef<FScenePrimitiveRenderingContextScopeHelper>> ScopeHelpers;
1887 Объявляет — TArray<const FSceneView*> SceneViews;
1888 Если (Scenes.Num() > 0)
1893   Объявляет — FSceneInterface* Scene = Scenes[0];
1894   Вызывает ViewFamilies.Add( MakeShared<FSceneViewFamilyContext>(FSceneViewFamily::ConstructionValues( RenderTarget, Scene, RenderSettings.EngineShowFlags) .SetTime(FGameTime::GetTimeSinceAppStart())) )
1902   Объявляет — FSceneViewFamilyContext& ViewFamily = ViewFamilies.Last().Get();
1904   Если (Scene)
1906     Вызывает Scene->IncrementFrameNumber()
1907     Записывает в ViewFamily.FrameNumber значение Scene->GetFrameNumber()
1909   Иначе
1911     Записывает в ViewFamily.FrameNumber значение GFrameNumber
1914   Вызывает ViewFamily.EngineShowFlags.SetHitProxies(bIsHitTesting)
1916   Вызывает ScopeHelpers.Add(MakeShared<FScenePrimitiveRenderingContextScopeHelper>(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily)))
1918   Объявляет — FSceneViewInitOptions NewInitOptions(RenderSettings.ViewInitOptions);
1919   Записывает в NewInitOptions.ViewFamily значение &ViewFamily
1921   Вызывает GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &NewInitOptions)
1922   Вызывает SceneViews.Add(ViewFamily.Views[0])
1925 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTarget->GetRenderTargetTexture(), TEXT("ViewRenderTarget")));
1926 Объявляет — FRenderTargetBinding OutputRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ELoad);
1927 Объявляет — FMeshProjectionElementCollector ElementCollector(HitProxyConsumer);
1929 Выбор ветви — switch (RenderSettings.RenderType)
1931   Ветка EDisplayClusterMeshProjectionOutput::Color
1932     Если (ViewFamilies[0]->EngineShowFlags.HitProxies)
1934       Вызывает RenderHitProxyOutput(GraphBuilder, SceneViews[0], RenderSettings, OutputRenderTargetBinding, HitProxyConsumer)
1936     Иначе
1938       Вызывает RenderColorOutputs(GraphBuilder, SceneViews, RenderSettings, OutputRenderTargetBinding)
1941     Если (RenderSimpleElementsDelegate.IsBound())
1943       Вызывает RenderSimpleElementsDelegate.Execute(SceneViews[0], &ElementCollector)
1944       Вызывает AddSimpleElementPass(GraphBuilder, SceneViews[0], OutputRenderTargetBinding, ElementCollector)
1946     Выходит из ближайшего цикла или switch — break;
1948   Ветка EDisplayClusterMeshProjectionOutput::Normals
1949     Вызывает RenderNormalsOutput(GraphBuilder, SceneViews[0], RenderSettings, OutputRenderTargetBinding)
1950     Выходит из ближайшего цикла или switch — break;
1953 Вызывает GraphBuilder.Execute()
```

<a id="sym-808490"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutputs

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 1957 · function

```
void FDisplayClusterMeshProjectionRenderer::RenderColorOutputs(FRDGBuilder & GraphBuilder,const TArray<const FSceneView * > & Views,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

AST с фрагментами · строки 1957–2040

```
1962 Объявляет — FRDGTextureRef ColorTexture = GraphBuilder.CreateTexture(OutputRenderTargetBinding.GetTexture()->Desc, TEXT("DisplayClusterMeshProjection.ColorTexture"));
1964 Объявляет — const FRDGTextureDesc DepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1965 Объявляет — FRDGTextureRef DepthTexture = GraphBuilder.CreateTexture(DepthDesc, TEXT("DisplayClusterMeshProjection.DepthTexture"));
1967 Объявляет — FRenderTargetBinding ColorRenderTargetBinding(ColorTexture, ERenderTargetLoadAction::EClear);
1968 Объявляет — FDepthStencilBinding DepthStencilBinding(DepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1970 Перебор — for (const FSceneView* ViewIt : Views)
1972   Вызывает AddBaseRenderPass(GraphBuilder, ViewIt, RenderSettings, ColorRenderTargetBinding, DepthStencilBinding)
1974   Вызывает ColorRenderTargetBinding.SetLoadAction(ERenderTargetLoadAction::ELoad)
1975   Вызывает DepthStencilBinding.SetDepthLoadAction(ERenderTargetLoadAction::ELoad)
1978 Перебор — for (const FSceneView* ViewIt : Views)
1980   Вызывает AddTranslucencyRenderPass(GraphBuilder, ViewIt, RenderSettings, ColorRenderTargetBinding, DepthStencilBinding)
1983 Ветка препроцессора — #if WITH_EDITOR
1984   Если (RenderSettings.EngineShowFlags.SelectionOutline)
1986     Объявляет — const FRDGTextureDesc SelectionDepthDesc = FRDGTextureDesc::Create2D(OutputRenderTargetBinding.GetTexture()->Desc.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource);
1987     Объявляет — FRDGTextureRef SelectionDepthTexture = GraphBuilder.CreateTexture(SelectionDepthDesc, TEXT("DisplayClusterMeshProjection.SelectionDepthTexture"));
1988     Объявляет — FDepthStencilBinding SelectionDepthStencilBinding(SelectionDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthWrite_StencilWrite);
1990     Перебор — for (const FSceneView* ViewIt : Views)
1992       Вызывает AddSelectionDepthRenderPass(GraphBuilder, ViewIt, RenderSettings, SelectionDepthStencilBinding)
1995     Перебор — for (const FSceneView* ViewIt : Views)
1997       Вызывает AddSelectionOutlineScreenPass(GraphBuilder, ViewIt, OutputRenderTargetBinding, ColorTexture, DepthTexture, SelectionDepthTexture)
2000   Фрагмент с неоднозначным синтаксисом — else
2004 Объявляет — FCopyRectPS::FParameters* ScreenPassParameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
2005 Записывает в ScreenPassParameters->InputTexture значение ColorTexture
2006 Записывает в ScreenPassParameters->InputSampler значение TStaticSamplerState<>::GetRHI()
2007 Записывает в ScreenPassParameters->RenderTargets[0] значение OutputRenderTargetBinding
2009 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(Views[0]->FeatureLevel);
2010 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
2011 Объявляет — TShaderMapRef<FCopyRectPS> CopyPixelShader(GlobalShaderMap);
2012 Если (!ScreenPassVS.IsValid() || !CopyPixelShader.IsValid())
2015   Завершает вызов без значения
2018 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
2019 Объявляет — const FScreenPassTextureViewport RegionViewport(OutputRenderTargetBinding.GetTexture());
2021 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MeshProjectionRenderer::CopyColorTexture"), ScreenPassParameters, ERDGPassFlags::Raster, [View = Views[0], ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); }); })
```

<a id="sym-808491"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutputs::__anon10daf5ba1c02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 2026 · function

```
FDisplayClusterMeshProjectionRenderer::RenderColorOutputs::__anon10daf5ba1c02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2026–2038

```
2025 Захват лямбды — [View = Views[0], ScreenPassVS, CopyPixelShader, RegionViewport, ScreenPassParameters, DefaultBlendState]
2027 Вызывает DrawScreenPass( RHICmdList, *View, RegionViewport, RegionViewport, FScreenPassPipelineState(ScreenPassVS, CopyPixelShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters); })
```

<a id="sym-808492"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutputs::__anon10daf5ba1c02::__anon10daf5ba1d02

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Private/DisplayClusterMeshProjectionRenderer.cpp, строка 2035 · function

```
FDisplayClusterMeshProjectionRenderer::RenderColorOutputs::__anon10daf5ba1c02::__anon10daf5ba1d02(FRHICommandList&)
```

Лямбда AST · строки 2035–2037

```
2034 Захват лямбды — [&]
2036 Вызывает SetShaderParameters(RHICmdList, CopyPixelShader, CopyPixelShader.GetPixelShader(), *ScreenPassParameters)
```

<a id="sym-808493"></a>

## FDisplayClusterMeshProjectionPrimitiveFilter::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 47 · prototype

```
FDisplayClusterMeshProjectionPrimitiveFilter::DECLARE_DELEGATE_RetVal_OneParam(bool,FPrimitiveFilter,const UPrimitiveComponent *)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPrimitiveFilter,const UPrimitiveComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-808494"></a>

## FDisplayClusterMeshProjectionPrimitiveFilter::ShouldRenderPrimitive

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 57 · prototype

```
bool FDisplayClusterMeshProjectionPrimitiveFilter::ShouldRenderPrimitive(const UPrimitiveComponent * InPrimitiveComponent) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808429)

Комментарий исходника

```
Gets whether a primitive component should be filtered out of the render pass or not
```

<a id="sym-808495"></a>

## FDisplayClusterMeshProjectionPrimitiveFilter::ShouldApplyProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 60 · prototype

```
bool FDisplayClusterMeshProjectionPrimitiveFilter::ShouldApplyProjection(const UPrimitiveComponent * InPrimitiveComponent) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808430)

Комментарий исходника

```
Gets whether a primitive component should be rendered using the current projection type or not
```

<a id="sym-808496"></a>

## FDisplayClusterMeshProjectionTransform::FDisplayClusterMeshProjectionTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 114 · function

```
FDisplayClusterMeshProjectionTransform::FDisplayClusterMeshProjectionTransform()
```

AST · строки 114–116

```
115 Инициализирует — : FDisplayClusterMeshProjectionTransform(EDisplayClusterMeshProjectionType::Linear, FMatrix::Identity)
116 Пустое тело функции.
```

<a id="sym-808497"></a>

## FDisplayClusterMeshProjectionTransform::FDisplayClusterMeshProjectionTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 118 · function

```
FDisplayClusterMeshProjectionTransform::FDisplayClusterMeshProjectionTransform(EDisplayClusterMeshProjectionType InProjection,const FMatrix & InViewMatrix)
```

AST · строки 118–122

```
119 Инициализирует — : Projection(InProjection) , ViewMatrix(InViewMatrix) , InvViewMatrix(InViewMatrix.Inverse())
122 Пустое тело функции.
```

<a id="sym-808498"></a>

## FDisplayClusterMeshProjectionTransform::ProjectPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 124 · prototype

```
FVector FDisplayClusterMeshProjectionTransform::ProjectPosition(const FVector & WorldPosition) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808431)

<a id="sym-808499"></a>

## FDisplayClusterMeshProjectionTransform::UnprojectPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 125 · prototype

```
FVector FDisplayClusterMeshProjectionTransform::UnprojectPosition(const FVector & ProjectedPosition) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808432)

<a id="sym-808500"></a>

## FDisplayClusterMeshProjectionRenderer::~FDisplayClusterMeshProjectionRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 138 · prototype

```
FDisplayClusterMeshProjectionRenderer::~FDisplayClusterMeshProjectionRenderer()
```

[Разбор связанной реализации](symbols-0809.md#sym-808433)

Комментарий исходника

```
Clean up any references to the renderer.
```

<a id="sym-808501"></a>

## FDisplayClusterMeshProjectionRenderer::ProjectViewPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 141 · prototype

```
FVector FDisplayClusterMeshProjectionRenderer::ProjectViewPosition(const FVector & ViewPosition,EDisplayClusterMeshProjectionType ProjectionType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808434)

Комментарий исходника

```
Projects a position in view coordinates into the projected view space of the specified projection type
```

<a id="sym-808502"></a>

## FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 144 · prototype

```
FVector FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition(const FVector & ProjectedViewPosition,EDisplayClusterMeshProjectionType ProjectionType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808435)

Комментарий исходника

```
Projects a position in the projected view space of the specified projection type to ordinary view coordinates
```

<a id="sym-808503"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 147 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808436)

Комментарий исходника

```
Adds an actor's primitive components to the list of primitives to render
```

<a id="sym-808504"></a>

## FDisplayClusterMeshProjectionRenderer::AddActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 150 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddActor(AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter)
```

[Разбор связанной реализации](symbols-0809.md#sym-808438)

Комментарий исходника

```
Adds an actor's primitive components to the list of primitives to render, filtering which primitive components get rendered using the specified callback
```

<a id="sym-808505"></a>

## FDisplayClusterMeshProjectionRenderer::RemoveActor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 153 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RemoveActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0809.md#sym-808440)

Комментарий исходника

```
Removes an actor's primitive components from the list of primitives to render
```

<a id="sym-808506"></a>

## FDisplayClusterMeshProjectionRenderer::ClearScene

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 156 · prototype

```
void FDisplayClusterMeshProjectionRenderer::ClearScene()
```

[Разбор связанной реализации](symbols-0809.md#sym-808442)

Комментарий исходника

```
Clears the list of primitives to render
```

<a id="sym-808507"></a>

## FDisplayClusterMeshProjectionRenderer::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 161 · prototype

```
void FDisplayClusterMeshProjectionRenderer::Render(FCanvas * Canvas,FSceneInterface * Scene,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808443)

Комментарий исходника

```
Renders its list of primitive components to the specified canvas using the desired projection type. Can be called from either the game thread or the rendering thread.
```

<a id="sym-808508"></a>

## FDisplayClusterMeshProjectionRenderer::RenderScenes

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 167 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderScenes(FCanvas * Canvas,const TArray<FSceneInterface * > & Scenes,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808488)

Комментарий исходника

```
Renders its list of primitive components to the specified canvas using the desired projection type. Can be called from either the game thread or the rendering thread.
Render scene by scene
```

<a id="sym-808509"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 171 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderColorOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808445)

Комментарий исходника

```
Constructs the necessary render passes for the default output of the rendered primitives
```

<a id="sym-808510"></a>

## FDisplayClusterMeshProjectionRenderer::RenderColorOutputs

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 177 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderColorOutputs(FRDGBuilder & GraphBuilder,const TArray<const FSceneView * > & Views,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808490)

Комментарий исходника

```
Constructs the necessary render passes for the default output of the rendered primitives
```

<a id="sym-808511"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 183 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderHitProxyOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FHitProxyConsumer * HitProxyConsumer)
```

[Разбор связанной реализации](symbols-0809.md#sym-808448)

Комментарий исходника

```
Constructs the necessary render passes for the hit proxy output of the rendered primitives
```

<a id="sym-808512"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormalsOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 190 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderNormalsOutput(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808451)

Комментарий исходника

```
Constructs the necessary render passes for the normals/depth output of the rendered primitives
```

<a id="sym-808513"></a>

## FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 196 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddBaseRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808452)

Комментарий исходника

```
Adds a pass to perform the base render for the mesh projection.
```

<a id="sym-808514"></a>

## FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 203 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddTranslucencyRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808454)

Комментарий исходника

```
Adds a pass to perform the translucency render for the mesh projection.
```

<a id="sym-808515"></a>

## FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 210 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddHitProxyRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808456)

Комментарий исходника

```
Adds a pass to perform the hit proxy render for the mesh projection
```

<a id="sym-808516"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 217 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddNormalsRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FRenderTargetBinding & OutputRenderTargetBinding,FDepthStencilBinding & OutputDepthStencilBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808458)

Комментарий исходника

```
Adds a pass to perform a render of the primitives' normals for the mesh projection
```

<a id="sym-808517"></a>

## FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 225 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddNormalsFilterPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FRDGTexture * SceneColor,FRDGTexture * SceneDepth,const FMatrix44f & NormalCorrectionMatrix)
```

[Разбор связанной реализации](symbols-0809.md#sym-808464)

Комментарий исходника

```
Adds a pass to filter the output normal map for the mesh projection, dilating and blurring it
to obtain a continuous normal map from primitives into empty space
```

<a id="sym-808518"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 234 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddSelectionDepthRenderPass(FRDGBuilder & GraphBuilder,const FSceneView * View,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FDepthStencilBinding & OutputDepthStencilBinding)
```

[Разбор связанной реализации](symbols-0809.md#sym-808467)

Комментарий исходника

```
Adds a pass to perform the depth render for any selected primitives for the mesh projection
```

<a id="sym-808519"></a>

## FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 240 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddSelectionOutlineScreenPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FRDGTexture * SceneColor,FRDGTexture * SceneDepth,FRDGTexture * SelectionDepth)
```

[Разбор связанной реализации](symbols-0809.md#sym-808469)

Комментарий исходника

```
Adds a pass to perform the post process selection outline for the mesh projection
```

<a id="sym-808520"></a>

## FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 249 · prototype

```
void FDisplayClusterMeshProjectionRenderer::AddSimpleElementPass(FRDGBuilder & GraphBuilder,const FSceneView * View,FRenderTargetBinding & OutputRenderTargetBinding,FSimpleElementCollector & ElementCollector)
```

[Разбор связанной реализации](symbols-0809.md#sym-808472)

Комментарий исходника

```
Adds a pass that renders any elements added to the PDI through the renderer's RenderSimpleElements callback
```

<a id="sym-808521"></a>

## FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 256 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderPrimitives_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,bool bTranslucencyPass)
```

[Разбор связанной реализации](symbols-0809.md#sym-808474)

Комментарий исходника

```
Renders the list of primitive components using the appropriate mesh pass processor given by the template parameter
```

<a id="sym-808522"></a>

## FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 263 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderHitProxies_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808477)

Комментарий исходника

```
Renders the hit proxies of the list of primitive components using the appropriate mesh pass processor given by the template parameter
```

<a id="sym-808523"></a>

## FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 269 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderNormals_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808480)

Комментарий исходника

```
Renders the normals of the list of primitive components using the appropriate mesh pass processor given by the template parameter
```

<a id="sym-808524"></a>

## FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 276 · prototype

```
void FDisplayClusterMeshProjectionRenderer::RenderSelection_RenderThread(const FSceneView * View,FRHICommandList & RHICmdList,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808483)

Комментарий исходника

```
Renders the list of primitive components using the appropriate mesh pass processor given by the template parameter
```

<a id="sym-808525"></a>

## FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 283 · prototype

```
bool FDisplayClusterMeshProjectionRenderer::IsPrimitiveComponentSelected(const UPrimitiveComponent * InPrimitiveComponent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808486)

Комментарий исходника

```
Callback used to determine if a primitive component should be rendered with a selection outline
```

<a id="sym-808526"></a>

## FDisplayClusterMeshProjectionRenderer::__anon73b675430102

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 295 · function

```
FDisplayClusterMeshProjectionRenderer::__anon73b675430102(const UPrimitiveComponent*)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает true
```

<a id="sym-808527"></a>

## FDisplayClusterMeshProjectionRenderer::GetSceneProxies

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 293 · prototype

```
void FDisplayClusterMeshProjectionRenderer::GetSceneProxies(TArray<FSceneProxyElement> & OutSceneProxyElements,const FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const TFunctionRef<bool (const UPrimitiveComponent *)> PrimitiveFilter=[](const UPrimitiveComponent *){})
```

[Разбор связанной реализации](symbols-0809.md#sym-808487)

Комментарий исходника

```
Collects all valid scene proxies to be rendered from the scene's primitive componets
```

<a id="sym-808528"></a>

## FDisplayClusterMeshProjectionRenderer::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 299 · prototype

```
FDisplayClusterMeshProjectionRenderer::DECLARE_DELEGATE_RetVal_OneParam(bool,FSelection,const AActor *)
```

Явное объявление · строки 299–299

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSelection,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-808529"></a>

## FDisplayClusterMeshProjectionRenderer::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/DisplayClusterMeshProjectionRenderer.h, строка 303 · prototype

```
FDisplayClusterMeshProjectionRenderer::DECLARE_DELEGATE_TwoParams(FSimpleElementPass,const FSceneView *,FPrimitiveDrawInterface *)
```

Явное объявление · строки 303–303

```
Объявляет одноадресный делегат. Аргументы объявления — (FSimpleElementPass,const FSceneView *,FPrimitiveDrawInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-808530"></a>

## IDisplayClusterLightCardEditorShaders::~IDisplayClusterLightCardEditorShaders

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/IDisplayClusterLightCardEditorShaders.h, строка 18 · prototype

```
IDisplayClusterLightCardEditorShaders::~IDisplayClusterLightCardEditorShaders()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808531"></a>

## IDisplayClusterLightCardEditorShaders::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/IDisplayClusterLightCardEditorShaders.h, строка 26 · function

```
IDisplayClusterLightCardEditorShaders & IDisplayClusterLightCardEditorShaders::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterLightCardEditorShaders>(ModuleName)
```

<a id="sym-808532"></a>

## IDisplayClusterLightCardEditorShaders::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/Public/IDisplayClusterLightCardEditorShaders.h, строка 36 · function

```
bool IDisplayClusterLightCardEditorShaders::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-808533"></a>

## FDisplayClusterMediaCaptureBase::FDisplayClusterMediaCaptureBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 28 · function

```
FDisplayClusterMediaCaptureBase::FDisplayClusterMediaCaptureBase(const FString & InMediaId,const FString & InClusterNodeId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * InSyncPolicy)
```

AST · строки 28–48

```
34 Инициализирует — : FDisplayClusterMediaBase(InMediaId, InClusterNodeId) , SyncPolicy(InSyncPolicy)
37 Вызывает checkSlow(InMediaOutput)
42 Записывает в CustomResolution значение InMediaOutput->GetRequestedSize()
44 Записывает в MediaOutput значение DuplicateObject(InMediaOutput, GetTransientPackage())
45 Вызывает checkSlow(MediaOutput)
47 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTick().AddRaw(this, &FDisplayClusterMediaCaptureBase::OnPostClusterTick)
```

<a id="sym-808534"></a>

## FDisplayClusterMediaCaptureBase::~FDisplayClusterMediaCaptureBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 51 · function

```
FDisplayClusterMediaCaptureBase::~FDisplayClusterMediaCaptureBase()
```

AST · строки 51–54

```
53 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTick().RemoveAll(this)
```

<a id="sym-808535"></a>

## FDisplayClusterMediaCaptureBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 56 · function

```
void FDisplayClusterMediaCaptureBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 56–72

```
58 Если (MediaOutput)
60   Вызывает Collector.AddReferencedObject(MediaOutput)
63 Если (MediaCapture)
65   Вызывает Collector.AddReferencedObject(MediaCapture)
68 Если (SyncPolicy)
70   Вызывает Collector.AddReferencedObject(SyncPolicy)
```

<a id="sym-808536"></a>

## FDisplayClusterMediaCaptureBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 74 · function

```
bool FDisplayClusterMediaCaptureBase::StartCapture()
```

AST · строки 74–121

```
76 Если (MediaOutput && !MediaCapture)
78   Записывает в MediaCapture значение MediaOutput->CreateMediaCapture()
79   Если (IsValid(MediaCapture))
81     Вызывает MediaCapture->SetMediaOutput(MediaOutput)
84     Если (IsValid(SyncPolicy))
86       Записывает в SyncPolicyHandler значение SyncPolicy->GetHandler()
87       Если (SyncPolicyHandler)
89         Если (SyncPolicyHandler->IsCaptureTypeSupported(MediaCapture))
91           Если (SyncPolicyHandler->StartSynchronization(MediaCapture, GetMediaId()))
93             Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "MediaCapture '%ls' started synchronization type '%ls'.", *GetMediaId(), *SyncPolicy->GetName())
95           Иначе
97             Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls': couldn't start synchronization.", *GetMediaId())
100         Иначе
102           Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls' is not compatible with media SyncPolicy '%ls'.", *GetMediaId(), *SyncPolicy->GetName())
105       Иначе
107         Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "Could not create media sync policy handler from '%ls'.", *SyncPolicy->GetName())
111     Записывает в bWasCaptureStarted значение StartMediaCapture()
112     Возвращает bWasCaptureStarted
114   Иначе
116     Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "Failed to create MediaCapture '%ls' from MediaOutput", *GetMediaId())
120 Возвращает false
```

<a id="sym-808537"></a>

## FDisplayClusterMediaCaptureBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 123 · function

```
void FDisplayClusterMediaCaptureBase::StopCapture()
```

AST · строки 123–138

```
126 Если (SyncPolicyHandler)
128   Вызывает SyncPolicyHandler->StopSynchronization()
132 Если (MediaCapture)
134   Вызывает MediaCapture->StopCapture(false)
135   Записывает в MediaCapture значение nullptr
136   Записывает в bWasCaptureStarted значение false
```

<a id="sym-808538"></a>

## FDisplayClusterMediaCaptureBase::ExportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 140 · function

```
void FDisplayClusterMediaCaptureBase::ExportMediaData_RenderThread(FRDGBuilder & GraphBuilder,const FMediaOutputTextureInfo & TextureInfo)
```

AST · строки 140–212

```
143 Если (!MediaCapture)
145   Вызывает UE_LOGF(LogDisplayClusterMedia, Verbose, "MediaCapture '%ls' is null, unable to export on RT frame %llu", *GetMediaId(), GFrameCounterRenderThread)
146   Завершает вызов без значения
150 Если (!IsValidRequestData(TextureInfo))
152   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls': no capture performed on RT frame %llu", *GetMediaId(), GFrameCounterRenderThread)
153   Завершает вызов без значения
156 Вызывает MediaCapture->SetValidSourceGPUMask(GraphBuilder.RHICmdList.GetGPUMask())
159 Объявляет — const FIntPoint& SrcTextureSize = TextureInfo.Texture->Desc.Extent;
160 Объявляет — const FIntPoint SrcRegionSize = TextureInfo.Region.Size();
162 Записывает в LastSrcRegionSize значение FIntSize(SrcRegionSize)
164 Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "MediaCapture '%ls': Requested texture export [size=%dx%d, rect=%dx%d, format=%u] on RT frame '%llu'...", *GetMediaId(), SrcTextureSize.X, SrcTextureSize.Y, SrcRegionSize.X, SrcRegionSize.Y, (uint32)TextureInfo.Texture->Desc.Format, GFrameCounterRenderThread)
168 Объявляет — bool bCaptureSucceeded = false;
171 Объявляет — constexpr bool bConsideringLateOCIOEnabled = true;
172 Объявляет — const bool bLateOCIOWithPQTransfer = IsTransferPQ(bConsideringLateOCIOEnabled);
175 Если (bLateOCIOWithPQTransfer)
178   Объявляет — FRDGTextureDesc TexturePQDesc = FRDGTextureDesc::Create2D(TextureInfo.Region.Size(), PF_A2B10G10R10, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
179   Объявляет — FRDGTextureRef TexturePQ = GraphBuilder.CreateTexture(TexturePQDesc, TEXT("DC.MediaTexturePQ"));
182   Объявляет — FDisplayClusterShaderParameters_MediaPQ Parameters{ TextureInfo.Texture, TextureInfo.Region, TexturePQ, { {0, 0}, TexturePQ->Desc.Extent } };
183   Вызывает IDisplayClusterShaders::Get().AddLinearToPQPass(GraphBuilder, Parameters)
185   Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "MediaCapture '%ls': PQ exporting TexSize[%ls], TexRect[%ls], TexFormat[%u] on RT frame '%llu'...", *GetMediaId(), *Parameters.OutputTexture->Desc.Extent.ToString(), *Parameters.OutputRect.ToString(), (uint32)Parameters.OutputTexture->Desc.Format, GFrameCounterRenderThread)
193   Записывает в bCaptureSucceeded значение MediaCapture->TryCaptureImmediate_RenderThread(GraphBuilder, Parameters.OutputTexture, Parameters.OutputRect)
195 Иначе
197   Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "MediaCapture '%ls': Direct exporting TexSize[%ls], TexRect[%ls], TexFormat[%u] on RT frame '%llu'...", *GetMediaId(), *TextureInfo.Texture->Desc.Extent.ToString(), *TextureInfo.Region.ToString(), (uint32)TextureInfo.Texture->Desc.Format, GFrameCounterRenderThread)
205   Записывает в bCaptureSucceeded значение MediaCapture->TryCaptureImmediate_RenderThread(GraphBuilder, TextureInfo.Texture, TextureInfo.Region)
208 Если (!bCaptureSucceeded)
210   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls': failed to capture resource", *GetMediaId())
```

<a id="sym-808539"></a>

## FDisplayClusterMediaCaptureBase::IsValidRequestData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 214 · function

```
bool FDisplayClusterMediaCaptureBase::IsValidRequestData(const FMediaOutputTextureInfo & TextureInfo) const
```

AST · строки 214–240

```
217 Если (!TextureInfo.Texture)
219   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls': invalid source texture on RT frame %llu", *GetMediaId(), GFrameCounterRenderThread)
220   Возвращает false
224 Объявляет — const FIntPoint RegionSize = TextureInfo.Region.Size();
225 Объявляет — const bool bCorrectRegion = TextureInfo.Region.Min.X >= 0 && TextureInfo.Region.Min.Y >= 0 && RegionSize.X > 0 && RegionSize.Y > 0 && RegionSize.X <= TextureInfo.Texture->Desc.Extent.X && RegionSize.Y <= TextureInfo.Texture->Desc.Extent.Y;
233 Если (!bCorrectRegion)
235   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaCapture '%ls': invalid source region on RT frame %llu", *GetMediaId(), GFrameCounterRenderThread)
236   Возвращает false
239 Возвращает true
```

<a id="sym-808540"></a>

## FDisplayClusterMediaCaptureBase::OnPostClusterTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 242 · function

```
void FDisplayClusterMediaCaptureBase::OnPostClusterTick()
```

AST · строки 242–292

```
244 Если (MediaCapture)
246   Объявляет — EMediaCaptureState MediaCaptureState = MediaCapture->GetState();
251   Если (MediaCaptureState == EMediaCaptureState::Capturing)
253     Объявляет — const FIntPoint LastSrcRegionIntPoint = LastSrcRegionSize.load().ToIntPoint();
254     Объявляет — const FIntPoint DesiredSize = MediaCapture->GetDesiredSize();
255     Объявляет — const bool bHasExportedAlready = (LastSrcRegionIntPoint != FIntPoint::ZeroValue);
256     Объявляет — const bool bDesiredSizeMatchesLastRegion = (DesiredSize == LastSrcRegionIntPoint);
257     Объявляет — const bool bDesiredSizeMatchesCustomRegion = (CustomResolution.X > 0 && CustomResolution.Y > 0 && DesiredSize == CustomResolution);
266     Если (bHasExportedAlready && !(bDesiredSizeMatchesLastRegion || bDesiredSizeMatchesCustomRegion))
268       Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Stopping MediaCapture '%ls' because its DesiredSize (%d, %d) doesn't match the captured texture size (%d, %d)", *GetMediaId(), DesiredSize.X, DesiredSize.Y, LastSrcRegionIntPoint.X, LastSrcRegionIntPoint.Y)
271       Вызывает MediaCapture->StopCapture(false /* bAllowPendingFrameToBeProcess */)
272       Записывает в MediaCaptureState значение MediaCapture->GetState()
276   Объявляет — const bool bMediaCaptureNeedsRestart = (MediaCaptureState == EMediaCaptureState::Error) || (MediaCaptureState == EMediaCaptureState::Stopped);
278   Если (!bWasCaptureStarted || bMediaCaptureNeedsRestart)
280     Объявляет — constexpr double Interval = 1.0;
281     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
283     Если (CurrentTime - LastRestartTimestamp > Interval)
285       Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "MediaCapture '%ls' is in error or stopped, restarting it.", *GetMediaId())
287       Записывает в bWasCaptureStarted значение StartMediaCapture()
288       Записывает в LastRestartTimestamp значение CurrentTime
```

<a id="sym-808541"></a>

## FDisplayClusterMediaCaptureBase::StartMediaCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.cpp, строка 294 · function

```
bool FDisplayClusterMediaCaptureBase::StartMediaCapture()
```

AST · строки 294–340

```
296 Объявляет — FRHICaptureResourceDescription Descriptor;
298 Если (LastSrcRegionSize.load().ToIntPoint() == FIntPoint::ZeroValue)
300   Записывает в Descriptor.ResourceSize значение GetCaptureSize()
302 Иначе
304   Записывает в Descriptor.ResourceSize значение LastSrcRegionSize.load().ToIntPoint()
307 Если (Descriptor.ResourceSize == FIntPoint::ZeroValue)
309   Возвращает false
312 Объявляет — FMediaCaptureOptions MediaCaptureOptions;
313 Записывает в MediaCaptureOptions.NumberOfFramesToCapture значение -1
314 Записывает в MediaCaptureOptions.bAutoRestartOnSourceSizeChange значение false
315 Записывает в MediaCaptureOptions.bSkipFrameWhenRunningExpensiveTasks значение false
316 Записывает в MediaCaptureOptions.OverrunAction значение EMediaCaptureOverrunAction::Flush
319 Если (CustomResolution.X > 0 && CustomResolution.Y > 0)
321   Записывает в Descriptor.ResourceSize значение CustomResolution
322   Записывает в MediaCaptureOptions.Crop значение EMediaCaptureCroppingType::None
323   Записывает в MediaCaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInRenderPass
326 Объявляет — const bool bCaptureStarted = MediaCapture->CaptureRHITexture(Descriptor, MediaCaptureOptions);
328 Если (bCaptureStarted)
330   Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Started media capture: '%ls' (%d x %d)", *GetMediaId(), Descriptor.ResourceSize.X, Descriptor.ResourceSize.Y)
333 Иначе
335   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "Couldn't start media capture '%ls' (%d x %d)", *GetMediaId(), Descriptor.ResourceSize.X, Descriptor.ResourceSize.Y)
339 Возвращает bCaptureStarted
```

<a id="sym-808542"></a>

## FDisplayClusterMediaCaptureBase::FDisplayClusterMediaCaptureBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 28 · prototype

```
FDisplayClusterMediaCaptureBase::FDisplayClusterMediaCaptureBase(const FString & MediaId,const FString & ClusterNodeId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808533)

<a id="sym-808543"></a>

## FDisplayClusterMediaCaptureBase::~FDisplayClusterMediaCaptureBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 35 · prototype

```
FDisplayClusterMediaCaptureBase::~FDisplayClusterMediaCaptureBase()
```

[Разбор связанной реализации](symbols-0809.md#sym-808534)

<a id="sym-808544"></a>

## FDisplayClusterMediaCaptureBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 40 · prototype

```
void FDisplayClusterMediaCaptureBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0809.md#sym-808535)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-808545"></a>

## FDisplayClusterMediaCaptureBase::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 41 · function

```
FString FDisplayClusterMediaCaptureBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDisplayClusterMediaCaptureBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FDisplayClusterMediaCaptureBase")
```

<a id="sym-808546"></a>

## FDisplayClusterMediaCaptureBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 50 · prototype

```
bool FDisplayClusterMediaCaptureBase::StartCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808536)

Комментарий исходника

```
Start capturing
```

<a id="sym-808547"></a>

## FDisplayClusterMediaCaptureBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 53 · prototype

```
void FDisplayClusterMediaCaptureBase::StopCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808537)

Комментарий исходника

```
Stop capturing
```

<a id="sym-808548"></a>

## FDisplayClusterMediaCaptureBase::GetMediaCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 56 · function

```
UMediaCapture * FDisplayClusterMediaCaptureBase::GetMediaCapture() const
```

AST · строки 56–59

```
58 Возвращает MediaCapture
```

<a id="sym-808549"></a>

## FDisplayClusterMediaCaptureBase::OnPostClusterTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 76 · prototype

```
void FDisplayClusterMediaCaptureBase::OnPostClusterTick()
```

[Разбор связанной реализации](symbols-0809.md#sym-808540)

Комментарий исходника

```
PostClusterTick event handler. It's used to restart capturing if needed
```

<a id="sym-808550"></a>

## FDisplayClusterMediaCaptureBase::StartMediaCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 79 · prototype

```
bool FDisplayClusterMediaCaptureBase::StartMediaCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808541)

Комментарий исходника

```
Re-starts media capturing after failure
```

<a id="sym-808551"></a>

## FDisplayClusterMediaCaptureBase::ExportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 82 · prototype

```
void FDisplayClusterMediaCaptureBase::ExportMediaData_RenderThread(FRDGBuilder & GraphBuilder,const FMediaOutputTextureInfo & TextureInfo)
```

[Разбор связанной реализации](symbols-0809.md#sym-808538)

Комментарий исходника

```
Passes capture data request to the capture device
```

<a id="sym-808552"></a>

## FDisplayClusterMediaCaptureBase::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 85 · prototype

```
FIntPoint FDisplayClusterMediaCaptureBase::GetCaptureSize() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808553"></a>

## FDisplayClusterMediaCaptureBase::IsValidRequestData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 90 · prototype

```
bool FDisplayClusterMediaCaptureBase::IsValidRequestData(const FMediaOutputTextureInfo & TextureInfo) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808539)

Комментарий исходника

```
Validate if capture request data is valid
```

<a id="sym-808554"></a>

## FDisplayClusterMediaCaptureBase::FIntSize::FIntSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 100 · function

```
FDisplayClusterMediaCaptureBase::FIntSize::FIntSize(int32 InX,int32 InY)
```

AST · строки 100–100

```
100 Инициализирует — : X(InX), Y(InY)
100 Пустое тело функции.
```

<a id="sym-808555"></a>

## FDisplayClusterMediaCaptureBase::FIntSize::FIntSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 101 · function

```
FDisplayClusterMediaCaptureBase::FIntSize::FIntSize(const FIntPoint & IntPoint)
```

AST · строки 101–101

```
101 Инициализирует — : X(IntPoint.X), Y(IntPoint.Y)
101 Пустое тело функции.
```

<a id="sym-808556"></a>

## FDisplayClusterMediaCaptureBase::FIntSize::ToIntPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureBase.h, строка 103 · function

```
FIntPoint FDisplayClusterMediaCaptureBase::FIntSize::ToIntPoint()
```

Возвращает результат FIntPoint с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FIntPoint(X, Y)
```

<a id="sym-808557"></a>

## FDisplayClusterMediaCaptureCameraBase::FDisplayClusterMediaCaptureCameraBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.cpp, строка 6 · function

```
FDisplayClusterMediaCaptureCameraBase::FDisplayClusterMediaCaptureCameraBase(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,const FString & InCameraViewportId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * InSyncPolicy)
```

AST · строки 6–17

```
14 Инициализирует — : FDisplayClusterMediaCaptureViewportBase(InMediaId, InClusterNodeId, InCameraViewportId, InMediaOutput, InSyncPolicy) , FDisplayClusterMediaCameraCommon(InCameraId)
16 Пустое тело функции.
```

<a id="sym-808558"></a>

## FDisplayClusterMediaCaptureCameraBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.cpp, строка 20 · function

```
void FDisplayClusterMediaCaptureCameraBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

AST · строки 20–29

```
22 Объявляет — FLateOCIOData NewLateOCIOConfiguration;
25 Вызывает FDisplayClusterMediaCameraCommon::GetLateOCIOParameters(NewLateOCIOConfiguration.bLateOCIO, NewLateOCIOConfiguration.bTransferPQ)
28 Вызывает SetLateOCIO(NewLateOCIOConfiguration)
```

<a id="sym-808559"></a>

## FDisplayClusterMediaCaptureCameraBase::UpdateMediaPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.cpp, строка 31 · function

```
void FDisplayClusterMediaCaptureCameraBase::UpdateMediaPassthrough(const IDisplayClusterViewport * Viewport)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-808560"></a>

## FDisplayClusterMediaCaptureCameraBase::FDisplayClusterMediaCaptureCameraBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.h, строка 18 · prototype

```
FDisplayClusterMediaCaptureCameraBase::FDisplayClusterMediaCaptureCameraBase(const FString & MediaId,const FString & ClusterNodeId,const FString & CameraId,const FString & CameraViewportId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808557)

<a id="sym-808561"></a>

## FDisplayClusterMediaCaptureCameraBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.h, строка 30 · prototype

```
void FDisplayClusterMediaCaptureCameraBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808558)

Комментарий исходника

```
Updates late OCIO state
```

<a id="sym-808562"></a>

## FDisplayClusterMediaCaptureCameraBase::UpdateMediaPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraBase.h, строка 33 · prototype

```
void FDisplayClusterMediaCaptureCameraBase::UpdateMediaPassthrough(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808559)

Комментарий исходника

```
Checks whether current frame should use media passthrough
```

<a id="sym-808563"></a>

## FDisplayClusterMediaCaptureCameraFull::FDisplayClusterMediaCaptureCameraFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraFull.cpp, строка 11 · function

```
FDisplayClusterMediaCaptureCameraFull::FDisplayClusterMediaCaptureCameraFull(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * InSyncPolicy)
```

AST · строки 11–26

```
18 Инициализирует — : FDisplayClusterMediaCaptureCameraBase( InMediaId, InClusterNodeId, InCameraId, DisplayClusterMediaHelpers::GenerateICVFXViewportName(InClusterNodeId, InCameraId), InMediaOutput, InSyncPolicy)
25 Пустое тело функции.
```

<a id="sym-808564"></a>

## FDisplayClusterMediaCaptureCameraFull::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraFull.cpp, строка 28 · function

```
bool FDisplayClusterMediaCaptureCameraFull::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

AST · строки 28–48

```
30 Объявляет — const UDisplayClusterICVFXCameraComponent* const ICVFXCameraComponent = GetCameraComponent();
31 Если (!ICVFXCameraComponent)
33   Возвращает false
36 Объявляет — const FDisplayClusterConfigurationICVFX_CameraSettings& CameraSettings = ICVFXCameraComponent->GetCameraSettingsICVFX();
38 Если (CameraSettings.CustomFrustum.bEnable)
40   Записывает в OutSize значение CameraSettings.CustomFrustum.EstimatedOverscanResolution
42 Иначе
44   Записывает в OutSize значение CameraSettings.CustomFrustum.InnerFrustumResolution
47 Возвращает true
```

<a id="sym-808565"></a>

## FDisplayClusterMediaCaptureCameraFull::FDisplayClusterMediaCaptureCameraFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraFull.h, строка 16 · prototype

```
FDisplayClusterMediaCaptureCameraFull::FDisplayClusterMediaCaptureCameraFull(const FString & MediaId,const FString & ClusterNodeId,const FString & CameraId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808563)

<a id="sym-808566"></a>

## FDisplayClusterMediaCaptureCameraFull::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraFull.h, строка 27 · prototype

```
bool FDisplayClusterMediaCaptureCameraFull::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808564)

Комментарий исходника

```
~ Begin FDisplayClusterMediaCaptureViewport
```

<a id="sym-808567"></a>

## FDisplayClusterMediaCaptureCameraTile::FDisplayClusterMediaCaptureCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraTile.cpp, строка 8 · function

```
FDisplayClusterMediaCaptureCameraTile::FDisplayClusterMediaCaptureCameraTile(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,const FIntPoint & InTilePosition,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * InSyncPolicy)
```

AST · строки 8–24

```
16 Инициализирует — : FDisplayClusterMediaCaptureCameraBase( InMediaId, InClusterNodeId, InCameraId, DisplayClusterMediaHelpers::GenerateICVFXTileViewportName(InClusterNodeId, InCameraId, InTilePosition), InMediaOutput, InSyncPolicy)
23 Пустое тело функции.
```

<a id="sym-808568"></a>

## FDisplayClusterMediaCaptureCameraTile::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraTile.cpp, строка 27 · function

```
bool FDisplayClusterMediaCaptureCameraTile::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

AST · строки 27–34

```
31 Записывает в OutSize значение { 64, 64 }
33 Возвращает true
```

<a id="sym-808569"></a>

## FDisplayClusterMediaCaptureCameraTile::FDisplayClusterMediaCaptureCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraTile.h, строка 16 · prototype

```
FDisplayClusterMediaCaptureCameraTile::FDisplayClusterMediaCaptureCameraTile(const FString & MediaId,const FString & ClusterNodeId,const FString & CameraId,const FIntPoint & TilePosition,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808567)

<a id="sym-808570"></a>

## FDisplayClusterMediaCaptureCameraTile::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureCameraTile.h, строка 28 · prototype

```
bool FDisplayClusterMediaCaptureCameraTile::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808568)

Комментарий исходника

```
~ Begin FDisplayClusterMediaCaptureViewport
```

<a id="sym-808571"></a>

## FDisplayClusterMediaCaptureNodeBase::FDisplayClusterMediaCaptureNodeBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.cpp, строка 17 · function

```
FDisplayClusterMediaCaptureNodeBase::FDisplayClusterMediaCaptureNodeBase(const FString & InMediaId,const FString & InClusterNodeId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 17–25

```
23 Инициализирует — : FDisplayClusterMediaCaptureBase(InMediaId, InClusterNodeId, InMediaOutput, SyncPolicy)
24 Пустое тело функции.
```

<a id="sym-808572"></a>

## FDisplayClusterMediaCaptureNodeBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.cpp, строка 28 · function

```
bool FDisplayClusterMediaCaptureNodeBase::StartCapture()
```

AST · строки 28–38

```
31 Если (FDisplayClusterMediaCaptureBase::StartCapture())
33   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().AddRaw(this, &FDisplayClusterMediaCaptureNodeBase::OnPostBackbufferUpdated_RenderThread)
34   Возвращает true
37 Возвращает false
```

<a id="sym-808573"></a>

## FDisplayClusterMediaCaptureNodeBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.cpp, строка 40 · function

```
void FDisplayClusterMediaCaptureNodeBase::StopCapture()
```

AST · строки 40–47

```
43 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().RemoveAll(this)
46 Вызывает FDisplayClusterMediaCaptureBase::StopCapture()
```

<a id="sym-808574"></a>

## FDisplayClusterMediaCaptureNodeBase::OnPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.cpp, строка 49 · function

```
void FDisplayClusterMediaCaptureNodeBase::OnPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

Передаёт управление ProcessPostBackbufferUpdated_RenderThread с аргументами RHICmdList, Viewport. Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
52 Вызывает ProcessPostBackbufferUpdated_RenderThread(RHICmdList, Viewport)
```

<a id="sym-808575"></a>

## FDisplayClusterMediaCaptureNodeBase::FDisplayClusterMediaCaptureNodeBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.h, строка 22 · prototype

```
FDisplayClusterMediaCaptureNodeBase::FDisplayClusterMediaCaptureNodeBase(const FString & MediaId,const FString & ClusterNodeId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808571)

Комментарий исходника

```
Constructor
```

<a id="sym-808576"></a>

## FDisplayClusterMediaCaptureNodeBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.h, строка 32 · prototype

```
bool FDisplayClusterMediaCaptureNodeBase::StartCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808572)

Комментарий исходника

```
Start backbuffer capture
```

<a id="sym-808577"></a>

## FDisplayClusterMediaCaptureNodeBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.h, строка 35 · prototype

```
void FDisplayClusterMediaCaptureNodeBase::StopCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808573)

Комментарий исходника

```
Stop backbuffer capture
```

<a id="sym-808578"></a>

## FDisplayClusterMediaCaptureNodeBase::ProcessPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.h, строка 40 · prototype

```
void FDisplayClusterMediaCaptureNodeBase::ProcessPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808579"></a>

## FDisplayClusterMediaCaptureNodeBase::OnPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeBase.h, строка 45 · prototype

```
void FDisplayClusterMediaCaptureNodeBase::OnPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808574)

Комментарий исходника

```
Main PostBackbufferUpdated event handler. It's passed as virtual ProcessPostBackbufferUpdated_RenderThread call to the children.
```

<a id="sym-808580"></a>

## FDisplayClusterMediaCaptureNodeFull::FDisplayClusterMediaCaptureNodeFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.cpp, строка 17 · function

```
FDisplayClusterMediaCaptureNodeFull::FDisplayClusterMediaCaptureNodeFull(const FString & InMediaId,const FString & InClusterNodeId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 17–25

```
23 Инициализирует — : FDisplayClusterMediaCaptureNodeBase(InMediaId, InClusterNodeId, InMediaOutput, SyncPolicy)
24 Пустое тело функции.
```

<a id="sym-808581"></a>

## FDisplayClusterMediaCaptureNodeFull::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.cpp, строка 27 · function

```
FIntPoint FDisplayClusterMediaCaptureNodeFull::GetCaptureSize() const
```

AST · строки 27–42

```
30 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
32   Объявляет — const FIntPoint Size = GEngine->GameViewport->Viewport->GetSizeXY();
34   Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "'%ls' capture size is [%d, %d]", *GetMediaId(), Size.X, Size.Y)
36   Возвращает Size
39 Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "'%ls' couldn't get viewport size", *GetMediaId())
41 Возвращает FIntPoint()
```

<a id="sym-808582"></a>

## FDisplayClusterMediaCaptureNodeFull::ProcessPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.cpp, строка 44 · function

```
void FDisplayClusterMediaCaptureNodeFull::ProcessPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

AST · строки 44–69

```
46 Если (!Viewport)
48   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "'%ls' capture failed, got invalid viewport", *GetMediaId())
49   Завершает вызов без значения
52 Если (FRHITexture* const BackbufferTexture = Viewport->GetRenderTargetTexture())
54   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
57   Объявляет — FRDGTextureRef BackbufferTextureRef = RegisterExternalTexture(GraphBuilder, BackbufferTexture, TEXT("DCMediaOutBackbufferTex"));
58   Объявляет — const FIntRect TextureRegion = { FIntPoint::ZeroValue, BackbufferTextureRef->Desc.Extent };
59   Объявляет — const FMediaOutputTextureInfo TextureInfo{ BackbufferTextureRef, TextureRegion };
61   Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "'%ls' capturing backbuffer of size %dx%d", *GetMediaId(), BackbufferTextureRef->Desc.Extent.X, BackbufferTextureRef->Desc.Extent.Y)
65   Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
67   Вызывает GraphBuilder.Execute()
```

<a id="sym-808583"></a>

## FDisplayClusterMediaCaptureNodeFull::FDisplayClusterMediaCaptureNodeFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.h, строка 22 · prototype

```
FDisplayClusterMediaCaptureNodeFull::FDisplayClusterMediaCaptureNodeFull(const FString & MediaId,const FString & ClusterNodeId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy=nullptr)
```

[Разбор связанной реализации](symbols-0809.md#sym-808580)

Комментарий исходника

```
Constructor
```

<a id="sym-808584"></a>

## FDisplayClusterMediaCaptureNodeFull::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.h, строка 32 · prototype

```
FIntPoint FDisplayClusterMediaCaptureNodeFull::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808581)

Комментарий исходника

```
Returns backbuffer size
```

<a id="sym-808585"></a>

## FDisplayClusterMediaCaptureNodeFull::ProcessPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeFull.h, строка 35 · prototype

```
void FDisplayClusterMediaCaptureNodeFull::ProcessPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808582)

Комментарий исходника

```
PostBackbufferUpdated handler
```

<a id="sym-808586"></a>

## FDisplayClusterMediaCaptureNodeTile::FDisplayClusterMediaCaptureNodeTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.cpp, строка 18 · function

```
FDisplayClusterMediaCaptureNodeTile::FDisplayClusterMediaCaptureNodeTile(const FString & InMediaId,const FString & InClusterNodeId,const FIntPoint & InTileLayout,const FIntPoint & InTilePosition,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 18–36

```
26 Инициализирует — : FDisplayClusterMediaCaptureNodeBase(InMediaId, InClusterNodeId, InMediaOutput, SyncPolicy) , bValidTileSettings( DisplayClusterMediaHelpers::IsValidLayout(InTileLayout, GetMaxTileLayout()) && // Valid layout DisplayClusterMediaHelpers::IsValidTileCoordinate(InTilePosition, InTileLayout)) // Valid coordinates , bEndingX(InTilePosition.X == InTileLayout.X - 1) , bEndingY(InTilePosition.Y == InTileLayout.Y - 1) , TileLayout(InTileLayout) , TilePosition(InTilePosition)
35 Вызывает checkSlow(bValidTileSettings)
```

<a id="sym-808587"></a>

## FDisplayClusterMediaCaptureNodeTile::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.cpp, строка 38 · function

```
bool FDisplayClusterMediaCaptureNodeTile::StartCapture()
```

AST · строки 38–47

```
41 Если (bValidTileSettings)
43   Возвращает FDisplayClusterMediaCaptureNodeBase::StartCapture()
46 Возвращает false
```

<a id="sym-808588"></a>

## FDisplayClusterMediaCaptureNodeTile::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.cpp, строка 49 · function

```
FIntPoint FDisplayClusterMediaCaptureNodeTile::GetCaptureSize() const
```

AST · строки 49–75

```
52 Если (!(GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport))
54   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "'%ls' couldn't get viewport size", *GetMediaId())
55   Возвращает { }
58 Объявляет — const FIntPoint GameViewportSize = GEngine->GameViewport->Viewport->GetSizeXY();
61 Объявляет — const int32 NonEndingTileWidth = GameViewportSize.X / TileLayout.X;
62 Объявляет — const int32 NonEndingTileHeight = GameViewportSize.Y / TileLayout.Y;
65 Объявляет — const int32 EndingTileWidth = (GameViewportSize.X % TileLayout.X == 0 ? NonEndingTileWidth : GameViewportSize.X % TileLayout.X);
66 Объявляет — const int32 EndingTileHeight = (GameViewportSize.Y % TileLayout.Y == 0 ? NonEndingTileHeight : GameViewportSize.Y % TileLayout.Y);
69 Объявляет — const int32 ThisTileWidth = bEndingX ? EndingTileWidth : NonEndingTileWidth;
70 Объявляет — const int32 ThisTileHeight = bEndingY ? EndingTileHeight : NonEndingTileHeight;
72 Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "'%ls' capture size is [%d, %d]", *GetMediaId(), ThisTileWidth, ThisTileHeight)
74 Возвращает FIntPoint{ ThisTileWidth, ThisTileHeight }
```

<a id="sym-808589"></a>

## FDisplayClusterMediaCaptureNodeTile::ProcessPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.cpp, строка 77 · function

```
void FDisplayClusterMediaCaptureNodeTile::ProcessPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

AST · строки 77–127

```
79 Если (!Viewport)
81   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "'%ls' couldn't capture backbuffer tile [%d:%d], nullptr viewport", *GetMediaId(), TilePosition.X, TilePosition.Y)
82   Завершает вызов без значения
85 Если (!bValidTileSettings)
87   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "'%ls' couldn't capture backbuffer tile [%d:%d], layout [%d:%d] - invalid tile settings", *GetMediaId(), TilePosition.X, TilePosition.Y, TileLayout.X, TileLayout.Y)
88   Завершает вызов без значения
91 Если (FRHITexture* const BackbufferTexture = Viewport->GetRenderTargetTexture())
93   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
95   Объявляет — FRDGTextureRef BackbufferTextureRef = RegisterExternalTexture(GraphBuilder, BackbufferTexture, TEXT("DCMediaOutBackbufferTex"));
98   Объявляет — const int32 TileWidth = BackbufferTextureRef->Desc.Extent.X / TileLayout.X;
99   Объявляет — const int32 TileHeight = BackbufferTextureRef->Desc.Extent.Y / TileLayout.Y;
102   Объявляет — const FIntPoint RectStart{ TilePosition.X * TileWidth, TilePosition.Y * TileHeight };
108   Объявляет — const FIntPoint RectEnd{ bEndingX ? BackbufferTextureRef->Desc.Extent.X : (TilePosition.X + 1) * TileWidth, bEndingY ? BackbufferTextureRef->Desc.Extent.Y : (TilePosition.Y + 1) * TileHeight };
114   Объявляет — const FIntRect TextureRegion = { RectStart, RectEnd };
116   Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "'%ls' capturing backbuffer tile [%d:%d], region [%d:%d - %d:%d] of size [%dx%d]", *GetMediaId(), TilePosition.X, TilePosition.Y, RectStart.X, RectStart.Y, RectEnd.X, RectEnd.Y, BackbufferTextureRef->Desc.Extent.X, BackbufferTextureRef->Desc.Extent.Y)
122   Объявляет — const FMediaOutputTextureInfo TextureInfo{ BackbufferTextureRef, TextureRegion };
123   Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
125   Вызывает GraphBuilder.Execute()
```

<a id="sym-808590"></a>

## FDisplayClusterMediaCaptureNodeTile::GetMaxTileLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.h, строка 22 · function

```
const FIntPoint FDisplayClusterMediaCaptureNodeTile::GetMaxTileLayout()
```

AST · строки 22–25

```
24 Возвращает FIntPoint{ 4, 4 }
```

<a id="sym-808591"></a>

## FDisplayClusterMediaCaptureNodeTile::FDisplayClusterMediaCaptureNodeTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.h, строка 30 · prototype

```
FDisplayClusterMediaCaptureNodeTile::FDisplayClusterMediaCaptureNodeTile(const FString & MediaId,const FString & ClusterNodeId,const FIntPoint & TileLayout,const FIntPoint & TilePosition,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy=nullptr)
```

[Разбор связанной реализации](symbols-0809.md#sym-808586)

Комментарий исходника

```
Constructor
```

<a id="sym-808592"></a>

## FDisplayClusterMediaCaptureNodeTile::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.h, строка 42 · prototype

```
bool FDisplayClusterMediaCaptureNodeTile::StartCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808587)

Комментарий исходника

```
Start backbuffer capture
```

<a id="sym-808593"></a>

## FDisplayClusterMediaCaptureNodeTile::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.h, строка 47 · prototype

```
FIntPoint FDisplayClusterMediaCaptureNodeTile::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808588)

Комментарий исходника

```
Returns tile size
```

<a id="sym-808594"></a>

## FDisplayClusterMediaCaptureNodeTile::ProcessPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureNodeTile.h, строка 50 · prototype

```
void FDisplayClusterMediaCaptureNodeTile::ProcessPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808589)

Комментарий исходника

```
PostBackbufferUpdated handler
```

<a id="sym-808595"></a>

## FDisplayClusterMediaCaptureViewportBase::FDisplayClusterMediaCaptureViewportBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 27 · function

```
FDisplayClusterMediaCaptureViewportBase::FDisplayClusterMediaCaptureViewportBase(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 27–37

```
34 Инициализирует — : FDisplayClusterMediaCaptureBase(InMediaId, InClusterNodeId, InMediaOutput, SyncPolicy) , ReferencedViewportId(InViewportId)
36 Пустое тело функции.
```

<a id="sym-808596"></a>

## FDisplayClusterMediaCaptureViewportBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 40 · function

```
bool FDisplayClusterMediaCaptureViewportBase::StartCapture()
```

AST · строки 40–61

```
43 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterUpdateViewportMediaState().AddRaw(this, &FDisplayClusterMediaCaptureViewportBase::OnUpdateViewportMediaState)
46 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTonemapPass_RenderThread().AddRaw(this, &FDisplayClusterMediaCaptureViewportBase::OnPostTonemapPass_RenderThread)
49 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostRenderViewFamily_RenderThread().AddRaw(this, &FDisplayClusterMediaCaptureViewportBase::OnPostRenderViewFamily_RenderThread)
52 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaCapture_RenderThread().AddRaw(this, &FDisplayClusterMediaCaptureViewportBase::OnPassthroughMediaCapture_RenderThread)
55 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostResolveOverridden_RenderThread().AddRaw(this, &FDisplayClusterMediaCaptureViewportBase::OnPostResolveOverridden_RenderThread)
58 Объявляет — const bool bStarted = FDisplayClusterMediaCaptureBase::StartCapture();
60 Возвращает bStarted
```

<a id="sym-808597"></a>

## FDisplayClusterMediaCaptureViewportBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 63 · function

```
void FDisplayClusterMediaCaptureViewportBase::StopCapture()
```

AST · строки 63–74

```
66 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostRenderViewFamily_RenderThread().RemoveAll(this)
67 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTonemapPass_RenderThread().RemoveAll(this)
68 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterUpdateViewportMediaState().RemoveAll(this)
69 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPassthroughMediaCapture_RenderThread().RemoveAll(this)
70 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostResolveOverridden_RenderThread().RemoveAll(this)
73 Вызывает FDisplayClusterMediaCaptureBase::StopCapture()
```

<a id="sym-808598"></a>

## FDisplayClusterMediaCaptureViewportBase::OnUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 76 · function

```
void FDisplayClusterMediaCaptureViewportBase::OnUpdateViewportMediaState(IDisplayClusterViewport * InViewport,EDisplayClusterViewportMediaState & InOutMediaState)
```

AST · строки 76–96

```
79 Если (InViewport && InViewport->GetId().Equals(GetViewportId(), ESearchCase::IgnoreCase))
82   Обновляет InOutMediaState операцией |= с EDisplayClusterViewportMediaState::Capture
85   Вызывает UpdateLateOCIOState(InViewport)
88   Если (IsLateOCIO())
90     Обновляет InOutMediaState операцией |= с EDisplayClusterViewportMediaState::CaptureLateOCIO
94   Вызывает UpdateMediaPassthrough(InViewport)
```

<a id="sym-808599"></a>

## FDisplayClusterMediaCaptureViewportBase::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 98 · function

```
FIntPoint FDisplayClusterMediaCaptureViewportBase::GetCaptureSize() const
```

Возвращает результат GetViewportSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GetViewportSize()
```

<a id="sym-808600"></a>

## FDisplayClusterMediaCaptureViewportBase::GetViewportSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 103 · function

```
FIntPoint FDisplayClusterMediaCaptureViewportBase::GetViewportSize() const
```

AST · строки 103–121

```
105 Объявляет — FIntPoint CaptureSize{ FIntPoint::ZeroValue };
107 Если (GetCaptureSizeFromGameProxy(CaptureSize))
109   Вызывает UE_LOGF(LogDisplayClusterMedia, Verbose, "'%ls' acquired capture size from game proxy [%d, %d]", *GetMediaId(), CaptureSize.X, CaptureSize.Y)
111 Иначе
111   Если (GetCaptureSizeFromConfig(CaptureSize))
113     Вызывает UE_LOGF(LogDisplayClusterMedia, Verbose, "'%ls' acquired capture size from config [%d, %d]", *GetMediaId(), CaptureSize.X, CaptureSize.Y)
115   Иначе
117     Вызывает UE_LOGF(LogDisplayClusterMedia, Verbose, "'%ls' couldn't acquire capture size", *GetMediaId())
120 Возвращает CaptureSize
```

<a id="sym-808601"></a>

## FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromGameProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 124 · function

```
bool FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromGameProxy(FIntPoint & OutSize) const
```

AST · строки 124–144

```
127 Если (const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr())
129   Если (const IDisplayClusterViewportManager* const ViewportMgr = RenderMgr->GetViewportManager())
131     Если (const IDisplayClusterViewport* const Viewport = ViewportMgr->FindViewport(GetViewportId()))
133       Объявляет — const TArray<FDisplayClusterViewport_Context>& Contexts = Viewport->GetContexts();
134       Если (Contexts.Num() > 0)
136         Записывает в OutSize значение Contexts[0].RenderTargetRect.Size()
137         Возвращает true
143 Возвращает false
```

<a id="sym-808602"></a>

## FDisplayClusterMediaCaptureViewportBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 146 · function

```
void FDisplayClusterMediaCaptureViewportBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

AST · строки 146–149

```
147 Пустое тело функции.
```

<a id="sym-808603"></a>

## FDisplayClusterMediaCaptureViewportBase::HandleLateOCIOChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 151 · function

```
void FDisplayClusterMediaCaptureViewportBase::HandleLateOCIOChanged(const FLateOCIOData & NewLateOCIOConfiguration)
```

AST · строки 151–156

```
154 Вызывает StopCapture()
155 Вызывает StartCapture()
```

<a id="sym-808604"></a>

## FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 158 · function

```
void FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough(const IDisplayClusterViewport * Viewport)
```

AST · строки 158–184

```
160 Объявляет — bool bNewPassthroughState = false;
163 Если (const ADisplayClusterRootActor* const RootActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
165   Если (const UDisplayClusterConfigurationData* const ConfigData = RootActor->GetConfigData())
167     Если (const UDisplayClusterConfigurationViewport* const ViewportCfg = ConfigData->GetViewport(GetClusterNodeId(), GetViewportId()))
169       Объявляет — const FDisplayClusterConfigurationMediaViewport& MediaSettings = ViewportCfg->RenderSettings.Media;
170       Если (MediaSettings.bEnable)
172         Записывает в bNewPassthroughState значение MediaSettings.IsMediaInputAssigned() && MediaSettings.IsMediaOutputAssigned()
179 Вызывает ENQUEUE_RENDER_COMMAND(DCMediaCaptureUpdatePassthrough)( [This = AsShared(), bSetVal = bNewPassthroughState](FRHICommandListImmediate& RHICmdList) { StaticCastSharedRef<FDisplayClusterMediaCaptureViewportBase>(This)->bUseMediaPassthrough_RT = bSetVal; })
```

<a id="sym-808605"></a>

## FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough::__anon78bd43e80102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 181 · function

```
FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough::__anon78bd43e80102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [This = AsShared(), bSetVal = bNewPassthroughState]
182 Записывает в StaticCastSharedRef<FDisplayClusterMediaCaptureViewportBase>(This)->bUseMediaPassthrough_RT значение bSetVal
```

<a id="sym-808606"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostTonemapPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 186 · function

```
void FDisplayClusterMediaCaptureViewportBase::OnPostTonemapPass_RenderThread(FRDGBuilder & GraphBuilder,const IDisplayClusterViewportProxy * ViewportProxy,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

AST · строки 186–224

```
188 Вызывает checkSlow(ViewportProxy)
191 Если (!IsLateOCIO())
193   Завершает вызов без значения
197 Если (ContextNum != 0)
199   Завершает вызов без значения
203 Если (!ViewportProxy)
205   Завершает вызов без значения
209 Объявляет — const bool bMatchingViewport = ViewportProxy->GetId().Equals(GetViewportId(), ESearchCase::IgnoreCase);
210 Если (!bMatchingViewport)
212   Завершает вызов без значения
216 Объявляет — const FScreenPassTexture& SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, Inputs.GetInput(EPostProcessMaterialInput::SceneColor));
219 Если (SceneColor.IsValid())
221   Объявляет — FMediaOutputTextureInfo TextureInfo{ SceneColor.Texture, SceneColor.ViewRect };
222   Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
```

<a id="sym-808607"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 226 · function

```
void FDisplayClusterMediaCaptureViewportBase::OnPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const IDisplayClusterViewportProxy * ViewportProxy)
```

AST · строки 226–254

```
228 Вызывает checkSlow(ViewportProxy)
231 Если (IsLateOCIO())
233   Завершает вызов без значения
237 Если (ViewportProxy && ViewportProxy->GetId().Equals(GetViewportId(), ESearchCase::IgnoreCase))
239   Объявляет — TArray<FRHITexture*> Textures;
240   Объявляет — TArray<FIntRect> Regions;
243   Если (ViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, Textures, Regions))
245     Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
247       Объявляет — FRDGTextureRef SrcTextureRef = RegisterExternalTexture(GraphBuilder, Textures[0], TEXT("DCMediaOutViewportTex"));
249       Объявляет — FMediaOutputTextureInfo TextureInfo{ SrcTextureRef, Regions[0] };
250       Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
```

<a id="sym-808608"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPassthroughMediaCapture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 256 · function

```
void FDisplayClusterMediaCaptureViewportBase::OnPassthroughMediaCapture_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy)
```

AST · строки 256–291

```
258 Вызывает checkSlow(ViewportManagerProxy)
261 Если (!bUseMediaPassthrough_RT)
263   Завершает вызов без значения
267 Если (ViewportManagerProxy)
269   Если (IDisplayClusterViewportProxy* ViewportProxy = ViewportManagerProxy->FindViewport_RenderThread(ReferencedViewportId))
271     Объявляет — TArray<FRHITexture*> Textures;
272     Объявляет — TArray<FIntRect> Regions;
275     Если (ViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetResource, Textures, Regions))
277       Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
279         Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
281         Объявляет — FRDGTextureRef SrcTextureRef = RegisterExternalTexture(GraphBuilder, Textures[0], TEXT("DCMediaOutViewportTex"));
283         Объявляет — FMediaOutputTextureInfo TextureInfo{ SrcTextureRef, Regions[0] };
284         Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
286         Вызывает GraphBuilder.Execute()
```

<a id="sym-808609"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostResolveOverridden_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.cpp, строка 293 · function

```
void FDisplayClusterMediaCaptureViewportBase::OnPostResolveOverridden_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy)
```

AST · строки 293–327

```
295 Вызывает checkSlow(ViewportProxy)
297 Если (!ViewportProxy)
299   Завершает вызов без значения
302 Объявляет — const FString CallbackViewportId = ViewportProxy->GetId();
303 Объявляет — const FString RequestedViewportId = GetViewportId();
304 Если (!CallbackViewportId.Equals(RequestedViewportId, ESearchCase::IgnoreCase))
306   Завершает вызов без значения
309 Объявляет — TArray<FRHITexture*> Textures;
310 Объявляет — TArray<FIntRect> Regions;
313 Если (ViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource, Textures, Regions))
315   Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
317     Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
319     Объявляет — FRDGTextureRef SrcTextureRef = RegisterExternalTexture(GraphBuilder, Textures[0], TEXT("DCMediaOutViewportTex"));
321     Объявляет — FMediaOutputTextureInfo TextureInfo{ SrcTextureRef, Regions[0] };
322     Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
324     Вызывает GraphBuilder.Execute()
```

<a id="sym-808610"></a>

## FDisplayClusterMediaCaptureViewportBase::FDisplayClusterMediaCaptureViewportBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 26 · prototype

```
FDisplayClusterMediaCaptureViewportBase::FDisplayClusterMediaCaptureViewportBase(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808595)

<a id="sym-808611"></a>

## FDisplayClusterMediaCaptureViewportBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 37 · prototype

```
bool FDisplayClusterMediaCaptureViewportBase::StartCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808596)

Комментарий исходника

```
Start capturing
```

<a id="sym-808612"></a>

## FDisplayClusterMediaCaptureViewportBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 40 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::StopCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808597)

Комментарий исходника

```
Stop capturing
```

<a id="sym-808613"></a>

## FDisplayClusterMediaCaptureViewportBase::GetViewportId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 43 · function

```
const FString & FDisplayClusterMediaCaptureViewportBase::GetViewportId() const
```

Границы Ctags · строки 43–46

```
45 Возвращает ReferencedViewportId
```

<a id="sym-808614"></a>

## FDisplayClusterMediaCaptureViewportBase::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 49 · prototype

```
FIntPoint FDisplayClusterMediaCaptureViewportBase::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808599)

Комментарий исходника

```
Returns texture size of a viewport assigned to capture (main thread)
```

<a id="sym-808615"></a>

## FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 52 · prototype

```
bool FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808616"></a>

## FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromGameProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 55 · prototype

```
bool FDisplayClusterMediaCaptureViewportBase::GetCaptureSizeFromGameProxy(FIntPoint & OutSize) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808601)

Комментарий исходника

```
Provides texture size from a game proxy (if available)
```

<a id="sym-808617"></a>

## FDisplayClusterMediaCaptureViewportBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 60 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808602)

Комментарий исходника

```
Updates late OCIO state
```

<a id="sym-808618"></a>

## FDisplayClusterMediaCaptureViewportBase::HandleLateOCIOChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 63 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::HandleLateOCIOChanged(const FLateOCIOData & NewLateOCIOConfiguration)
```

[Разбор связанной реализации](symbols-0809.md#sym-808603)

Комментарий исходника

```
Process late OCIO state updates
```

<a id="sym-808619"></a>

## FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 66 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::UpdateMediaPassthrough(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808604)

Комментарий исходника

```
Checks whether current frame should use media passthrough
```

<a id="sym-808620"></a>

## FDisplayClusterMediaCaptureViewportBase::OnUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 71 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::OnUpdateViewportMediaState(IDisplayClusterViewport * InViewport,EDisplayClusterViewportMediaState & InOutMediaState)
```

[Разбор связанной реализации](symbols-0809.md#sym-808598)

Комментарий исходника

```
UpdateViewportMediaState callback to configure media state for a viewoprt
```

<a id="sym-808621"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 74 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::OnPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const IDisplayClusterViewportProxy * ViewportProxy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808607)

Комментарий исходника

```
PostRenderViewFamily callback handler where data is captured (no late OCIO)
```

<a id="sym-808622"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostTonemapPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 77 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::OnPostTonemapPass_RenderThread(FRDGBuilder & GraphBuilder,const IDisplayClusterViewportProxy * ViewportProxy,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0809.md#sym-808606)

Комментарий исходника

```
PostTonemapPass callback handler (late OCIO)
```

<a id="sym-808623"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPassthroughMediaCapture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 80 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::OnPassthroughMediaCapture_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808608)

Комментарий исходника

```
PassthroughMediaCapture callback handler is used to capture in the passthrough scenarios
```

<a id="sym-808624"></a>

## FDisplayClusterMediaCaptureViewportBase::OnPostResolveOverridden_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 83 · prototype

```
void FDisplayClusterMediaCaptureViewportBase::OnPostResolveOverridden_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808609)

Комментарий исходника

```
PostResolveOverridden callback for the viewports that grab textures from somewhere and don't emit PostRender events
```

<a id="sym-808625"></a>

## FDisplayClusterMediaCaptureViewportBase::GetViewportSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportBase.h, строка 88 · prototype

```
FIntPoint FDisplayClusterMediaCaptureViewportBase::GetViewportSize() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808600)

Комментарий исходника

```
Returns size of the viewport bound to this media
```

<a id="sym-808626"></a>

## FDisplayClusterMediaCaptureViewportFull::FDisplayClusterMediaCaptureViewportFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportFull.cpp, строка 13 · function

```
FDisplayClusterMediaCaptureViewportFull::FDisplayClusterMediaCaptureViewportFull(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 13–22

```
20 Инициализирует — : FDisplayClusterMediaCaptureViewportBase(InMediaId, InClusterNodeId, InViewportId, InMediaOutput, SyncPolicy)
21 Пустое тело функции.
```

<a id="sym-808627"></a>

## FDisplayClusterMediaCaptureViewportFull::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportFull.cpp, строка 25 · function

```
bool FDisplayClusterMediaCaptureViewportFull::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

AST · строки 25–44

```
27 Если (const ADisplayClusterRootActor* const ActiveRootActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
29   Если (const UDisplayClusterConfigurationData* const ConfigData = ActiveRootActor->GetConfigData())
31     Объявляет — const FString& NodeId = GetClusterNodeId();
32     Объявляет — const FString& ViewportId = GetViewportId();
33     Если (const UDisplayClusterConfigurationViewport* const ViewportCfg = ConfigData->GetViewport(NodeId, ViewportId))
35       Объявляет — const FIntRect ViewportRect = ViewportCfg->Region.ToRect();
36       Записывает в OutSize значение FIntPoint(ViewportRect.Width(), ViewportRect.Height())
38       Возвращает true
43 Возвращает false
```

<a id="sym-808628"></a>

## FDisplayClusterMediaCaptureViewportFull::FDisplayClusterMediaCaptureViewportFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportFull.h, строка 16 · prototype

```
FDisplayClusterMediaCaptureViewportFull::FDisplayClusterMediaCaptureViewportFull(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808626)

<a id="sym-808629"></a>

## FDisplayClusterMediaCaptureViewportFull::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportFull.h, строка 27 · prototype

```
bool FDisplayClusterMediaCaptureViewportFull::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808627)

Комментарий исходника

```
Provides default capture size from config
```

<a id="sym-808630"></a>

## FDisplayClusterMediaCaptureViewportTile::FDisplayClusterMediaCaptureViewportTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportTile.cpp, строка 8 · function

```
FDisplayClusterMediaCaptureViewportTile::FDisplayClusterMediaCaptureViewportTile(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,const FIntPoint & InTilePosition,UMediaOutput * InMediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

AST · строки 8–23

```
16 Инициализирует — : FDisplayClusterMediaCaptureViewportBase( InMediaId, InClusterNodeId, DisplayClusterMediaHelpers::GenerateTileViewportName(InViewportId, InTilePosition), InMediaOutput, SyncPolicy)
22 Пустое тело функции.
```

<a id="sym-808631"></a>

## FDisplayClusterMediaCaptureViewportTile::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportTile.cpp, строка 25 · function

```
bool FDisplayClusterMediaCaptureViewportTile::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

AST · строки 25–50

```
47 Записывает в OutSize значение { 64, 64 }
49 Возвращает true
```

<a id="sym-808632"></a>

## FDisplayClusterMediaCaptureViewportTile::FDisplayClusterMediaCaptureViewportTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportTile.h, строка 16 · prototype

```
FDisplayClusterMediaCaptureViewportTile::FDisplayClusterMediaCaptureViewportTile(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,const FIntPoint & TilePosition,UMediaOutput * MediaOutput,UDisplayClusterMediaOutputSynchronizationPolicy * SyncPolicy)
```

[Разбор связанной реализации](symbols-0809.md#sym-808630)

<a id="sym-808633"></a>

## FDisplayClusterMediaCaptureViewportTile::GetCaptureSizeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Capture/DisplayClusterMediaCaptureViewportTile.h, строка 28 · prototype

```
bool FDisplayClusterMediaCaptureViewportTile::GetCaptureSizeFromConfig(FIntPoint & OutSize) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808631)

Комментарий исходника

```
~ Begin FDisplayClusterMediaCaptureViewport
```

<a id="sym-808634"></a>

## FDisplayClusterMediaBase::IsLateOCIO

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.cpp, строка 7 · function

```
bool FDisplayClusterMediaBase::IsLateOCIO() const
```

AST · строки 7–19

```
9 Если (IsInGameThread())
11   Возвращает LateOCIOConfiguration.bLateOCIO
13 Иначе
13   Если (IsInRenderingThread())
15     Возвращает LateOCIOConfiguration_RT.bLateOCIO
18 Возвращает false
```

<a id="sym-808635"></a>

## FDisplayClusterMediaBase::IsTransferPQ

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.cpp, строка 21 · function

```
bool FDisplayClusterMediaBase::IsTransferPQ(bool bConsideringLateOCIOState) const
```

AST · строки 21–37

```
23 Если (IsInGameThread())
25   Возвращает bConsideringLateOCIOState ? LateOCIOConfiguration.bLateOCIO && LateOCIOConfiguration.bTransferPQ : LateOCIOConfiguration.bTransferPQ
29 Иначе
29   Если (IsInRenderingThread())
31     Возвращает bConsideringLateOCIOState ? LateOCIOConfiguration_RT.bLateOCIO && LateOCIOConfiguration_RT.bTransferPQ : LateOCIOConfiguration_RT.bTransferPQ
36 Возвращает false
```

<a id="sym-808636"></a>

## FDisplayClusterMediaBase::SetLateOCIO

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.cpp, строка 39 · function

```
void FDisplayClusterMediaBase::SetLateOCIO(const FLateOCIOData & NewLateOCIOConfiguration)
```

AST · строки 39–59

```
41 Если (IsInGameThread())
44   Если (NewLateOCIOConfiguration != LateOCIOConfiguration)
46     Вызывает HandleLateOCIOChanged(NewLateOCIOConfiguration)
50   Записывает в LateOCIOConfiguration значение NewLateOCIOConfiguration
53   Вызывает ENQUEUE_RENDER_COMMAND(DCMediaUpdateOCIOState)( [This = AsShared(), SetNewLateOCIO = LateOCIOConfiguration](FRHICommandListImmediate& RHICmdList) { This->LateOCIOConfiguration_RT = SetNewLateOCIO; })
```

<a id="sym-808637"></a>

## FDisplayClusterMediaBase::SetLateOCIO::__anon87382d290102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.cpp, строка 55 · function

```
FDisplayClusterMediaBase::SetLateOCIO::__anon87382d290102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [This = AsShared(), SetNewLateOCIO = LateOCIOConfiguration]
56 Записывает в This->LateOCIOConfiguration_RT значение SetNewLateOCIO
```

<a id="sym-808638"></a>

## FDisplayClusterMediaBase::FDisplayClusterMediaBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 17 · function

```
FDisplayClusterMediaBase::FDisplayClusterMediaBase(const FString & InMediaId,const FString & InClusterNodeId)
```

AST · строки 17–20

```
18 Инициализирует — : MediaId(InMediaId) , ClusterNodeId(InClusterNodeId)
20 Пустое тело функции.
```

<a id="sym-808639"></a>

## FDisplayClusterMediaBase::~FDisplayClusterMediaBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 22 · prototype

```
FDisplayClusterMediaBase::~FDisplayClusterMediaBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808640"></a>

## FDisplayClusterMediaBase::GetMediaId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 27 · function

```
const FString & FDisplayClusterMediaBase::GetMediaId() const
```

Границы Ctags · строки 27–30

```
29 Возвращает MediaId
```

<a id="sym-808641"></a>

## FDisplayClusterMediaBase::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 33 · function

```
const FString & FDisplayClusterMediaBase::GetClusterNodeId() const
```

Границы Ctags · строки 33–36

```
35 Возвращает ClusterNodeId
```

<a id="sym-808642"></a>

## FDisplayClusterMediaBase::IsLateOCIO

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 39 · prototype

```
bool FDisplayClusterMediaBase::IsLateOCIO() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808634)

Комментарий исходника

```
Whether late OCIO is active on current frame
```

<a id="sym-808643"></a>

## FDisplayClusterMediaBase::IsTransferPQ

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 46 · prototype

```
bool FDisplayClusterMediaBase::IsTransferPQ(bool bConsideringLateOCIOState=true) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808635)

Комментарий исходника

```
Is PQ transfer required?

@param bConsideringLateOCIOState - Should the OCIO on/off state be logically AND-ed with the PQ on/off state
```

<a id="sym-808644"></a>

## FDisplayClusterMediaBase::FLateOCIOData::operator ==

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 60 · function

```
bool FDisplayClusterMediaBase::FLateOCIOData::operator ==(const FLateOCIOData & Other)
```

AST · строки 60–68

```
62 Объявляет — const bool bSameEnabledState = (this->bLateOCIO == Other.bLateOCIO);
63 Объявляет — const bool bSamePQ = (this->bTransferPQ == Other.bTransferPQ);
65 Объявляет — const bool bEqual = (bSameEnabledState && bSamePQ);
67 Возвращает bEqual
```

<a id="sym-808645"></a>

## FDisplayClusterMediaBase::SetLateOCIO

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 72 · prototype

```
void FDisplayClusterMediaBase::SetLateOCIO(const FLateOCIOData & NewLateOCIOConfiguration)
```

[Разбор связанной реализации](symbols-0809.md#sym-808636)

Комментарий исходника

```
Set late OCIO configuration by children
```

<a id="sym-808646"></a>

## FDisplayClusterMediaBase::HandleLateOCIOChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaBase.h, строка 75 · function

```
void FDisplayClusterMediaBase::HandleLateOCIOChanged(const FLateOCIOData & NewLateOCIOConfiguration)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-808647"></a>

## FDisplayClusterMediaCameraCommon::FDisplayClusterMediaCameraCommon

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.cpp, строка 12 · function

```
FDisplayClusterMediaCameraCommon::FDisplayClusterMediaCameraCommon(const FString & InCameraId)
```

AST · строки 12–15

```
13 Инициализирует — : CameraId(InCameraId)
14 Пустое тело функции.
```

<a id="sym-808648"></a>

## FDisplayClusterMediaCameraCommon::GetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.cpp, строка 17 · function

```
UDisplayClusterICVFXCameraComponent * FDisplayClusterMediaCameraCommon::GetCameraComponent() const
```

AST · строки 17–28

```
19 Если (const ADisplayClusterRootActor* const DCRA = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
21   Если (UDisplayClusterICVFXCameraComponent* ICVFXCameraComponent = DCRA->GetComponentByName<UDisplayClusterICVFXCameraComponent>(CameraId))
23     Возвращает IsValid(ICVFXCameraComponent) ? ICVFXCameraComponent : nullptr
27 Возвращает nullptr
```

<a id="sym-808649"></a>

## FDisplayClusterMediaCameraCommon::GetLateOCIOParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.cpp, строка 30 · function

```
void FDisplayClusterMediaCameraCommon::GetLateOCIOParameters(bool & bOutLateOCIOEnabled,bool & bOutTransferPQ) const
```

AST · строки 30–52

```
32 Если (const UDisplayClusterICVFXCameraComponent* const ICVFXCameraComponent = GetCameraComponent())
35   Объявляет — const bool bEnabledOCIO = ICVFXCameraComponent->CameraSettings.CameraOCIO.AllNodesOCIOConfiguration.bIsEnabled;
37   Объявляет — const bool bEnabledMedia = ICVFXCameraComponent->CameraSettings.RenderSettings.Media.bEnable;
39   Объявляет — const bool bValidPerNodeOCIO = HasAnyValidPerNodeOCIOConfiguration();
42   Записывает в bOutLateOCIOEnabled значение bEnabledOCIO && bEnabledMedia && bValidPerNodeOCIO
44   Записывает в bOutTransferPQ значение true
46 Иначе
49   Записывает в bOutLateOCIOEnabled значение false
50   Записывает в bOutTransferPQ значение true
```

<a id="sym-808650"></a>

## FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.cpp, строка 54 · function

```
bool FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration() const
```

AST · строки 54–69

```
56 Если (const UDisplayClusterICVFXCameraComponent* const ICVFXCamera = GetCameraComponent())
59   Объявляет — const bool bHasValidPerNodeOCIO = ICVFXCamera->GetCameraSettingsICVFX().CameraOCIO.PerNodeOCIOProfiles.ContainsByPredicate( [](const FDisplayClusterConfigurationOCIOProfile& Item) { return Item.bIsEnabled && Item.ColorConfiguration.IsValid() && !Item.ApplyOCIOToObjects.IsEmpty(); });
65   Возвращает bHasValidPerNodeOCIO
68 Возвращает false
```

<a id="sym-808651"></a>

## FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration::__anona4ac16600102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.cpp, строка 61 · function

```
FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration::__anona4ac16600102(const FDisplayClusterConfigurationOCIOProfile& Item)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Возвращает Item.bIsEnabled && Item.ColorConfiguration.IsValid() && !Item.ApplyOCIOToObjects.IsEmpty()
```

<a id="sym-808652"></a>

## FDisplayClusterMediaCameraCommon::FDisplayClusterMediaCameraCommon

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.h, строка 17 · prototype

```
FDisplayClusterMediaCameraCommon::FDisplayClusterMediaCameraCommon(const FString & CameraId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808647)

<a id="sym-808653"></a>

## FDisplayClusterMediaCameraCommon::~FDisplayClusterMediaCameraCommon

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.h, строка 18 · prototype

```
FDisplayClusterMediaCameraCommon::~FDisplayClusterMediaCameraCommon()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808654"></a>

## FDisplayClusterMediaCameraCommon::GetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.h, строка 23 · prototype

```
UDisplayClusterICVFXCameraComponent * FDisplayClusterMediaCameraCommon::GetCameraComponent() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808648)

Комментарий исходника

```
Finds an ICVFX camera component by name, otherwise nullptr
```

<a id="sym-808655"></a>

## FDisplayClusterMediaCameraCommon::GetLateOCIOParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.h, строка 26 · prototype

```
void FDisplayClusterMediaCameraCommon::GetLateOCIOParameters(bool & bOutLateOCIOEnabled,bool & bOutTransferPQ) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808649)

Комментарий исходника

```
Returns late OCIO parameters of the current camera
```

<a id="sym-808656"></a>

## FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Common/DisplayClusterMediaCameraCommon.h, строка 31 · prototype

```
bool FDisplayClusterMediaCameraCommon::HasAnyValidPerNodeOCIOConfiguration() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808650)

Комментарий исходника

```
Checks whether any valid per-node OCIO configuration is set
```

<a id="sym-808657"></a>

## DisplayClusterMediaHelpers::MediaId::GenerateMediaId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 16 · function

```
FString DisplayClusterMediaHelpers::MediaId::GenerateMediaId(EMediaDeviceType DeviceType,EMediaOwnerType OwnerType,const FString & NodeId,const FString & DCRAName,const FString & OwnerName,uint8 Index,const FIntPoint * InTilePos)
```

AST · строки 16–65

```
18 Если (DeviceType == EMediaDeviceType::Input)
20   Выбор ветви — switch (OwnerType)
22     Ветка EMediaOwnerType::Backbuffer
23       Возвращает FString::Printf(TEXT("%s_%s_backbuffer_input"), *NodeId, *DCRAName)
25     Ветка EMediaOwnerType::Viewport
26       Возвращает InTilePos ? FString::Printf(TEXT("%s_%s_%s_viewport_tile_%d_%d_input"), *NodeId, *DCRAName, *OwnerName, InTilePos->X, InTilePos->Y) : FString::Printf(TEXT("%s_%s_%s_viewport_input"), *NodeId, *DCRAName, *OwnerName)
30     Ветка EMediaOwnerType::ICVFXCamera
31       Возвращает InTilePos ? FString::Printf(TEXT("%s_%s_%s_icvfx_tile_%d_%d_input"), *NodeId, *DCRAName, *OwnerName, InTilePos->X, InTilePos->Y) : FString::Printf(TEXT("%s_%s_%s_icvfx_input"), *NodeId, *DCRAName, *OwnerName)
35     Ветка default
36       Вызывает checkNoEntry()
39 Иначе
39   Если (DeviceType == EMediaDeviceType::Output)
41     Выбор ветви — switch (OwnerType)
43       Ветка EMediaOwnerType::Backbuffer
44         Возвращает InTilePos ? FString::Printf(TEXT("%s_%s_backbuffer_tile_%d_%d_capture_%u"), *NodeId, *DCRAName, InTilePos->X, InTilePos->Y, Index) : FString::Printf(TEXT("%s_%s_backbuffer_capture_%u"), *NodeId, *DCRAName, Index)
48       Ветка EMediaOwnerType::Viewport
49         Возвращает InTilePos ? FString::Printf(TEXT("%s_%s_%s_viewport_tile_%d_%d_capture_%u"), *NodeId, *DCRAName, *OwnerName, InTilePos->X, InTilePos->Y, Index) : FString::Printf(TEXT("%s_%s_%s_viewport_capture_%u"), *NodeId, *DCRAName, *OwnerName, Index)
53       Ветка EMediaOwnerType::ICVFXCamera
54         Возвращает InTilePos ? FString::Printf(TEXT("%s_%s_%s_icvfx_tile_%d_%d_capture_%u"), *NodeId, *DCRAName, *OwnerName, InTilePos->X, InTilePos->Y, Index) : FString::Printf(TEXT("%s_%s_%s_icvfx_capture_%u"), *NodeId, *DCRAName, *OwnerName, Index)
56         Операция — ;
58       Ветка default
59         Вызывает checkNoEntry()
64 Возвращает FString()
```

<a id="sym-808658"></a>

## DisplayClusterMediaHelpers::GenerateICVFXViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 69 · function

```
FString DisplayClusterMediaHelpers::GenerateICVFXViewportName(const FString & ClusterNodeId,const FString & ICVFXCameraName)
```

AST · строки 69–72

```
71 Возвращает FString::Printf(TEXT("%s_icvfx_%s_incamera"), *ClusterNodeId, *ICVFXCameraName)
```

<a id="sym-808659"></a>

## DisplayClusterMediaHelpers::GenerateTileViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 75 · function

```
FString DisplayClusterMediaHelpers::GenerateTileViewportName(const FString & InViewportId,const FIntPoint & InTilePos)
```

AST · строки 75–78

```
77 Возвращает FString::Printf(TEXT("%s_tile_%d_%d"), *InViewportId, InTilePos.X, InTilePos.Y)
```

<a id="sym-808660"></a>

## DisplayClusterMediaHelpers::GenerateICVFXTileViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 80 · function

```
FString DisplayClusterMediaHelpers::GenerateICVFXTileViewportName(const FString & ClusterNodeId,const FString & ICVFXCameraName,const FIntPoint & InTilePos)
```

AST · строки 80–86

```
82 Объявляет — const FString BaseCameraViewportId = GenerateICVFXViewportName(ClusterNodeId, ICVFXCameraName);
83 Объявляет — const FString CameraTileViewportId = GenerateTileViewportName(BaseCameraViewportId, InTilePos);
85 Возвращает CameraTileViewportId
```

<a id="sym-808661"></a>

## DisplayClusterMediaHelpers::ResampleTextureImpl_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 89 · function

```
void DisplayClusterMediaHelpers::ResampleTextureImpl_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture,const FIntRect & SrcRect,const FIntRect & DstRect)
```

AST · строки 89–147

```
91 Объявляет — FRHIRenderPassInfo RPInfo(DstTexture, ERenderTargetActions::Load_Store);
92 Вызывает RHICmdList.Transition(FRHITransitionInfo(DstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
94 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("DisaplyClusterMedia_ResampleTexture"))
96 Объявляет — FIntVector SrcSizeXYZ = SrcTexture->GetSizeXYZ();
97 Объявляет — FIntVector DstSizeXYZ = DstTexture->GetSizeXYZ();
99 Объявляет — FIntPoint SrcSize(SrcSizeXYZ.X, SrcSizeXYZ.Y);
100 Объявляет — FIntPoint DstSize(DstSizeXYZ.X, DstSizeXYZ.Y);
102 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.0f, DstSize.X, DstSize.Y, 1.0f)
104 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
105 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
107 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
108 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
109 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
112 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
113 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
114 Объявляет — TShaderMapRef<TScreenPixelShader> PixelShader(ShaderMap);
115 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
118   Завершает вызов без значения
121 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
122 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
123 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
124 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
126 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
128 Объявляет — FRHISamplerState* SamplerState = (SrcRect.Size() != DstRect.Size()) ? TStaticSamplerState<SF_Bilinear>::GetRHI() : TStaticSamplerState<SF_Point>::GetRHI();
130 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SamplerState, SrcTexture)
135 Вызывает UE::Renderer::PostProcess::DrawRectangle( RHICmdList, VertexShader, DstRect.Min.X, DstRect.Min.Y, DstRect.Size().X, DstRect.Size().Y, SrcRect.Min.X, SrcRect.Min.Y, SrcRect.Size().X, SrcRect.Size().Y, DstSize, SrcSize )
145 Вызывает RHICmdList.EndRenderPass()
146 Вызывает RHICmdList.Transition(FRHITransitionInfo(DstTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-808662"></a>

## DisplayClusterMediaHelpers::ResampleTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 149 · function

```
void DisplayClusterMediaHelpers::ResampleTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture,const FIntRect & SrcRect,const FIntRect & DstRect)
```

AST · строки 149–166

```
151 Вызывает check(SrcTexture)
152 Вызывает check(DstTexture)
154 Объявляет — const bool bSrcSrgb = EnumHasAnyFlags(SrcTexture->GetFlags(), TexCreate_SRGB);
155 Объявляет — const bool bDstSrgb = EnumHasAnyFlags(DstTexture->GetFlags(), TexCreate_SRGB);
158 Если (bSrcSrgb && !bDstSrgb)
160   Вызывает ResampleTextureImpl_RenderThread<FScreenPSsRGBSource>(RHICmdList, SrcTexture, DstTexture, SrcRect, DstRect)
162 Иначе
164   Вызывает ResampleTextureImpl_RenderThread<FScreenPS>(RHICmdList, SrcTexture, DstTexture, SrcRect, DstRect)
```

<a id="sym-808663"></a>

## DisplayClusterMediaHelpers::IsValidLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 168 · function

```
bool DisplayClusterMediaHelpers::IsValidLayout(const FIntPoint & TileLayout,const FIntPoint & MaxLayout)
```

AST · строки 168–177

```
170 Объявляет — const bool bValidX = TileLayout.X > 0 && TileLayout.X <= MaxLayout.X;
171 Объявляет — const bool bValidY = TileLayout.Y > 0 && TileLayout.Y <= MaxLayout.Y;
172 Объявляет — const bool bNot1by1 = TileLayout.X > 1 || TileLayout.Y > 1;
174 Объявляет — const bool bIsValid = bValidX && bValidY && bNot1by1;
176 Возвращает bIsValid
```

<a id="sym-808664"></a>

## DisplayClusterMediaHelpers::IsValidTileCoordinate

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.cpp, строка 179 · function

```
bool DisplayClusterMediaHelpers::IsValidTileCoordinate(const FIntPoint & TilePosition,const FIntPoint & TileLayout)
```

AST · строки 179–187

```
181 Объявляет — const bool bValidX = TilePosition.X >= 0 && TilePosition.X < TileLayout.X;
182 Объявляет — const bool bValidY = TilePosition.Y >= 0 && TilePosition.Y < TileLayout.Y;
184 Объявляет — const bool bIsValid = bValidX && bValidY;
186 Возвращает bIsValid
```

<a id="sym-808665"></a>

## DisplayClusterMediaHelpers::MediaId::GenerateMediaId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 31 · prototype

```
FString DisplayClusterMediaHelpers::MediaId::GenerateMediaId(EMediaDeviceType DeviceType,EMediaOwnerType OwnerType,const FString & NodeId,const FString & DCRAName,const FString & OwnerName,uint8 Index,const FIntPoint * InTilePos=nullptr)
```

[Разбор связанной реализации](symbols-0809.md#sym-808657)

Комментарий исходника

```
Generate media ID for a specific entity
```

<a id="sym-808666"></a>

## DisplayClusterMediaHelpers::GenerateICVFXViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 35 · prototype

```
FString DisplayClusterMediaHelpers::GenerateICVFXViewportName(const FString & ClusterNodeId,const FString & ICVFXCameraName)
```

[Разбор связанной реализации](symbols-0809.md#sym-808658)

Комментарий исходника

```
Generates internal ICVFX viewport IDs
```

<a id="sym-808667"></a>

## DisplayClusterMediaHelpers::GenerateTileViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 38 · prototype

```
FString DisplayClusterMediaHelpers::GenerateTileViewportName(const FString & InViewportId,const FIntPoint & InTilePos)
```

[Разбор связанной реализации](symbols-0809.md#sym-808659)

Комментарий исходника

```
Generates viewport tile IDs
```

<a id="sym-808668"></a>

## DisplayClusterMediaHelpers::GenerateICVFXTileViewportName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 41 · prototype

```
FString DisplayClusterMediaHelpers::GenerateICVFXTileViewportName(const FString & ClusterNodeId,const FString & ICVFXCameraName,const FIntPoint & InTilePos)
```

[Разбор связанной реализации](symbols-0809.md#sym-808660)

Комментарий исходника

```
Generates viewport tile IDs for an ICVFX camera
```

<a id="sym-808669"></a>

## DisplayClusterMediaHelpers::ResampleTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 44 · prototype

```
void DisplayClusterMediaHelpers::ResampleTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture,const FIntRect & SrcRect,const FIntRect & DstRect)
```

[Разбор связанной реализации](symbols-0809.md#sym-808662)

Комментарий исходника

```
Copy and resize an RHI texture
```

<a id="sym-808670"></a>

## DisplayClusterMediaHelpers::IsValidLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 47 · prototype

```
bool DisplayClusterMediaHelpers::IsValidLayout(const FIntPoint & TileLayout,const FIntPoint & MaxLayout)
```

[Разбор связанной реализации](symbols-0809.md#sym-808663)

Комментарий исходника

```
Checks whether a tile layout is valid
```

<a id="sym-808671"></a>

## DisplayClusterMediaHelpers::IsValidTileCoordinate

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaHelpers.h, строка 50 · prototype

```
bool DisplayClusterMediaHelpers::IsValidTileCoordinate(const FIntPoint & TilePosition,const FIntPoint & TileLayout)
```

[Разбор связанной реализации](symbols-0809.md#sym-808664)

Комментарий исходника

```
Checks the correctness of the coordinates of the tile in the given layout
```

<a id="sym-808672"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-808673"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMediaSync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-808674"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-808675"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMediaSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-808676"></a>

## FDisplayClusterMediaModule::FDisplayClusterMediaModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 35 · function

```
FDisplayClusterMediaModule::FDisplayClusterMediaModule()
```

AST · строки 35–38

```
36 Инициализирует — : FrameQueue(MakeShared<FDisplayClusterFrameQueue>())
37 Пустое тело функции.
```

<a id="sym-808677"></a>

## FDisplayClusterMediaModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 40 · function

```
void FDisplayClusterMediaModule::StartupModule()
```

AST · строки 40–46

```
42 Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Starting module 'DisplayClusterMedia'...")
44 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().AddRaw(this, &FDisplayClusterMediaModule::OnPreSubmitViewFamilies)
45 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FDisplayClusterMediaModule::OnEnginePreExit)
```

<a id="sym-808678"></a>

## FDisplayClusterMediaModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 48 · function

```
void FDisplayClusterMediaModule::ShutdownModule()
```

AST · строки 48–56

```
50 Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Shutting down module 'DisplayClusterMedia'...")
53 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().RemoveAll(this)
55 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-808679"></a>

## FDisplayClusterMediaModule::OnPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 58 · function

```
void FDisplayClusterMediaModule::OnPreSubmitViewFamilies(TArray<FSceneViewFamilyContext * > &)
```

AST · строки 58–67

```
61 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().RemoveAll(this)
63 Вызывает InitializeMedia()
65 Вызывает StartCapture()
66 Вызывает PlayMedia()
```

<a id="sym-808680"></a>

## FDisplayClusterMediaModule::OnEnginePreExit

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 69 · function

```
void FDisplayClusterMediaModule::OnEnginePreExit()
```

Передаёт управление ReleaseMedia без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ReleaseMedia()
```

<a id="sym-808681"></a>

## FDisplayClusterMediaModule::InitializeMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 74 · function

```
void FDisplayClusterMediaModule::InitializeMedia()
```

AST · строки 74–140

```
77 Если (IDisplayCluster::Get().GetOperationMode() != EDisplayClusterOperationMode::Cluster)
79   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "DisplayClusterMedia is available in 'cluster' operation mode only")
80   Завершает вызов без значения
84 Если (!CVarMediaEnabled.GetValueOnGameThread())
86   Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "nDisplay media subsytem is disabled by a cvar")
87   Завершает вызов без значения
91 Вызывает FrameQueue->Init()
94 Если (const ADisplayClusterRootActor* const RootActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
96   Объявляет — const FString ClusterNodeId = IDisplayCluster::Get().GetClusterMgr()->GetNodeId();
97   Объявляет — const FString RootActorName = RootActor->GetName();
99   Если (const UDisplayClusterConfigurationClusterNode* const ClusterNode = RootActor->GetConfigData()->Cluster->GetNode(ClusterNodeId))
103     Вызывает InitializeBackbufferFullFrameOutput(ClusterNode, RootActorName, ClusterNodeId)
104     Вызывает InitializeBackbufferUniformTilesOutput(ClusterNode, RootActorName, ClusterNodeId)
108     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportIt : ClusterNode->Viewports)
110       Вызывает InitializeViewportInput(ViewportIt.Value, ViewportIt.Key, RootActorName, ClusterNodeId)
111       Вызывает InitializeViewportOutput(ViewportIt.Value, ViewportIt.Key, RootActorName, ClusterNodeId)
117     Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXCameraComponents;
118     Вызывает RootActor->GetComponents(ICVFXCameraComponents)
120     Перебор — for (const UDisplayClusterICVFXCameraComponent* const ICVFXCameraComponent : ICVFXCameraComponents)
122       Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
125       Если (MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
127         Вызывает InitializeICVFXCameraFullFrameInput(ICVFXCameraComponent, RootActorName, ClusterNodeId)
128         Вызывает InitializeICVFXCameraFullFrameOutput(ICVFXCameraComponent, RootActorName, ClusterNodeId)
131       Иначе
131         Если (MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
133           Вызывает InitializeICVFXCameraUniformTilesInput(ICVFXCameraComponent, RootActorName, ClusterNodeId)
134           Вызывает InitializeICVFXCameraUniformTilesOutput(ICVFXCameraComponent, RootActorName, ClusterNodeId)
```

<a id="sym-808682"></a>

## FDisplayClusterMediaModule::ReleaseMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 142 · function

```
void FDisplayClusterMediaModule::ReleaseMedia()
```

AST · строки 142–151

```
144 Вызывает StopCapture()
145 Вызывает StopMedia()
147 Вызывает CaptureDevices.Reset()
148 Вызывает InputDevices.Reset()
150 Вызывает FrameQueue->Release()
```

<a id="sym-808683"></a>

## FDisplayClusterMediaModule::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 153 · function

```
void FDisplayClusterMediaModule::StartCapture()
```

AST · строки 153–160

```
156 Перебор — for (TPair<FString, TSharedPtr<FDisplayClusterMediaCaptureBase>>& CaptureDevice : CaptureDevices)
158   Вызывает CaptureDevice.Value->StartCapture()
```

<a id="sym-808684"></a>

## FDisplayClusterMediaModule::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 162 · function

```
void FDisplayClusterMediaModule::StopCapture()
```

AST · строки 162–169

```
165 Перебор — for (TPair<FString, TSharedPtr<FDisplayClusterMediaCaptureBase>>& CaptureDevice : CaptureDevices)
167   Вызывает CaptureDevice.Value->StopCapture()
```

<a id="sym-808685"></a>

## FDisplayClusterMediaModule::PlayMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 171 · function

```
void FDisplayClusterMediaModule::PlayMedia()
```

AST · строки 171–178

```
174 Перебор — for (TPair<FString, TSharedPtr<FDisplayClusterMediaInputBase>>& InputDevice : InputDevices)
176   Вызывает InputDevice.Value->Play()
```

<a id="sym-808686"></a>

## FDisplayClusterMediaModule::StopMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 180 · function

```
void FDisplayClusterMediaModule::StopMedia()
```

AST · строки 180–187

```
183 Перебор — for (TPair<FString, TSharedPtr<FDisplayClusterMediaInputBase>>& InputDevice : InputDevices)
185   Вызывает InputDevice.Value->Stop()
```

<a id="sym-808687"></a>

## FDisplayClusterMediaModule::InitializeBackbufferFullFrameOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 189 · function

```
void FDisplayClusterMediaModule::InitializeBackbufferFullFrameOutput(const UDisplayClusterConfigurationClusterNode * ClusterNode,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 189–222

```
191 Если (IsValid(ClusterNode))
193   Объявляет — const FDisplayClusterConfigurationMediaNodeBackbuffer& MediaSettings = ClusterNode->MediaSettings;
195   Если (MediaSettings.bEnable)
197     Объявляет — uint8 CaptureIdx = 0;
198     Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutputItem : MediaSettings.MediaOutputs)
200       Если (IsValid(MediaOutputItem.MediaOutput))
202         Объявляет — const FString MediaCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Backbuffer, ClusterNodeId, RootActorName, FString(), CaptureIdx);
207         Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing backbuffer media capture [%u]: '%ls'", CaptureIdx, *MediaCaptureId)
209         Объявляет — TSharedPtr<FDisplayClusterMediaCaptureNodeFull> NewNodeCapture = MakeShared<FDisplayClusterMediaCaptureNodeFull>( MediaCaptureId, ClusterNodeId, MediaOutputItem.MediaOutput, MediaOutputItem.OutputSyncPolicy);
215         Вызывает CaptureDevices.Emplace(MediaCaptureId, MoveTemp(NewNodeCapture))
217         Операция — ++CaptureIdx
```

<a id="sym-808688"></a>

## FDisplayClusterMediaModule::InitializeBackbufferUniformTilesOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 224 · function

```
void FDisplayClusterMediaModule::InitializeBackbufferUniformTilesOutput(const UDisplayClusterConfigurationClusterNode * ClusterNode,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 224–275

```
226 Если (IsValid(ClusterNode))
228   Объявляет — const FDisplayClusterConfigurationMediaNodeBackbuffer& MediaSettings = ClusterNode->MediaSettings;
230   Если (MediaSettings.bEnable)
232     Объявляет — const FIntPoint MaxLayout = FDisplayClusterMediaCaptureNodeTile::GetMaxTileLayout();
233     Объявляет — const bool bLayoutIsValid = DisplayClusterMediaHelpers::IsValidLayout(MediaSettings.TiledSplitLayout, MaxLayout);
236     Если (!bLayoutIsValid)
238       Если (MediaSettings.TiledMediaOutputs.Num() > 0)
240         Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "Invalid layout [%dx%d] was requested for backbuffer capture. Max layout is [%dx%d].", MediaSettings.TiledSplitLayout.X, MediaSettings.TiledSplitLayout.Y, MaxLayout.X, MaxLayout.Y)
244       Завершает вызов без значения
247     Объявляет — uint8 CaptureIdx = 0;
248     Перебор — for (const FDisplayClusterConfigurationMediaUniformTileOutput& MediaOutputTile : MediaSettings.TiledMediaOutputs)
250       Если (IsValid(MediaOutputTile.MediaOutput))
252         Объявляет — const FString MediaCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Backbuffer, ClusterNodeId, RootActorName, FString(), CaptureIdx, &MediaOutputTile.Position);
258         Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing backbuffer media capture tile [%u]:'%d,%d': '%ls'", CaptureIdx, MediaOutputTile.Position.X, MediaOutputTile.Position.Y, *MediaCaptureId)
261         Объявляет — TSharedPtr<FDisplayClusterMediaCaptureNodeTile> NewNodeCapture = MakeShared<FDisplayClusterMediaCaptureNodeTile>( MediaCaptureId, ClusterNodeId, MediaSettings.TiledSplitLayout, MediaOutputTile.Position, MediaOutputTile.MediaOutput, MediaOutputTile.OutputSyncPolicy);
268         Вызывает CaptureDevices.Emplace(MediaCaptureId, NewNodeCapture)
270         Операция — ++CaptureIdx
```

<a id="sym-808689"></a>

## FDisplayClusterMediaModule::InitializeViewportInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 277 · function

```
void FDisplayClusterMediaModule::InitializeViewportInput(const UDisplayClusterConfigurationViewport * Viewport,const FString & ViewportId,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 277–304

```
279 Если (IsValid(Viewport))
281   Объявляет — const FDisplayClusterConfigurationMediaViewport& MediaSettings = Viewport->RenderSettings.Media;
283   Если (MediaSettings.bEnable)
285     Если (MediaSettings.IsMediaInputAssigned())
287       Объявляет — const FString MediaInputId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Input, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Viewport, ClusterNodeId, RootActorName, ViewportId, 0);
292       Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing viewport media input '%ls' for viewport '%ls'", *MediaInputId, *ViewportId)
294       Объявляет — TSharedPtr<FDisplayClusterMediaInputViewportFull> NewViewportInput = MakeShared<FDisplayClusterMediaInputViewportFull>( MediaInputId, ClusterNodeId, ViewportId, MediaSettings.MediaInput.MediaSource);
300       Вызывает InputDevices.Emplace(MediaInputId, MoveTemp(NewViewportInput))
```

<a id="sym-808690"></a>

## FDisplayClusterMediaModule::InitializeViewportOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 306 · function

```
void FDisplayClusterMediaModule::InitializeViewportOutput(const UDisplayClusterConfigurationViewport * Viewport,const FString & ViewportId,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 306–341

```
308 Если (IsValid(Viewport))
310   Объявляет — const FDisplayClusterConfigurationMediaViewport& MediaSettings = Viewport->RenderSettings.Media;
312   Если (MediaSettings.bEnable)
315     Объявляет — uint8 CaptureIdx = 0;
316     Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutputItem : MediaSettings.MediaOutputs)
318       Если (IsValid(MediaOutputItem.MediaOutput))
320         Объявляет — const FString MediaCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Viewport, ClusterNodeId, RootActorName, ViewportId, CaptureIdx);
325         Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing viewport capture [%u]: '%ls' for viewport '%ls'", CaptureIdx, *MediaCaptureId, *ViewportId)
327         Объявляет — TSharedPtr<FDisplayClusterMediaCaptureViewportFull> NewViewportCapture = MakeShared<FDisplayClusterMediaCaptureViewportFull>( MediaCaptureId, ClusterNodeId, ViewportId, MediaOutputItem.MediaOutput, MediaOutputItem.OutputSyncPolicy);
334         Вызывает CaptureDevices.Emplace(MediaCaptureId, MoveTemp(NewViewportCapture))
336         Операция — ++CaptureIdx
```

<a id="sym-808691"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 343 · function

```
void FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameInput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 343–372

```
345 Если (IsValid(ICVFXCameraComponent))
347   Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
349   Если (MediaSettings.bEnable && MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
351     Если (UMediaSource* MediaSource = MediaSettings.GetMediaSource(ClusterNodeId))
353       Объявляет — const FString ICVFXCameraName = ICVFXCameraComponent->GetName();
355       Объявляет — const FString MediaInputId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Input, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, ClusterNodeId, RootActorName, ICVFXCameraName, 0);
360       Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing ICVFX media input '%ls' for camera '%ls'", *MediaInputId, *ICVFXCameraName)
362       Объявляет — TSharedPtr<FDisplayClusterMediaInputCameraFull> NewICVFXInput = MakeShared<FDisplayClusterMediaInputCameraFull>( MediaInputId, ClusterNodeId, ICVFXCameraName, MediaSource);
368       Вызывает InputDevices.Emplace(MediaInputId, MoveTemp(NewICVFXInput))
```

<a id="sym-808692"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 374 · function

```
void FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameOutput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 374–412

```
376 Если (IsValid(ICVFXCameraComponent))
378   Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
380   Если (MediaSettings.bEnable && MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
382     Объявляет — const FString ICVFXCameraName = ICVFXCameraComponent->GetName();
385     Объявляет — const TArray<FDisplayClusterConfigurationMediaOutputGroup> MediaOutputItems = MediaSettings.GetMediaOutputGroups(ClusterNodeId);
386     Объявляет — uint8 CaptureIdx = 0;
387     Перебор — for (const FDisplayClusterConfigurationMediaOutputGroup& MediaOutputItem : MediaOutputItems)
389       Если (IsValid(MediaOutputItem.MediaOutput))
391         Объявляет — const FString MediaCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, ClusterNodeId, RootActorName, ICVFXCameraName, CaptureIdx);
396         Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing ICVFX capture [%u]: '%ls' for camera '%ls'", CaptureIdx, *MediaCaptureId, *ICVFXCameraName)
398         Объявляет — TSharedPtr<FDisplayClusterMediaCaptureCameraFull> NewICVFXCapture = MakeShared<FDisplayClusterMediaCaptureCameraFull>( MediaCaptureId, ClusterNodeId, ICVFXCameraName, MediaOutputItem.MediaOutput, MediaOutputItem.OutputSyncPolicy);
405         Вызывает CaptureDevices.Emplace(MediaCaptureId, MoveTemp(NewICVFXCapture))
407         Операция — ++CaptureIdx
```

<a id="sym-808693"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 414 · function

```
void FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesInput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 414–459

```
416 Если (IsValid(ICVFXCameraComponent))
418   Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
420   Если (MediaSettings.bEnable && MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
423     Объявляет — TArray<FDisplayClusterConfigurationMediaUniformTileInput> MediaInputTiles;
424     Объявляет — const bool bMediaInputGroupFound = MediaSettings.GetMediaInputTiles(ClusterNodeId, MediaInputTiles);
426     Если (bMediaInputGroupFound)
428       Объявляет — const FString ICVFXCameraName = ICVFXCameraComponent->GetName();
430       Объявляет — uint8 Index = 0;
431       Перебор — for (const FDisplayClusterConfigurationMediaUniformTileInput& MediaInputTile : MediaInputTiles)
433         Если (IsValid(MediaInputTile.MediaSource))
435           Объявляет — const FString MediaInputId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Input, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, ClusterNodeId, RootActorName, ICVFXCameraName, static_cast<uint8>(Index), &MediaInputTile.Position);
441           Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing ICVFX media input '%ls' for camera '%ls' tile '%d,%d'", *MediaInputId, *ICVFXCameraName, MediaInputTile.Position.X, MediaInputTile.Position.Y)
444           Объявляет — TSharedPtr<FDisplayClusterMediaInputCameraTile> NewICVFXTileInput = MakeShared<FDisplayClusterMediaInputCameraTile>( MediaInputId, ClusterNodeId, ICVFXCameraName, MediaInputTile.Position, MediaInputTile.MediaSource);
451           Вызывает InputDevices.Emplace(MediaInputId, MoveTemp(NewICVFXTileInput))
453           Операция — ++Index
```

<a id="sym-808694"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 461 · function

```
void FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesOutput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

AST · строки 461–507

```
463 Если (IsValid(ICVFXCameraComponent))
465   Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
467   Если (MediaSettings.bEnable && MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
470     Объявляет — TArray<FDisplayClusterConfigurationMediaUniformTileOutput> MediaOutputTiles;
471     Объявляет — const bool bMediaOutputGroupFound = MediaSettings.GetMediaOutputTiles(ClusterNodeId, MediaOutputTiles);
473     Если (bMediaOutputGroupFound)
475       Объявляет — const FString ICVFXCameraName = ICVFXCameraComponent->GetName();
477       Объявляет — uint8 Index = 0;
478       Перебор — for (const FDisplayClusterConfigurationMediaUniformTileOutput& MediaOutputTile : MediaOutputTiles)
480         Если (IsValid(MediaOutputTile.MediaOutput))
482           Объявляет — const FString MediaOutputId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, ClusterNodeId, RootActorName, ICVFXCameraName, static_cast<uint8>(Index), &MediaOutputTile.Position);
488           Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Initializing ICVFX media output '%ls' for camera '%ls' tile '%d,%d'", *MediaOutputId, *ICVFXCameraName, MediaOutputTile.Position.X, MediaOutputTile.Position.Y)
491           Объявляет — TSharedPtr<FDisplayClusterMediaCaptureCameraTile> NewICVFXTileOutput = MakeShared<FDisplayClusterMediaCaptureCameraTile>( MediaOutputId, ClusterNodeId, ICVFXCameraName, MediaOutputTile.Position, MediaOutputTile.MediaOutput, MediaOutputTile.OutputSyncPolicy);
499           Вызывает CaptureDevices.Emplace(MediaOutputId, MoveTemp(NewICVFXTileOutput))
501           Операция — ++Index
```

<a id="sym-808695"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.cpp, строка 509 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterMediaModule,DisplayClusterMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-808696"></a>

## FDisplayClusterMediaModule::FDisplayClusterMediaModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 26 · prototype

```
FDisplayClusterMediaModule::FDisplayClusterMediaModule()
```

[Разбор связанной реализации](symbols-0809.md#sym-808676)

<a id="sym-808697"></a>

## FDisplayClusterMediaModule::~FDisplayClusterMediaModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 27 · prototype

```
FDisplayClusterMediaModule::~FDisplayClusterMediaModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808698"></a>

## FDisplayClusterMediaModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 32 · prototype

```
void FDisplayClusterMediaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0809.md#sym-808677)

Комментарий исходника

```
~ Begin IModuleInterface Implementation
```

<a id="sym-808699"></a>

## FDisplayClusterMediaModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 33 · prototype

```
void FDisplayClusterMediaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0809.md#sym-808678)

<a id="sym-808700"></a>

## FDisplayClusterMediaModule::InitializeMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 39 · prototype

```
void FDisplayClusterMediaModule::InitializeMedia()
```

[Разбор связанной реализации](symbols-0809.md#sym-808681)

Комментарий исходника

```
Initialize all media internals (from instance)
```

<a id="sym-808701"></a>

## FDisplayClusterMediaModule::ReleaseMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 42 · prototype

```
void FDisplayClusterMediaModule::ReleaseMedia()
```

[Разбор связанной реализации](symbols-0809.md#sym-808682)

Комментарий исходника

```
Release all media internals
```

<a id="sym-808702"></a>

## FDisplayClusterMediaModule::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 45 · prototype

```
void FDisplayClusterMediaModule::StartCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808683)

Комментарий исходника

```
Start media capture (all sources)
```

<a id="sym-808703"></a>

## FDisplayClusterMediaModule::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 48 · prototype

```
void FDisplayClusterMediaModule::StopCapture()
```

[Разбор связанной реализации](symbols-0809.md#sym-808684)

Комментарий исходника

```
Stop media capture (all sources)
```

<a id="sym-808704"></a>

## FDisplayClusterMediaModule::PlayMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 51 · prototype

```
void FDisplayClusterMediaModule::PlayMedia()
```

[Разбор связанной реализации](symbols-0809.md#sym-808685)

Комментарий исходника

```
Start playing media (all inputs)
```

<a id="sym-808705"></a>

## FDisplayClusterMediaModule::StopMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 54 · prototype

```
void FDisplayClusterMediaModule::StopMedia()
```

[Разбор связанной реализации](symbols-0809.md#sym-808686)

Комментарий исходника

```
Stop playing media (all inputs)
```

<a id="sym-808706"></a>

## FDisplayClusterMediaModule::InitializeBackbufferFullFrameOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 59 · prototype

```
void FDisplayClusterMediaModule::InitializeBackbufferFullFrameOutput(const UDisplayClusterConfigurationClusterNode * ClusterNode,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808687)

Комментарий исходника

```
Backbuffer output initializer (full frame)
```

<a id="sym-808707"></a>

## FDisplayClusterMediaModule::InitializeBackbufferUniformTilesOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 62 · prototype

```
void FDisplayClusterMediaModule::InitializeBackbufferUniformTilesOutput(const UDisplayClusterConfigurationClusterNode * ClusterNode,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808688)

Комментарий исходника

```
Backbuffer output initializer (uniform tiles)
```

<a id="sym-808708"></a>

## FDisplayClusterMediaModule::InitializeViewportInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 65 · prototype

```
void FDisplayClusterMediaModule::InitializeViewportInput(const UDisplayClusterConfigurationViewport * Viewport,const FString & ViewportId,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808689)

Комментарий исходника

```
Viewport input initializer
```

<a id="sym-808709"></a>

## FDisplayClusterMediaModule::InitializeViewportOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 68 · prototype

```
void FDisplayClusterMediaModule::InitializeViewportOutput(const UDisplayClusterConfigurationViewport * Viewport,const FString & ViewportId,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808690)

Комментарий исходника

```
Viewport output initializer
```

<a id="sym-808710"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 71 · prototype

```
void FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameInput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808691)

Комментарий исходника

```
ICVFX camera input initializer (full frame)
```

<a id="sym-808711"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 74 · prototype

```
void FDisplayClusterMediaModule::InitializeICVFXCameraFullFrameOutput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808692)

Комментарий исходника

```
ICVFX camera output initializer (full frame)
```

<a id="sym-808712"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesInput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 77 · prototype

```
void FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesInput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808693)

Комментарий исходника

```
ICVFX camera input initializer (uniform tiles)
```

<a id="sym-808713"></a>

## FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 80 · prototype

```
void FDisplayClusterMediaModule::InitializeICVFXCameraUniformTilesOutput(const UDisplayClusterICVFXCameraComponent * ICVFXCameraComponent,const FString & RootActorName,const FString & ClusterNodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808694)

Комментарий исходника

```
ICVFX camera output initializer (uniform tiles)
```

<a id="sym-808714"></a>

## FDisplayClusterMediaModule::OnPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 85 · prototype

```
void FDisplayClusterMediaModule::OnPreSubmitViewFamilies(TArray<FSceneViewFamilyContext * > &)
```

[Разбор связанной реализации](symbols-0809.md#sym-808679)

Комментарий исходника

```
PreSubmitViewFamilies event handler. It's used to initialize media on start.
```

<a id="sym-808715"></a>

## FDisplayClusterMediaModule::OnEnginePreExit

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/DisplayClusterMediaModule.h, строка 88 · prototype

```
void FDisplayClusterMediaModule::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0809.md#sym-808680)

Комментарий исходника

```
EnginePreExit event handler
```

<a id="sym-808716"></a>

## FDisplayClusterMediaInputBase::FDisplayClusterMediaInputBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 58 · function

```
FDisplayClusterMediaInputBase::FDisplayClusterMediaInputBase(const FString & InMediaId,const FString & InClusterNodeId,UMediaSource * InMediaSource)
```

AST · строки 58–86

```
63 Инициализирует — : FDisplayClusterMediaBase(InMediaId, InClusterNodeId)
65 Вызывает checkSlow(InMediaSource)
66 Записывает в MediaSource значение DuplicateObject(InMediaSource, GetTransientPackage())
67 Вызывает checkSlow(MediaSource)
70 Записывает в MediaPlayer значение NewObject<UMediaPlayer>()
71 Если (MediaPlayer)
73   Вызывает MediaPlayer->SetLooping(false)
74   Записывает в MediaPlayer->PlayOnOpen значение false
77   Записывает в MediaTexture значение NewObject<UMediaTexture>()
78   Если (MediaTexture)
80     Записывает в MediaTexture->NewStyleOutput значение true
81     Вызывает MediaTexture->SetRenderMode(UMediaTexture::ERenderMode::JustInTime)
82     Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
83     Вызывает MediaTexture->UpdateResource()
```

<a id="sym-808717"></a>

## FDisplayClusterMediaInputBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 89 · function

```
void FDisplayClusterMediaInputBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 89–94

```
91 Вызывает Collector.AddReferencedObject(MediaSource)
92 Вызывает Collector.AddReferencedObject(MediaPlayer)
93 Вызывает Collector.AddReferencedObject(MediaTexture)
```

<a id="sym-808718"></a>

## FDisplayClusterMediaInputBase::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 96 · function

```
bool FDisplayClusterMediaInputBase::Play()
```

AST · строки 96–112

```
98 Если (MediaSource && MediaPlayer && MediaTexture)
100   Записывает в MediaPlayer->PlayOnOpen значение true
101   Вызывает MediaPlayer->OnMediaEvent().AddRaw(this, &FDisplayClusterMediaInputBase::OnMediaEvent)
103   Записывает в bWasPlayerStarted значение MediaPlayer->OpenSource(MediaSource)
105   Объявляет — static FName RiverMaxPlayerName(TEXT("RivermaxMedia"));
106   Записывает в bRunningRivermaxMedia значение MediaPlayer->GetPlayerName() == RiverMaxPlayerName
108   Возвращает bWasPlayerStarted
111 Возвращает false
```

<a id="sym-808719"></a>

## FDisplayClusterMediaInputBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 114 · function

```
void FDisplayClusterMediaInputBase::Stop()
```

AST · строки 114–124

```
116 Если (MediaPlayer)
118   Записывает в bWasPlayerStarted значение false
119   Вызывает MediaPlayer->Close()
120   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
123 Записывает в bRunningRivermaxMedia значение false
```

<a id="sym-808720"></a>

## FDisplayClusterMediaInputBase::OverrideTextureRegions_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 126 · function

```
void FDisplayClusterMediaInputBase::OverrideTextureRegions_RenderThread(FIntRect & InOutSrcRect,FIntRect & InOutDstRect) const
```

AST · строки 126–159

```
128 Объявляет — const FIntPoint SrcSize = InOutSrcRect.Size();
129 Объявляет — const FIntPoint DstSize = InOutDstRect.Size();
130 Если (SrcSize == DstSize)
132   Завершает вызов без значения
139 Если (bRunningRivermaxMedia && CVarTempRivermaxCropWorkaround.GetValueOnRenderThread())
141   Объявляет — const int32 ExtraPixelsThreshold = CVarTempRivermaxExtraPixelsThreshold.GetValueOnRenderThread();
144   Если (SrcSize.Y == DstSize.Y && SrcSize.X >= DstSize.X && (SrcSize.X - DstSize.X) <= ExtraPixelsThreshold)
149     Записывает в InOutSrcRect.Max.X значение InOutSrcRect.Min.X + DstSize.X
151     Завершает вызов без значения
155   Объявляет — const int32 ExtraPixelsRemove = CVarTempRivermaxExtraPixelsRemove.GetValueOnRenderThread();
157   Обновляет InOutSrcRect.Max.X операцией -= с ExtraPixelsRemove
```

<a id="sym-808721"></a>

## FDisplayClusterMediaInputBase::ImportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 161 · function

```
void FDisplayClusterMediaInputBase::ImportMediaData_RenderThread(FRHICommandListImmediate & RHICmdList,const FMediaInputTextureInfo & TextureInfo)
```

AST · строки 161–192

```
163 Вызывает UE_LOGF(LogDisplayClusterMedia, Verbose, "MediaInput '%ls': importing texture on RT frame '%llu'...", *GetMediaId(), GFrameCounterRenderThread)
166 Вызывает MediaTexture->JustInTimeRender()
168 Объявляет — FRHITexture* SrcTexture = MediaTexture->GetResource() ? MediaTexture->GetResource()->GetTextureRHI().GetReference() : nullptr;
169 Объявляет — FRHITexture* const DstTexture = TextureInfo.Texture;
171 Если (!SrcTexture || !DstTexture)
173   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "MediaInput '%ls': wrong texture on RT frame '%llu'...", *GetMediaId(), GFrameCounterRenderThread)
174   Завершает вызов без значения
179 Объявляет — FIntRect SrcRect{ { 0, 0 }, SrcTexture->GetDesc().Extent };
180 Объявляет — FIntRect DstRect{ TextureInfo.Region };
181 Вызывает OverrideTextureRegions_RenderThread(SrcRect, DstRect)
184 Если (IsLateOCIO())
186   Вызывает ImportMediaDataOCIO_RenderThread(RHICmdList, SrcTexture, SrcRect, DstTexture, DstRect, TextureInfo.OCIOPassResources)
188 Иначе
190   Вызывает ImportMediaDataDirect_RenderThread(RHICmdList, SrcTexture, SrcRect, DstTexture, DstRect)
```

<a id="sym-808722"></a>

## FDisplayClusterMediaInputBase::ImportMediaDataDirect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 194 · function

```
void FDisplayClusterMediaInputBase::ImportMediaDataDirect_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,const FIntRect & SrcRect,FRHITexture * DstTexture,const FIntRect & DstRect)
```

AST · строки 194–224

```
196 Если (!SrcTexture || !DstTexture)
198   Завершает вызов без значения
201 Объявляет — const bool bSrcSrgb = EnumHasAnyFlags(SrcTexture->GetFlags(), TexCreate_SRGB);
202 Объявляет — const bool bDstSrgb = EnumHasAnyFlags(DstTexture->GetFlags(), TexCreate_SRGB);
204 Объявляет — const bool bSameSrgb = (bSrcSrgb == bDstSrgb);
205 Объявляет — const bool bSameFormat = (SrcTexture->GetDesc().Format == DstTexture->GetDesc().Format);
206 Объявляет — const bool bSameSize = (SrcRect.Size() == DstRect.Size());
208 Объявляет — const bool bCanCopy = (bSameFormat && bSameSize && bSameSrgb);
211 Если (bCanCopy)
213   Объявляет — FRHICopyTextureInfo CopyInfo;
214   Записывает в CopyInfo.SourcePosition значение FIntVector(SrcRect.Min.X, SrcRect.Min.Y, 0)
215   Записывает в CopyInfo.DestPosition значение FIntVector(DstRect.Min.X, DstRect.Min.Y, 0)
216   Записывает в CopyInfo.Size значение FIntVector(DstRect.Size().X, DstRect.Size().Y, 1)
218   Вызывает TransitionAndCopyTexture(RHICmdList, SrcTexture, DstTexture, CopyInfo)
220 Иначе
222   Вызывает DisplayClusterMediaHelpers::ResampleTexture_RenderThread(RHICmdList, SrcTexture, DstTexture, SrcRect, DstRect)
```

<a id="sym-808723"></a>

## FDisplayClusterMediaInputBase::ImportMediaDataOCIO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 226 · function

```
void FDisplayClusterMediaInputBase::ImportMediaDataOCIO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InSrcTexture,const FIntRect & InSrcRect,FRHITexture * InDstTexture,const FIntRect & InDstRect,const FOpenColorIORenderPassResources & OCIOResources)
```

AST · строки 226–267

```
228 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
231 Объявляет — FRDGTextureRef SrcTexture = RegisterExternalTexture(GraphBuilder, InSrcTexture, TEXT("DC.MediaTextureSrc"));
232 Объявляет — FRDGTextureRef DstTexture = RegisterExternalTexture(GraphBuilder, InDstTexture, TEXT("DC.MediaTextureDst"));
235 Объявляет — FRDGTextureRef InputTexture = SrcTexture;
238 Если (IsTransferPQ())
241   Объявляет — FRDGTextureDesc InterimTextureDesc = FRDGTextureDesc::Create2D(InDstRect.Size(), PF_FloatRGBA, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
242   Объявляет — FRDGTextureRef TextureLinear = GraphBuilder.CreateTexture(InterimTextureDesc, TEXT("DC.MediaTextureTempLinear"));
245   Объявляет — FDisplayClusterShaderParameters_MediaPQ Parameters{ SrcTexture, InSrcRect, TextureLinear, FIntRect{ FIntPoint::ZeroValue, InDstRect.Size() }};
246   Вызывает IDisplayClusterShaders::Get().AddPQToLinearPass(GraphBuilder, Parameters)
249   Записывает в InputTexture значение TextureLinear
254 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, FScreenPassViewInfo(), GEngine->GetDefaultWorldFeatureLevel(), FScreenPassTexture(InputTexture, InSrcRect), FScreenPassRenderTarget(DstTexture, InDstRect, ERenderTargetLoadAction::EClear), OCIOResources, 1.0f, EOpenColorIOTransformAlpha::None )
266 Вызывает GraphBuilder.Execute()
```

<a id="sym-808724"></a>

## FDisplayClusterMediaInputBase::OnMediaEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 269 · function

```
void FDisplayClusterMediaInputBase::OnMediaEvent(EMediaEvent MediaEvent)
```

AST · строки 269–298

```
271 Выбор ветви — switch (MediaEvent)
274   Ветка EMediaEvent::MediaConnecting
275     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Media event for '%ls': Connection", *GetMediaId())
276     Выходит из ближайшего цикла или switch — break;
279   Ветка EMediaEvent::MediaOpened
280     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Media event for '%ls': Opened", *GetMediaId())
281     Выходит из ближайшего цикла или switch — break;
284   Ветка EMediaEvent::MediaClosed
285     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Media event for '%ls': Closed", *GetMediaId())
286     Вызывает OnPlayerClosed()
287     Выходит из ближайшего цикла или switch — break;
290   Ветка EMediaEvent::MediaOpenFailed
291     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Media event for '%ls': OpenFailed", *GetMediaId())
292     Выходит из ближайшего цикла или switch — break;
294   Ветка default
295     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Media event for '%ls': %d", *GetMediaId(), static_cast<int32>(MediaEvent))
296     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-808725"></a>

## FDisplayClusterMediaInputBase::StartPlayer

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 300 · function

```
bool FDisplayClusterMediaInputBase::StartPlayer()
```

AST · строки 300–313

```
302 Объявляет — const bool bIsPlaying = MediaPlayer->OpenSource(MediaSource);
303 Если (bIsPlaying)
305   Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "Started playing media: %ls", *GetMediaId())
307 Иначе
309   Вызывает UE_LOGF(LogDisplayClusterMedia, Warning, "Couldn't start playing media: %ls", *GetMediaId())
312 Возвращает bIsPlaying
```

<a id="sym-808726"></a>

## FDisplayClusterMediaInputBase::OnPlayerClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.cpp, строка 315 · function

```
void FDisplayClusterMediaInputBase::OnPlayerClosed()
```

AST · строки 315–329

```
317 Если (MediaPlayer && bWasPlayerStarted)
319   Объявляет — constexpr double Interval = 1.0;
320   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
321   Если (CurrentTime - LastRestartTimestamp > Interval)
323     Вызывает UE_LOGF(LogDisplayClusterMedia, Log, "MediaPlayer '%ls' is in error, restarting it.", *GetMediaId())
325     Вызывает StartPlayer()
326     Записывает в LastRestartTimestamp значение CurrentTime
```

<a id="sym-808727"></a>

## FDisplayClusterMediaInputBase::FDisplayClusterMediaInputBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 30 · prototype

```
FDisplayClusterMediaInputBase::FDisplayClusterMediaInputBase(const FString & MediaId,const FString & ClusterNodeId,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808716)

<a id="sym-808728"></a>

## FDisplayClusterMediaInputBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 39 · prototype

```
void FDisplayClusterMediaInputBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0809.md#sym-808717)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-808729"></a>

## FDisplayClusterMediaInputBase::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 40 · function

```
FString FDisplayClusterMediaInputBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDisplayClusterMediaInputBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("FDisplayClusterMediaInputBase")
```

<a id="sym-808730"></a>

## FDisplayClusterMediaInputBase::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 49 · prototype

```
bool FDisplayClusterMediaInputBase::Play()
```

[Разбор связанной реализации](symbols-0809.md#sym-808718)

Комментарий исходника

```
Start playback
```

<a id="sym-808731"></a>

## FDisplayClusterMediaInputBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 52 · prototype

```
void FDisplayClusterMediaInputBase::Stop()
```

[Разбор связанной реализации](symbols-0809.md#sym-808719)

Комментарий исходника

```
Stop playback
```

<a id="sym-808732"></a>

## FDisplayClusterMediaInputBase::GetMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 57 · function

```
UMediaSource * FDisplayClusterMediaInputBase::GetMediaSource() const
```

AST · строки 57–60

```
59 Возвращает MediaSource
```

<a id="sym-808733"></a>

## FDisplayClusterMediaInputBase::GetMediaPlayer

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 63 · function

```
UMediaPlayer * FDisplayClusterMediaInputBase::GetMediaPlayer() const
```

AST · строки 63–66

```
65 Возвращает MediaPlayer
```

<a id="sym-808734"></a>

## FDisplayClusterMediaInputBase::GetMediaTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 69 · function

```
UMediaTexture * FDisplayClusterMediaInputBase::GetMediaTexture() const
```

AST · строки 69–72

```
71 Возвращает MediaTexture
```

<a id="sym-808735"></a>

## FDisplayClusterMediaInputBase::ImportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 92 · prototype

```
void FDisplayClusterMediaInputBase::ImportMediaData_RenderThread(FRHICommandListImmediate & RHICmdList,const FMediaInputTextureInfo & TextureInfo)
```

[Разбор связанной реализации](symbols-0809.md#sym-808721)

Комментарий исходника

```
Imports texture from a media source
```

<a id="sym-808736"></a>

## FDisplayClusterMediaInputBase::ImportMediaDataDirect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 97 · prototype

```
void FDisplayClusterMediaInputBase::ImportMediaDataDirect_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,const FIntRect & SrcRect,FRHITexture * DstTexture,const FIntRect & DstRect)
```

[Разбор связанной реализации](symbols-0809.md#sym-808722)

Комментарий исходника

```
Import implementation for non-OCIO path
```

<a id="sym-808737"></a>

## FDisplayClusterMediaInputBase::ImportMediaDataOCIO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 100 · prototype

```
void FDisplayClusterMediaInputBase::ImportMediaDataOCIO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,const FIntRect & SrcRect,FRHITexture * DstTexture,const FIntRect & DstRect,const FOpenColorIORenderPassResources & OCIOResources)
```

[Разбор связанной реализации](symbols-0809.md#sym-808723)

Комментарий исходника

```
Import implementation for OCIO path
```

<a id="sym-808738"></a>

## FDisplayClusterMediaInputBase::OnMediaEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 105 · prototype

```
void FDisplayClusterMediaInputBase::OnMediaEvent(EMediaEvent MediaEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808724)

Комментарий исходника

```
Media events root handler
```

<a id="sym-808739"></a>

## FDisplayClusterMediaInputBase::StartPlayer

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 108 · prototype

```
bool FDisplayClusterMediaInputBase::StartPlayer()
```

[Разбор связанной реализации](symbols-0809.md#sym-808725)

Комментарий исходника

```
Start playback. Used to restart playback after failure
```

<a id="sym-808740"></a>

## FDisplayClusterMediaInputBase::OnPlayerClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 111 · prototype

```
void FDisplayClusterMediaInputBase::OnPlayerClosed()
```

[Разбор связанной реализации](symbols-0809.md#sym-808726)

Комментарий исходника

```
Media event handler. Called when media source is closed.
```

<a id="sym-808741"></a>

## FDisplayClusterMediaInputBase::OverrideTextureRegions_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputBase.h, строка 114 · prototype

```
void FDisplayClusterMediaInputBase::OverrideTextureRegions_RenderThread(FIntRect & InOutSrcRect,FIntRect & InOutDstRect) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808720)

Комментарий исходника

```
[TEMP] A temporary workaround to cut off extra pixels for Rivermax input streams
```

<a id="sym-808742"></a>

## FDisplayClusterMediaInputCameraBase::FDisplayClusterMediaInputCameraBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraBase.cpp, строка 15 · function

```
FDisplayClusterMediaInputCameraBase::FDisplayClusterMediaInputCameraBase(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,const FString & InCameraViewportId,UMediaSource * InMediaSource)
```

AST · строки 15–25

```
22 Инициализирует — : FDisplayClusterMediaInputViewportBase(InMediaId, InClusterNodeId, InCameraViewportId, InMediaSource) , FDisplayClusterMediaCameraCommon(InCameraId)
24 Пустое тело функции.
```

<a id="sym-808743"></a>

## FDisplayClusterMediaInputCameraBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraBase.cpp, строка 27 · function

```
void FDisplayClusterMediaInputCameraBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

AST · строки 27–36

```
29 Объявляет — FLateOCIOData NewLateOCIOConfiguration;
32 Вызывает FDisplayClusterMediaCameraCommon::GetLateOCIOParameters(NewLateOCIOConfiguration.bLateOCIO, NewLateOCIOConfiguration.bTransferPQ)
35 Вызывает SetLateOCIO(NewLateOCIOConfiguration)
```

<a id="sym-808744"></a>

## FDisplayClusterMediaInputCameraBase::FDisplayClusterMediaInputCameraBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraBase.h, строка 20 · prototype

```
FDisplayClusterMediaInputCameraBase::FDisplayClusterMediaInputCameraBase(const FString & MediaId,const FString & ClusterNodeId,const FString & CameraId,const FString & CameraViewportId,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808742)

<a id="sym-808745"></a>

## FDisplayClusterMediaInputCameraBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraBase.h, строка 31 · prototype

```
void FDisplayClusterMediaInputCameraBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808743)

Комментарий исходника

```
Updates late OCIO state
```

<a id="sym-808746"></a>

## FDisplayClusterMediaInputCameraFull::FDisplayClusterMediaInputCameraFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraFull.cpp, строка 8 · function

```
FDisplayClusterMediaInputCameraFull::FDisplayClusterMediaInputCameraFull(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,UMediaSource * InMediaSource)
```

AST · строки 8–21

```
14 Инициализирует — : FDisplayClusterMediaInputCameraBase( InMediaId, InClusterNodeId, InCameraId, DisplayClusterMediaHelpers::GenerateICVFXViewportName(InClusterNodeId, InCameraId), InMediaSource)
20 Пустое тело функции.
```

<a id="sym-808747"></a>

## FDisplayClusterMediaInputCameraFull::FDisplayClusterMediaInputCameraFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraFull.h, строка 16 · prototype

```
FDisplayClusterMediaInputCameraFull::FDisplayClusterMediaInputCameraFull(const FString & MediaId,const FString & ClusterNodeId,const FString & CameraId,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808746)

<a id="sym-808748"></a>

## FDisplayClusterMediaInputCameraTile::FDisplayClusterMediaInputCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraTile.cpp, строка 8 · function

```
FDisplayClusterMediaInputCameraTile::FDisplayClusterMediaInputCameraTile(const FString & InMediaId,const FString & InClusterNodeId,const FString & InCameraId,const FIntPoint & InTilePosition,UMediaSource * InMediaSource)
```

AST · строки 8–22

```
15 Инициализирует — : FDisplayClusterMediaInputCameraBase( InMediaId, InClusterNodeId, InCameraId, DisplayClusterMediaHelpers::GenerateICVFXTileViewportName(InClusterNodeId, InCameraId, InTilePosition), InMediaSource)
21 Пустое тело функции.
```

<a id="sym-808749"></a>

## FDisplayClusterMediaInputCameraTile::FDisplayClusterMediaInputCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputCameraTile.h, строка 16 · prototype

```
FDisplayClusterMediaInputCameraTile::FDisplayClusterMediaInputCameraTile(const FString & MediaId,const FString & InClusterNodeId,const FString & CameraId,const FIntPoint & TilePosition,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808748)

<a id="sym-808750"></a>

## FDisplayClusterMediaInputViewportBase::FDisplayClusterMediaInputViewportBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 24 · function

```
FDisplayClusterMediaInputViewportBase::FDisplayClusterMediaInputViewportBase(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,UMediaSource * InMediaSource)
```

AST · строки 24–33

```
30 Инициализирует — : FDisplayClusterMediaInputBase(InMediaId, InClusterNodeId, InMediaSource) , ViewportId(InViewportId)
32 Пустое тело функции.
```

<a id="sym-808751"></a>

## FDisplayClusterMediaInputViewportBase::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 36 · function

```
bool FDisplayClusterMediaInputViewportBase::Play()
```

AST · строки 36–49

```
39 Если (FDisplayClusterMediaInputBase::Play())
41   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().AddRaw(this, &FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies)
42   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostCrossGpuTransfer_RenderThread().AddRaw(this, &FDisplayClusterMediaInputViewportBase::OnPostCrossGpuTransfer_RenderThread)
43   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterUpdateViewportMediaState().AddRaw(this, &FDisplayClusterMediaInputViewportBase::OnUpdateViewportMediaState)
45   Возвращает true
48 Возвращает false
```

<a id="sym-808752"></a>

## FDisplayClusterMediaInputViewportBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 51 · function

```
void FDisplayClusterMediaInputViewportBase::Stop()
```

AST · строки 51–60

```
54 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreSubmitViewFamilies().RemoveAll(this)
55 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostCrossGpuTransfer_RenderThread().RemoveAll(this)
56 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterUpdateViewportMediaState().RemoveAll(this)
59 Вызывает FDisplayClusterMediaInputBase::Stop()
```

<a id="sym-808753"></a>

## FDisplayClusterMediaInputViewportBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 62 · function

```
void FDisplayClusterMediaInputViewportBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-808754"></a>

## FDisplayClusterMediaInputViewportBase::HandleLateOCIOChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 67 · function

```
void FDisplayClusterMediaInputViewportBase::HandleLateOCIOChanged(const FLateOCIOData & NewLateOCIOConfiguration)
```

AST · строки 67–72

```
70 Вызывает Stop()
71 Вызывает Play()
```

<a id="sym-808755"></a>

## FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 74 · function

```
void FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies(TArray<FSceneViewFamilyContext * > &)
```

AST · строки 74–103

```
77 Если (const IDisplayClusterViewportManager* const ViewportMgr = IDisplayCluster::Get().GetRenderMgr()->GetViewportManager())
79   Если (const IDisplayClusterViewport* const Viewport = ViewportMgr->FindViewport(ViewportId))
82     Объявляет — FOpenColorIOColorConversionSettings OCIOConversionSettings;
83     Вызывает Viewport->GetOCIOConversionSettings(OCIOConversionSettings)
85     Объявляет — const UWorld* const CurrentWorld = ViewportMgr->GetConfiguration().GetCurrentWorld();
87     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (CurrentWorld ? CurrentWorld->GetFeatureLevel() : GEngine->GetDefaultWorldFeatureLevel());
92     Объявляет — FOpenColorIORenderPassResources OCIOPassResources = FOpenColorIORendering::GetRenderPassResources(OCIOConversionSettings, FeatureLevel);
95     Вызывает ENQUEUE_RENDER_COMMAND(DCMediaInputUpdateOCIOResources)( [This = AsShared(), InOCIOPassResources = MoveTemp(OCIOPassResources)](FRHICommandListImmediate& RHICmdList) { StaticCastSharedRef<FDisplayClusterMediaInputViewportBase>(This)->OCIOPassResources_RT = InOCIOPassResources; } )
```

<a id="sym-808756"></a>

## FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies::__anon940f59a00102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 97 · function

```
FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies::__anon940f59a00102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [This = AsShared(), InOCIOPassResources = MoveTemp(OCIOPassResources)]
98 Записывает в StaticCastSharedRef<FDisplayClusterMediaInputViewportBase>(This)->OCIOPassResources_RT значение InOCIOPassResources
```

<a id="sym-808757"></a>

## FDisplayClusterMediaInputViewportBase::OnUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 105 · function

```
void FDisplayClusterMediaInputViewportBase::OnUpdateViewportMediaState(IDisplayClusterViewport * InViewport,EDisplayClusterViewportMediaState & InOutMediaState)
```

AST · строки 105–123

```
109 Если (InViewport && InViewport->GetId().Equals(GetViewportId(), ESearchCase::IgnoreCase))
112   Обновляет InOutMediaState операцией |= с EDisplayClusterViewportMediaState::Input
115   Вызывает UpdateLateOCIOState(InViewport)
118   Если (IsLateOCIO())
120     Обновляет InOutMediaState операцией |= с EDisplayClusterViewportMediaState::InputLateOCIO
```

<a id="sym-808758"></a>

## FDisplayClusterMediaInputViewportBase::OnPostCrossGpuTransfer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.cpp, строка 125 · function

```
void FDisplayClusterMediaInputViewportBase::OnPostCrossGpuTransfer_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy,FViewport * Viewport)
```

AST · строки 125–152

```
127 Вызывает checkSlow(ViewportManagerProxy)
129 Если (const IDisplayClusterViewportProxy* const PlaybackViewport = ViewportManagerProxy->FindViewport_RenderThread(GetViewportId()))
131   Объявляет — const bool bShouldImportMedia = !PlaybackViewport->GetPostRenderSettings_RenderThread().Replace.IsEnabled();
133   Если (bShouldImportMedia)
135     Объявляет — TArray<FRHITexture*> Textures;
136     Объявляет — TArray<FIntRect> Regions;
139     Если (PlaybackViewport->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, Textures, Regions))
141       Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
144         Объявляет — FMediaInputTextureInfo TextureInfo{ Textures[0], Regions[0], MoveTemp(OCIOPassResources_RT) };
147         Вызывает ImportMediaData_RenderThread(RHICmdList, TextureInfo)
```

<a id="sym-808759"></a>

## FDisplayClusterMediaInputViewportBase::FDisplayClusterMediaInputViewportBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 24 · prototype

```
FDisplayClusterMediaInputViewportBase::FDisplayClusterMediaInputViewportBase(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808750)

<a id="sym-808760"></a>

## FDisplayClusterMediaInputViewportBase::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 33 · prototype

```
bool FDisplayClusterMediaInputViewportBase::Play()
```

[Разбор связанной реализации](symbols-0809.md#sym-808751)

Комментарий исходника

```
Start playback
```

<a id="sym-808761"></a>

## FDisplayClusterMediaInputViewportBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 36 · prototype

```
void FDisplayClusterMediaInputViewportBase::Stop()
```

[Разбор связанной реализации](symbols-0809.md#sym-808752)

Комментарий исходника

```
Stop playback
```

<a id="sym-808762"></a>

## FDisplayClusterMediaInputViewportBase::GetViewportId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 39 · function

```
const FString & FDisplayClusterMediaInputViewportBase::GetViewportId() const
```

Границы Ctags · строки 39–42

```
41 Возвращает ViewportId
```

<a id="sym-808763"></a>

## FDisplayClusterMediaInputViewportBase::UpdateLateOCIOState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 47 · prototype

```
void FDisplayClusterMediaInputViewportBase::UpdateLateOCIOState(const IDisplayClusterViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808753)

Комментарий исходника

```
Updates late OCIO state
```

<a id="sym-808764"></a>

## FDisplayClusterMediaInputViewportBase::HandleLateOCIOChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 50 · prototype

```
void FDisplayClusterMediaInputViewportBase::HandleLateOCIOChanged(const FLateOCIOData & NewLateOCIOConfiguration)
```

[Разбор связанной реализации](symbols-0809.md#sym-808754)

Комментарий исходника

```
Process late OCIO state updates
```

<a id="sym-808765"></a>

## FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 55 · prototype

```
void FDisplayClusterMediaInputViewportBase::OnPreSubmitViewFamilies(TArray<FSceneViewFamilyContext * > &)
```

[Разбор связанной реализации](symbols-0809.md#sym-808755)

Комментарий исходника

```
PreSubmitViewFamilies event handler. It's used to initialize media on start.
```

<a id="sym-808766"></a>

## FDisplayClusterMediaInputViewportBase::OnPostCrossGpuTransfer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 58 · prototype

```
void FDisplayClusterMediaInputViewportBase::OnPostCrossGpuTransfer_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808758)

Комментарий исходника

```
PostCrossGpuTransfer callback handler where media data is pushed into nDisplay internal buffers
```

<a id="sym-808767"></a>

## FDisplayClusterMediaInputViewportBase::OnUpdateViewportMediaState

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportBase.h, строка 61 · prototype

```
void FDisplayClusterMediaInputViewportBase::OnUpdateViewportMediaState(IDisplayClusterViewport * InViewport,EDisplayClusterViewportMediaState & InOutMediaState)
```

[Разбор связанной реализации](symbols-0809.md#sym-808757)

Комментарий исходника

```
UpdateViewportMediaState callback to configure media state for a viewoprt
```

<a id="sym-808768"></a>

## FDisplayClusterMediaInputViewportFull::FDisplayClusterMediaInputViewportFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportFull.cpp, строка 6 · function

```
FDisplayClusterMediaInputViewportFull::FDisplayClusterMediaInputViewportFull(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,UMediaSource * InMediaSource)
```

AST · строки 6–14

```
12 Инициализирует — : FDisplayClusterMediaInputViewportBase(InMediaId, InClusterNodeId, InViewportId, InMediaSource)
13 Пустое тело функции.
```

<a id="sym-808769"></a>

## FDisplayClusterMediaInputViewportFull::FDisplayClusterMediaInputViewportFull

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportFull.h, строка 15 · prototype

```
FDisplayClusterMediaInputViewportFull::FDisplayClusterMediaInputViewportFull(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808768)

<a id="sym-808770"></a>

## FDisplayClusterMediaInputViewportTile::FDisplayClusterMediaInputViewportTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportTile.cpp, строка 8 · function

```
FDisplayClusterMediaInputViewportTile::FDisplayClusterMediaInputViewportTile(const FString & InMediaId,const FString & InClusterNodeId,const FString & InViewportId,const FIntPoint & InTilePosition,UMediaSource * InMediaSource)
```

AST · строки 8–21

```
15 Инициализирует — : FDisplayClusterMediaInputViewportBase( InMediaId, InClusterNodeId, DisplayClusterMediaHelpers::GenerateTileViewportName(InViewportId, InTilePosition), InMediaSource)
20 Пустое тело функции.
```

<a id="sym-808771"></a>

## FDisplayClusterMediaInputViewportTile::FDisplayClusterMediaInputViewportTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Input/DisplayClusterMediaInputViewportTile.h, строка 15 · prototype

```
FDisplayClusterMediaInputViewportTile::FDisplayClusterMediaInputViewportTile(const FString & MediaId,const FString & ClusterNodeId,const FString & ViewportId,const FIntPoint & TilePosition,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0809.md#sym-808770)

<a id="sym-808772"></a>

## FDisplayClusterFrameQueue::Init

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 23 · function

```
void FDisplayClusterFrameQueue::Init()
```

AST · строки 23–37

```
26 Если (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
28   Если (GEngine && GEngine->GameViewport)
30     Вызывает GEngine->GameViewport->OnBeginDraw().AddRaw(this, &FDisplayClusterFrameQueue::HandleBeginDraw)
31     Вызывает GEngine->GameViewport->OnEndDraw().AddRaw(this, &FDisplayClusterFrameQueue::HandleEndDraw)
34   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterProcessLatency_RenderThread().AddRaw(this, &FDisplayClusterFrameQueue::HandleProcessLatency_RenderThread)
35   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreProcessIcvfx_RenderThread().AddRaw(this, &FDisplayClusterFrameQueue::HandlePreProcessIcvfx_RenderThread)
```

<a id="sym-808773"></a>

## FDisplayClusterFrameQueue::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 39 · function

```
void FDisplayClusterFrameQueue::Release()
```

AST · строки 39–60

```
42 Если (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
44   Если (GEngine && GEngine->GameViewport)
46     Вызывает GEngine->GameViewport->OnBeginDraw().RemoveAll(this)
47     Вызывает GEngine->GameViewport->OnEndDraw().RemoveAll(this)
50   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterProcessLatency_RenderThread().RemoveAll(this)
51   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreProcessIcvfx_RenderThread().RemoveAll(this)
55 Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterFrameQueue_Release)( [This = AsShared()](FRHICommandListImmediate& RHICmdList) { This->CleanQueue_RenderThread(); })
```

<a id="sym-808774"></a>

## FDisplayClusterFrameQueue::Release::__anon3110a42b0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 57 · function

```
FDisplayClusterFrameQueue::Release::__anon3110a42b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [This = AsShared()]
58 Вызывает This->CleanQueue_RenderThread()
```

<a id="sym-808775"></a>

## FDisplayClusterFrameQueue::HandleBeginDraw

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 62 · function

```
void FDisplayClusterFrameQueue::HandleBeginDraw()
```

AST · строки 62–88

```
65 Если (ADisplayClusterRootActor* RootActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
67   Если (const UDisplayClusterConfigurationData* const ConfigData = RootActor->GetConfigData())
70     Объявляет — const int32 NewLatency = FMath::Clamp(ConfigData->MediaSettings.Latency, 0, 10);
71     Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "New latency is %u", NewLatency)
74     Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterFrameQueue_SetLatency)( [This = AsShared(), NewLatency](FRHICommandListImmediate& RHICmdList) { This->SetLatency_RenderThread(NewLatency); })
83 Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterFrameQueue_ProcessAddingPendingFrames)( [This = AsShared()](FRHICommandListImmediate& RHICmdList) { This->ProcessAddingPendingFrames_RenderThread(); })
```

<a id="sym-808776"></a>

## FDisplayClusterFrameQueue::HandleBeginDraw::__anon3110a42b0202

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 76 · function

```
FDisplayClusterFrameQueue::HandleBeginDraw::__anon3110a42b0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [This = AsShared(), NewLatency]
77 Вызывает This->SetLatency_RenderThread(NewLatency)
```

<a id="sym-808777"></a>

## FDisplayClusterFrameQueue::HandleBeginDraw::__anon3110a42b0302

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 85 · function

```
FDisplayClusterFrameQueue::HandleBeginDraw::__anon3110a42b0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [This = AsShared()]
86 Вызывает This->ProcessAddingPendingFrames_RenderThread()
```

<a id="sym-808778"></a>

## FDisplayClusterFrameQueue::HandleEndDraw

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 90 · function

```
void FDisplayClusterFrameQueue::HandleEndDraw()
```

AST · строки 90–98

```
93 Вызывает ENQUEUE_RENDER_COMMAND(FDisplayClusterFrameQueue_StepQueueIndices)( [This = AsShared()](FRHICommandListImmediate& RHICmdList) { This->StepQueueIndices_RenderThread(); })
```

<a id="sym-808779"></a>

## FDisplayClusterFrameQueue::HandleEndDraw::__anon3110a42b0402

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 95 · function

```
FDisplayClusterFrameQueue::HandleEndDraw::__anon3110a42b0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [This = AsShared()]
96 Вызывает This->StepQueueIndices_RenderThread()
```

<a id="sym-808780"></a>

## FDisplayClusterFrameQueue::HandleProcessLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 100 · function

```
void FDisplayClusterFrameQueue::HandleProcessLatency_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy,FViewport * Viewport)
```

AST · строки 100–137

```
102 Если (Frames.Num() > 0)
105   Если (IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr())
107     Если (IDisplayClusterViewportManager* ViewportMgr = RenderMgr->GetViewportManager())
109       Если (IDisplayClusterViewportManagerProxy* ViewportMgrProxy = ViewportMgr->GetProxy())
111         Объявляет — TArrayView<TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>> ViewportProxies = ViewportMgrProxy->GetViewports_RenderThread();
112         Перебор — for (TSharedPtr<IDisplayClusterViewportProxy, ESPMode::ThreadSafe>& ViewportProxyIt : ViewportProxies)
115           Если (ViewportProxyIt.IsValid() && !(ViewportProxyIt->GetRenderSettings_RenderThread().HasAnyMediaStates(EDisplayClusterViewportMediaState::Input)))
118             Объявляет — TArray<FRHITexture*> Textures;
119             Вызывает ViewportProxyIt->GetResources_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, Textures)
122             Если (Textures.Num() > 0)
124               Объявляет — const FString ViewportId(ViewportProxyIt->GetId());
127               Вызывает Frames[IdxHead].SaveView(RHICmdList, ViewportId, Textures[0])
129               Вызывает Frames[IdxTail].LoadView(RHICmdList, ViewportId, Textures[0])
```

<a id="sym-808781"></a>

## FDisplayClusterFrameQueue::HandlePreProcessIcvfx_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 139 · function

```
void FDisplayClusterFrameQueue::HandlePreProcessIcvfx_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

AST · строки 139–149

```
142 Если (Frames.Num() > 0)
144   Объявляет — const FString ViewportId(ViewportProxy->GetId());
146   Вызывает Frames[IdxHead].SaveData(RHICmdList, ViewportId, WarpBlendParameters, ICVFXParameters)
147   Вызывает Frames[IdxTail].LoadData(RHICmdList, ViewportId, WarpBlendParameters, ICVFXParameters)
```

<a id="sym-808782"></a>

## FDisplayClusterFrameQueue::SetLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 151 · function

```
void FDisplayClusterFrameQueue::SetLatency_RenderThread(int32 NewLatency)
```

AST · строки 151–189

```
154 Если (LastRequestedLatency != NewLatency && NewLatency >= 0)
157   Если (NewLatency == 0)
160     Вызывает CleanQueue_RenderThread()
163   Иначе
163     Если (NewLatency > LastRequestedLatency)
165       Записывает в FramesPendingToAdd значение (NewLatency + 1) - Frames.Num()
168     Иначе
168       Если (NewLatency < LastRequestedLatency)
171         Объявляет — const int32 TargetQueueSize = NewLatency + 1;
174         Если (TargetQueueSize < Frames.Num())
176           Вызывает RemoveFromQueue_RenderThread(Frames.Num() - TargetQueueSize)
177           Записывает в FramesPendingToAdd значение 0
180         Иначе
182           Записывает в FramesPendingToAdd значение TargetQueueSize - Frames.Num()
187   Записывает в LastRequestedLatency значение NewLatency
```

<a id="sym-808783"></a>

## FDisplayClusterFrameQueue::ProcessAddingPendingFrames_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 191 · function

```
void FDisplayClusterFrameQueue::ProcessAddingPendingFrames_RenderThread()
```

AST · строки 191–205

```
193 Если (FramesPendingToAdd > 0)
197   Записывает в FramesAdded значение 1
198   Вызывает AddToQueue_RenderThread(FramesAdded)
200 Иначе
203   Записывает в FramesAdded значение 0
```

<a id="sym-808784"></a>

## FDisplayClusterFrameQueue::AddToQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 207 · function

```
void FDisplayClusterFrameQueue::AddToQueue_RenderThread(int32 FramesAmount)
```

AST · строки 207–241

```
209 Вызывает checkSlow(FramesAmount > 0)
212 Цикл — for (int32 Idx = 0; Idx < FramesAmount; ++Idx)
215   Если (Frames.IsEmpty())
217     Вызывает Frames.AddDefaulted()
220     Записывает в IdxHead значение 0
221     Записывает в IdxTail значение 0
224   Иначе
231     Объявляет — FDisplayClusterFrameQueueItem ClonedItem(Frames[IdxHead]);
232     Вызывает Frames.Insert(MoveTemp(ClonedItem), IdxHead)
235     Если (IdxTail > IdxHead)
237       Операция — ++IdxTail
```

<a id="sym-808785"></a>

## FDisplayClusterFrameQueue::RemoveFromQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 243 · function

```
void FDisplayClusterFrameQueue::RemoveFromQueue_RenderThread(int32 FramesAmout)
```

AST · строки 243–265

```
245 Вызывает checkSlow(FramesAmout < Frames.Num())
248 Цикл — for (int32 Idx = 0; Idx < FramesAmout; ++Idx)
251   Вызывает Frames.RemoveAt(IdxTail)
254   Если (IdxHead > IdxTail)
256     Операция — --IdxHead
260   Если (IdxTail >= Frames.Num())
262     Записывает в IdxTail значение 0
```

<a id="sym-808786"></a>

## FDisplayClusterFrameQueue::CleanQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 267 · function

```
void FDisplayClusterFrameQueue::CleanQueue_RenderThread()
```

AST · строки 267–276

```
270 Вызывает Frames.Empty()
273 Записывает в IdxHead значение 0
274 Записывает в IdxTail значение 0
275 Записывает в FramesPendingToAdd значение 0
```

<a id="sym-808787"></a>

## FDisplayClusterFrameQueue::StepQueueIndices_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.cpp, строка 278 · function

```
void FDisplayClusterFrameQueue::StepQueueIndices_RenderThread()
```

AST · строки 278–307

```
281 Если (Frames.IsEmpty())
283   Вызывает UE_LOGF(LogDisplayClusterMedia, VeryVerbose, "Queue indices weren't updated, latency=0")
284   Завершает вызов без значения
288 Если (++IdxHead >= Frames.Num())
290   Записывает в IdxHead значение 0
294 Если (FramesAdded == 0)
296   Если (++IdxTail >= Frames.Num())
298     Записывает в IdxTail значение 0
302 Иначе
304   Обновляет FramesPendingToAdd операцией -= с FramesAdded
305   Вызывает checkSlow(FramesPendingToAdd >= 0)
```

<a id="sym-808788"></a>

## FDisplayClusterFrameQueue::Init

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 33 · prototype

```
void FDisplayClusterFrameQueue::Init()
```

[Разбор связанной реализации](symbols-0809.md#sym-808772)

Комментарий исходника

```
Initializes latency feature
```

<a id="sym-808789"></a>

## FDisplayClusterFrameQueue::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 35 · prototype

```
void FDisplayClusterFrameQueue::Release()
```

[Разбор связанной реализации](symbols-0809.md#sym-808773)

Комментарий исходника

```
Releases latency feature
```

<a id="sym-808790"></a>

## FDisplayClusterFrameQueue::HandleBeginDraw

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 39 · prototype

```
void FDisplayClusterFrameQueue::HandleBeginDraw()
```

[Разбор связанной реализации](symbols-0809.md#sym-808775)

Комментарий исходника

```
Handles BeginDraw event
```

<a id="sym-808791"></a>

## FDisplayClusterFrameQueue::HandleEndDraw

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 41 · prototype

```
void FDisplayClusterFrameQueue::HandleEndDraw()
```

[Разбор связанной реализации](symbols-0809.md#sym-808778)

Комментарий исходника

```
Handles EndDraw event
```

<a id="sym-808792"></a>

## FDisplayClusterFrameQueue::HandleProcessLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 43 · prototype

```
void FDisplayClusterFrameQueue::HandleProcessLatency_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * ViewportManagerProxy,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0809.md#sym-808780)

Комментарий исходника

```
Handles latency processing event
```

<a id="sym-808793"></a>

## FDisplayClusterFrameQueue::HandlePreProcessIcvfx_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 45 · prototype

```
void FDisplayClusterFrameQueue::HandlePreProcessIcvfx_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

[Разбор связанной реализации](symbols-0809.md#sym-808781)

Комментарий исходника

```
Handles ICVFX pre-processing event
```

<a id="sym-808794"></a>

## FDisplayClusterFrameQueue::SetLatency_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 49 · prototype

```
void FDisplayClusterFrameQueue::SetLatency_RenderThread(int32 NewLatency)
```

[Разбор связанной реализации](symbols-0809.md#sym-808782)

Комментарий исходника

```
Changes current latency
```

<a id="sym-808795"></a>

## FDisplayClusterFrameQueue::ProcessAddingPendingFrames_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 51 · prototype

```
void FDisplayClusterFrameQueue::ProcessAddingPendingFrames_RenderThread()
```

[Разбор связанной реализации](symbols-0809.md#sym-808783)

Комментарий исходника

```
Auxiliary method to process queue resize
```

<a id="sym-808796"></a>

## FDisplayClusterFrameQueue::AddToQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 53 · prototype

```
void FDisplayClusterFrameQueue::AddToQueue_RenderThread(int32 FramesAmount)
```

[Разбор связанной реализации](symbols-0809.md#sym-808784)

Комментарий исходника

```
Auxiliary method to increase queue length by amount of frames
```

<a id="sym-808797"></a>

## FDisplayClusterFrameQueue::RemoveFromQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 55 · prototype

```
void FDisplayClusterFrameQueue::RemoveFromQueue_RenderThread(int32 FramesAmout)
```

[Разбор связанной реализации](symbols-0809.md#sym-808785)

Комментарий исходника

```
Auxiliary method to decrease queue length by amount of frames
```

<a id="sym-808798"></a>

## FDisplayClusterFrameQueue::CleanQueue_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 57 · prototype

```
void FDisplayClusterFrameQueue::CleanQueue_RenderThread()
```

[Разбор связанной реализации](symbols-0809.md#sym-808786)

Комментарий исходника

```
Cleans the queue container
```

<a id="sym-808799"></a>

## FDisplayClusterFrameQueue::StepQueueIndices_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueue.h, строка 59 · prototype

```
void FDisplayClusterFrameQueue::StepQueueIndices_RenderThread()
```

[Разбор связанной реализации](symbols-0809.md#sym-808787)

Комментарий исходника

```
Updates head and tail indices every frame
```

<a id="sym-808800"></a>

## FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 19 · function

```
FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem(const FDisplayClusterFrameQueueItem & Other)
```

AST · строки 19–31

```
21 Перебор — for (const TPair<FString, FDisplayClusterFrameQueueItemView>& View : Other.Views)
23   Объявляет — FDisplayClusterFrameQueueItemView& NewItem = this->Views.Emplace(View.Key, View.Value);
24   Если (View.Value.Texture.IsValid())
26     Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
27     Записывает в NewItem.Texture значение CreateTexture(RHICmdList, View.Value.Texture)
28     Вызывает TransitionAndCopyTexture(RHICmdList, View.Value.Texture.GetReference(), NewItem.Texture, FRHICopyTextureInfo())
```

<a id="sym-808801"></a>

## FDisplayClusterFrameQueueItem::SaveView

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 33 · function

```
void FDisplayClusterFrameQueueItem::SaveView(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FRHITexture * Texture)
```

AST · строки 33–58

```
35 Вызывает checkSlow(Texture)
38 Объявляет — FDisplayClusterFrameQueueItemView* View = Views.Find(ViewportId);
39 Если (!View)
41   Записывает в View значение &Views.Emplace(ViewportId)
45 Если (!View->Texture.IsValid() || Texture->GetFormat() != View->Texture.GetReference()->GetFormat() || Texture->GetDesc().Extent != View->Texture.GetReference()->GetDesc().Extent)
49   Записывает в View->Texture значение CreateTexture(RHICmdList, Texture)
50   Вызывает check(View->Texture.IsValid())
54 Если (View->Texture.IsValid())
56   Вызывает TransitionAndCopyTexture(RHICmdList, Texture, View->Texture.GetReference(), FRHICopyTextureInfo())
```

<a id="sym-808802"></a>

## FDisplayClusterFrameQueueItem::LoadView

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 60 · function

```
void FDisplayClusterFrameQueueItem::LoadView(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FRHITexture * Texture)
```

AST · строки 60–85

```
62 Вызывает checkSlow(Texture)
65 Объявляет — const FDisplayClusterFrameQueueItemView* const View = Views.Find(ViewportId);
66 Если (View && View->Texture.IsValid())
68   Если (View->Texture->GetDesc().Extent != Texture->GetDesc().Extent || View->Texture->GetFormat() != Texture->GetFormat())
71     Вызывает DisplayClusterMediaHelpers::ResampleTexture_RenderThread ( RHICmdList, View->Texture.GetReference(), Texture, { FIntPoint::ZeroValue, View->Texture->GetDesc().Extent }, { FIntPoint::ZeroValue, Texture->GetDesc().Extent } )
80   Иначе
82     Вызывает TransitionAndCopyTexture(RHICmdList, View->Texture.GetReference(), Texture, FRHICopyTextureInfo())
```

<a id="sym-808803"></a>

## FDisplayClusterFrameQueueItem::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 87 · function

```
void FDisplayClusterFrameQueueItem::SaveData(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

AST · строки 87–98

```
89 Если (FDisplayClusterFrameQueueItemView* View = Views.Find(ViewportId))
92   Записывает в View->WarpBlendData.bRenderAlphaChannel значение WarpBlendParameters.bRenderAlphaChannel
93   Записывает в View->WarpBlendData.Context значение WarpBlendParameters.Context
96   Записывает в View->IcvfxData.Cameras значение ICVFXParameters.Cameras
```

<a id="sym-808804"></a>

## FDisplayClusterFrameQueueItem::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 100 · function

```
void FDisplayClusterFrameQueueItem::LoadData(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

AST · строки 100–127

```
102 Если (const FDisplayClusterFrameQueueItemView* const View = Views.Find(ViewportId))
105   Записывает в WarpBlendParameters.bRenderAlphaChannel значение View->WarpBlendData.bRenderAlphaChannel
106   Записывает в WarpBlendParameters.Context значение View->WarpBlendData.Context
109   Перебор — for (const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& CameraSettings : View->IcvfxData.Cameras)
112     Объявляет — FDisplayClusterShaderParameters_ICVFX::FCameraSettings* TargetCameraSettings = ICVFXParameters.Cameras.FindByPredicate([CameraSettings](const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Item) { return Item.Resource.ViewportId.Equals(CameraSettings.Resource.ViewportId, ESearchCase::IgnoreCase); });
117     Если (TargetCameraSettings)
120       Объявляет — const bool bIncludeResources = false;
123       Вызывает TargetCameraSettings->SetCameraSettings(CameraSettings, bIncludeResources)
```

<a id="sym-808805"></a>

## FDisplayClusterFrameQueueItem::LoadData::__anonc198233a0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 113 · function

```
FDisplayClusterFrameQueueItem::LoadData::__anonc198233a0102(const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Item)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [CameraSettings]
114 Возвращает Item.Resource.ViewportId.Equals(CameraSettings.Resource.ViewportId, ESearchCase::IgnoreCase)
```

<a id="sym-808806"></a>

## FDisplayClusterFrameQueueItem::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.cpp, строка 129 · function

```
FTextureRHIRef FDisplayClusterFrameQueueItem::CreateTexture(FRHICommandListBase & RHICmdList,FRHITexture * ReferenceTexture)
```

AST · строки 129–157

```
131 Если (ReferenceTexture)
134   Объявляет — const int32 SizeX = ReferenceTexture->GetDesc().Extent.X;
135   Объявляет — const int32 SizeY = ReferenceTexture->GetDesc().Extent.Y;
136   Объявляет — const EPixelFormat Format = ReferenceTexture->GetFormat();
139   Объявляет — const ETextureCreateFlags RefFlags = ReferenceTexture->GetFlags();
140   Объявляет — const bool bIsSRGB = EnumHasAnyFlags(RefFlags, ETextureCreateFlags::SRGB);
141   Объявляет — const ETextureCreateFlags NewSRGBFlags = (bIsSRGB ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None);
142   Объявляет — const ETextureCreateFlags NewFlags = NewSRGBFlags | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::MultiGPUGraphIgnore;
145   Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DisplayClusterFrameQueueCacheTexture"), SizeX, SizeY, Format) .SetClearValue(FClearValueBinding::Black) .SetNumMips(1) .SetFlags(NewFlags) .SetInitialState(ERHIAccess::SRVMask);
153   Возвращает RHICmdList.CreateTexture(Desc)
156 Возвращает nullptr
```

<a id="sym-808807"></a>

## FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 40 · prototype

```
FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808808"></a>

## FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 41 · prototype

```
FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem(const FDisplayClusterFrameQueueItem & Other)
```

[Разбор связанной реализации](symbols-0809.md#sym-808800)

<a id="sym-808809"></a>

## FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 42 · prototype

```
FDisplayClusterFrameQueueItem::FDisplayClusterFrameQueueItem(FDisplayClusterFrameQueueItem && Other)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808810"></a>

## FDisplayClusterFrameQueueItem::~FDisplayClusterFrameQueueItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 44 · prototype

```
FDisplayClusterFrameQueueItem::~FDisplayClusterFrameQueueItem()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-808811"></a>

## FDisplayClusterFrameQueueItem::SaveView

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 48 · prototype

```
void FDisplayClusterFrameQueueItem::SaveView(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0809.md#sym-808801)

Комментарий исходника

```
Save texture of a viewport
```

<a id="sym-808812"></a>

## FDisplayClusterFrameQueueItem::LoadView

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 50 · prototype

```
void FDisplayClusterFrameQueueItem::LoadView(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0809.md#sym-808802)

Комментарий исходника

```
Load texture of a viewport
```

<a id="sym-808813"></a>

## FDisplayClusterFrameQueueItem::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 53 · prototype

```
void FDisplayClusterFrameQueueItem::SaveData(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

[Разбор связанной реализации](symbols-0809.md#sym-808803)

Комментарий исходника

```
Save shader data of a viewport
```

<a id="sym-808814"></a>

## FDisplayClusterFrameQueueItem::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 55 · prototype

```
void FDisplayClusterFrameQueueItem::LoadData(FRHICommandListImmediate & RHICmdList,const FString & ViewportId,FDisplayClusterShaderParameters_WarpBlend & WarpBlendParameters,FDisplayClusterShaderParameters_ICVFX & ICVFXParameters)
```

[Разбор связанной реализации](symbols-0809.md#sym-808804)

Комментарий исходника

```
Load shader data of a viewport
```

<a id="sym-808815"></a>

## FDisplayClusterFrameQueueItem::CreateTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/LatencyQueue/DisplayClusterFrameQueueItem.h, строка 59 · prototype

```
FTextureRHIRef FDisplayClusterFrameQueueItem::CreateTexture(FRHICommandListBase & RHICmdList,FRHITexture * ReferenceTexture)
```

[Разбор связанной реализации](symbols-0809.md#sym-808806)

Комментарий исходника

```
Auxiliary function that creates a new texture based on the reference (same format, size)
```

<a id="sym-808816"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.cpp, строка 6 · function

```
FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler(UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier * InPolicyObject)
```

AST · строки 6–10

```
7 Инициализирует — : Super(InPolicyObject)
8 Пустое тело функции.
```

<a id="sym-808817"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::GetPolicyClass

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.cpp, строка 12 · function

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::GetPolicyClass() const
```

Возвращает результат UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::StaticClass()
```

<a id="sym-808818"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.cpp, строка 17 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::Synchronize()
```

Передаёт управление SyncThreadOnBarrier без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает SyncThreadOnBarrier()
```

<a id="sym-808819"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::GetHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.cpp, строка 23 · function

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::GetHandler()
```

AST · строки 23–31

```
25 Если (!Handler)
27   Записывает в Handler значение MakeShared<FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler>(this)
30 Возвращает Handler
```

<a id="sym-808820"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 21 · function

```
FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler(UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase * InPolicyObject)
```

AST · строки 21–25

```
22 Инициализирует — : BarrierTimeoutMs(InPolicyObject->BarrierTimeoutMs)
23 Пустое тело функции.
```

<a id="sym-808821"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StartSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 27 · function

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StartSynchronization(UMediaCapture * MediaCapture,const FString & MediaId)
```

AST · строки 27–72

```
30 Если (IDisplayCluster::Get().GetOperationMode() != EDisplayClusterOperationMode::Cluster)
32   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Media synchronization is available in cluster mode only", *MediaId)
33   Возвращает false
37 Если (bIsRunning)
39   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Synchronization is on already", *MediaId)
40   Возвращает true
43 Если (!MediaCapture)
45   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Invalid capture device (nullptr)", *MediaId)
46   Возвращает false
49 Если (!IsCaptureTypeSupported(MediaCapture))
51   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Synchronization of media capture '%ls' is not supported by this sync policy", *MediaId, *MediaCapture->GetName())
52   Возвращает false
56 Записывает в CapturingDevice значение MediaCapture
57 Записывает в MediaDeviceId значение MediaId
60 Если (!InitializeBarrier(MediaId))
62   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Couldn't initialize barrier client", *MediaId)
63   Возвращает false
66 Вызывает CapturingDevice->OnOutputSynchronization.BindSP(this, &FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ProcessMediaSynchronizationCallback)
69 Записывает в bIsRunning значение true
71 Возвращает true
```

<a id="sym-808822"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StopSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 74 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StopSynchronization()
```

AST · строки 74–91

```
76 Если (bIsRunning)
79   Если (CapturingDevice)
81     Вызывает CapturingDevice->OnOutputSynchronization.Unbind()
82     Записывает в CapturingDevice значение nullptr
86   Вызывает ReleaseBarrier()
89   Записывает в bIsRunning значение false
```

<a id="sym-808823"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 93 · function

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsRunning()
```

AST · строки 93–96

```
95 Возвращает bIsRunning
```

<a id="sym-808824"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsCaptureTypeSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 98 · function

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsCaptureTypeSupported(UMediaCapture * MediaCapture) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-808825"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetMediaDeviceId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 103 · function

```
FString FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetMediaDeviceId() const
```

AST · строки 103–106

```
105 Возвращает MediaDeviceId
```

<a id="sym-808826"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 108 · function

```
TSharedPtr<IDisplayClusterGenericBarriersClient> FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient()
```

AST · строки 108–111

```
110 Возвращает EthernetBarrierClient
```

<a id="sym-808827"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 113 · function

```
const FString & FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierId() const
```

Границы Ctags · строки 113–116

```
115 Возвращает BarrierId
```

<a id="sym-808828"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetThreadMarker

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 118 · function

```
const FString & FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetThreadMarker() const
```

Границы Ctags · строки 118–121

```
120 Возвращает ThreadMarker
```

<a id="sym-808829"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::SyncThreadOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 123 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::SyncThreadOnBarrier()
```

AST · строки 123–131

```
126 Если (bIsRunning && EthernetBarrierClient)
128   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Verbose, "'%ls': Synchronizing caller '%ls' at the barrier '%ls'", *GetMediaDeviceId(), *ThreadMarker, *BarrierId)
129   Вызывает EthernetBarrierClient->Synchronize(BarrierId, ThreadMarker)
```

<a id="sym-808830"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::InitializeBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 133 · function

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::InitializeBarrier(const FString & MediaId)
```

AST · строки 133–165

```
135 Если (MediaId.IsEmpty())
137   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Wrong MediaId", *MediaId)
138   Возвращает false
142 Записывает в EthernetBarrierClient значение IDisplayCluster::Get().GetClusterMgr()->CreateGenericBarriersClient()
143 Если (!EthernetBarrierClient)
145   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Couldn't get generic barriers API", *MediaId)
146   Возвращает false
149 Записывает в BarrierId значение GenerateBarrierName()
150 Записывает в ThreadMarker значение MediaId
153 Объявляет — TMap<FString, TSet<FString>> NodeToSyncCallers;
154 Вызывает GenerateSyncCallersMapping(NodeToSyncCallers)
157 Если (!EthernetBarrierClient->CreateBarrier(BarrierId, NodeToSyncCallers, BarrierTimeoutMs))
159   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Warning, "'%ls': Couldn't create barrier '%ls'", *MediaId, *BarrierId)
160   Вызывает EthernetBarrierClient.Reset()
161   Возвращает false
164 Возвращает true
```

<a id="sym-808831"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 167 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ReleaseBarrier()
```

AST · строки 167–178

```
169 Если (EthernetBarrierClient)
171   Если (!BarrierId.IsEmpty())
173     Вызывает EthernetBarrierClient->ReleaseBarrier(BarrierId)
176   Вызывает EthernetBarrierClient.Reset()
```

<a id="sym-808832"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateBarrierName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 180 · function

```
FString FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateBarrierName() const
```

AST · строки 180–192

```
191 Возвращает GetPolicyClass()->GetName()
```

<a id="sym-808833"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateSyncCallersMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 194 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateSyncCallersMapping(TMap<FString,TSet<FString>> & OutNodeToSyncCallers) const
```

AST · строки 194–380

```
196 Вызывает OutNodeToSyncCallers.Empty()
198 Вызывает UE_LOGF(LogDisplayClusterMediaSync, Verbose, "'%ls': Generating sync caller mappings for barrier '%ls'...", *GetMediaDeviceId(), *BarrierId)
201 Если (const ADisplayClusterRootActor* const RootActor = IDisplayCluster::Get().GetGameMgr()->GetRootActor())
205   Объявляет — const UDisplayClusterConfigurationData* const CfgData = RootActor->GetConfigData();
206   Если (CfgData && CfgData->Cluster)
209     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodeIt : CfgData->Cluster->Nodes)
212       Если (NodeIt.Key.IsEmpty() || !IsValid(NodeIt.Value))
214         Переходит к следующей итерации — continue;
220       Объявляет — const FDisplayClusterConfigurationMediaNodeBackbuffer& MediaSettings = NodeIt.Value->MediaSettings;
222       Если (MediaSettings.bEnable)
226         Объявляет — uint8 CaptureIdx = 0;
227         Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutputItem : MediaSettings.MediaOutputs)
229           Если (IsValid(MediaOutputItem.MediaOutput) && IsValid(MediaOutputItem.OutputSyncPolicy))
232             Если (MediaOutputItem.OutputSyncPolicy->GetClass() == GetPolicyClass())
234               Объявляет — const FString BackbufferCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Backbuffer, NodeIt.Key, RootActor->GetName(), FString(), CaptureIdx++);
239               Вызывает OutNodeToSyncCallers.FindOrAdd(NodeIt.Key).Add(BackbufferCaptureId)
247         Если (MediaSettings.TiledSplitLayout.X > 1 || MediaSettings.TiledSplitLayout.Y > 1)
249           Объявляет — uint8 CaptureIdx = 0;
250           Перебор — for (const FDisplayClusterConfigurationMediaUniformTileOutput& OutputTile : MediaSettings.TiledMediaOutputs)
252             Если (IsValid(OutputTile.MediaOutput) && IsValid(OutputTile.OutputSyncPolicy))
255               Если (OutputTile.OutputSyncPolicy->GetClass() == GetPolicyClass())
257                 Объявляет — const FString BackbufferCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Backbuffer, NodeIt.Key, RootActor->GetName(), FString(), CaptureIdx++, &OutputTile.Position);
262                 Вызывает OutNodeToSyncCallers.FindOrAdd(NodeIt.Key).Add(BackbufferCaptureId)
275       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportIt : NodeIt.Value->Viewports)
278         Если (ViewportIt.Key.IsEmpty() || !IsValid(ViewportIt.Value))
280           Переходит к следующей итерации — continue;
283         Объявляет — const FDisplayClusterConfigurationMediaViewport& MediaSettings = ViewportIt.Value->RenderSettings.Media;
285         Если (MediaSettings.bEnable)
287           Объявляет — uint8 CaptureIdx = 0;
288           Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutputItem : MediaSettings.MediaOutputs)
290             Если (IsValid(MediaOutputItem.MediaOutput) && IsValid(MediaOutputItem.OutputSyncPolicy))
293               Если (MediaOutputItem.OutputSyncPolicy->GetClass() == GetPolicyClass())
295                 Объявляет — const FString ViewportCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::Viewport, NodeIt.Key, RootActor->GetName(), ViewportIt.Key, CaptureIdx++);
300                 Вызывает OutNodeToSyncCallers.FindOrAdd(NodeIt.Key).Add(ViewportCaptureId)
314   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXCameraComponents;
315   Вызывает RootActor->GetComponents(ICVFXCameraComponents)
318   Перебор — for (UDisplayClusterICVFXCameraComponent* const ICVFXCameraComponent : ICVFXCameraComponents)
320     Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = ICVFXCameraComponent->CameraSettings.RenderSettings.Media;
322     Если (MediaSettings.bEnable)
325       Если (MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
327         Объявляет — uint8 CaptureIdx = 0;
328         Перебор — for (const FDisplayClusterConfigurationMediaOutputGroup& MediaOutputGroup : MediaSettings.MediaOutputGroups)
331           Если (IsValid(MediaOutputGroup.MediaOutput) && IsValid(MediaOutputGroup.OutputSyncPolicy))
333             Если (MediaOutputGroup.OutputSyncPolicy->GetClass() == GetPolicyClass())
335               Перебор — for (const FString& NodeId : MediaOutputGroup.ClusterNodes.ItemNames)
337                 Объявляет — const FString ICVFXCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, NodeId, RootActor->GetName(), ICVFXCameraComponent->GetName(), CaptureIdx++);
342                 Вызывает OutNodeToSyncCallers.FindOrAdd(NodeId).Add(ICVFXCaptureId)
348       Иначе
348         Если (MediaSettings.SplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
350           Объявляет — uint8 CaptureIdx = 0;
351           Перебор — for (const FDisplayClusterConfigurationMediaTiledOutputGroup& OutputGroup : MediaSettings.TiledMediaOutputGroups)
353             Перебор — for (const FDisplayClusterConfigurationMediaUniformTileOutput& OutputTile : OutputGroup.Tiles)
356               Если (IsValid(OutputTile.MediaOutput) && IsValid(OutputTile.OutputSyncPolicy))
358                 Если (OutputTile.OutputSyncPolicy->GetClass() == GetPolicyClass())
360                   Перебор — for (const FString& NodeId : OutputGroup.ClusterNodes.ItemNames)
362                     Объявляет — const FString ICVFXCaptureId = DisplayClusterMediaHelpers::MediaId::GenerateMediaId( DisplayClusterMediaHelpers::MediaId::EMediaDeviceType::Output, DisplayClusterMediaHelpers::MediaId::EMediaOwnerType::ICVFXCamera, NodeId, RootActor->GetName(), ICVFXCameraComponent->GetName(), CaptureIdx++, &OutputTile.Position);
367                     Вызывает OutNodeToSyncCallers.FindOrAdd(NodeId).Add(ICVFXCaptureId)
379 Вызывает LogSyncCallersMapping(OutNodeToSyncCallers)
```

<a id="sym-808834"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::LogSyncCallersMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 382 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::LogSyncCallersMapping(const TMap<FString,TSet<FString>> & NodeToSyncCallers) const
```

AST · строки 382–402

```
384 Если (UE_GET_LOG_VERBOSITY(LogDisplayClusterMediaSync) >= ELogVerbosity::Type::Verbose)
386   Объявляет — FString LogMsg;
387   Вызывает LogMsg.Reserve(2048)
389   Записывает в LogMsg значение FString::Printf(TEXT("'%s': Generated the following NodeToCallers mapping:\n"), *GetMediaDeviceId())
390   Перебор — for (const TPair<FString, TSet<FString>>& NodeMapping : NodeToSyncCallers)
392     Обновляет LogMsg операцией += с FString::Printf(TEXT(" [%s] "), *NodeMapping.Key)
393     Перебор — for (const FString& CallerId : NodeMapping.Value)
395       Обновляет LogMsg операцией += с FString::Printf(TEXT("%s, "), *CallerId)
397     Обновляет LogMsg операцией += с TEXT("\n")
400   Вызывает UE_LOGF(LogDisplayClusterMediaSync, Verbose, "%ls", *LogMsg)
```

<a id="sym-808835"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ProcessMediaSynchronizationCallback

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.cpp, строка 404 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ProcessMediaSynchronizationCallback()
```

AST · строки 404–410

```
406 Вызывает UE_LOGF(LogDisplayClusterMediaSync, VeryVerbose, "'%ls': Synchronizing capture...", *GetMediaDeviceId())
409 Вызывает Synchronize()
```

<a id="sym-808836"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyThresholdBase.cpp, строка 8 · function

```
FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler(UDisplayClusterMediaOutputSynchronizationPolicyThresholdBase * InPolicyObject)
```

AST · строки 8–13

```
9 Инициализирует — : Super(InPolicyObject) , MarginMs(InPolicyObject->MarginMs)
11 Пустое тело функции.
```

<a id="sym-808837"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyThresholdBase.cpp, строка 15 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::Synchronize()
```

AST · строки 15–38

```
18 Объявляет — const double TimeLeftSeconds = GetTimeBeforeNextSyncPoint();
20 Объявляет — const double MarginSeconds = double(MarginMs) / 1000;
23 Если (TimeLeftSeconds < MarginSeconds)
26   Объявляет — const float SleepTime = TimeLeftSeconds * 1.01f;
28   Вызывает UE_LOGF(LogDisplayClusterMediaSync, VeryVerbose, "'%ls': TimeLeft(%lf) < Margin(%lf) --> Sleeping for %lf...", *GetMediaDeviceId(), TimeLeftSeconds, MarginSeconds, SleepTime)
31   Вызывает FPlatformProcess::SleepNoStats(SleepTime)
35 Вызывает SyncThreadOnBarrier()
```

<a id="sym-808838"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyVblank.cpp, строка 12 · function

```
FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler(UDisplayClusterMediaOutputSynchronizationPolicyVblank * InPolicyObject)
```

AST · строки 12–16

```
13 Инициализирует — : Super(InPolicyObject)
14 Пустое тело функции.
```

<a id="sym-808839"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetPolicyClass

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyVblank.cpp, строка 18 · function

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetPolicyClass() const
```

Возвращает результат UDisplayClusterMediaOutputSynchronizationPolicyVblank::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UDisplayClusterMediaOutputSynchronizationPolicyVblank::StaticClass()
```

<a id="sym-808840"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::StartSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyVblank.cpp, строка 23 · function

```
bool FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::StartSynchronization(UMediaCapture * MediaCapture,const FString & MediaId)
```

AST · строки 23–41

```
26 Если (!VblankMonitor)
28   Если (IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr())
30     Записывает в VblankMonitor значение RenderMgr->GetVblankMonitor()
35 Если (!VblankMonitor->IsMonitoring())
37   Вызывает VblankMonitor->StartMonitoring()
40 Возвращает Super::StartSynchronization(MediaCapture, MediaId)
```

<a id="sym-808841"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetTimeBeforeNextSyncPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyVblank.cpp, строка 43 · function

```
double FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetTimeBeforeNextSyncPoint()
```

AST · строки 43–55

```
46 Если (VblankMonitor->IsVblankTimeDataAvailable())
48   Объявляет — const double TimeRemaining = VblankMonitor->GetNextVblankTime() - FPlatformTime::Seconds();
49   Вызывает UE_LOGF(LogDisplayClusterMediaSync, VeryVerbose, "V-blank media sync: time before V-blank - %lf", TimeRemaining)
50   Возвращает TimeRemaining
54 Возвращает 1
```

<a id="sym-808842"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblank::GetHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Private/Synchronization/SyncPolicies/DisplayClusterMediaOutputSynchronizationPolicyVblank.cpp, строка 57 · function

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UDisplayClusterMediaOutputSynchronizationPolicyVblank::GetHandler()
```

AST · строки 57–65

```
59 Если (!Handler)
61   Записывает в Handler значение MakeShared<FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler>(this)
64 Возвращает Handler
```

<a id="sym-808843"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.h, строка 19 · prototype

```
FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler(UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier * InPolicyObject)
```

[Разбор связанной реализации](symbols-0809.md#sym-808816)

<a id="sym-808844"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::GetPolicyClass

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.h, строка 22 · prototype

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::GetPolicyClass() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808817)

Комментарий исходника

```
~ Begin IDisplayClusterMediaOutputSynchronizationPolicyHandler interface
```

<a id="sym-808845"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.h, строка 27 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierHandler::Synchronize()
```

[Разбор связанной реализации](symbols-0809.md#sym-808818)

Комментарий исходника

```
~ Begin FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler interface
```

<a id="sym-808846"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::GetHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier.h, строка 41 · prototype

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::GetHandler()
```

[Разбор связанной реализации](symbols-0809.md#sym-808819)

<a id="sym-808847"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 20 · prototype

```
FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler(UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase * InPolicyObject)
```

[Разбор связанной реализации](symbols-0809.md#sym-808820)

<a id="sym-808848"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StartSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 25 · prototype

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StartSynchronization(UMediaCapture * MediaCapture,const FString & MediaId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808821)

Комментарий исходника

```
~ Begin IDisplayClusterMediaOutputSynchronizationPolicyHandler interface
```

<a id="sym-808849"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StopSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 26 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::StopSynchronization()
```

[Разбор связанной реализации](symbols-0809.md#sym-808822)

<a id="sym-808850"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 27 · prototype

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsRunning()
```

[Разбор связанной реализации](symbols-0809.md#sym-808823)

<a id="sym-808851"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsCaptureTypeSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 28 · prototype

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::IsCaptureTypeSupported(UMediaCapture * MediaCapture) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808824)

<a id="sym-808852"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 34 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::Synchronize()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808853"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::InitializeBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 39 · prototype

```
bool FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::InitializeBarrier(const FString & SyncInstanceId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808830)

Комментарий исходника

```
Initializes dynamic barrier on the primary node.
```

<a id="sym-808854"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::SyncThreadOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 42 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::SyncThreadOnBarrier()
```

[Разбор связанной реализации](symbols-0809.md#sym-808829)

Комментарий исходника

```
Synchronizes calling thread at the barrier.
```

<a id="sym-808855"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetMediaDeviceId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 45 · prototype

```
FString FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetMediaDeviceId() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808825)

Комментарий исходника

```
Returns media device ID being synchronized
```

<a id="sym-808856"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 49 · function

```
IDisplayClusterGenericBarriersClient * const FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient() const
```

Возвращает результат EthernetBarrierClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает EthernetBarrierClient.Get()
```

<a id="sym-808857"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 55 · prototype

```
TSharedPtr<IDisplayClusterGenericBarriersClient> FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierClient()
```

[Разбор связанной реализации](symbols-0809.md#sym-808826)

Комментарий исходника

```
Returns barrier client created for this sync policy
```

<a id="sym-808858"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierId

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 58 · prototype

```
const FString & FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetBarrierId() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808827)

Комментарий исходника

```
Get Barrier ID for this sync policy
```

<a id="sym-808859"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetThreadMarker

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 61 · prototype

```
const FString & FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GetThreadMarker() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808828)

Комментарий исходника

```
Get thread marker for this sync policy
```

<a id="sym-808860"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 66 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ReleaseBarrier()
```

[Разбор связанной реализации](symbols-0809.md#sym-808831)

Комментарий исходника

```
Releases dynamic barrier on the primary node.
```

<a id="sym-808861"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateBarrierName

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 69 · prototype

```
FString FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateBarrierName() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808832)

Комментарий исходника

```
Generates name of the dynamic barrier.
```

<a id="sym-808862"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateSyncCallersMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 72 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateSyncCallersMapping(TMap<FString,TSet<FString>> & OutMarkers) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808833)

Комментарий исходника

```
Generates per-node sync callers mapping.
```

<a id="sym-808863"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::LogSyncCallersMapping

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 75 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::LogSyncCallersMapping(const TMap<FString,TSet<FString>> & OutNodeToSyncCallers) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808834)

Комментарий исходника

```
Auxiliary function to log custom barrier callers mapping.
```

<a id="sym-808864"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateListOfThreadMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 78 · function

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::GenerateListOfThreadMarkers(TArray<FString> & OutMarkers) const
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-808865"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ProcessMediaSynchronizationCallback

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBase.h, строка 82 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler::ProcessMediaSynchronizationCallback()
```

[Разбор связанной реализации](symbols-0809.md#sym-808835)

Комментарий исходника

```
Handles media capture sync callbacks.
```

<a id="sym-808866"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyThresholdBase.h, строка 18 · prototype

```
FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler(UDisplayClusterMediaOutputSynchronizationPolicyThresholdBase * InPolicyObject)
```

[Разбор связанной реализации](symbols-0809.md#sym-808836)

<a id="sym-808867"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::Synchronize

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyThresholdBase.h, строка 22 · prototype

```
void FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::Synchronize()
```

[Разбор связанной реализации](symbols-0809.md#sym-808837)

Комментарий исходника

```
~ Begin FDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierBaseHandler interface
```

<a id="sym-808868"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::GetTimeBeforeNextSyncPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyThresholdBase.h, строка 27 · prototype

```
double FDisplayClusterMediaOutputSynchronizationPolicyThresholdBaseHandler::GetTimeBeforeNextSyncPoint()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-808869"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyVblank.h, строка 21 · prototype

```
FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler(UDisplayClusterMediaOutputSynchronizationPolicyVblank * InPolicyObject)
```

[Разбор связанной реализации](symbols-0809.md#sym-808838)

<a id="sym-808870"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetPolicyClass

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyVblank.h, строка 24 · prototype

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetPolicyClass() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808839)

Комментарий исходника

```
~ Begin IDisplayClusterMediaOutputSynchronizationPolicyHandler interface
```

<a id="sym-808871"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::StartSynchronization

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyVblank.h, строка 25 · prototype

```
bool FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::StartSynchronization(UMediaCapture * MediaCapture,const FString & MediaId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808840)

<a id="sym-808872"></a>

## FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetTimeBeforeNextSyncPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyVblank.h, строка 30 · prototype

```
double FDisplayClusterMediaOutputSynchronizationPolicyVblankHandler::GetTimeBeforeNextSyncPoint()
```

[Разбор связанной реализации](symbols-0809.md#sym-808841)

Комментарий исходника

```
Returns amount of time before next synchronization point.
```

<a id="sym-808873"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblank::GetHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/Public/Synchronization/DisplayClusterMediaOutputSynchronizationPolicyVblank.h, строка 47 · prototype

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UDisplayClusterMediaOutputSynchronizationPolicyVblank::GetHandler()
```

[Разбор связанной реализации](symbols-0809.md#sym-808842)

<a id="sym-808874"></a>

## UAssetDefinition_SharedMemoryMediaOutput::GetAssetDisplayName

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/AssetDefinition/AssetDefinition_SharedMemoryMediaOutput.h, строка 14 · function

```
FText UAssetDefinition_SharedMemoryMediaOutput::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SharedMemoryMediaOutput", "Shared Memory Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SharedMemoryMediaOutput", "Shared Memory Media Output")
```

<a id="sym-808875"></a>

## UAssetDefinition_SharedMemoryMediaOutput::GetAssetClass

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/AssetDefinition/AssetDefinition_SharedMemoryMediaOutput.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SharedMemoryMediaOutput::GetAssetClass() const
```

Возвращает результат USharedMemoryMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает USharedMemoryMediaOutput::StaticClass()
```

<a id="sym-808876"></a>

## UAssetDefinition_SharedMemoryMediaOutput::GetAssetCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/AssetDefinition/AssetDefinition_SharedMemoryMediaOutput.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SharedMemoryMediaOutput::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_SharedMemoryMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-808877"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaEditorModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DisplayClusterMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-808878"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 14 · function

```
UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-808879"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 22 · function

```
UObject * UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–25

```
24 Возвращает NewObject<UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrier>(InParent, InClass, InName, Flags)
```

<a id="sym-808880"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 27 · function

```
uint32 UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::GetMenuCategories() const
```

AST · строки 27–30

```
29 Возвращает EAssetTypeCategories::None
```

<a id="sym-808881"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 32 · function

```
bool UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-808882"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 41 · function

```
UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–47

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в SupportedClass значение UDisplayClusterMediaOutputSynchronizationPolicyVblank::StaticClass()
45 Записывает в bCreateNew значение true
46 Записывает в bEditAfterNew значение true
```

<a id="sym-808883"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 49 · function

```
UObject * UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 49–52

```
51 Возвращает NewObject<UDisplayClusterMediaOutputSynchronizationPolicyVblank>(InParent, InClass, InName, Flags)
```

<a id="sym-808884"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 54 · function

```
uint32 UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::GetMenuCategories() const
```

AST · строки 54–57

```
56 Возвращает EAssetTypeCategories::None
```

<a id="sym-808885"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.cpp, строка 59 · function

```
bool UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-808886"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 23 · prototype

```
UObject * UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0809.md#sym-808879)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-808887"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 24 · prototype

```
uint32 UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808880)

<a id="sym-808888"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 25 · prototype

```
bool UDisplayClusterMediaOutputSynchronizationPolicyEthernetBarrierFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808881)

<a id="sym-808889"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 40 · prototype

```
UObject * UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0809.md#sym-808883)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-808890"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 41 · prototype

```
uint32 UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808884)

<a id="sym-808891"></a>

## UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/DisplayClusterMediaOutputSynchronizationPolicyFactories.h, строка 42 · prototype

```
bool UDisplayClusterMediaOutputSynchronizationPolicyVblankFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808885)

<a id="sym-808892"></a>

## USharedMemoryMediaOutputFactory::USharedMemoryMediaOutputFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.cpp, строка 13 · function

```
USharedMemoryMediaOutputFactory::USharedMemoryMediaOutputFactory()
```

AST · строки 13–18

```
15 Записывает в SupportedClass значение USharedMemoryMediaOutput::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-808893"></a>

## USharedMemoryMediaOutputFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.cpp, строка 30 · function

```
UObject * USharedMemoryMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–38

```
32 Если (FEngineAnalytics::IsAvailable())
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.SharedMemoryMediaOutputCreated"))
37 Возвращает NewObject<USharedMemoryMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-808894"></a>

## USharedMemoryMediaOutputFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.cpp, строка 41 · function

```
uint32 USharedMemoryMediaOutputFactory::GetMenuCategories() const
```

AST · строки 41–44

```
43 Возвращает EAssetTypeCategories::Media
```

<a id="sym-808895"></a>

## USharedMemoryMediaOutputFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.cpp, строка 47 · function

```
bool USharedMemoryMediaOutputFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-808896"></a>

## USharedMemoryMediaOutputFactory::USharedMemoryMediaOutputFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.h, строка 21 · prototype

```
USharedMemoryMediaOutputFactory::USharedMemoryMediaOutputFactory()
```

[Разбор связанной реализации](symbols-0809.md#sym-808892)

<a id="sym-808897"></a>

## USharedMemoryMediaOutputFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.h, строка 24 · prototype

```
UObject * USharedMemoryMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0809.md#sym-808893)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-808898"></a>

## USharedMemoryMediaOutputFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.h, строка 25 · prototype

```
uint32 USharedMemoryMediaOutputFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808894)

<a id="sym-808899"></a>

## USharedMemoryMediaOutputFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaOutputFactory.h, строка 26 · prototype

```
bool USharedMemoryMediaOutputFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808895)

<a id="sym-808900"></a>

## USharedMemoryMediaSourceFactory::USharedMemoryMediaSourceFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.cpp, строка 13 · function

```
USharedMemoryMediaSourceFactory::USharedMemoryMediaSourceFactory()
```

AST · строки 13–18

```
15 Записывает в SupportedClass значение USharedMemoryMediaSource::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-808901"></a>

## USharedMemoryMediaSourceFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.cpp, строка 30 · function

```
UObject * USharedMemoryMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–38

```
32 Если (FEngineAnalytics::IsAvailable())
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.SharedMemoryMediaSourceCreated"))
37 Возвращает NewObject<USharedMemoryMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-808902"></a>

## USharedMemoryMediaSourceFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.cpp, строка 41 · function

```
uint32 USharedMemoryMediaSourceFactory::GetMenuCategories() const
```

AST · строки 41–44

```
43 Возвращает EAssetTypeCategories::Media
```

<a id="sym-808903"></a>

## USharedMemoryMediaSourceFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.cpp, строка 47 · function

```
bool USharedMemoryMediaSourceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-808904"></a>

## USharedMemoryMediaSourceFactory::USharedMemoryMediaSourceFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.h, строка 20 · prototype

```
USharedMemoryMediaSourceFactory::USharedMemoryMediaSourceFactory()
```

[Разбор связанной реализации](symbols-0809.md#sym-808900)

<a id="sym-808905"></a>

## USharedMemoryMediaSourceFactory::FactoryCreateNew

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.h, строка 24 · prototype

```
UObject * USharedMemoryMediaSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0809.md#sym-808901)

<a id="sym-808906"></a>

## USharedMemoryMediaSourceFactory::GetMenuCategories

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.h, строка 25 · prototype

```
uint32 USharedMemoryMediaSourceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808902)

<a id="sym-808907"></a>

## USharedMemoryMediaSourceFactory::ShouldShowInNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/Private/SharedMemoryMediaSourceFactory.h, строка 26 · prototype

```
bool USharedMemoryMediaSourceFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808903)

<a id="sym-808908"></a>

## FSetBoolOnPreTick::operator bool

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 48 · function

```
FSetBoolOnPreTick::operator bool() const
```

Границы Ctags · строки 48–52

```
50 Объявляет — FScopeLock Lock(&InternalsCS);
51 Возвращает bValue
```

<a id="sym-808909"></a>

## FSetBoolOnPreTick::operator =

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 54 · function

```
FSetBoolOnPreTick & FSetBoolOnPreTick::operator =(bool bInValue)
```

Границы Ctags · строки 54–62

```
56 Объявляет — FScopeLock Lock(&InternalsCS);
57 Если (bInValue != bValue)
59   Записывает в bPendingValue значение bInValue
61 Возвращает *this
```

<a id="sym-808910"></a>

## FSetBoolOnPreTick::ResetWithValue

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 64 · function

```
void FSetBoolOnPreTick::ResetWithValue(bool bInValue)
```

AST · строки 64–70

```
66 Объявляет — FScopeLock Lock(&InternalsCS);
68 Записывает в bValue значение bInValue
69 Вызывает bPendingValue.Reset()
```

<a id="sym-808911"></a>

## FSetBoolOnPreTick::UpdateOnPreTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 72 · function

```
void FSetBoolOnPreTick::UpdateOnPreTick()
```

AST · строки 72–81

```
74 Объявляет — FScopeLock Lock(&InternalsCS);
76 Если (bPendingValue.IsSet())
78   Записывает в bValue значение *bPendingValue
79   Вызывает bPendingValue.Reset()
```

<a id="sym-808912"></a>

## FDisplayClusterMessageInterceptionModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 96 · function

```
void FDisplayClusterMessageInterceptionModule::StartupModule()
```

AST · строки 96–134

```
98 Если (IDisplayCluster::IsAvailable())
101   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().AddRaw(this, &FDisplayClusterMessageInterceptionModule::OnDisplayClusterStartSession)
102   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartScene().AddRaw(this, &FDisplayClusterMessageInterceptionModule::OnNewSceneEvent)
106 Записывает в StartMessageSyncCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("nDisplay.MessageBusSync.Start"), TEXT("Start MessageBus syncing"), FConsoleCommandDelegate::CreateRaw(this, &FDisplayClusterMessageInterceptionModule::StartInterception) )
111 Записывает в StopMessageSyncCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("nDisplay.MessageBusSync.Stop"), TEXT("Stop MessageBus syncing"), FConsoleCommandDelegate::CreateRaw(this, &FDisplayClusterMessageInterceptionModule::StopInterception))
116 Записывает в ResetMultiUserSyncCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("nDisplay.MessageBusSync.ResetSyncFlags"), TEXT("Reset interceptor sync flags for Multi-user session connections."), FConsoleCommandDelegate::CreateRaw(this, &FDisplayClusterMessageInterceptionModule::ResetSyncFlags) )
123 Ветка препроцессора — #if WITH_EDITOR
124   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
126     Вызывает SettingsModule->RegisterSettings( "Project", "Plugins", "nDisplay Message Interception", LOCTEXT("InterceptionSettingsName", "nDisplay Message Interception"), LOCTEXT("InterceptionSettingsDescription", "Configure nDisplay Message Interception."), GetMutableDefault<UDisplayClusterMessageInterceptionSettings>() )
```

<a id="sym-808913"></a>

## FDisplayClusterMessageInterceptionModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 136 · function

```
void FDisplayClusterMessageInterceptionModule::ShutdownModule()
```

AST · строки 136–179

```
138 Ветка препроцессора — #if WITH_EDITOR
139   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
141     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "nDisplay Message Interception")
145 Ветка препроцессора — #if defined(WITH_CONCERT)
146   Если (IConcertSyncClientModule::IsAvailable())
148     Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
150       Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
151       Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
152       Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
153       Вызывает ConcertClient->OnSessionConnectionChanged().RemoveAll(this)
158 Если (IDisplayCluster::IsAvailable())
161   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
162   Если (ClusterManager && ListenerDelegate.IsBound())
164     Вызывает ClusterManager->RemoveClusterEventJsonListener(ListenerDelegate)
165     Вызывает ListenerDelegate.Unbind()
169   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().RemoveAll(this)
170   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartScene().RemoveAll(this)
171   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndSession().RemoveAll(this)
172   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreTick().RemoveAll(this)
173   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterFailoverNodeDown().RemoveAll(this)
175 Вызывает Interceptor.Reset()
176 Вызывает StartMessageSyncCommand.Reset()
177 Вызывает StopMessageSyncCommand.Reset()
178 Вызывает ResetMultiUserSyncCommand.Reset()
```

<a id="sym-808914"></a>

## FDisplayClusterMessageInterceptionModule::ResetSyncFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 182 · function

```
void FDisplayClusterMessageInterceptionModule::ResetSyncFlags()
```

Выполняет присваивание bWasEverDisconnected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–186

```
185 Записывает в bWasEverDisconnected значение false
```

<a id="sym-808915"></a>

## FDisplayClusterMessageInterceptionModule::SetupForMultiUser

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 188 · function

```
void FDisplayClusterMessageInterceptionModule::SetupForMultiUser()
```

AST · строки 188–213

```
190 Ветка препроцессора — #if defined(WITH_CONCERT)
191   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
193     Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace();
194     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
196     Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FDisplayClusterMessageInterceptionModule::OnMultiUserStartup)
197     Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FDisplayClusterMessageInterceptionModule::OnMultiUserShutdown)
198     Вызывает ConcertClient->OnSessionConnectionChanged().AddRaw(this, &FDisplayClusterMessageInterceptionModule::OnSessionConnectionChanged)
200     Если (Workspace.IsValid())
202       Вызывает Workspace->RemoveWorkspaceFinalizeDelegate(TEXT("nDisplay Interceptor"))
203       Вызывает Workspace->OnWorkspaceSynchronized().RemoveAll(this)
206   Иначе
208     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "No multi-user detected. Not intercepting initial activity sync.")
210   Ветка препроцессора — #else
211     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "No multi-user available.")
```

<a id="sym-808916"></a>

## FDisplayClusterMessageInterceptionModule::OnNewSceneEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 214 · function

```
void FDisplayClusterMessageInterceptionModule::OnNewSceneEvent()
```

AST · строки 214–224

```
216 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
217 Если (bStartInterceptionRequested && !bSettingsSynchronizationDone && ClusterManager && ListenerDelegate.IsBound())
221   Вызывает ResendSyncEvent(ClusterManager)
223 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "New scene event")
```

<a id="sym-808917"></a>

## FDisplayClusterMessageInterceptionModule::ResendSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 226 · function

```
void FDisplayClusterMessageInterceptionModule::ResendSyncEvent(IDisplayClusterClusterManager * ClusterManager)
```

AST · строки 226–243

```
229 Если (ClusterManager->IsPrimary())
231   Объявляет — FString ExportedSettings;
232   Объявляет — const UDisplayClusterMessageInterceptionSettings* CurrentSettings = GetDefault<UDisplayClusterMessageInterceptionSettings>();
233   Вызывает FMessageInterceptionSettings::StaticStruct()->ExportText(ExportedSettings, &CurrentSettings->InterceptionSettings, nullptr, nullptr, PPF_None, nullptr)
235   Объявляет — FDisplayClusterClusterEventJson SettingsEvent;
236   Записывает в SettingsEvent.Category значение DisplayClusterInterceptionModuleUtils::EventSetup
237   Записывает в SettingsEvent.Name значение ClusterManager->GetNodeId()
238   Записывает в SettingsEvent.bIsSystemEvent значение true
239   Записывает в SettingsEvent.Parameters.FindOrAdd(DisplayClusterInterceptionModuleUtils::EventParameterSettings) значение MoveTemp(ExportedSettings)
240   Объявляет — const bool bPrimaryOnly = true;
241   Вызывает ClusterManager->EmitClusterEventJson(SettingsEvent, bPrimaryOnly)
```

<a id="sym-808918"></a>

## FDisplayClusterMessageInterceptionModule::PackageSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 245 · function

```
void FDisplayClusterMessageInterceptionModule::PackageSyncEvent(int64 ActivityId)
```

AST · строки 245–266

```
247 Если (!CanFinalizeWorkspaceSync())
249   Завершает вызов без значения
252 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Sending package sync event.")
253 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
254 Вызывает check(ClusterManager != nullptr)
256 Записывает в bAllowPackages значение false
258 Объявляет — FDisplayClusterClusterEventJson SyncMessagesEvent;
259 Записывает в SyncMessagesEvent.Category значение DisplayClusterInterceptionModuleUtils::PackageSync
260 Записывает в SyncMessagesEvent.Type значение LexToString(ActivityId)
261 Записывает в SyncMessagesEvent.Name значение ClusterManager->GetNodeId()
262 Записывает в SyncMessagesEvent.bIsSystemEvent значение true
263 Записывает в SyncMessagesEvent.bShouldDiscardOnRepeat значение false
264 Объявляет — const bool bPrimaryOnly = false;
265 Вызывает ClusterManager->EmitClusterEventJson(SyncMessagesEvent, bPrimaryOnly)
```

<a id="sym-808919"></a>

## FDisplayClusterMessageInterceptionModule::WorkspaceSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 268 · function

```
void FDisplayClusterMessageInterceptionModule::WorkspaceSyncEvent()
```

AST · строки 268–287

```
270 Если (bWasEverDisconnected)
272   Завершает вызов без значения
275 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Sending activity sync event.")
276 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
277 Вызывает check(ClusterManager != nullptr)
279 Объявляет — FDisplayClusterClusterEventJson SyncMessagesEvent;
280 Записывает в SyncMessagesEvent.Category значение DisplayClusterInterceptionModuleUtils::EventSync
281 Записывает в SyncMessagesEvent.Type значение TEXT("WorkspaceSync")
282 Записывает в SyncMessagesEvent.Name значение ClusterManager->GetNodeId()
283 Записывает в SyncMessagesEvent.bIsSystemEvent значение true
284 Записывает в SyncMessagesEvent.bShouldDiscardOnRepeat значение false
285 Объявляет — const bool bPrimaryOnly = false;
286 Вызывает ClusterManager->EmitClusterEventJson(SyncMessagesEvent, bPrimaryOnly)
```

<a id="sym-808920"></a>

## FDisplayClusterMessageInterceptionModule::CanFinalizeWorkspaceSync

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 289 · function

```
bool FDisplayClusterMessageInterceptionModule::CanFinalizeWorkspaceSync() const
```

AST · строки 289–292

```
291 Возвращает CanFinalizeWorkspace || bWasEverDisconnected
```

<a id="sym-808921"></a>

## FDisplayClusterMessageInterceptionModule::CanProcessPendingPackages

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 294 · function

```
bool FDisplayClusterMessageInterceptionModule::CanProcessPendingPackages() const
```

AST · строки 294–297

```
296 Возвращает bAllowPackages
```

<a id="sym-808922"></a>

## FDisplayClusterMessageInterceptionModule::OnSessionConnectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 300 · function

```
void FDisplayClusterMessageInterceptionModule::OnSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 300–334

```
302 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
303 Вызывает check(ConcertSyncClient.IsValid())
305 Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace();
306 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
308   Вызывает ResetFinalizeSync()
309   Вызывает Workspace->OnWorkspaceSynchronized().AddRaw(this, &FDisplayClusterMessageInterceptionModule::WorkspaceSyncEvent)
310   Вызывает Workspace->OnActivityAddedOrUpdated().AddRaw(this, &FDisplayClusterMessageInterceptionModule::ActivityUpdated)
311   Вызывает Workspace->AddWorkspaceFinalizeDelegate(TEXT("nDisplay Interceptor"), FCanFinalizeWorkspaceDelegate::CreateRaw( this, &FDisplayClusterMessageInterceptionModule::CanFinalizeWorkspaceSync))
314   Вызывает Workspace->AddWorkspaceCanProcessPackagesDelegate(TEXT("nDisplay Interceptor"), FCanProcessPendingPackages::CreateRaw( this, &FDisplayClusterMessageInterceptionModule::CanProcessPendingPackages))
318 Иначе
318   Если (ConnectionStatus == EConcertConnectionStatus::Disconnected)
324     Записывает в bWasEverDisconnected значение true
325     Записывает в CanFinalizeWorkspace значение true
326     Записывает в bAllowPackages значение true
328     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Disconnecting from session.")
329     Вызывает Workspace->RemoveWorkspaceFinalizeDelegate(TEXT("nDisplay Interceptor"))
330     Вызывает Workspace->RemoveWorkspaceCanProcessPackagesDelegate(TEXT("nDisplay Interceptor"))
331     Вызывает Workspace->OnWorkspaceSynchronized().RemoveAll(this)
332     Вызывает Workspace->OnActivityAddedOrUpdated().RemoveAll(this)
```

<a id="sym-808923"></a>

## FDisplayClusterMessageInterceptionModule::ActivityUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 336 · function

```
void FDisplayClusterMessageInterceptionModule::ActivityUpdated(const FConcertClientInfo & InClientInfo,const FConcertSyncActivity & InActivity,const FStructOnScope &)
```

AST · строки 336–342

```
338 Если (InActivity.EventType == EConcertSyncActivityEventType::Package)
340   Вызывает PackageSyncEvent(InActivity.ActivityId)
```

<a id="sym-808924"></a>

## FDisplayClusterMessageInterceptionModule::OnMultiUserStartup

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 344 · function

```
void FDisplayClusterMessageInterceptionModule::OnMultiUserStartup(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 344–350

```
346 Если (InSession->GetConnectionStatus() == EConcertConnectionStatus::Connected)
348   Вызывает OnSessionConnectionChanged(*InSession, EConcertConnectionStatus::Connected)
```

<a id="sym-808925"></a>

## FDisplayClusterMessageInterceptionModule::OnMultiUserShutdown

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 352 · function

```
void FDisplayClusterMessageInterceptionModule::OnMultiUserShutdown(TSharedRef<IConcertClientSession> InSession)
```

Выполняет присваивание CanFinalizeWorkspace из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в CanFinalizeWorkspace значение true
```

<a id="sym-808926"></a>

## FDisplayClusterMessageInterceptionModule::OnDisplayClusterStartSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 358 · function

```
void FDisplayClusterMessageInterceptionModule::OnDisplayClusterStartSession()
```

AST · строки 358–384

```
360 Если (IDisplayCluster::IsAvailable() && IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
363   Записывает в Interceptor значение MakeShared<FDisplayClusterMessageInterceptor, ESPMode::ThreadSafe>()
366   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
367   Если (ClusterManager && !ListenerDelegate.IsBound())
369     Записывает в ListenerDelegate значение FOnClusterEventJsonListener::CreateRaw(this, &FDisplayClusterMessageInterceptionModule::HandleClusterEvent)
370     Вызывает ClusterManager->AddClusterEventJsonListener(ListenerDelegate)
371     Вызывает ResendSyncEvent(ClusterManager)
375   Записывает в bStartInterceptionRequested значение true
378   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndSession().AddRaw(this, &FDisplayClusterMessageInterceptionModule::StopInterception)
379   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreTick().AddRaw(this, &FDisplayClusterMessageInterceptionModule::HandleClusterPreTick)
380   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterFailoverNodeDown().AddRaw(this, &FDisplayClusterMessageInterceptionModule::HandleClusterNodeFailed)
382   Вызывает SetupForMultiUser()
```

<a id="sym-808927"></a>

## FDisplayClusterMessageInterceptionModule::HandleClusterEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 386 · function

```
void FDisplayClusterMessageInterceptionModule::HandleClusterEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 386–409

```
388 Если (InEvent.Category == DisplayClusterInterceptionModuleUtils::EventSetup)
390   Вызывает HandleMessageInterceptorSetupEvent(InEvent)
392 Иначе
392   Если (InEvent.Category == DisplayClusterInterceptionModuleUtils::EventSync)
394     Вызывает HandleWorkspaceSyncEvent(InEvent)
396   Иначе
396     Если (InEvent.Category == DisplayClusterInterceptionModuleUtils::PackageSync)
398       Вызывает HandlePackageEvent(InEvent)
400     Иначе
403       Если (Interceptor)
405         Вызывает Interceptor->HandleClusterEvent(InEvent)
```

<a id="sym-808928"></a>

## FDisplayClusterMessageInterceptionModule::HandleClusterPreTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 411 · function

```
void FDisplayClusterMessageInterceptionModule::HandleClusterPreTick()
```

AST · строки 411–433

```
414 Если (bStartInterceptionRequested)
416   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
417   Если (Interceptor && ClusterManager)
419     Если (bSettingsSynchronizationDone)
421       Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Sync received! Starting interception!")
422       Записывает в bStartInterceptionRequested значение false
423       Вызывает Interceptor->Start(IMessagingModule::Get().GetDefaultBus().ToSharedRef())
428 Если (Interceptor)
430   Вызывает Interceptor->SyncMessages()
432 Вызывает CanFinalizeWorkspace.UpdateOnPreTick()
```

<a id="sym-808929"></a>

## FDisplayClusterMessageInterceptionModule::StartInterception

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 435 · function

```
void FDisplayClusterMessageInterceptionModule::StartInterception()
```

Выполняет присваивание bStartInterceptionRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 435–438

```
437 Записывает в bStartInterceptionRequested значение true
```

<a id="sym-808930"></a>

## FDisplayClusterMessageInterceptionModule::StopInterception

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 440 · function

```
void FDisplayClusterMessageInterceptionModule::StopInterception()
```

AST · строки 440–446

```
442 Если (Interceptor)
444   Вызывает Interceptor->Stop()
```

<a id="sym-808931"></a>

## FDisplayClusterMessageInterceptionModule::HandleClusterNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 448 · function

```
void FDisplayClusterMessageInterceptionModule::HandleClusterNodeFailed(const FString & NodeId)
```

AST · строки 448–459

```
450 Вызывает UE_LOGF(LogDisplayClusterInterception, Log, "Handling '%ls' node failure...", *NodeId)
452 Вызывает HandleWorkspaceNodeFailure(NodeId)
453 Вызывает HandlePackageNodeFailure(NodeId)
455 Если (Interceptor)
457   Вызывает Interceptor->HandleClusterNodeFailure(NodeId)
```

<a id="sym-808932"></a>

## FDisplayClusterMessageInterceptionModule::HandlePackageEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 461 · function

```
void FDisplayClusterMessageInterceptionModule::HandlePackageEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 461–481

```
463 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Handle multi-user package event sync with id %ls -> %ls.", *InEvent.Type, *InEvent.Name)
465 Объявляет — FScopeLock Lock(&PackageActivitiesCS);
467 Объявляет — TSet<FString>& NodesReceivedPackage = PackageActivities.FindOrAdd(InEvent.Type);
468 Вызывает NodesReceivedPackage.Add(InEvent.Name)
470 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
471 Если (NodesReceivedPackage.Num() >= (int32)ClusterManager->GetNodesAmount())
473   Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "All nodes have received package event %ls.", *InEvent.Type)
474   Вызывает PackageActivities.Remove(InEvent.Type)
475   Если (PackageActivities.Num() == 0)
477     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Releasing the package lock.")
478     Записывает в bAllowPackages значение true
```

<a id="sym-808933"></a>

## FDisplayClusterMessageInterceptionModule::HandlePackageNodeFailure

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 484 · function

```
void FDisplayClusterMessageInterceptionModule::HandlePackageNodeFailure(const FString & NodeId)
```

AST · строки 484–517

```
486 Объявляет — FScopeLock Lock(&PackageActivitiesCS);
488 Объявляет — TSet<FString> ActivitiesToClean;
490 Объявляет — const int32 NodesAmount = (int32)IDisplayCluster::Get().GetClusterMgr()->GetNodesAmount();
493 Перебор — for (TPair<FString, TSet<FString>>& PackageActivity : PackageActivities)
495   Если (PackageActivity.Value.Remove(NodeId) > 0)
497     Если (PackageActivity.Value.Num() >= NodesAmount)
499       Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "All nodes have received package event %ls.", *PackageActivity.Key)
500       Вызывает ActivitiesToClean.Add(PackageActivity.Key)
506 Перебор — for (const FString& ActivityId : ActivitiesToClean)
508   Вызывает PackageActivities.Remove(ActivityId)
512 Если (PackageActivities.Num() == 0)
514   Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Releasing the package lock.")
515   Записывает в bAllowPackages значение true
```

<a id="sym-808934"></a>

## FDisplayClusterMessageInterceptionModule::HandleWorkspaceSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 519 · function

```
void FDisplayClusterMessageInterceptionModule::HandleWorkspaceSyncEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 519–533

```
521 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Handle multi-user workspace sync -> %ls.", *InEvent.Name)
523 Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
525 Объявляет — FScopeLock Lock(&NodesReadyCS);
527 Вызывает NodesReady.Add(InEvent.Name)
528 Если (NodesReady.Num() >= (int32)ClusterManager->GetNodesAmount())
530   Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Allowing multi-user workspace sync on next pre-tick.")
531   Записывает в CanFinalizeWorkspace значение true
```

<a id="sym-808935"></a>

## FDisplayClusterMessageInterceptionModule::HandleWorkspaceNodeFailure

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 535 · function

```
void FDisplayClusterMessageInterceptionModule::HandleWorkspaceNodeFailure(const FString & NodeId)
```

AST · строки 535–547

```
537 Объявляет — FScopeLock Lock(&NodesReadyCS);
539 Если (NodesReady.Remove(NodeId) > 0)
541   Если (NodesReady.Num() >= (int32)IDisplayCluster::Get().GetClusterMgr()->GetNodesAmount())
543     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Allowing multi-user workspace sync on next pre-tick.")
544     Записывает в CanFinalizeWorkspace значение true
```

<a id="sym-808936"></a>

## FDisplayClusterMessageInterceptionModule::HandleMessageInterceptorSetupEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 549 · function

```
void FDisplayClusterMessageInterceptionModule::HandleMessageInterceptorSetupEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 549–565

```
551 Если (Interceptor)
553   Объявляет — const FString& ExportedSettings = InEvent.Parameters.FindChecked(DisplayClusterInterceptionModuleUtils::EventParameterSettings);
554   Вызывает FMessageInterceptionSettings::StaticStruct()->ImportText(*ExportedSettings, &SynchronizedSettings, nullptr, EPropertyPortFlags::PPF_None, GLog, FMessageInterceptionSettings::StaticStruct()->GetName())
556   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
557   Если (ClusterManager)
559     Вызывает Interceptor->Setup(ClusterManager, SynchronizedSettings)
560     Записывает в bSettingsSynchronizationDone значение true
562     Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Node '%ls' received synchronization settings event", *ClusterManager->GetNodeId())
```

<a id="sym-808937"></a>

## FDisplayClusterMessageInterceptionModule::ResetFinalizeSync

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 568 · function

```
void FDisplayClusterMessageInterceptionModule::ResetFinalizeSync()
```

AST · строки 568–575

```
570 Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Temporarily disabling multi-user workspace sync.")
571 Вызывает CanFinalizeWorkspace.ResetWithValue(false)
```

<a id="sym-808938"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptionModule.cpp, строка 611 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterMessageInterceptionModule,DisplayClusterMessageInterception)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-808939"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterInterception)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-808940"></a>

## FDisplayClusterMessageInterceptor::FDisplayClusterMessageInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 20 · function

```
FDisplayClusterMessageInterceptor::FDisplayClusterMessageInterceptor()
```

AST · строки 20–25

```
21 Инициализирует — : bIsIntercepting(false) , InterceptorId(FGuid::NewGuid()) , Address(FMessageAddress::NewAddress()) , ClusterManager(nullptr)
25 Пустое тело функции.
```

<a id="sym-808941"></a>

## FDisplayClusterMessageInterceptor::Setup

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 27 · function

```
void FDisplayClusterMessageInterceptor::Setup(IDisplayClusterClusterManager * InClusterManager,const FMessageInterceptionSettings & InInterceptionSettings)
```

AST · строки 27–37

```
29 Записывает в ClusterManager значение InClusterManager
30 Записывает в InterceptionSettings значение InInterceptionSettings
33 Если (InterceptionSettings.bInterceptMultiUserMessages)
35   Вызывает InterceptedMessages.Emplace(DisplayClusterMessageInterceptorUtils::MultiUserInterception)
```

<a id="sym-808942"></a>

## FDisplayClusterMessageInterceptor::Purge

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 39 · function

```
void FDisplayClusterMessageInterceptor::Purge()
```

AST · строки 39–57

```
41 Объявляет — TArray<TSharedPtr<IMessageContext, ESPMode::ThreadSafe>> ContextToForward;
43 Объявляет — FScopeLock Lock(&ContextQueueCS);
44 Перебор — for (const auto& ContextPair : ContextMap)
46   Вызывает ContextToForward.Add(ContextPair.Value.ContextPtr)
48 Вызывает ContextMap.Empty()
50 Если (InterceptedBus)
52   Перебор — for (const auto& Context : ContextToForward)
54     Вызывает InterceptedBus->Forward(Context.ToSharedRef(), Context->GetRecipients(), FTimespan::Zero(), AsShared())
```

<a id="sym-808943"></a>

## FDisplayClusterMessageInterceptor::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 59 · function

```
void FDisplayClusterMessageInterceptor::Start(TSharedPtr<IMessageBus,ESPMode::ThreadSafe> InBus)
```

AST · строки 59–80

```
61 Записывает в InterceptedBus значение InBus
63 Если (!bIsIntercepting && InterceptionSettings.bIsEnabled && InterceptedBus)
65   Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Starting interception of bus messages")
67   Перебор — for (const FInterceptedMessageDescriptor& Descriptor : InterceptedMessages)
69     Объявляет — const FString AnnotationString = Descriptor.Annotation.ToString();
70     Перебор — for (const FTopLevelAssetPath& MessageType : Descriptor.MessageTypes)
72       Вызывает InterceptedBus->Intercept(AsShared(), MessageType)
73       Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Intercepting message type: '%ls' with annotation '%ls'", *MessageType.ToString(), *AnnotationString)
78   Записывает в bIsIntercepting значение true
```

<a id="sym-808944"></a>

## FDisplayClusterMessageInterceptor::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 82 · function

```
void FDisplayClusterMessageInterceptor::Stop()
```

AST · строки 82–93

```
84 Если (bIsIntercepting && InterceptedBus)
86   Вызывает InterceptedBus->Unintercept(AsShared(), IMessageBus::PATHNAME_All)
87   Записывает в bIsIntercepting значение false
88   Вызывает Purge()
89   Вызывает UE_LOGF(LogDisplayClusterInterception, Display, "Stopping interception of bus messages.")
92 Вызывает InterceptedBus.Reset()
```

<a id="sym-808945"></a>

## FDisplayClusterMessageInterceptor::SyncMessages

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 95 · function

```
void FDisplayClusterMessageInterceptor::SyncMessages()
```

AST · строки 95–152

```
97 Если (ClusterManager)
99   Объявляет — TArray<FString> MessageIds;
101   Объявляет — FScopeLock Lock(&ContextQueueCS);
102   Вызывает ContextMap.GenerateKeyArray(MessageIds)
104   Объявляет — FDisplayClusterClusterEventJson SyncMessagesEvent;
105   Записывает в SyncMessagesEvent.Category значение TEXT("nDCI")
106   Записывает в SyncMessagesEvent.Name значение ClusterManager->GetNodeId()
107   Записывает в SyncMessagesEvent.bIsSystemEvent значение true
108   Записывает в SyncMessagesEvent.bShouldDiscardOnRepeat значение false
109   Перебор — for (const FString& MessageId : MessageIds)
111     Записывает в SyncMessagesEvent.Type значение MessageId
112     Объявляет — const bool bPrimaryOnly = false;
113     Вызывает ClusterManager->EmitClusterEventJson(SyncMessagesEvent, bPrimaryOnly)
114     Вызывает UE_LOGF(LogDisplayClusterInterception, VeryVerbose, "Emitting cluster event for message %ls on frame %lld", *MessageId, GFrameCounter)
119 Объявляет — const FTimespan MessageTimeoutSpan = FTimespan::FromSeconds(InterceptionSettings.TimeoutSeconds);
120 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
122 Объявляет — TArray<TSharedPtr<IMessageContext, ESPMode::ThreadSafe>> ContextToForward;
124 Объявляет — FScopeLock Lock(&ContextQueueCS);
125 Цикл — for (auto It = ContextMap.CreateIterator(); It; ++It)
127   Если (It.Value().ContextPtr->GetTimeForwarded() + MessageTimeoutSpan <= UtcNow)
129     Если (!EnumHasAnyFlags(It.Value().ContextPtr->GetFlags(), EMessageFlags::Reliable))
131       Вызывает UE_LOGF(LogDisplayClusterInterception, VeryVerbose, "Discarding unreliable message '%ls' left intercepted for more than %0.1f seconds", *It.Key(), InterceptionSettings.TimeoutSeconds)
132       Вызывает It.RemoveCurrent()
134     Иначе
136       Вызывает UE_LOGF(LogDisplayClusterInterception, Warning, "Forcing dispatching of reliable message '%ls' left intercepted for more than %0.1f seconds", *It.Key(), InterceptionSettings.TimeoutSeconds)
139       Вызывает ContextToForward.Add(It.Value().ContextPtr)
140       Вызывает It.RemoveCurrent()
145 Если (InterceptedBus)
147   Перебор — for (const auto& Context : ContextToForward)
149     Вызывает InterceptedBus->Forward(Context.ToSharedRef(), Context->GetRecipients(), FTimespan::Zero(), AsShared())
```

<a id="sym-808946"></a>

## FDisplayClusterMessageInterceptor::HandleClusterEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 154 · function

```
void FDisplayClusterMessageInterceptor::HandleClusterEvent(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 154–178

```
156 Объявляет — TArray<TSharedPtr<IMessageContext, ESPMode::ThreadSafe>> ContextToForward;
157 Если (InEvent.Category == TEXT("nDCI") && ClusterManager)
159   Объявляет — FScopeLock Lock(&ContextQueueCS);
160   Если (FContextSync* ContextSync = ContextMap.Find(InEvent.Type))
162     Вызывает ContextSync->NodesReceived.Add(InEvent.Name)
163     Если (ContextSync->NodesReceived.Num() >= (int32)ClusterManager->GetNodesAmount())
165       Вызывает UE_LOGF(LogDisplayClusterInterception, VeryVerbose, "Fowarding message for message id %ls on frame %lld", *InEvent.Type, GFrameCounter)
166       Вызывает ContextToForward.Add(ContextSync->ContextPtr)
167       Вызывает ContextMap.Remove(InEvent.Type)
171 Если (InterceptedBus)
173   Перебор — for (const auto& Context : ContextToForward)
175     Вызывает InterceptedBus->Forward(Context.ToSharedRef(), Context->GetRecipients(), FTimespan::Zero(), AsShared())
```

<a id="sym-808947"></a>

## FDisplayClusterMessageInterceptor::HandleClusterNodeFailure

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 180 · function

```
void FDisplayClusterMessageInterceptor::HandleClusterNodeFailure(const FString & NodeId)
```

AST · строки 180–227

```
182 Объявляет — TArray<TSharedPtr<IMessageContext, ESPMode::ThreadSafe>> ContextToForward;
184 Если (!ClusterManager)
186   Завершает вызов без значения
190 Объявляет — FScopeLock Lock(&ContextQueueCS);
192 Объявляет — const uint32 NodesInCluster = ClusterManager->GetNodesAmount();
195 Объявляет — TSet<FString> ContextsToClear;
198 Перебор — for (TPair<FString, FContextSync>& MessageContext : ContextMap)
200   Вызывает MessageContext.Value.NodesReceived.Remove(NodeId)
203   Объявляет — const uint32 NodesReceivedNum = static_cast<uint32>(MessageContext.Value.NodesReceived.Num());
204   Если (NodesReceivedNum >= NodesInCluster)
206     Вызывает UE_LOGF(LogDisplayClusterInterception, VeryVerbose, "Fowarding message for message id %ls on frame %lld", *MessageContext.Key, GFrameCounter)
207     Вызывает ContextToForward.Add(MessageContext.Value.ContextPtr)
208     Вызывает ContextsToClear.Add(MessageContext.Key)
213 Перебор — for (const FString& MessageId : ContextsToClear)
215   Вызывает ContextMap.Remove(MessageId)
220 Если (InterceptedBus)
222   Перебор — for (const auto& Context : ContextToForward)
224     Вызывает InterceptedBus->Forward(Context.ToSharedRef(), Context->GetRecipients(), FTimespan::Zero(), AsShared())
```

<a id="sym-808948"></a>

## FDisplayClusterMessageInterceptor::GetDebugName

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 229 · function

```
FName FDisplayClusterMessageInterceptor::GetDebugName() const
```

Возвращает результат FName с аргументами "DisplayClusterInterceptor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FName("DisplayClusterInterceptor")
```

<a id="sym-808949"></a>

## FDisplayClusterMessageInterceptor::GetInterceptorId

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 234 · function

```
const FGuid & FDisplayClusterMessageInterceptor::GetInterceptorId() const
```

Границы Ctags · строки 234–237

```
236 Возвращает InterceptorId
```

<a id="sym-808950"></a>

## FDisplayClusterMessageInterceptor::InterceptMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 239 · function

```
bool FDisplayClusterMessageInterceptor::InterceptMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 239–266

```
242 Если (!bIsIntercepting || !Context->IsForwarded())
244   Возвращает false
247 Если (Context->GetForwarder() != Address)
249   Объявляет — const FTopLevelAssetPath MessageType = Context->GetMessageTypePathName();
250   Объявляет — const FInterceptedMessageDescriptor* Descriptor = InterceptedMessages.FindByPredicate([MessageType](const FInterceptedMessageDescriptor& Other) { return Other.MessageTypes.Contains(MessageType); });
251   Если (Descriptor)
253     Объявляет — const FString* MessageId = Context->GetAnnotations().Find(Descriptor->Annotation);
254     Если (MessageId)
256       Вызывает UE_LOGF(LogDisplayClusterInterception, VeryVerbose, "Intercepted message '%ls'", **MessageId)
258       Объявляет — FScopeLock Lock(&ContextQueueCS);
259       Вызывает ContextMap.Add(*MessageId, FContextSync(Context))
260       Возвращает true
265 Возвращает false
```

<a id="sym-808951"></a>

## FDisplayClusterMessageInterceptor::InterceptMessage::__anon523a1d1e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 250 · function

```
FDisplayClusterMessageInterceptor::InterceptMessage::__anon523a1d1e0102(const FInterceptedMessageDescriptor& Other)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [MessageType]
250 Возвращает Other.MessageTypes.Contains(MessageType)
```

<a id="sym-808952"></a>

## FDisplayClusterMessageInterceptor::GetSenderAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 268 · function

```
FMessageAddress FDisplayClusterMessageInterceptor::GetSenderAddress()
```

AST · строки 268–271

```
270 Возвращает Address
```

<a id="sym-808953"></a>

## FDisplayClusterMessageInterceptor::NotifyMessageError

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.cpp, строка 273 · function

```
void FDisplayClusterMessageInterceptor::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-808954"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterInterception,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-808955"></a>

## FInterceptedMessageDescriptor::FInterceptedMessageDescriptor

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 20 · function

```
FInterceptedMessageDescriptor::FInterceptedMessageDescriptor(TArray<FTopLevelAssetPath> && InMessageTypes,FName InAnnotation)
```

AST · строки 20–23

```
21 Инициализирует — : MessageTypes(MoveTemp(InMessageTypes)) , Annotation(InAnnotation)
23 Пустое тело функции.
```

<a id="sym-808956"></a>

## FDisplayClusterMessageInterceptor::FDisplayClusterMessageInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 38 · prototype

```
FDisplayClusterMessageInterceptor::FDisplayClusterMessageInterceptor()
```

[Разбор связанной реализации](symbols-0809.md#sym-808940)

<a id="sym-808957"></a>

## FDisplayClusterMessageInterceptor::Setup

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 40 · prototype

```
void FDisplayClusterMessageInterceptor::Setup(IDisplayClusterClusterManager * InClusterManager,const FMessageInterceptionSettings & InInterceptionSettings)
```

[Разбор связанной реализации](symbols-0809.md#sym-808941)

<a id="sym-808958"></a>

## FDisplayClusterMessageInterceptor::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 42 · prototype

```
void FDisplayClusterMessageInterceptor::Start(TSharedPtr<IMessageBus,ESPMode::ThreadSafe> InBus)
```

[Разбор связанной реализации](symbols-0809.md#sym-808943)

<a id="sym-808959"></a>

## FDisplayClusterMessageInterceptor::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 43 · prototype

```
void FDisplayClusterMessageInterceptor::Stop()
```

[Разбор связанной реализации](symbols-0809.md#sym-808944)

<a id="sym-808960"></a>

## FDisplayClusterMessageInterceptor::SyncMessages

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 45 · prototype

```
void FDisplayClusterMessageInterceptor::SyncMessages()
```

[Разбор связанной реализации](symbols-0809.md#sym-808945)

<a id="sym-808961"></a>

## FDisplayClusterMessageInterceptor::HandleClusterEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 46 · prototype

```
void FDisplayClusterMessageInterceptor::HandleClusterEvent(const FDisplayClusterClusterEventJson & InEvent)
```

[Разбор связанной реализации](symbols-0809.md#sym-808946)

<a id="sym-808962"></a>

## FDisplayClusterMessageInterceptor::HandleClusterNodeFailure

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 47 · prototype

```
void FDisplayClusterMessageInterceptor::HandleClusterNodeFailure(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0809.md#sym-808947)

<a id="sym-808963"></a>

## FDisplayClusterMessageInterceptor::GetDebugName

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 50 · prototype

```
FName FDisplayClusterMessageInterceptor::GetDebugName() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808948)

Комментарий исходника

```
IMessageInterceptor interface
```

<a id="sym-808964"></a>

## FDisplayClusterMessageInterceptor::GetInterceptorId

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 51 · prototype

```
const FGuid & FDisplayClusterMessageInterceptor::GetInterceptorId() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808949)

<a id="sym-808965"></a>

## FDisplayClusterMessageInterceptor::InterceptMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 52 · prototype

```
bool FDisplayClusterMessageInterceptor::InterceptMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0809.md#sym-808950)

<a id="sym-808966"></a>

## FDisplayClusterMessageInterceptor::GetSenderAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 55 · prototype

```
FMessageAddress FDisplayClusterMessageInterceptor::GetSenderAddress()
```

[Разбор связанной реализации](symbols-0809.md#sym-808952)

Комментарий исходника

```
IMessageSender interface
```

<a id="sym-808967"></a>

## FDisplayClusterMessageInterceptor::NotifyMessageError

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 56 · prototype

```
void FDisplayClusterMessageInterceptor::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

[Разбор связанной реализации](symbols-0809.md#sym-808953)

<a id="sym-808968"></a>

## FDisplayClusterMessageInterceptor::Purge

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 59 · prototype

```
void FDisplayClusterMessageInterceptor::Purge()
```

[Разбор связанной реализации](symbols-0809.md#sym-808942)

Комментарий исходника

```
Purge the message map and force their forwarding.
```

<a id="sym-808969"></a>

## FDisplayClusterMessageInterceptor::FContextSync::FContextSync

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/Private/DisplayClusterMessageInterceptor.h, строка 88 · function

```
FDisplayClusterMessageInterceptor::FContextSync::FContextSync(TSharedPtr<IMessageContext,ESPMode::ThreadSafe> InContext)
```

AST · строки 88–90

```
89 Инициализирует — : ContextPtr(InContext)
90 Пустое тело функции.
```

<a id="sym-808970"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMonitor)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-808971"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMonitorMsg)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-808972"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMonitorProviderMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-808973"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMonitorObservableMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-808974"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMonitor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-808975"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMonitorMsg,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-808976"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMonitorProviderMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-808977"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMonitorObservableMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-808978"></a>

## UE::nDisplay::Monitor::FDCMessenger::~FDCMessenger

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 25 · function

```
UE::nDisplay::Monitor::FDCMessenger::~FDCMessenger()
```

AST · строки 25–31

```
27 Если (TickerHandle.IsValid())
29   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-808979"></a>

## UE::nDisplay::Monitor::FDCMessenger::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 33 · function

```
bool UE::nDisplay::Monitor::FDCMessenger::Start(const FString & InEndpointName,const TSet<EDCMessengerRole> & InEndpointRoles)
```

AST · строки 33–97

```
36 Если (bIsRunning)
38   Возвращает true
42 Если (InEndpointRoles.IsEmpty())
44   Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Error, "Messenger '%ls' could not start. No roles specified.", *InEndpointName)
45   Возвращает false
49 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(*InEndpointName) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FDCMMessage_DiscoveryRequest>(this, &FDCMessenger::OnDiscoveryRequest) .Handling<FDCMMessage_DiscoveryResponse>(this, &FDCMessenger::OnDiscoveryResponse) .Handling<FDCMMessage_Heartbeat>(this, &FDCMessenger::OnHeartbeat) .Handling<FDCMMessage_Shutdown>(this, &FDCMessenger::OnShutdown) .Handling<FDCMMessage_ExecuteConsoleCommand>(this, &FDCMessenger::OnExecuteConsoleCommand) .WithCatchall(this, &FDCMessenger::OnUserMessages)
58 Если (!MessageEndpoint.IsValid())
60   Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Error, "Could not build '%ls' message endpoint.", *InEndpointName)
61   Возвращает false
64 Записывает в bIsRunning значение true
67 Записывает в ThisEndpoint значение FDCEndpoint { .Residence = GetResidenceDescriptor(), .Endpoint = FDCMData_EndpointDescriptor { .Id = FGuid::NewGuid(), .Name = InEndpointName, .Roles = InEndpointRoles, }, .Address = MessageEndpoint->GetAddress(), }
80 Вызывает MessageEndpoint->Subscribe<FDCMMessage_DiscoveryRequest>()
81 Вызывает MessageEndpoint->Subscribe<FDCMMessage_Heartbeat>()
82 Вызывает MessageEndpoint->Subscribe<FDCMMessage_Shutdown>()
84 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Log, "Messenger '%ls' has started at address %ls", *InEndpointName, *MessageEndpoint->GetAddress().ToString())
88 Записывает в LastHeartbeatPulseTime значение FPlatformTime::Seconds()
91 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FDCMessenger::Tick), 0.0f)
94 Вызывает BroadcastJoin()
96 Возвращает true
```

<a id="sym-808980"></a>

## UE::nDisplay::Monitor::FDCMessenger::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 99 · function

```
void UE::nDisplay::Monitor::FDCMessenger::Stop(const FString & InReason)
```

AST · строки 99–135

```
102 Если (!bIsRunning)
104   Завершает вызов без значения
108 Если (TickerHandle.IsValid())
110   Вызывает FTSTicker::RemoveTicker(TickerHandle)
114 Вызывает BroadcastLeave(InReason)
117 Если (MessageEndpoint.IsValid())
119   Вызывает MessageEndpoint->Disable()
120   Вызывает MessageEndpoint->Unsubscribe<FDCMMessage_DiscoveryRequest>()
121   Вызывает MessageEndpoint->Unsubscribe<FDCMMessage_Heartbeat>()
122   Вызывает MessageEndpoint->Unsubscribe<FDCMMessage_Shutdown>()
123   Вызывает MessageEndpoint.Reset()
126 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Log, "Messenger '%ls' has stopped", *ThisEndpoint.Endpoint.Name)
129 Записывает в bIsRunning значение false
132 Вызывает UserMessageEvents.Empty()
133 Вызывает DiscoveredEndpoints.Empty()
134 Записывает в ThisEndpoint значение { }
```

<a id="sym-808981"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 137 · function

```
FMessageAddress UE::nDisplay::Monitor::FDCMessenger::GetAddress() const
```

AST · строки 137–145

```
139 Если (MessageEndpoint && MessageEndpoint->IsConnected())
141   Возвращает MessageEndpoint->GetAddress()
144 Возвращает FMessageAddress()
```

<a id="sym-808982"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 147 · function

```
FMessageAddress UE::nDisplay::Monitor::FDCMessenger::GetAddress(const FGuid & InClusterId,const FGuid & InNodeId) const
```

AST · строки 147–155

```
149 Объявляет — const FDCEndpoint* FoundEP = DiscoveredEndpoints.FindByPredicate([&InClusterId, &InNodeId](const FDCEndpoint& EP) { return EP.Residence.ClusterId == InClusterId && EP.Residence.NodeId == InNodeId; });
154 Возвращает FoundEP ? FoundEP->Address : FMessageAddress()
```

<a id="sym-808983"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetAddress::__anon1451744f0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 150 · function

```
UE::nDisplay::Monitor::FDCMessenger::GetAddress::__anon1451744f0102(const FDCEndpoint& EP)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&InClusterId, &InNodeId]
151 Возвращает EP.Residence.ClusterId == InClusterId && EP.Residence.NodeId == InNodeId
```

<a id="sym-808984"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpointInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 157 · function

```
const FDCEndpoint & UE::nDisplay::Monitor::FDCMessenger::GetEndpointInfo() const
```

Границы Ctags · строки 157–160

```
159 Возвращает ThisEndpoint
```

<a id="sym-808985"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetDiscoveredEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 162 · function

```
TConstArrayView<FDCEndpoint> UE::nDisplay::Monitor::FDCMessenger::GetDiscoveredEndpoints() const
```

AST · строки 162–165

```
164 Возвращает DiscoveredEndpoints
```

<a id="sym-808986"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 167 · function

```
void UE::nDisplay::Monitor::FDCMessenger::SendImpl(const TArray<FMessageAddress> & InRecipients,void * InPayload,UScriptStruct * InType)
```

AST · строки 167–187

```
170 Если (!MessageEndpoint || !InPayload || !IsValid(InType) || InRecipients.IsEmpty())
172   Завершает вызов без значения
176 Если (UE_GET_LOG_VERBOSITY(LogDisplayClusterMonitorMsg) >= ELogVerbosity::VeryVerbose)
178   Перебор — for (const FMessageAddress& Recipient : InRecipients)
180     Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, VeryVerbose, "MSG: sending to %ls: '%ls'", *InType->GetName(), *Recipient.ToString())
185 Объявляет — constexpr EMessageFlags Flags = EMessageFlags::Reliable;
186 Вызывает MessageEndpoint->Send(InPayload, InType, Flags, nullptr, InRecipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-808987"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendToRoles

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 189 · function

```
void UE::nDisplay::Monitor::FDCMessenger::SendToRoles(const TSet<EDCMessengerRole> & InEndpointTypes,void * InPayload,UScriptStruct * InType)
```

AST · строки 189–218

```
192 Если (!MessageEndpoint || !InPayload || !IsValid(InType) || InEndpointTypes.IsEmpty())
194   Завершает вызов без значения
198 Объявляет — TArray<FMessageAddress> Recipients;
199 Вызывает Recipients.Reserve(DiscoveredEndpoints.Num())
202 Вызывает Algo::TransformIf(DiscoveredEndpoints, Recipients, [&InEndpointTypes](const FDCEndpoint& EP) { return EP.Endpoint.Roles.Intersect(InEndpointTypes).Num() > 0; }, [&InEndpointTypes](const FDCEndpoint& EP) { return EP.Address; })
207 Если (UE_GET_LOG_VERBOSITY(LogDisplayClusterMonitorMsg) >= ELogVerbosity::VeryVerbose)
209   Перебор — for (const FMessageAddress& Recipient : Recipients)
211     Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, VeryVerbose, "MSG: sending to %ls: '%ls'", *InType->GetName(), *Recipient.ToString())
216 Объявляет — constexpr EMessageFlags Flags = EMessageFlags::Reliable;
217 Вызывает MessageEndpoint->Send(InPayload, InType, Flags, nullptr, Recipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-808988"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendToRoles::__anon1451744f0202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 203 · function

```
UE::nDisplay::Monitor::FDCMessenger::SendToRoles::__anon1451744f0202(const FDCEndpoint& EP)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [&InEndpointTypes]
203 Возвращает EP.Endpoint.Roles.Intersect(InEndpointTypes).Num() > 0
```

<a id="sym-808989"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendToRoles::__anon1451744f0302

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 204 · function

```
UE::nDisplay::Monitor::FDCMessenger::SendToRoles::__anon1451744f0302(const FDCEndpoint& EP)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — [&InEndpointTypes]
204 Возвращает EP.Address
```

<a id="sym-808990"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 220 · function

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastImpl(void * InPayload,UScriptStruct * InType)
```

AST · строки 220–228

```
222 Если (!MessageEndpoint || !InPayload || !IsValid(InType))
224   Завершает вызов без значения
227 Вызывает MessageEndpoint->Publish(InPayload, InType, EMessageScope::All, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-808991"></a>

## UE::nDisplay::Monitor::FDCMessenger::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 230 · function

```
bool UE::nDisplay::Monitor::FDCMessenger::Tick(float InDeltaTime)
```

AST · строки 230–236

```
232 Вызывает TickTask_PulseHearbeat(InDeltaTime)
233 Вызывает TickTask_CheckInactiveEndpoints(InDeltaTime)
235 Возвращает true
```

<a id="sym-808992"></a>

## UE::nDisplay::Monitor::FDCMessenger::TickTask_PulseHearbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 238 · function

```
void UE::nDisplay::Monitor::FDCMessenger::TickTask_PulseHearbeat(float InDeltaTime)
```

AST · строки 238–252

```
240 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
241 Объявляет — const double TimePassed = CurrentTime - LastHeartbeatPulseTime;
244 Объявляет — const double HeartbeatInterval = GetDefault<UDisplayClusterMonitorSettings>()->HeartbeatInterval;
247 Если (TimePassed > HeartbeatInterval)
249   Записывает в LastHeartbeatPulseTime значение CurrentTime
250   Вызывает BroadcastHeartbeat()
```

<a id="sym-808993"></a>

## UE::nDisplay::Monitor::FDCMessenger::TickTask_CheckInactiveEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 254 · function

```
void UE::nDisplay::Monitor::FDCMessenger::TickTask_CheckInactiveEndpoints(float InDeltaTime)
```

AST · строки 254–272

```
257 Объявляет — const double UnresponsiveTimeThreshold = GetDefault<UDisplayClusterMonitorSettings>()->UnresponsiveTimeThreshold;
258 Объявляет — const double TimeNow = GetLastActivityTime();
261 Цикл — for (auto It = DiscoveredEndpoints.CreateIterator(); It; ++It)
263   Объявляет — const double TimeSinceLastActivity = TimeNow - It->LastActivityTime;
264   Если (TimeSinceLastActivity > UnresponsiveTimeThreshold)
267     Вызывает OnEndpointTimeout.Broadcast(*It)
269     Вызывает It.RemoveCurrent()
```

<a id="sym-808994"></a>

## UE::nDisplay::Monitor::FDCMessenger::MakeDeterministicClusterGuid

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 274 · function

```
FGuid UE::nDisplay::Monitor::FDCMessenger::MakeDeterministicClusterGuid(const FString & InPrimaryNodeId,const FString & InPrimaryNodeAddr,uint16 InPrimaryExclusiveCommPort)
```

AST · строки 274–285

```
277 Объявляет — const FString CombinedStrId = FString::Printf(TEXT("%ls@%ls:%u"), *InPrimaryNodeId.ToLower().TrimStartAndEnd(), *InPrimaryNodeAddr.ToLower().TrimStartAndEnd(), InPrimaryExclusiveCommPort);
282 Объявляет — const FGuid Guid = FGuid::NewDeterministicGuid(CombinedStrId);
284 Возвращает Guid
```

<a id="sym-808995"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetResidenceDescriptor

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 287 · function

```
FDCMData_ResidenceDescriptor UE::nDisplay::Monitor::FDCMessenger::GetResidenceDescriptor() const
```

AST · строки 287–325

```
290 Если (!FDCMessenger::ThisResidence.IsSet())
292   Объявляет — const EDisplayClusterOperationMode OpMode = IDisplayCluster::Get().GetOperationMode();
293   Объявляет — const IDisplayClusterClusterManager* const ClusterMgr = IDisplayCluster::Get().GetClusterMgr();
294   Объявляет — const IDisplayClusterConfigManager* const ConfigMgr = IDisplayCluster::Get().GetConfigMgr();
295   Если (OpMode != EDisplayClusterOperationMode::Cluster || !ClusterMgr || !ConfigMgr)
297     Возвращает { }
300   Объявляет — const UDisplayClusterConfigurationData* const Config = ConfigMgr->GetConfig();
301   Если (!IsValid(Config))
303     Возвращает { }
306   Объявляет — const UDisplayClusterConfigurationClusterNode* const PrimaryNode = Config->GetPrimaryNode();
307   Если (!IsValid(PrimaryNode))
309     Возвращает { }
313   Записывает в FDCMessenger::ThisResidence значение FDCMData_ResidenceDescriptor { .ClusterId = MakeDeterministicClusterGuid(Config->Cluster->PrimaryNode.Id, PrimaryNode->Host, Config->Cluster->PrimaryNode.Ports.ClusterSync), .NodeId = FGuid::NewGuid(), .NodeName = ClusterMgr->GetNodeId(), .Hostname = FPlatformProcess::ComputerName(), .bIsPrimary = ClusterMgr->IsPrimary(), .bIsOffscreen = FParse::Param(FCommandLine::Get(), TEXT("RenderOffscreen")), }
324 Возвращает FDCMessenger::ThisResidence.GetValue()
```

<a id="sym-808996"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastJoin

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 327 · function

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastJoin()
```

AST · строки 327–337

```
329 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "Broadcasting discovery request...")
331 Вызывает Broadcast( FDCMMessage_DiscoveryRequest { .Residence = ThisEndpoint.Residence, .Endpoint = ThisEndpoint.Endpoint, })
```

<a id="sym-808997"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastHeartbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 339 · function

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastHeartbeat()
```

AST · строки 339–348

```
341 Операция — ++HeartbeatPulseCounter
342 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "Broadcasting heartbeat pulse %u...", HeartbeatPulseCounter)
344 Вызывает Broadcast( FDCMMessage_Heartbeat { })
```

<a id="sym-808998"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 350 · function

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastLeave(const FString & InShutdownReason)
```

AST · строки 350–359

```
352 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "Broadcasting leave notification...")
354 Вызывает Broadcast( FDCMMessage_Shutdown { .Reason = InShutdownReason })
```

<a id="sym-808999"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 361 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest(const FDCMMessage_DiscoveryRequest & InMessage,const TSharedRef<IMessageContext> & InContext)
```

AST · строки 361–406

```
364 Если (InContext->GetSender() == MessageEndpoint->GetAddress())
366   Завершает вызов без значения
372 Объявляет — const bool bAlreadyExists = DiscoveredEndpoints.ContainsByPredicate([Addr = InContext->GetSender()](const FDCEndpoint& Item) { return Item.Address == Addr; });
378 Если (bAlreadyExists)
380   Завершает вызов без значения
384 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "MSG: received DiscoveryRequest from %ls @ %ls", *InMessage.Endpoint.Name, *InContext->GetSender().ToString())
388 Объявляет — const FDCEndpoint& EndpointJoinedRef = DiscoveredEndpoints.Add_GetRef( { .Residence = InMessage.Residence, .Endpoint = InMessage.Endpoint, .Address = InContext->GetSender(), .LastActivityTime = GetLastActivityTime(), });
397 Вызывает Send({ InContext->GetSender() }, FDCMMessage_DiscoveryResponse { .Residence = ThisEndpoint.Residence, .Endpoint = ThisEndpoint.Endpoint, })
405 Вызывает OnEndpointJoined.Broadcast(EndpointJoinedRef)
```

<a id="sym-809000"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest::__anon1451744f0402

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 373 · function

```
UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest::__anon1451744f0402(const FDCEndpoint& Item)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [Addr = InContext->GetSender()]
374 Возвращает Item.Address == Addr
```

