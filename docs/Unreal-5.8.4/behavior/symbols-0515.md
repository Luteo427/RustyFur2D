# Записи 514001–515000

[По модулям](README.md) · [Предыдущий том](symbols-0514.md) · [Следующий том](symbols-0516.md)

<a id="sym-514001"></a>

## FMoviePipelineSettingCategory::AsCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 275 · function

```
TSharedPtr<FMoviePipelineSettingCategory> FMoviePipelineSettingCategory::AsCategory()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает SharedThis(this)
```

<a id="sym-514002"></a>

## FMoviePipelineSettingCategory::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 280 · function

```
TSharedRef<SWidget> FMoviePipelineSettingCategory::ConstructWidget(TWeakPtr<SMoviePipelineConfigSettings> SettingsWidget)
```

AST · строки 280–292

```
282 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(20, 4) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FMoviePipelineSettingCategory::GetLabel) ]
```

<a id="sym-514003"></a>

## FMoviePipelineSettingCategory::GetLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 296 · function

```
FText FMoviePipelineSettingCategory::GetLabel() const
```

AST · строки 296–300

```
298 Возвращает FText::Format(LOCTEXT("CategoryFormatString", "{0}"), Category)
```

<a id="sym-514004"></a>

## SMoviePipelineConfigSettings::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 304 · function

```
void SMoviePipelineConfigSettings::Construct(const FArguments & InArgs)
```

AST · строки 304–330

```
306 Записывает в CachedSettingsSerialNumber значение uint32(-1)
308 Записывает в TreeView значение SNew(STreeView<TSharedPtr<IMoviePipelineSettingTreeItem>>) .TreeItemsSource(&RootNodes) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnGenerateRow(this, &SMoviePipelineConfigSettings::OnGenerateRow) .OnGetChildren(this, &SMoviePipelineConfigSettings::OnGetChildren) .OnIsSelectableOrNavigable(this, &SMoviePipelineConfigSettings::IsSelectableOrNavigable) // Only works for Keyboard Navigation .ClearSelectionOnClick(false)
316 Записывает в CommandList значение MakeShared<FUICommandList>()
317 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMoviePipelineConfigSettings::OnDeleteSelected), FCanExecuteAction() )
323 Операция — ChildSlot [ TreeView.ToSharedRef() ]
329 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-514005"></a>

## SMoviePipelineConfigSettings::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 332 · function

```
void SMoviePipelineConfigSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 332–356

```
334 Объявляет — UMoviePipelineConfigBase* ShotConfig = WeakShotConfig.Get();
337 Если (ShotConfig)
339   Если (CachedSettingsSerialNumber != ShotConfig->GetSettingsSerialNumber())
341     Вызывает ReconstructTree()
345 Иначе
345   Если (CachedSettingsSerialNumber != uint32(-1))
347     Вызывает ReconstructTree()
351 Если (PendingSettingsToSelect.Num() > 0)
353   Вызывает SetSelectedSettings_Impl(PendingSettingsToSelect)
354   Вызывает PendingSettingsToSelect.Empty()
```

<a id="sym-514006"></a>

## SMoviePipelineConfigSettings::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 358 · function

```
FReply SMoviePipelineConfigSettings::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 358–366

```
360 Если (CommandList->ProcessCommandBindings(InKeyEvent))
362   Возвращает FReply::Handled()
365 Возвращает FReply::Unhandled()
```

<a id="sym-514007"></a>

## SMoviePipelineConfigSettings::GetSelectedSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 368 · function

```
void SMoviePipelineConfigSettings::GetSelectedSettings(TArray<UMoviePipelineSetting * > & OutSettings) const
```

AST · строки 368–382

```
370 Объявляет — TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> SelectedItems;
372 Вызывает TreeView->GetSelectedItems(SelectedItems)
373 Перебор — for (TSharedPtr<IMoviePipelineSettingTreeItem> Item : SelectedItems)
375   Объявляет — TSharedPtr<FMoviePipelineSettingTreeItem> SettingItem = Item->AsSetting();
376   Объявляет — UMoviePipelineSetting* SettingPtr = SettingItem.IsValid() ? SettingItem->WeakSetting.Get() : nullptr;
377   Если (SettingPtr)
379     Вызывает OutSettings.Add(SettingPtr)
```

<a id="sym-514008"></a>

## SMoviePipelineConfigSettings::SetSelectedSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 384 · function

```
void SMoviePipelineConfigSettings::SetSelectedSettings(const TArray<UMoviePipelineSetting * > & Settings)
```

Выполняет присваивание PendingSettingsToSelect из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в PendingSettingsToSelect значение Settings
```

<a id="sym-514009"></a>

## SMoviePipelineConfigSettings::SetSelectedSettings_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 389 · function

```
void SMoviePipelineConfigSettings::SetSelectedSettings_Impl(const TArray<UMoviePipelineSetting * > & Settings)
```

AST · строки 389–417

```
391 Вызывает TreeView->ClearSelection()
393 Объявляет — TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> AllSettingTreeItems;
396 Перебор — for (TSharedPtr<IMoviePipelineSettingTreeItem> Item : RootNodes)
398   Вызывает AllSettingTreeItems.Add(Item)
399   Вызывает OnGetChildren(Item, AllSettingTreeItems)
403 Объявляет — TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> SelectedTreeItems;
404 Перебор — for (TSharedPtr<IMoviePipelineSettingTreeItem> Item : AllSettingTreeItems)
406   Объявляет — TSharedPtr<FMoviePipelineSettingTreeItem> SettingTreeItem = Item->AsSetting();
407   Если (SettingTreeItem.IsValid())
409     Если (Settings.Contains(SettingTreeItem->WeakSetting.Get()))
411       Вызывает SelectedTreeItems.Add(Item)
416 Вызывает TreeView->SetItemSelection(SelectedTreeItems, true, ESelectInfo::Direct)
```

<a id="sym-514010"></a>

## SMoviePipelineConfigSettings::SetShotConfigObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 419 · function

```
void SMoviePipelineConfigSettings::SetShotConfigObject(UMoviePipelineConfigBase * InShotConfig)
```

AST · строки 419–423

```
421 Записывает в WeakShotConfig значение InShotConfig
422 Вызывает ReconstructTree()
```

<a id="sym-514011"></a>

## SMoviePipelineConfigSettings::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 425 · function

```
void SMoviePipelineConfigSettings::PostUndo(bool bSuccess)
```

AST · строки 425–428

```
427 Операция — CachedSettingsSerialNumber++
```

<a id="sym-514012"></a>

## SMoviePipelineConfigSettings::ReconstructTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 431 · function

```
void SMoviePipelineConfigSettings::ReconstructTree()
```

AST · строки 431–548

```
433 Объявляет — UMoviePipelineConfigBase* ShotConfig = WeakShotConfig.Get();
434 Если (!ShotConfig)
436   Записывает в CachedSettingsSerialNumber значение uint32(-1)
437   Вызывает RootNodes.Reset()
438   Завершает вызов без значения
441 Записывает в CachedSettingsSerialNumber значение ShotConfig->GetSettingsSerialNumber()
443 Объявляет — TSortedMap<FString, TSharedPtr<FMoviePipelineSettingCategory>> RootCategories;
444 Перебор — for (TSharedPtr<IMoviePipelineSettingTreeItem> RootItem : RootNodes)
446   Объявляет — TSharedPtr<FMoviePipelineSettingCategory> RootCategory = RootItem->AsCategory();
447   Если (RootCategory.IsValid())
449     Вызывает RootCategory->Children.Reset()
450     Вызывает RootCategories.Add(RootCategory->Category.ToString(), RootCategory)
454 Вызывает RootNodes.Reset()
457 Объявляет — TMap<FObjectKey, TSharedPtr<FMoviePipelineSettingTreeItem>> OldSettingToTreeItem;
458 Вызывает Swap(SettingToTreeItem, OldSettingToTreeItem)
461 Объявляет — static const FName CategoryName = "Category";
463 Перебор — for (UMoviePipelineSetting* Setting : ShotConfig->GetUserSettings())
465   Если (!Setting)
467     Переходит к следующей итерации — continue;
471   Объявляет — FString Category = Setting->GetCategoryText().ToString();
472   Если (Category.IsEmpty())
474     Записывает в Category значение Setting->GetClass()->GetMetaData(CategoryName)
478   Объявляет — TSharedPtr<FMoviePipelineSettingCategory> CategoryNode = RootCategories.FindRef(Category);
479   Если (!CategoryNode.IsValid())
481     Записывает в CategoryNode значение RootCategories.Add(Category, MakeShared<FMoviePipelineSettingCategory>(Category))
483     Вызывает TreeView->SetItemExpansion(CategoryNode, true)
487   Объявляет — FObjectKey SettingKey(Setting);
488   Объявляет — TSharedPtr<FMoviePipelineSettingTreeItem> SettingItem = SettingToTreeItem.FindRef(SettingKey);
489   Если (!SettingItem.IsValid())
491     Записывает в SettingItem значение OldSettingToTreeItem.FindRef(Setting)
492     Если (SettingItem.IsValid())
494       Вызывает SettingToTreeItem.Add(SettingKey, SettingItem)
496     Иначе
498       Записывает в SettingItem значение MakeShared<FMoviePipelineSettingTreeItem>(Setting)
499       Вызывает SettingToTreeItem.Add(SettingKey, SettingItem)
501       Вызывает TreeView->SetItemExpansion(SettingItem, true)
505   Вызывает check(SettingItem.IsValid())
506   Вызывает CategoryNode->Children.Add(SettingItem)
510 Вызывает RootNodes.Reset(RootCategories.Num())
511 Перебор — for(TTuple<FString, TSharedPtr<FMoviePipelineSettingCategory>>& Pair : RootCategories)
513   Если (Pair.Value->Children.Num() == 0)
515     Переходит к следующей итерации — continue;
519   Объявляет — TArray<TTuple<int32, FString>> SortData;
520   Вызывает SortData.Reserve(Pair.Value->Children.Num())
521   Перебор — for (TSharedPtr<FMoviePipelineSettingTreeItem> Item : Pair.Value->Children)
523     Вызывает SortData.Add(MakeTuple(SortData.Num(), Item->GetLabel().ToString()))
526   Объявляет — auto SortPredicate = [](TTuple<int32, FString>& A, TTuple<int32, FString>& B) { return A.Get<1>() < B.Get<1>(); };
531   Вызывает Algo::Sort(SortData, SortPredicate)
534   Объявляет — TArray<TSharedPtr<FMoviePipelineSettingTreeItem>> NewChildren;
535   Вызывает NewChildren.Reserve(SortData.Num())
536   Перебор — for (const TTuple<int32, FString>& Item : SortData)
538     Вызывает NewChildren.Add(Pair.Value->Children[Item.Get<0>()])
541   Вызывает Swap(Pair.Value->Children, NewChildren)
544   Вызывает RootNodes.Add(Pair.Value)
547 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-514013"></a>

## SMoviePipelineConfigSettings::ReconstructTree::__anon093aea350102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 527 · function

```
SMoviePipelineConfigSettings::ReconstructTree::__anon093aea350102(TTuple<int32, FString>& A, TTuple<int32, FString>& B)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — []
528 Возвращает A.Get<1>() < B.Get<1>()
```

<a id="sym-514014"></a>

## SMoviePipelineConfigSettings::OnGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 550 · function

```
TSharedRef<ITableRow> SMoviePipelineConfigSettings::OnGenerateRow(TSharedPtr<IMoviePipelineSettingTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

AST · строки 550–557

```
552 Возвращает SNew(STableRow<TSharedPtr<IMoviePipelineSettingTreeItem>>, Tree) [ Item->ConstructWidget(SharedThis(this)) ]
```

<a id="sym-514015"></a>

## SMoviePipelineConfigSettings::OnGetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 559 · function

```
void SMoviePipelineConfigSettings::OnGetChildren(TSharedPtr<IMoviePipelineSettingTreeItem> Item,TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> & OutChildItems)
```

AST · строки 559–566

```
561 Объявляет — TSharedPtr<FMoviePipelineSettingCategory> Category = Item->AsCategory();
562 Если (Category.IsValid())
564   Вызывает OutChildItems.Append(Category->Children)
```

<a id="sym-514016"></a>

## SMoviePipelineConfigSettings::IsSelectableOrNavigable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 568 · function

```
bool SMoviePipelineConfigSettings::IsSelectableOrNavigable(TSharedPtr<IMoviePipelineSettingTreeItem> Item) const
```

AST · строки 568–571

```
570 Возвращает !Item->AsCategory().IsValid()
```

<a id="sym-514017"></a>

## SMoviePipelineConfigSettings::OnDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.cpp, строка 573 · function

```
void SMoviePipelineConfigSettings::OnDeleteSelected()
```

AST · строки 573–588

```
575 Объявляет — UMoviePipelineConfigBase* ShotConfig = WeakShotConfig.Get();
576 Если (ShotConfig)
578   Объявляет — TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> Items = TreeView->GetSelectedItems();
580   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteSelection", "Delete Selected {0}|plural(one=Setting, other=Settings)"), Items.Num()));
581   Вызывает ShotConfig->Modify()
583   Перебор — for (TSharedPtr<IMoviePipelineSettingTreeItem> Item : Items)
585     Вызывает Item->Delete(ShotConfig)
```

<a id="sym-514018"></a>

## SMoviePipelineConfigSettings::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 33 · function

```
SMoviePipelineConfigSettings::SLATE_BEGIN_ARGS(SMoviePipelineConfigSettings)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-514019"></a>

## SMoviePipelineConfigSettings::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 34 · prototype

```
SMoviePipelineConfigSettings::SLATE_EVENT(FOnSettingSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-514020"></a>

## SMoviePipelineConfigSettings::SetShotConfigObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 39 · prototype

```
void SMoviePipelineConfigSettings::SetShotConfigObject(UMoviePipelineConfigBase * InShotConfig)
```

[Разбор связанной реализации](symbols-0515.md#sym-514010)

<a id="sym-514021"></a>

## SMoviePipelineConfigSettings::GetSelectedSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 41 · prototype

```
void SMoviePipelineConfigSettings::GetSelectedSettings(TArray<UMoviePipelineSetting * > & OutSettings) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514007)

<a id="sym-514022"></a>

## SMoviePipelineConfigSettings::SetSelectedSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 42 · prototype

```
void SMoviePipelineConfigSettings::SetSelectedSettings(const TArray<UMoviePipelineSetting * > & Settings)
```

[Разбор связанной реализации](symbols-0515.md#sym-514008)

<a id="sym-514023"></a>

## SMoviePipelineConfigSettings::InvalidateCachedSettingsSerialNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 43 · function

```
void SMoviePipelineConfigSettings::InvalidateCachedSettingsSerialNumber()
```

Выполняет присваивание CachedSettingsSerialNumber из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в CachedSettingsSerialNumber значение -1
```

<a id="sym-514024"></a>

## SMoviePipelineConfigSettings::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 46 · prototype

```
FReply SMoviePipelineConfigSettings::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514006)

<a id="sym-514025"></a>

## SMoviePipelineConfigSettings::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 47 · prototype

```
void SMoviePipelineConfigSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0515.md#sym-514005)

<a id="sym-514026"></a>

## SMoviePipelineConfigSettings::SetSelectedSettings_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 48 · prototype

```
void SMoviePipelineConfigSettings::SetSelectedSettings_Impl(const TArray<UMoviePipelineSetting * > & Settings)
```

[Разбор связанной реализации](symbols-0515.md#sym-514009)

<a id="sym-514027"></a>

## SMoviePipelineConfigSettings::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 51 · prototype

```
void SMoviePipelineConfigSettings::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0515.md#sym-514011)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-514028"></a>

## SMoviePipelineConfigSettings::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 52 · function

```
void SMoviePipelineConfigSettings::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает PostUndo(bSuccess)
```

<a id="sym-514029"></a>

## SMoviePipelineConfigSettings::ReconstructTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 57 · prototype

```
void SMoviePipelineConfigSettings::ReconstructTree()
```

[Разбор связанной реализации](symbols-0515.md#sym-514012)

<a id="sym-514030"></a>

## SMoviePipelineConfigSettings::OnGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 59 · prototype

```
TSharedRef<ITableRow> SMoviePipelineConfigSettings::OnGenerateRow(TSharedPtr<IMoviePipelineSettingTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

[Разбор связанной реализации](symbols-0515.md#sym-514014)

<a id="sym-514031"></a>

## SMoviePipelineConfigSettings::OnGetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 61 · prototype

```
void SMoviePipelineConfigSettings::OnGetChildren(TSharedPtr<IMoviePipelineSettingTreeItem> Item,TArray<TSharedPtr<IMoviePipelineSettingTreeItem>> & OutChildItems)
```

[Разбор связанной реализации](symbols-0515.md#sym-514015)

<a id="sym-514032"></a>

## SMoviePipelineConfigSettings::OnDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 63 · prototype

```
void SMoviePipelineConfigSettings::OnDeleteSelected()
```

[Разбор связанной реализации](symbols-0515.md#sym-514017)

<a id="sym-514033"></a>

## SMoviePipelineConfigSettings::IsSelectableOrNavigable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigSettings.h, строка 64 · prototype

```
bool SMoviePipelineConfigSettings::IsSelectableOrNavigable(TSharedPtr<IMoviePipelineSettingTreeItem> Item) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514016)

<a id="sym-514034"></a>

## SMoviePipelineConfigTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.cpp, строка 15 · function

```
void SMoviePipelineConfigTabContent::Construct(const FArguments & InArgs)
```

AST · строки 15–25

```
19 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SMoviePipelineConfigTabContent::OnActiveTimer))
21 Если (FEngineAnalytics::IsAvailable())
23   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MoviePipeline.PanelOpened"))
```

<a id="sym-514035"></a>

## SMoviePipelineConfigTabContent::OnActiveTimer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.cpp, строка 27 · function

```
EActiveTimerReturnType SMoviePipelineConfigTabContent::OnActiveTimer(double InCurrentTime,float InDeltaTime)
```

AST · строки 27–31

```
29 Вызывает SetupForPipeline((UMoviePipelineConfigBase*)nullptr)
30 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-514036"></a>

## SMoviePipelineConfigTabContent::SetupForPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.cpp, строка 33 · function

```
void SMoviePipelineConfigTabContent::SetupForPipeline(UMoviePipelineConfigBase * BasePreset)
```

AST · строки 33–50

```
36 Операция — ChildSlot [ SNullWidget::NullWidget ]
38 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, SMoviePipelineConfigPanel, UMoviePipelineConfigBase::StaticClass()) .BasePreset(BasePreset) ]
46 Если (FEngineAnalytics::IsAvailable())
48   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MoviePipeline.SetupForPipelineFromPreset"))
```

<a id="sym-514037"></a>

## SMoviePipelineConfigTabContent::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.h, строка 15 · function

```
SMoviePipelineConfigTabContent::SLATE_BEGIN_ARGS(SMoviePipelineConfigTabContent)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-514038"></a>

## SMoviePipelineConfigTabContent::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.h, строка 16 · prototype

```
SMoviePipelineConfigTabContent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-514039"></a>

## SMoviePipelineConfigTabContent::SetupForPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.h, строка 21 · prototype

```
void SMoviePipelineConfigTabContent::SetupForPipeline(UMoviePipelineConfigBase * BasePreset)
```

[Разбор связанной реализации](symbols-0515.md#sym-514036)

Комментарий исходника

```
Set this tab up for a specific Pipeline preset. Passing nullptr will initialize a default pipeline.
```

<a id="sym-514040"></a>

## SMoviePipelineConfigTabContent::OnActiveTimer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineConfigTabContent.h, строка 24 · prototype

```
EActiveTimerReturnType SMoviePipelineConfigTabContent::OnActiveTimer(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0515.md#sym-514035)

<a id="sym-514041"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 10 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::Construct(const FArguments & InArgs)
```

AST · строки 10–57

```
12 Записывает в TextHandle значение InArgs._TextHandle
14 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .Placement(MenuPlacement_ComboBox) [ SAssignNew(TextBox, SMultiLineEditableTextBox) .Text_Lambda([this]() { FString TextValue; TextHandle->GetValue(TextValue); return FText::FromString(TextValue); }) .HintText(InArgs._HintText) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnKeyDownHandler(this, &SMoviePipelineFormatTokenAutoCompleteBox::OnKeyDown) .OnTextChanged(this, &SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextChanged) .SelectWordOnMouseDoubleClick(true) .AllowMultiLine(false) .IsEnabled(InArgs._IsEnabled) ] .MenuContent ( SNew(SBorder) .Padding(FMargin(2)) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SuggestionListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&Suggestions) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SMoviePipelineFormatTokenAutoCompleteBox::HandleSuggestionListViewGenerateRow) .OnMouseButtonClick(this, &SMoviePipelineFormatTokenAutoCompleteBox::OnItemClicked) ] ] ) ]
56 Вызывает AllSuggestions.Append(InArgs._Suggestions.Get())
```

<a id="sym-514042"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::Construct::__anona84044d30102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 21 · function

```
SMoviePipelineFormatTokenAutoCompleteBox::Construct::__anona84044d30102()
```

Лямбда AST · строки 21–26

```
20 Захват лямбды — [this]
22 Объявляет — FString TextValue;
23 Вызывает TextHandle->GetValue(TextValue)
25 Возвращает FText::FromString(TextValue)
```

<a id="sym-514043"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnFocusChanging

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 59 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 59–81

```
63 Если (NewWidgetPath.ContainsWidget(SuggestionListView.Get()))
65   Завершает вызов без значения
69 Если (PreviousFocusPath.ContainsWidget(TextBox.Get()) && !NewWidgetPath.ContainsWidget(SuggestionListView.Get()) && MenuAnchor->IsOpen())
71   Вызывает CloseMenuAndReset()
76 Объявляет — FString TextValue;
77 Вызывает TextHandle->GetValue(TextValue)
78 Вызывает HandleTextBoxTextCommitted(FText::FromString(TextValue), ETextCommit::Default)
80 Вызывает SWidget::OnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
```

<a id="sym-514044"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 83 · function

```
FReply SMoviePipelineFormatTokenAutoCompleteBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 83–135

```
85 Если (MenuAnchor->IsOpen())
87   Если (KeyEvent.GetKey() == EKeys::Up)
90     Объявляет — int32 NewSuggestionIndex = CurrentSuggestionIndex - 1;
91     Если (NewSuggestionIndex < 0)
93       Записывает в NewSuggestionIndex значение Suggestions.Num() - 1
96     Вызывает SetActiveSuggestionIndex(NewSuggestionIndex)
97     Возвращает FReply::Handled()
99   Иначе
99     Если (KeyEvent.GetKey() == EKeys::Down)
101       Объявляет — int32 NewSuggestionIndex = CurrentSuggestionIndex + 1;
102       Если (NewSuggestionIndex > Suggestions.Num() - 1)
104         Записывает в NewSuggestionIndex значение 0
107       Вызывает SetActiveSuggestionIndex(NewSuggestionIndex)
108       Возвращает FReply::Handled()
110     Иначе
110       Если (KeyEvent.GetKey() == EKeys::Escape)
112         Вызывает CloseMenuAndReset()
113         Возвращает FReply::Handled()
115       Иначе
115         Если (KeyEvent.GetKey() == EKeys::Tab || KeyEvent.GetKey() == EKeys::Enter)
117           Если (CurrentSuggestionIndex >= 0 && CurrentSuggestionIndex <= Suggestions.Num() - 1)
120             Объявляет — const FString SuggestionText = *Suggestions[CurrentSuggestionIndex];
121             Вызывает ReplaceRelevantTextWithSuggestion(SuggestionText)
122             Вызывает CloseMenuAndReset()
123             Возвращает FReply::Handled()
127 Иначе
127   Если ((KeyEvent.GetKey() == EKeys::LeftBracket) && KeyEvent.IsShiftDown())
130     Вызывает FilterVisibleSuggestions(FString(), false)
131     Возвращает FReply::Handled()
134 Возвращает FReply::Unhandled()
```

<a id="sym-514045"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SetText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 137 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::SetText(const FText & InText)
```

AST · строки 137–143

```
140 Объявляет — const FTextLocation OriginalCursorLocation = TextBox->GetCursorLocation();
141 Вызывает TextBox->SetText(InText)
142 Вызывает TextBox->GoTo(OriginalCursorLocation)
```

<a id="sym-514046"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnItemClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 145 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::OnItemClicked(TSharedPtr<FString> Item)
```

AST · строки 145–149

```
147 Вызывает ReplaceRelevantTextWithSuggestion(*Item)
148 Вызывает CloseMenuAndReset()
```

<a id="sym-514047"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::FindAutoCompletableTextAtPos

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 151 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::FindAutoCompletableTextAtPos(const FString & InWholeString,int32 InCursorPos,FString & OutStr,bool & bShowAutoComplete)
```

AST · строки 151–175

```
153 Записывает в OutStr значение FString()
154 Записывает в bShowAutoComplete значение false
156 Объявляет — int32 StartingBracePos, EndBracePos;
157 Вызывает GetBracePositionsForCursor(InWholeString, InCursorPos, StartingBracePos, EndBracePos)
159 Объявляет — FString AutoCompleteText;
162 Если (StartingBracePos >= 0)
164   Объявляет — int32 Count = InWholeString.Len() - StartingBracePos;
165   Если (EndBracePos >= 0)
167     Записывает в Count значение EndBracePos - StartingBracePos
170   Записывает в AutoCompleteText значение InWholeString.Mid(StartingBracePos + 1, Count - 1)
173 Записывает в OutStr значение AutoCompleteText
174 Записывает в bShowAutoComplete значение StartingBracePos >= 0 && OutStr.Len() == 0
```

<a id="sym-514048"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::ReplaceRelevantTextWithSuggestion

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 177 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::ReplaceRelevantTextWithSuggestion(const FString & InSuggestionText)
```

AST · строки 177–224

```
179 Объявляет — FString TextBoxText = TextBox->GetText().ToString();
180 Объявляет — int32 CursorPos = TextBoxText.Len();
181 Объявляет — const FTextLocation CursorLoc = TextBox->GetCursorLocation();
182 Если (CursorLoc.IsValid())
184   Записывает в CursorPos значение FMath::Clamp(CursorLoc.GetOffset(), 0, CursorPos)
187 Объявляет — int32 StartingBracePos, EndBracePos;
188 Вызывает GetBracePositionsForCursor(TextBoxText, CursorPos, StartingBracePos, EndBracePos)
192 Объявляет — int32 NewCursorPos = 0;
193 Если (StartingBracePos >= 0)
196   Объявляет — const FString Left = TextBoxText.Left(StartingBracePos+1);
197   Объявляет — FString Right;
199   Если (EndBracePos >= 0)
201     Записывает в Right значение TextBoxText.RightChop(EndBracePos)
205   Если (!Right.StartsWith(TEXT("}")))
207     Записывает в Right значение FString::Printf(TEXT("}%s"), *Right)
210   Записывает в TextBoxText значение Left + InSuggestionText + Right
213   Записывает в NewCursorPos значение TextBoxText.Len() - (Right.Len() - 1)
217 Вызывает HandleTextBoxTextCommitted(FText::FromString(TextBoxText), ETextCommit::Default)
221 Вызывает TextBox->Refresh()
223 Вызывает TextBox->GoTo(FTextLocation(0, NewCursorPos))
```

<a id="sym-514049"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 226 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextChanged(const FText & InText)
```

AST · строки 226–242

```
228 Вызывает TextHandle->SetValue(InText.ToString(), EPropertyValueSetFlags::InteractiveChange)
230 Объявляет — const FString TextAsStr = InText.ToString();
231 Объявляет — int32 CursorPos = TextAsStr.Len();
232 Объявляет — const FTextLocation CursorLoc = TextBox->GetCursorLocation();
233 Если (CursorLoc.IsValid())
235   Записывает в CursorPos значение FMath::Clamp(CursorLoc.GetOffset(), 0, CursorPos)
238 Объявляет — FString OutStr;
239 Объявляет — bool bShowAutoComplete;
240 Вызывает FindAutoCompletableTextAtPos(TextAsStr, CursorPos, OutStr, bShowAutoComplete)
241 Вызывает FilterVisibleSuggestions(OutStr, bShowAutoComplete)
```

<a id="sym-514050"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 244 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo) const
```

AST · строки 244–247

```
246 Вызывает TextHandle->SetValue(InText.ToString(), EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-514051"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::FilterVisibleSuggestions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 249 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::FilterVisibleSuggestions(const FString & StrToMatch,const bool bForceShowAll)
```

AST · строки 249–302

```
253 Если (StrToMatch.IsEmpty())
255   Объявляет — bool bForceHideAutocomplete = false;
257   Объявляет — const FString TextBoxString = TextBox->GetText().ToString();
258   Объявляет — const int32 CursorLocation = TextBox->GetCursorLocation().GetOffset();
259   Если (TextBoxString.IsValidIndex(CursorLocation - 1))
261     Объявляет — const TCHAR& CharBeforeCursor = TextBoxString[CursorLocation - 1];
262     Если (CharBeforeCursor != '{')
264       Записывает в bForceHideAutocomplete значение true
267   Иначе
270     Записывает в bForceHideAutocomplete значение true
273   Если (bForceHideAutocomplete)
275     Вызывает CloseMenuAndReset()
276     Завершает вызов без значения
280 Вызывает Suggestions.Reset()
281 Перебор — for (const FString& Suggestion : AllSuggestions)
283   Если (Suggestion.Contains(StrToMatch) || bForceShowAll)
285     Вызывает Suggestions.Add(MakeShared<FString>(Suggestion))
289 Если (Suggestions.Num() > 0)
293   Объявляет — constexpr bool bIsOpen = true;
294   Объявляет — constexpr bool bFocusMenu = false;
295   Вызывает MenuAnchor->SetIsOpen(bIsOpen, bFocusMenu)
296   Вызывает SuggestionListView->RequestScrollIntoView(Suggestions[0])
298 Иначе
300   Вызывает CloseMenuAndReset()
```

<a id="sym-514052"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::CloseMenuAndReset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 304 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::CloseMenuAndReset()
```

AST · строки 304–311

```
306 Объявляет — constexpr bool bIsOpen = false;
307 Вызывает MenuAnchor->SetIsOpen(bIsOpen)
310 Записывает в CurrentSuggestionIndex значение -1
```

<a id="sym-514053"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SetActiveSuggestionIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 313 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::SetActiveSuggestionIndex(int32 InIndex)
```

AST · строки 313–327

```
315 Если (InIndex < 0 || InIndex >= Suggestions.Num())
317   Завершает вызов без значения
320 Объявляет — const TSharedPtr<FString> Suggestion = Suggestions[InIndex];
321 Вызывает SuggestionListView->SetSelection(Suggestion)
322 Если (!SuggestionListView->IsItemVisible(Suggestion))
324   Вызывает SuggestionListView->RequestScrollIntoView(Suggestion)
326 Записывает в CurrentSuggestionIndex значение InIndex
```

<a id="sym-514054"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleSuggestionListViewGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 329 · function

```
TSharedRef<ITableRow> SMoviePipelineFormatTokenAutoCompleteBox::HandleSuggestionListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 329–342

```
332 Объявляет — const FString SuggestionText = *Text;
334 Возвращает SNew(STableRow<TSharedPtr<FString> >, OwnerTable) [ SNew(SBox) [ SNew(STextBlock) .Text(FText::FromString(SuggestionText)) ] ]
```

<a id="sym-514055"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 344 · function

```
TArray<FString> SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions()
```

AST · строки 344–360

```
346 Объявляет — TArray<FString> FileNameFormatSuggestions;
350 Объявляет — const FString FormatString;
351 Объявляет — const FMovieGraphFilenameResolveParams ResolveParams;
352 Объявляет — FMovieGraphResolveArgs FormatArgs;
353 Вызывает UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FormatString, ResolveParams, FormatArgs)
356 Вызывает FormatArgs.FilenameArguments.GetKeys(FileNameFormatSuggestions)
357 Вызывает FileNameFormatSuggestions.Sort()
359 Возвращает FileNameFormatSuggestions
```

<a id="sym-514056"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::GetBracePositionsForCursor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.cpp, строка 362 · function

```
void SMoviePipelineFormatTokenAutoCompleteBox::GetBracePositionsForCursor(const FString & InText,int32 CursorPos,int32 & OutStartingBracePos,int32 & OutEndBracePos)
```

AST · строки 362–375

```
364 Записывает в OutStartingBracePos значение InText.Find( TEXT("{"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromEnd, CursorPos)
367 Объявляет — const int32 NextStartingBracePos = InText.Find( TEXT("{"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromStart, CursorPos);
369 Объявляет — const int32 EndBracePos = InText.Find( TEXT("}"), ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromStart, CursorPos);
374 Записывает в OutEndBracePos значение (NextStartingBracePos != -1) && (NextStartingBracePos < EndBracePos) ? NextStartingBracePos : EndBracePos
```

<a id="sym-514057"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 18 · function

```
SMoviePipelineFormatTokenAutoCompleteBox::SLATE_BEGIN_ARGS(SMoviePipelineFormatTokenAutoCompleteBox)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-514058"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 20 · prototype

```
SMoviePipelineFormatTokenAutoCompleteBox::SLATE_ARGUMENT(FText,InitialText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-514059"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnFocusChanging

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 29 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514043)

Комментарий исходника

```
SWidget interface
```

<a id="sym-514060"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 30 · prototype

```
FReply SMoviePipelineFormatTokenAutoCompleteBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514044)

<a id="sym-514061"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SetText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 33 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-0515.md#sym-514045)

<a id="sym-514062"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::OnItemClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 35 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::OnItemClicked(TSharedPtr<FString>)
```

[Разбор связанной реализации](symbols-0515.md#sym-514046)

<a id="sym-514063"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::FindAutoCompletableTextAtPos

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 37 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::FindAutoCompletableTextAtPos(const FString & InWholeString,int32 InCursorPos,FString & OutStr,bool & bShowAutoComplete)
```

[Разбор связанной реализации](symbols-0515.md#sym-514047)

<a id="sym-514064"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::ReplaceRelevantTextWithSuggestion

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 39 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::ReplaceRelevantTextWithSuggestion(const FString & InSuggestionText)
```

[Разбор связанной реализации](symbols-0515.md#sym-514048)

<a id="sym-514065"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 41 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0515.md#sym-514049)

<a id="sym-514066"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 43 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::HandleTextBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514050)

<a id="sym-514067"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::FilterVisibleSuggestions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 45 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::FilterVisibleSuggestions(const FString & StrToMatch,const bool bForceShowAll)
```

[Разбор связанной реализации](symbols-0515.md#sym-514051)

<a id="sym-514068"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::CloseMenuAndReset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 47 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::CloseMenuAndReset()
```

[Разбор связанной реализации](symbols-0515.md#sym-514052)

<a id="sym-514069"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::SetActiveSuggestionIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 49 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::SetActiveSuggestionIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0515.md#sym-514053)

<a id="sym-514070"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::HandleSuggestionListViewGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 51 · prototype

```
TSharedRef<ITableRow> SMoviePipelineFormatTokenAutoCompleteBox::HandleSuggestionListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514054)

<a id="sym-514071"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 56 · prototype

```
TArray<FString> SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions()
```

[Разбор связанной реализации](symbols-0515.md#sym-514055)

Комментарий исходника

```
A helper to get file name format suggestions. Can be passed to the "Suggestions" argument.
```

<a id="sym-514072"></a>

## SMoviePipelineFormatTokenAutoCompleteBox::GetBracePositionsForCursor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineFormatTokenAutoCompleteBox.h, строка 60 · prototype

```
void SMoviePipelineFormatTokenAutoCompleteBox::GetBracePositionsForCursor(const FString & InText,int32 CursorPos,int32 & OutStartingBracePos,int32 & OutEndBracePos)
```

[Разбор связанной реализации](symbols-0515.md#sym-514056)

Комментарий исходника

```
Get the relevant brace positions for the given cursor position within the text.
```

<a id="sym-514073"></a>

## UE::MovieGraph::Private::CreateNewSavedGraphAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 69 · function

```
UMovieGraphConfig * UE::MovieGraph::Private::CreateNewSavedGraphAsset()
```

AST · строки 69–85

```
71 Если (UMovieGraphConfigFactory* GraphFactory = NewObject<UMovieGraphConfigFactory>())
74   Объявляет — const FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
75   Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAssetWithDialog(GraphFactory->GetSupportedClass(), GraphFactory);
78   Если (UMovieGraphConfig* NewGraph = Cast<UMovieGraphConfig>(NewAsset))
80     Возвращает NewGraph
84 Возвращает nullptr
```

<a id="sym-514074"></a>

## IMoviePipelineQueueTreeItem::~IMoviePipelineQueueTreeItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 90 · function

```
IMoviePipelineQueueTreeItem::~IMoviePipelineQueueTreeItem()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-514075"></a>

## IMoviePipelineQueueTreeItem::AsJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 92 · function

```
TSharedPtr<FMoviePipelineQueueJobTreeItem> IMoviePipelineQueueTreeItem::AsJob()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–92

```
92 Возвращает nullptr
```

<a id="sym-514076"></a>

## IMoviePipelineQueueTreeItem::AsShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 93 · function

```
TSharedPtr<FMoviePipelineShotItem> IMoviePipelineQueueTreeItem::AsShot()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 93–93

```
93 Возвращает nullptr
```

<a id="sym-514077"></a>

## IMoviePipelineQueueTreeItem::GetOwningJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 94 · function

```
UMoviePipelineExecutorJob * IMoviePipelineQueueTreeItem::GetOwningJob()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–94

```
94 Возвращает nullptr
```

<a id="sym-514078"></a>

## IMoviePipelineQueueTreeItem::GetOwningShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 95 · function

```
UMoviePipelineExecutorShot * IMoviePipelineQueueTreeItem::GetOwningShot()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–95

```
95 Возвращает nullptr
```

<a id="sym-514079"></a>

## IMoviePipelineQueueTreeItem::Delete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 96 · function

```
void IMoviePipelineQueueTreeItem::Delete(UMoviePipelineQueue * InOwningQueue)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-514080"></a>

## IMoviePipelineQueueTreeItem::ResetStatus

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 97 · function

```
void IMoviePipelineQueueTreeItem::ResetStatus()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-514081"></a>

## IMoviePipelineQueueTreeItem::Duplicate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 98 · function

```
UMoviePipelineExecutorJob * IMoviePipelineQueueTreeItem::Duplicate(UMoviePipelineQueue * InOwningQueue)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-514082"></a>

## IMoviePipelineQueueTreeItem::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 100 · prototype

```
TSharedRef<ITableRow> IMoviePipelineQueueTreeItem::ConstructWidget(TWeakPtr<SMoviePipelineQueueEditor> InQueueWidget,const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-514083"></a>

## IMoviePipelineQueueTreeItem::GetMultiSelectAffectedItems

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 103 · function

```
TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> IMoviePipelineQueueTreeItem::GetMultiSelectAffectedItems(TWeakPtr<SMoviePipelineQueueEditor> WeakQueueEditor,bool bIsShot) const
```

AST · строки 103–138

```
105 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems;
107 Объявляет — TSharedPtr<SMoviePipelineQueueEditor> QueueEditor = WeakQueueEditor.Pin();
108 Если (!QueueEditor)
110   Возвращает AffectedItems
114 Объявляет — TSharedPtr<IMoviePipelineQueueTreeItem> NonConstSelf = ConstCastSharedRef<IMoviePipelineQueueTreeItem>(AsShared());
115 Вызывает AffectedItems.Add(NonConstSelf)
119 Если (!QueueEditor->GetSelectedItems().Contains(AsShared()))
121   Возвращает AffectedItems
125 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : QueueEditor->GetSelectedItems())
127   Если (Item->AsJob() && !bIsShot)
129     Вызывает AffectedItems.Add(Item)
131   Иначе
131     Если (Item->AsShot() && bIsShot)
133       Вызывает AffectedItems.Add(Item)
137 Возвращает AffectedItems
```

<a id="sym-514084"></a>

## SQueueJobListRow::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 144 · function

```
SQueueJobListRow::SLATE_BEGIN_ARGS(SQueueJobListRow)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-514085"></a>

## SQueueJobListRow::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 145 · prototype

```
SQueueJobListRow::SLATE_ARGUMENT(TSharedPtr<FMoviePipelineQueueJobTreeItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-514086"></a>

## SQueueJobListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 157 · prototype

```
void SQueueJobListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0515.md#sym-514127)

<a id="sym-514087"></a>

## SQueueJobListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 158 · prototype

```
TSharedRef<SWidget> SQueueJobListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0515.md#sym-514128)

<a id="sym-514088"></a>

## SQueueJobListRow::OnDragDetected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 161 · prototype

```
FReply SQueueJobListRow::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514131)

<a id="sym-514089"></a>

## SQueueJobListRow::OnCanAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 162 · prototype

```
TOptional<EItemDropZone> SQueueJobListRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<IMoviePipelineQueueTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0515.md#sym-514132)

<a id="sym-514090"></a>

## SQueueJobListRow::OnAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 163 · prototype

```
FReply SQueueJobListRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<IMoviePipelineQueueTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0515.md#sym-514133)

<a id="sym-514091"></a>

## FMoviePipelineQueueJobTreeItem::FMoviePipelineQueueJobTreeItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 182 · function

```
FMoviePipelineQueueJobTreeItem::FMoviePipelineQueueJobTreeItem(UMoviePipelineExecutorJob * InJob,FOnMoviePipelineEditConfig InOnEditConfigCallback,FOnMoviePipelineEditConfig InOnChosePresetCallback)
```

AST · строки 182–186

```
183 Инициализирует — : WeakJob(InJob) , OnEditConfigCallback(InOnEditConfigCallback) , OnChosePresetCallback(InOnChosePresetCallback)
186 Пустое тело функции.
```

<a id="sym-514092"></a>

## FMoviePipelineQueueJobTreeItem::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 188 · function

```
TSharedRef<ITableRow> FMoviePipelineQueueJobTreeItem::ConstructWidget(TWeakPtr<SMoviePipelineQueueEditor> InQueueWidget,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 188–194

```
190 Записывает в WeakQueueEditor значение InQueueWidget
192 Возвращает SNew(SQueueJobListRow, OwnerTable) .Item(SharedThis(this))
```

<a id="sym-514093"></a>

## FMoviePipelineQueueJobTreeItem::AsJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 196 · function

```
TSharedPtr<FMoviePipelineQueueJobTreeItem> FMoviePipelineQueueJobTreeItem::AsJob()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает SharedThis(this)
```

<a id="sym-514094"></a>

## FMoviePipelineQueueJobTreeItem::GetOwningJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 201 · function

```
UMoviePipelineExecutorJob * FMoviePipelineQueueJobTreeItem::GetOwningJob()
```

Возвращает результат WeakJob.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает WeakJob.Get()
```

<a id="sym-514095"></a>

## FMoviePipelineQueueJobTreeItem::Delete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 206 · function

```
void FMoviePipelineQueueJobTreeItem::Delete(UMoviePipelineQueue * InOwningQueue)
```

AST · строки 206–209

```
208 Вызывает InOwningQueue->DeleteJob(WeakJob.Get())
```

<a id="sym-514096"></a>

## FMoviePipelineQueueJobTreeItem::Duplicate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 211 · function

```
UMoviePipelineExecutorJob * FMoviePipelineQueueJobTreeItem::Duplicate(UMoviePipelineQueue * InOwningQueue)
```

AST · строки 211–214

```
213 Возвращает InOwningQueue->DuplicateJob(WeakJob.Get())
```

<a id="sym-514097"></a>

## FMoviePipelineQueueJobTreeItem::ResetStatus

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 216 · function

```
void FMoviePipelineQueueJobTreeItem::ResetStatus()
```

AST · строки 216–222

```
218 Если (WeakJob.Get())
220   Вызывает WeakJob->SetConsumed(false)
```

<a id="sym-514098"></a>

## FMoviePipelineQueueJobTreeItem::GetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 225 · function

```
ECheckBoxState FMoviePipelineQueueJobTreeItem::GetCheckState() const
```

AST · строки 225–234

```
227 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
228 Если (Job)
230   Возвращает Job->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
233 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-514099"></a>

## FMoviePipelineQueueJobTreeItem::SetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 236 · function

```
void FMoviePipelineQueueJobTreeItem::SetCheckState(const ECheckBoxState NewState)
```

AST · строки 236–252

```
238 Объявляет — const bool bIsShot = false;
239 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
241 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
243   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
244   Если (JobTreeItem.IsValid())
246     Если (UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get())
248       Вызывает Job->SetIsEnabled(NewState == ECheckBoxState::Checked)
```

<a id="sym-514100"></a>

## FMoviePipelineQueueJobTreeItem::GetJobName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 254 · function

```
FText FMoviePipelineQueueJobTreeItem::GetJobName() const
```

AST · строки 254–263

```
256 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
257 Если (Job)
259   Возвращает FText::FromString(Job->JobName)
262 Возвращает FText()
```

<a id="sym-514101"></a>

## FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 265 · function

```
FText FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabel() const
```

AST · строки 265–308

```
267 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
268 Если (Job)
270   Если (Job->IsUsingBasicConfiguration())
272     Возвращает LOCTEXT("BasicConfigLabel", "Basic")
275   Если (Job->IsUsingGraphConfiguration())
277     Если (Job->GetGraphPreset())
279       Возвращает FText::FromString(Job->GetGraphPreset()->GetName())
281     Иначе
283       Возвращает LOCTEXT("QueueEditorDefaultJobGraph_Text", "Default Graph")
290   Объявляет — UMoviePipelineConfigBase* Config = Job->GetPresetOrigin();
291   Если (!Config)
293     Записывает в Config значение Job->GetConfiguration()
295     Если (Config && Config->GetConfigOrigin())
297       Записывает в Config значение Config->GetConfigOrigin()
301   Если (Config)
303     Возвращает FText::FromString(Config->DisplayName)
307 Возвращает FText()
```

<a id="sym-514102"></a>

## FMoviePipelineQueueJobTreeItem::OnPickPresetFromAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 310 · function

```
void FMoviePipelineQueueJobTreeItem::OnPickPresetFromAsset(const FAssetData & AssetData)
```

AST · строки 310–354

```
313 Вызывает FSlateApplication::Get().DismissAllMenus()
315 Объявляет — UMoviePipelineExecutorJob* CurrentJob = WeakJob.Get();
316 Если (!CurrentJob)
318   Завершает вызов без значения
321 Объявляет — FScopedTransaction Transaction(LOCTEXT("PickJobPresetAsset_Transaction", "Set Job Configuration Asset"));
323 Объявляет — const bool bIsShot = false;
324 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
326 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
328   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
329   Если (JobTreeItem.IsValid())
331     Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
332     Если (Job)
335       Объявляет — const bool bSelectedJobIsGraphJob = CurrentJob->IsUsingGraphConfiguration();
336       Объявляет — const bool bCurrentJobIsGraphJob = Job->IsUsingGraphConfiguration();
338       Если (bSelectedJobIsGraphJob && bCurrentJobIsGraphJob)
340         Вызывает Job->Modify()
341         Вызывает Job->SetGraphPreset(CastChecked<UMovieGraphConfig>(AssetData.GetAsset()))
343       Иначе
343         Если (!bSelectedJobIsGraphJob && !bCurrentJobIsGraphJob)
345           Вызывает Job->Modify()
346           Вызывает Job->SetPresetOrigin(CastChecked<UMoviePipelinePrimaryConfig>(AssetData.GetAsset()))
353 Вызывает OnChosePresetCallback.ExecuteIfBound(WeakJob, nullptr)
```

<a id="sym-514103"></a>

## FMoviePipelineQueueJobTreeItem::OnClearNonGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 356 · function

```
void FMoviePipelineQueueJobTreeItem::OnClearNonGraphPreset()
```

AST · строки 356–392

```
359 Вызывает FSlateApplication::Get().DismissAllMenus()
361 Объявляет — UMoviePipelineExecutorJob* CurrentJob = WeakJob.Get();
362 Если (!CurrentJob)
364   Завершает вызов без значения
367 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearJobPreset_Transaction", "Clear Job Configuration Preset"));
370 Объявляет — const bool bIsShot = false;
371 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
373 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
375   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
376   Если (JobTreeItem.IsValid())
378     Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
379     Если (Job)
382       Если (!Job->IsUsingGraphConfiguration())
384         Вызывает Job->SetConfiguration(GetMutableDefault<UMoviePipelineExecutorJob>()->GetConfiguration())
385         Вызывает UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(Job, /*bForce=*/true)
```

<a id="sym-514104"></a>

## FMoviePipelineQueueJobTreeItem::OnSwitchToGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 394 · function

```
void FMoviePipelineQueueJobTreeItem::OnSwitchToGraph()
```

AST · строки 394–415

```
396 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetGraphConfig_Transaction", "Set Graph Configuration"));
398 Объявляет — const bool bIsShot = false;
399 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
401 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
403   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
404   Если (JobTreeItem.IsValid())
406     Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
407     Если (Job && !Job->SetConfigMode(EMoviePipelineConfigMode::Graph))
409       Вызывает SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(Job)
414 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-514105"></a>

## FMoviePipelineQueueJobTreeItem::OnCreateNewGraphAndAssign

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 417 · function

```
void FMoviePipelineQueueJobTreeItem::OnCreateNewGraphAndAssign()
```

AST · строки 417–440

```
419 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateNewGraphAndAssign_Transaction", "Create Graph"));
421 Объявляет — const bool bIsShot = false;
422 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
425 Если (const UMovieGraphConfig* NewGraph = UE::MovieGraph::Private::CreateNewSavedGraphAsset())
427   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
429     Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
430     Если (JobTreeItem.IsValid())
432       Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
433       Если (Job)
435         Вызывает Job->SetGraphPreset(NewGraph)
```

<a id="sym-514106"></a>

## FMoviePipelineQueueJobTreeItem::OnSwitchToPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 442 · function

```
void FMoviePipelineQueueJobTreeItem::OnSwitchToPreset()
```

AST · строки 442–464

```
444 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPresetConfig_Transaction", "Set Preset Configuration"));
446 Объявляет — const bool bIsShot = false;
447 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
449 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
451   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
452   Если (JobTreeItem.IsValid())
454     Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
455     Если (Job)
457       Вызывает Job->SetConfigMode(EMoviePipelineConfigMode::Preset)
458       Вызывает UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(Job)
463 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-514107"></a>

## FMoviePipelineQueueJobTreeItem::GetPrimaryConfigModifiedVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 466 · function

```
EVisibility FMoviePipelineQueueJobTreeItem::GetPrimaryConfigModifiedVisibility() const
```

AST · строки 466–486

```
468 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
469 Если (Job)
472   Если (Job->IsUsingBasicConfiguration())
474     Возвращает EVisibility::Collapsed
477   Если (const UMovieGraphConfig* GraphPreset = Job->GetGraphPreset())
479     Возвращает GraphPreset->GetPackage()->IsDirty() ? EVisibility::Visible : EVisibility::Collapsed
482   Возвращает (Job->GetPresetOrigin() == nullptr) ? EVisibility::Visible : EVisibility::Collapsed
485 Возвращает EVisibility::Collapsed
```

<a id="sym-514108"></a>

## FMoviePipelineQueueJobTreeItem::GetConfigLabelWidgetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 488 · function

```
int32 FMoviePipelineQueueJobTreeItem::GetConfigLabelWidgetIndex() const
```

AST · строки 488–492

```
490 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
491 Возвращает (Job && Job->IsUsingBasicConfiguration()) ? 0 : 1
```

<a id="sym-514109"></a>

## FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabelWithModifiedIndicator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 494 · function

```
FText FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabelWithModifiedIndicator() const
```

AST · строки 494–501

```
496 Если (GetPrimaryConfigModifiedVisibility() == EVisibility::Visible)
498   Возвращает FText::Format(INVTEXT("{0} *"), GetPrimaryConfigLabel())
500 Возвращает GetPrimaryConfigLabel()
```

<a id="sym-514110"></a>

## FMoviePipelineQueueJobTreeItem::OnEditPrimaryConfigForJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 503 · function

```
void FMoviePipelineQueueJobTreeItem::OnEditPrimaryConfigForJob()
```

Передаёт управление OnEditConfigCallback.ExecuteIfBound с аргументами WeakJob, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает OnEditConfigCallback.ExecuteIfBound(WeakJob, nullptr)
```

<a id="sym-514111"></a>

## FMoviePipelineQueueJobTreeItem::GetOutputLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 508 · function

```
FText FMoviePipelineQueueJobTreeItem::GetOutputLabel() const
```

AST · строки 508–518

```
510 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
511 Объявляет — FString OutputDir;
512 Если (UMoviePipelineEditorBlueprintLibrary::GetDisplayOutputPathFromJob(Job, OutputDir))
514   Возвращает FText::FromString(OutputDir)
517 Возвращает LOCTEXT("MissingConfigOutput_Label", "[No Config Set]")
```

<a id="sym-514112"></a>

## FMoviePipelineQueueJobTreeItem::BrowseToOutputFolder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 520 · function

```
void FMoviePipelineQueueJobTreeItem::BrowseToOutputFolder()
```

AST · строки 520–544

```
522 Если (UMoviePipelineExecutorJob* Job = WeakJob.Get())
524   Объявляет — FText ResolveError;
525   Объявляет — const FString ResolvedOutputDir = UMoviePipelineEditorBlueprintLibrary::TryResolveOutputDirectoryFromJob(Job, ResolveError);
527   Если (!ResolvedOutputDir.IsEmpty())
531     Вызывает IFileManager::Get().MakeDirectory(*ResolvedOutputDir, true)
533     Вызывает FPlatformProcess::ExploreFolder(*ResolvedOutputDir)
535   Иначе
535     Если (!ResolveError.IsEmpty())
537       Объявляет — FNotificationInfo Info(LOCTEXT("BrowseToOutputFolder_FailedNotification", "Unable to Open Output Folder"));
538       Записывает в Info.SubText значение ResolveError
539       Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Warning"))
540       Записывает в Info.ExpireDuration значение 5.0f
541       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-514113"></a>

## FMoviePipelineQueueJobTreeItem::GetStatusIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 546 · function

```
int32 FMoviePipelineQueueJobTreeItem::GetStatusIndex() const
```

AST · строки 546–556

```
548 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
549 Если (Job)
552   Возвращает Job->GetStatusProgress() > 0
555 Возвращает 0
```

<a id="sym-514114"></a>

## FMoviePipelineQueueJobTreeItem::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 558 · function

```
bool FMoviePipelineQueueJobTreeItem::IsEnabled() const
```

AST · строки 558–566

```
560 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
561 Если (Job)
563   Возвращает Job->IsEnabled() && !Job->IsConsumed()
565 Возвращает false
```

<a id="sym-514115"></a>

## FMoviePipelineQueueJobTreeItem::IsConfigEditingEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 568 · function

```
bool FMoviePipelineQueueJobTreeItem::IsConfigEditingEnabled() const
```

AST · строки 568–576

```
571 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
572 Вызывает check(Subsystem)
573 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
575 Возвращает IsEnabled() && bNotRendering
```

<a id="sym-514116"></a>

## FMoviePipelineQueueJobTreeItem::GetProgressPercent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 578 · function

```
TOptional<float> FMoviePipelineQueueJobTreeItem::GetProgressPercent() const
```

AST · строки 578–582

```
580 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
581 Возвращает Job ? Job->GetStatusProgress() : TOptional<float>()
```

<a id="sym-514117"></a>

## FMoviePipelineQueueJobTreeItem::GetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 584 · function

```
FText FMoviePipelineQueueJobTreeItem::GetStatusMessage() const
```

AST · строки 584–588

```
586 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
587 Возвращает Job ? FText::FromString(Job->GetStatusMessage()) : FText()
```

<a id="sym-514118"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateSequencePickerMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 590 · function

```
TSharedRef<SWidget> FMoviePipelineQueueJobTreeItem::OnGenerateSequencePickerMenu()
```

AST · строки 590–631

```
592 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
593 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
595 Объявляет — FAssetPickerConfig AssetPickerConfig;
597 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
598 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
599 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
600 Записывает в AssetPickerConfig.bAllowNullSelection значение false
601 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
602 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
603 Записывает в AssetPickerConfig.bAllowDragging значение false
604 Записывает в AssetPickerConfig.bCanShowClasses значение false
605 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
606 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
607 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
608 Записывает в AssetPickerConfig.ThumbnailScale значение 0.1f
609 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("MoviePipelineSequenceAsset")
611 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoSequencesInPicker_Warning", "No Level Sequences Found")
612 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ULevelSequence::StaticClass()->GetClassPathName())
613 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
614 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnPickSequenceFromAsset)
617 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PickSequence_MenuSection", "Level Sequence"))
619 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
626 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
628 Вызывает MenuBuilder.EndSection()
630 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514119"></a>

## FMoviePipelineQueueJobTreeItem::OnPickSequenceFromAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 633 · function

```
void FMoviePipelineQueueJobTreeItem::OnPickSequenceFromAsset(const FAssetData & AssetData)
```

AST · строки 633–668

```
635 Вызывает FSlateApplication::Get().DismissAllMenus()
637 Объявляет — UMoviePipelineExecutorJob* CurrentJob = WeakJob.Get();
638 Если (!CurrentJob)
640   Завершает вызов без значения
643 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(AssetData.GetAsset());
644 Если (!LevelSequence)
646   Завершает вызов без значения
649 Объявляет — FScopedTransaction Transaction(LOCTEXT("PickJobSequence_Transaction", "Set Job Sequence"));
651 Объявляет — const bool bIsShot = false;
652 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
654 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
656   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
657   Если (JobTreeItem.IsValid())
659     Объявляет — UMoviePipelineExecutorJob* Job = JobTreeItem->WeakJob.Get();
660     Если (Job)
662       Вызывает Job->Modify()
663       Вызывает Job->SetSequence(FSoftObjectPath(LevelSequence))
664       Записывает в Job->JobName значение LevelSequence->GetName()
```

<a id="sym-514120"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 670 · function

```
TSharedRef<SWidget> FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenu()
```

AST · строки 670–691

```
672 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
673 Если (!Job)
675   Возвращает SNullWidget::NullWidget
678 Объявляет — UClass* ConfigType = Job->IsUsingGraphConfiguration() ? UMovieGraphConfig::StaticClass() : UMoviePipelinePrimaryConfig::StaticClass();
679 Объявляет — constexpr bool bIsShot = false;
681 Возвращает OnGenerateConfigPresetPickerMenuFromClass( ConfigType, WeakJob, bIsShot, FOnAssetSelected::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnPickPresetFromAsset), FExecuteAction::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnClearNonGraphPreset), FExecuteAction::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnSwitchToGraph), FExecuteAction::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnCreateNewGraphAndAssign), FExecuteAction::CreateRaw(this, &FMoviePipelineQueueJobTreeItem::OnSwitchToPreset) )
```

<a id="sym-514121"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 693 · function

```
TSharedRef<SWidget> FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass(UClass * InClass,TWeakObjectPtr<UMoviePipelineExecutorJob> TargetJob,const bool bIsShot,FOnAssetSelected InOnAssetSelected,FExecuteAction InClearNonGraphConfig,FExecuteAction InSwitchToGraph,FExecuteAction InCreateNewGraphAndAssign,FExecuteAction InSwitchToPreset)
```

AST · строки 693–884

```
697 Если (!TargetJob.IsValid())
699   Возвращает SNullWidget::NullWidget
702 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
703 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
705 Объявляет — FAssetPickerConfig AssetPickerConfig;
707 Объявляет — const FText NoAssetsFoundWarning = InClass->IsChildOf(UMoviePipelineConfigBase::StaticClass()) ? LOCTEXT("NoConfigs_Warning", "No Configurations Found") : LOCTEXT("NoGraphs_Warning", "No Render Graphs Found");
711 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
712 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
713 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
714 Записывает в AssetPickerConfig.bAllowNullSelection значение false
715 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
716 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
717 Записывает в AssetPickerConfig.bAllowDragging значение false
718 Записывает в AssetPickerConfig.bCanShowClasses значение false
719 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
720 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
721 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
722 Записывает в AssetPickerConfig.ThumbnailScale значение 0.1f
723 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("MoviePipelineConfigAsset")
725 Записывает в AssetPickerConfig.AssetShowWarningText значение NoAssetsFoundWarning
726 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(InClass->GetClassPathName())
727 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
728 Записывает в AssetPickerConfig.OnAssetSelected значение InOnAssetSelected
731 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentConfig_MenuSection", "Current Configuration"))
733 Если (!TargetJob->IsUsingGraphConfiguration())
735   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetConfig_Label", "Reset Configuration"), LOCTEXT("ResetConfig_Tooltip", "Resets the changes to the config and goes back to the defaults."), FSlateIcon(), FUIAction(InClearNonGraphConfig), NAME_None, EUserInterfaceActionType::Button )
744 Иначе
746   Если (bIsShot)
749     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearGraph_Label", "Clear Graph"), LOCTEXT("ClearGraph_Tooltip", "Remove the graph assigned to this shot. After removal, the shot will inherit the graph from the primary job."), FSlateIcon(), FUIAction(InSwitchToPreset), NAME_None, EUserInterfaceActionType::Button )
758   Иначе
761     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetGraphConfig_Label", "Reset Configuration"), LOCTEXT("ResetGraphConfig_Tooltip", "Resets the graph to the default render graph specified in project settings."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([TargetJob]() { if (TargetJob.IsValid()) { SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(TargetJob.Get()); FSlateApplication::Get().DismissAllMenus(); } })), NAME_None, EUserInterfaceActionType::Button )
779 Вызывает MenuBuilder.EndSection()
781 Если (!bIsShot)
783   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ConfigurationType_MenuSection", "Configuration Type"))
786   Объявляет — FUIAction SwitchToBasicAction;
787   Записывает в SwitchToBasicAction.ExecuteAction значение FExecuteAction::CreateLambda([TargetJob]() { if (TargetJob.IsValid()) { FScopedTransaction Transaction(LOCTEXT("SetBasicConfig", "Set Basic Configuration")); TargetJob->SetConfigMode(EMoviePipelineConfigMode::Basic); FSlateApplication::Get().DismissAllMenus(); } })
796   Записывает в SwitchToBasicAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([TargetJob]() -> ECheckBoxState { return (TargetJob.IsValid() && TargetJob->IsUsingBasicConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
801   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConfigurationType_BasicLabel", "Basic"), LOCTEXT("ConfigurationType_BasicTooltip", "Use a simplified set of rendering settings."), FSlateIcon(), SwitchToBasicAction, NAME_None, EUserInterfaceActionType::RadioButton )
811   Объявляет — FUIAction SwitchToPresetAction;
812   Записывает в SwitchToPresetAction.ExecuteAction значение InSwitchToPreset
813   Записывает в SwitchToPresetAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([TargetJob]() -> ECheckBoxState { return (TargetJob.IsValid() && !TargetJob->IsUsingGraphConfiguration() && !TargetJob->IsUsingBasicConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
820   Объявляет — FUIAction SwitchToGraphAction;
821   Записывает в SwitchToGraphAction.ExecuteAction значение InSwitchToGraph
822   Записывает в SwitchToGraphAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([TargetJob]() -> ECheckBoxState { return (TargetJob.IsValid() && TargetJob->IsUsingGraphConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
827   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConfigurationType_GraphLabel", "Movie Render Graph"), LOCTEXT("ConfigurationType_GraphTooltip", "Updates this job or shot to use a graph-based configuration."), FSlateIcon(), SwitchToGraphAction, NAME_None, EUserInterfaceActionType::RadioButton )
837   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConfigurationType_PresetLabel", "Legacy Preset"), LOCTEXT("ConfigurationType_PresetTooltip", "Updates this job or shot to use a preset-based configuration."), FSlateIcon(), SwitchToPresetAction, NAME_None, EUserInterfaceActionType::RadioButton )
846   Вызывает MenuBuilder.EndSection()
850 Если (TargetJob->IsUsingGraphConfiguration())
852   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CreateNewAsset_MenuSection", "Create New Asset"))
854   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NewGraph_Label", "Movie Render Graph"), LOCTEXT("NewGraph_Tooltip", "Creates a new graph asset and assigns it to this job or shot."), FSlateIcon(), FUIAction(InCreateNewGraphAndAssign), NAME_None, EUserInterfaceActionType::Button )
863   Вызывает MenuBuilder.EndSection()
867 Если (!TargetJob->IsUsingBasicConfiguration())
869   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ImportConfig_MenuSection", "Import Configuration"))
871   Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
878   Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
880   Вызывает MenuBuilder.EndSection()
883 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514122"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 766 · function

```
FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0102()
```

Лямбда AST · строки 766–772

```
765 Захват лямбды — [TargetJob]
767 Если (TargetJob.IsValid())
769   Вызывает SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(TargetJob.Get())
770   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-514123"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 788 · function

```
FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0202()
```

Лямбда AST · строки 788–795

```
787 Захват лямбды — [TargetJob]
789 Если (TargetJob.IsValid())
791   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBasicConfig", "Set Basic Configuration"));
792   Вызывает TargetJob->SetConfigMode(EMoviePipelineConfigMode::Basic)
793   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-514124"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 797 · function

```
ECheckBoxState FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0302()
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [TargetJob]
798 Возвращает (TargetJob.IsValid() && TargetJob->IsUsingBasicConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-514125"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 814 · function

```
ECheckBoxState FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0402()
```

Лямбда AST · строки 814–817

```
813 Захват лямбды — [TargetJob]
815 Возвращает (TargetJob.IsValid() && !TargetJob->IsUsingGraphConfiguration() && !TargetJob->IsUsingBasicConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-514126"></a>

## FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 823 · function

```
ECheckBoxState FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass::__anona55ab21a0502()
```

Лямбда AST · строки 823–825

```
822 Захват лямбды — [TargetJob]
824 Возвращает (TargetJob.IsValid() && TargetJob->IsUsingGraphConfiguration()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-514127"></a>

## SQueueJobListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 887 · function

```
void SQueueJobListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 887–898

```
889 Записывает в Item значение InArgs._Item
890 Записывает в OnEditConfigRequested значение InArgs._OnEditConfigRequested
892 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments();
893 Вызывает FSuperRowType::Construct(SuperArgs .OnDragDetected(this, &SQueueJobListRow::OnDragDetected) .OnCanAcceptDrop(this, &SQueueJobListRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SQueueJobListRow::OnAcceptDrop), OwnerTable)
```

<a id="sym-514128"></a>

## SQueueJobListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 900 · function

```
TSharedRef<SWidget> SQueueJobListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 900–1074

```
902 Если (ColumnName == NAME_Enabled)
904   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsFocusable(false) .IsChecked(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetCheckState) .OnCheckStateChanged(Item.Get(), &FMoviePipelineQueueJobTreeItem::SetCheckState) ]
914 Иначе
914   Если (ColumnName == NAME_JobName)
916     Возвращает SNew(SBox) .Padding(2.0f) .IsEnabled(Item.Get(), &FMoviePipelineQueueJobTreeItem::IsEnabled) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ SNew(SExpanderArrow, SharedThis(this)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ClassIcon.CameraComponent")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetJobName) ] // Sequence picker dropdown +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4, 0, 4, 0) [ SNew(SComboButton) .ContentPadding(1) .IsEnabled(Item.Get(), &FMoviePipelineQueueJobTreeItem::IsConfigEditingEnabled) .OnGetMenuContent(Item.Get(), &FMoviePipelineQueueJobTreeItem::OnGenerateSequencePickerMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SBox) .Padding(FMargin(2, 0)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Caret_Down) ] ] ] ]
973   Иначе
973     Если (ColumnName == NAME_Settings)
975       Возвращает SNew(SHorizontalBox) .IsEnabled(Item.Get(), &FMoviePipelineQueueJobTreeItem::IsConfigEditingEnabled) // Preset Label + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(SWidgetSwitcher) .WidgetIndex(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetConfigLabelWidgetIndex) // Index 0: Basic config — plain text, no hyperlink + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabel))) ] // Index 1: Preset/graph config — hyperlink to open preset picker + SWidgetSwitcher::Slot() [ SNew(SHyperlink) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetPrimaryConfigLabelWithModifiedIndicator))) .OnNavigate(Item.Get(), &FMoviePipelineQueueJobTreeItem::OnEditPrimaryConfigForJob) ] ] // Dropdown Arrow + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4,0,4,0) [ SNew(SComboButton) .ContentPadding(1) .OnGetMenuContent(Item.Get(), &FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SBox) .Padding(FMargin(2, 0)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Caret_Down) ] ] ]
1028     Иначе
1028       Если (ColumnName == NAME_Output)
1030         Возвращает SNew(SBox) .IsEnabled(Item.Get(), &FMoviePipelineQueueJobTreeItem::IsEnabled) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(5, 0)) [ SNew(SHyperlink) .Text(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetOutputLabel) .ToolTipText(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetOutputLabel) .OnNavigate(Item.Get(), &FMoviePipelineQueueJobTreeItem::BrowseToOutputFolder) ]
1043       Иначе
1043         Если (ColumnName == NAME_Status)
1045           Возвращает SNew(SBox) .Padding(FMargin(5, 0)) [ SNew(SWidgetSwitcher) .WidgetIndex(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetStatusIndex) .IsEnabled(Item.Get(), &FMoviePipelineQueueJobTreeItem::IsEnabled) // Status Message Label + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetStatusMessage) ] // Progress Bar + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SProgressBar) .Percent(Item.Get(), &FMoviePipelineQueueJobTreeItem::GetProgressPercent) ] ]
1073 Возвращает SNullWidget::NullWidget
```

<a id="sym-514129"></a>

## FQueueJobListDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1088 · prototype

```
FQueueJobListDragDropOp::DRAG_DROP_OPERATOR_TYPE(FQueueJobListDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-514130"></a>

## FQueueJobListDragDropOp::New

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1094 · function

```
TSharedRef<FQueueJobListDragDropOp> FQueueJobListDragDropOp::New(const TSharedPtr<IMoviePipelineQueueTreeItem> & InListItem,FText InDragText)
```

AST · строки 1094–1103

```
1096 Объявляет — TSharedRef<FQueueJobListDragDropOp> Operation = MakeShared<FQueueJobListDragDropOp>();
1097 Записывает в Operation->ListItem значение InListItem
1098 Записывает в Operation->DefaultHoverText значение InDragText
1099 Записывает в Operation->CurrentHoverText значение InDragText
1100 Вызывает Operation->Construct()
1102 Возвращает Operation
```

<a id="sym-514131"></a>

## SQueueJobListRow::OnDragDetected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1107 · function

```
FReply SQueueJobListRow::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1107–1115

```
1109 Если (Item.IsValid())
1111   Объявляет — FText DefaultText = LOCTEXT("DefaultDragDropFormat", "Move 1 item(s)");
1112   Возвращает FReply::Handled().BeginDragDrop(FQueueJobListDragDropOp::New(Item, DefaultText))
1114 Возвращает FReply::Unhandled()
```

<a id="sym-514132"></a>

## SQueueJobListRow::OnCanAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1118 · function

```
TOptional<EItemDropZone> SQueueJobListRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<IMoviePipelineQueueTreeItem> InItem)
```

AST · строки 1118–1134

```
1120 Объявляет — TSharedPtr<FQueueJobListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FQueueJobListDragDropOp>();
1121 Если (DragDropOp.IsValid())
1123   Если (InItemDropZone == EItemDropZone::OntoItem)
1125     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
1127   Иначе
1129     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok"))
1131   Возвращает InItemDropZone
1133 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-514133"></a>

## SQueueJobListRow::OnAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1137 · function

```
FReply SQueueJobListRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<IMoviePipelineQueueTreeItem> InItem)
```

AST · строки 1137–1176

```
1139 Объявляет — TSharedPtr<FQueueJobListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FQueueJobListDragDropOp>();
1140 Если (!DragDropOp.IsValid() || !DragDropOp->ListItem.IsValid())
1142   Возвращает FReply::Unhandled()
1145 Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> DragDropJobItem = StaticCastSharedPtr<FMoviePipelineQueueJobTreeItem>(DragDropOp->ListItem);
1146 Объявляет — UMoviePipelineExecutorJob* DragDropJob = DragDropJobItem->GetOwningJob();
1148 Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobItem = StaticCastSharedPtr<FMoviePipelineQueueJobTreeItem>(InItem);
1149 Объявляет — UMoviePipelineExecutorJob* Job = JobItem->GetOwningJob();
1151 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
1152 Если (!ActiveQueue || !DragDropJob || !Job)
1154   Возвращает FReply::Unhandled()
1157 Объявляет — int32 Index = 0;
1158 Вызывает ActiveQueue->GetJobs().Find(Job, Index)
1160 Если (InItemDropZone == EItemDropZone::BelowItem)
1162   Операция — ++Index
1163   Если (Index > ActiveQueue->GetJobs().Num())
1165     Записывает в Index значение ActiveQueue->GetJobs().Num()-1
1169 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderJob_Transaction", "Reorder Job"));
1171 Вызывает ActiveQueue->Modify()
1173 Вызывает ActiveQueue->SetJobIndex(DragDropJob, Index)
1175 Возвращает FReply::Handled()
```

<a id="sym-514134"></a>

## SQueueShotListRow::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1181 · function

```
SQueueShotListRow::SLATE_BEGIN_ARGS(SQueueShotListRow)
```

AST · строки 1181–1181

```
1181 Пустое тело функции.
```

<a id="sym-514135"></a>

## SQueueShotListRow::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1182 · prototype

```
SQueueShotListRow::SLATE_ARGUMENT(TSharedPtr<FMoviePipelineShotItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-514136"></a>

## SQueueShotListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1188 · prototype

```
void SQueueShotListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0515.md#sym-514162)

<a id="sym-514137"></a>

## SQueueShotListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1189 · prototype

```
TSharedRef<SWidget> SQueueShotListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0515.md#sym-514163)

<a id="sym-514138"></a>

## FMoviePipelineShotItem::FMoviePipelineShotItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1208 · function

```
FMoviePipelineShotItem::FMoviePipelineShotItem(UMoviePipelineExecutorJob * InJob,UMoviePipelineExecutorShot * InShot,FOnMoviePipelineEditConfig InOnEditConfigCallback,FOnMoviePipelineEditConfig InOnChosePresetCallback)
```

AST · строки 1208–1213

```
1209 Инициализирует — : WeakJob(InJob) , WeakShot(InShot) , OnEditConfigCallback(InOnEditConfigCallback) , OnChosePresetCallback(InOnChosePresetCallback)
1213 Пустое тело функции.
```

<a id="sym-514139"></a>

## FMoviePipelineShotItem::GetOwningJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1215 · function

```
UMoviePipelineExecutorJob * FMoviePipelineShotItem::GetOwningJob()
```

Возвращает результат WeakJob.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1218

```
1217 Возвращает WeakJob.Get()
```

<a id="sym-514140"></a>

## FMoviePipelineShotItem::GetOwningShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1220 · function

```
UMoviePipelineExecutorShot * FMoviePipelineShotItem::GetOwningShot()
```

Возвращает результат WeakShot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1220–1223

```
1222 Возвращает WeakShot.Get()
```

<a id="sym-514141"></a>

## FMoviePipelineShotItem::AsShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1225 · function

```
TSharedPtr<FMoviePipelineShotItem> FMoviePipelineShotItem::AsShot()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает SharedThis(this)
```

<a id="sym-514142"></a>

## FMoviePipelineShotItem::ConstructWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1230 · function

```
TSharedRef<ITableRow> FMoviePipelineShotItem::ConstructWidget(TWeakPtr<SMoviePipelineQueueEditor> InQueueWidget,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1230–1236

```
1232 Записывает в WeakQueueEditor значение InQueueWidget
1234 Возвращает SNew(SQueueShotListRow, OwnerTable) .Item(SharedThis(this))
```

<a id="sym-514143"></a>

## FMoviePipelineShotItem::GetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1238 · function

```
ECheckBoxState FMoviePipelineShotItem::GetCheckState() const
```

AST · строки 1238–1246

```
1240 Если (UMoviePipelineExecutorShot* Shot = WeakShot.Get())
1242   Возвращает Shot->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1245 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-514144"></a>

## FMoviePipelineShotItem::SetCheckState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1248 · function

```
void FMoviePipelineShotItem::SetCheckState(ECheckBoxState InNewState)
```

AST · строки 1248–1264

```
1250 Объявляет — const bool bIsShot = true;
1251 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
1253 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
1255   Объявляет — TSharedPtr<FMoviePipelineShotItem> ShotTreeItem = Item->AsShot();
1256   Если (ShotTreeItem.IsValid())
1258     Если (UMoviePipelineExecutorShot* Shot = ShotTreeItem->WeakShot.Get())
1260       Записывает в Shot->bEnabled значение InNewState == ECheckBoxState::Checked
```

<a id="sym-514145"></a>

## FMoviePipelineShotItem::GetShotLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1266 · function

```
FText FMoviePipelineShotItem::GetShotLabel() const
```

AST · строки 1266–1275

```
1268 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1269 Если (Shot)
1271   Объявляет — FString FormattedTitle = FString::Printf(TEXT("%s %s"), *Shot->OuterName, *Shot->InnerName);
1272   Возвращает FText::FromString(FormattedTitle)
1274 Возвращает FText()
```

<a id="sym-514146"></a>

## FMoviePipelineShotItem::GetPresetLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1277 · function

```
FText FMoviePipelineShotItem::GetPresetLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1280

```
1279 Возвращает FText()
```

<a id="sym-514147"></a>

## FMoviePipelineShotItem::GetStatusIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1282 · function

```
int32 FMoviePipelineShotItem::GetStatusIndex() const
```

AST · строки 1282–1292

```
1284 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1285 Если (Shot)
1288   Возвращает Shot->GetStatusProgress() > 0
1291 Возвращает 0
```

<a id="sym-514148"></a>

## FMoviePipelineShotItem::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1294 · function

```
bool FMoviePipelineShotItem::IsEnabled() const
```

AST · строки 1294–1302

```
1296 Объявляет — UMoviePipelineExecutorJob* Job = WeakJob.Get();
1297 Если (Job)
1299   Возвращает Job->IsEnabled() && !Job->IsConsumed()
1301 Возвращает false
```

<a id="sym-514149"></a>

## FMoviePipelineShotItem::IsConfigEditingEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1304 · function

```
bool FMoviePipelineShotItem::IsConfigEditingEnabled() const
```

AST · строки 1304–1312

```
1307 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
1308 Вызывает check(Subsystem)
1309 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
1311 Возвращает IsEnabled() && bNotRendering
```

<a id="sym-514150"></a>

## FMoviePipelineShotItem::GetProgressPercent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1314 · function

```
TOptional<float> FMoviePipelineShotItem::GetProgressPercent() const
```

AST · строки 1314–1318

```
1316 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1317 Возвращает Shot ? Shot->GetStatusProgress() : TOptional<float>()
```

<a id="sym-514151"></a>

## FMoviePipelineShotItem::GetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1320 · function

```
FText FMoviePipelineShotItem::GetStatusMessage() const
```

AST · строки 1320–1324

```
1322 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1323 Возвращает Shot ? FText::FromString(Shot->GetStatusMessage()) : FText()
```

<a id="sym-514152"></a>

## FMoviePipelineShotItem::GetShotConfigLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1326 · function

```
FText FMoviePipelineShotItem::GetShotConfigLabel() const
```

AST · строки 1326–1373

```
1328 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1329 Если (Shot)
1331   Если (Shot->IsUsingBasicConfiguration())
1333     Объявляет — const UMoviePipelineBasicConfig* ShotConfig = Shot->GetBasicShotConfig();
1334     Если (ShotConfig && ShotConfig->HasAnyOverrides())
1336       Возвращает LOCTEXT("BasicShotOverrideLabel", "Basic (Override)")
1339     Возвращает LOCTEXT("BasicShotInheritLabel", "Basic")
1342   Если (Shot->IsUsingGraphConfiguration())
1344     Если (const UMovieGraphConfig* GraphConfig = Shot->GetGraphPreset())
1346       Возвращает FText::FromString(GraphConfig->GetName())
1349     Возвращает LOCTEXT("QueueEditorMakeNewShotSubgraph", "Make Subgraph")
1355   Объявляет — UMoviePipelineShotConfig* Config = Shot->GetShotOverridePresetOrigin();
1356   Если (!Config)
1358     Записывает в Config значение Shot->GetShotOverrideConfiguration()
1360     Если (Config && Config->GetConfigOrigin())
1362       Записывает в Config значение Cast<UMoviePipelineShotConfig>(Config->GetConfigOrigin())
1366   Если (Config)
1368     Возвращает FText::FromString(Config->DisplayName)
1372 Возвращает FText::FromString(TEXT("Edit"))
```

<a id="sym-514153"></a>

## FMoviePipelineShotItem::OnPickShotPresetFromAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1375 · function

```
void FMoviePipelineShotItem::OnPickShotPresetFromAsset(const FAssetData & AssetData)
```

AST · строки 1375–1419

```
1378 Вызывает FSlateApplication::Get().DismissAllMenus()
1380 Объявляет — UMoviePipelineExecutorShot* SelectedShot = WeakShot.Get();
1381 Если (!SelectedShot)
1383   Завершает вызов без значения
1386 Объявляет — FScopedTransaction Transaction(LOCTEXT("PickShotPresetAsset_Transaction", "Set Shot Configuration Asset"));
1388 Объявляет — const bool bIsShot = true;
1389 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
1391 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
1393   Объявляет — TSharedPtr<FMoviePipelineShotItem> ShotTreeItem = Item->AsShot();
1394   Если (ShotTreeItem.IsValid())
1396     Объявляет — UMoviePipelineExecutorShot* Shot = ShotTreeItem->WeakShot.Get();
1397     Если (Shot)
1399       Объявляет — const bool bSelectedShotIsGraph = SelectedShot->IsUsingGraphConfiguration();
1400       Объявляет — const bool bCurrentShotIsGraph = Shot->IsUsingGraphConfiguration();
1403       Если (bSelectedShotIsGraph && bCurrentShotIsGraph)
1405         Вызывает Shot->Modify()
1406         Вызывает Shot->SetGraphPreset(CastChecked<UMovieGraphConfig>(AssetData.GetAsset()))
1408       Иначе
1408         Если (!bSelectedShotIsGraph && !bCurrentShotIsGraph)
1410           Вызывает Shot->Modify()
1411           Вызывает Shot->SetShotOverridePresetOrigin(CastChecked<UMoviePipelineShotConfig>(AssetData.GetAsset()))
1418 Вызывает OnChosePresetCallback.ExecuteIfBound(WeakJob, WeakShot)
```

<a id="sym-514154"></a>

## FMoviePipelineShotItem::OnClearNonGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1421 · function

```
void FMoviePipelineShotItem::OnClearNonGraphPreset()
```

AST · строки 1421–1457

```
1424 Вызывает FSlateApplication::Get().DismissAllMenus()
1426 Объявляет — UMoviePipelineExecutorShot* SelectedShot = WeakShot.Get();
1427 Если (!SelectedShot)
1429   Завершает вызов без значения
1432 Объявляет — FScopedTransaction Transaction(LOCTEXT("PickShotClearConfig_Transaction", "Clear Configuration Asset"));
1434 Объявляет — const bool bIsShot = true;
1435 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
1437 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
1439   Объявляет — TSharedPtr<FMoviePipelineShotItem> ShotTreeItem = Item->AsShot();
1440   Если (ShotTreeItem.IsValid())
1442     Объявляет — UMoviePipelineExecutorShot* Shot = ShotTreeItem->WeakShot.Get();
1443     Если (Shot)
1446       Если (!Shot->IsUsingGraphConfiguration())
1448         Вызывает Shot->Modify()
1449         Вызывает Shot->SetShotOverrideConfiguration(nullptr)
1456 Вызывает OnChosePresetCallback.ExecuteIfBound(WeakJob, WeakShot)
```

<a id="sym-514155"></a>

## FMoviePipelineShotItem::OnCreateNewGraphAndAssign

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1461 · function

```
void FMoviePipelineShotItem::OnCreateNewGraphAndAssign()
```

AST · строки 1461–1496

```
1463 Объявляет — UMoviePipelineExecutorShot* SelectedShot = WeakShot.Get();
1464 Если (!SelectedShot)
1466   Завершает вызов без значения
1469 Если (const UMovieGraphConfig* NewGraph = UE::MovieGraph::Private::CreateNewSavedGraphAsset())
1471   Объявляет — FScopedTransaction Transaction(LOCTEXT("PickCreateNewGraphAsset_Transaction", "Assign Graph Configuration Asset"));
1473   Объявляет — const bool bIsShot = true;
1474   Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
1476   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
1478     Объявляет — TSharedPtr<FMoviePipelineShotItem> ShotTreeItem = Item->AsShot();
1479     Если (ShotTreeItem.IsValid())
1481       Объявляет — UMoviePipelineExecutorShot* Shot = ShotTreeItem->WeakShot.Get();
1482       Если (Shot)
1485         Если (Shot->IsUsingGraphConfiguration())
1487           Вызывает Shot->Modify()
1488           Вызывает Shot->SetGraphPreset(NewGraph)
```

<a id="sym-514156"></a>

## FMoviePipelineShotItem::OnClearGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1499 · function

```
void FMoviePipelineShotItem::OnClearGraph()
```

AST · строки 1499–1529

```
1501 Объявляет — UMoviePipelineExecutorShot* SelectedShot = WeakShot.Get();
1502 Если (!SelectedShot)
1504   Завершает вызов без значения
1507 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearShotGraph_Transaction", "Clear Graph Config"));
1509 Объявляет — const bool bIsShot = true;
1510 Объявляет — TSet<TSharedPtr<IMoviePipelineQueueTreeItem>> AffectedItems = GetMultiSelectAffectedItems(WeakQueueEditor, bIsShot);
1512 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AffectedItems)
1514   Объявляет — TSharedPtr<FMoviePipelineShotItem> ShotTreeItem = Item->AsShot();
1515   Если (ShotTreeItem.IsValid())
1517     Объявляет — UMoviePipelineExecutorShot* Shot = ShotTreeItem->WeakShot.Get();
1518     Если (Shot)
1521       Если (Shot->IsUsingGraphConfiguration())
1523         Вызывает Shot->Modify()
1524         Вызывает Shot->SetGraphPreset(nullptr)
```

<a id="sym-514157"></a>

## FMoviePipelineShotItem::GetShotConfigModifiedVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1531 · function

```
EVisibility FMoviePipelineShotItem::GetShotConfigModifiedVisibility() const
```

AST · строки 1531–1553

```
1533 Если (const UMoviePipelineExecutorShot* Shot = WeakShot.Get())
1536   Если (Shot->IsUsingBasicConfiguration())
1538     Возвращает EVisibility::Collapsed
1541   Если (const UMovieGraphConfig* GraphPreset = Shot->GetGraphPreset())
1543     Возвращает GraphPreset->GetPackage()->IsDirty() ? EVisibility::Visible : EVisibility::Collapsed
1546   Если (Shot->GetShotOverrideConfiguration() && (Shot->GetShotOverridePresetOrigin() == nullptr))
1548     Возвращает EVisibility::Visible
1552 Возвращает EVisibility::Collapsed
```

<a id="sym-514158"></a>

## FMoviePipelineShotItem::GetShotConfigLabelWithModifiedIndicator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1555 · function

```
FText FMoviePipelineShotItem::GetShotConfigLabelWithModifiedIndicator() const
```

AST · строки 1555–1562

```
1557 Если (GetShotConfigModifiedVisibility() == EVisibility::Visible)
1559   Возвращает FText::Format(INVTEXT("{0} *"), GetShotConfigLabel())
1561 Возвращает GetShotConfigLabel()
```

<a id="sym-514159"></a>

## FMoviePipelineShotItem::GetShotConfigLabelWidgetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1564 · function

```
int32 FMoviePipelineShotItem::GetShotConfigLabelWidgetIndex() const
```

AST · строки 1564–1568

```
1566 Объявляет — UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1567 Возвращает (Shot && Shot->IsUsingBasicConfiguration()) ? 0 : 1
```

<a id="sym-514160"></a>

## FMoviePipelineShotItem::OnEditConfigForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1570 · function

```
void FMoviePipelineShotItem::OnEditConfigForShot()
```

Передаёт управление OnEditConfigCallback.ExecuteIfBound с аргументами WeakJob, WeakShot. Сам вызов записан как отдельная инструкция.

AST · строки 1570–1573

```
1572 Вызывает OnEditConfigCallback.ExecuteIfBound(WeakJob, WeakShot)
```

<a id="sym-514161"></a>

## FMoviePipelineShotItem::OnGenerateShotConfigPresetPickerMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1575 · function

```
TSharedRef<SWidget> FMoviePipelineShotItem::OnGenerateShotConfigPresetPickerMenu()
```

AST · строки 1575–1592

```
1577 Объявляет — const UMoviePipelineExecutorShot* Shot = WeakShot.Get();
1578 Объявляет — UClass* ConfigType = Shot && Shot->IsUsingGraphConfiguration() ? UMovieGraphConfig::StaticClass() : UMoviePipelineShotConfig::StaticClass();
1579 Объявляет — constexpr bool bIsShot = true;
1580 Объявляет — const FExecuteAction SwitchToGraph = nullptr;
1582 Возвращает FMoviePipelineQueueJobTreeItem::OnGenerateConfigPresetPickerMenuFromClass( ConfigType, WeakJob, bIsShot, FOnAssetSelected::CreateRaw(this, &FMoviePipelineShotItem::OnPickShotPresetFromAsset), FExecuteAction::CreateRaw(this, &FMoviePipelineShotItem::OnClearNonGraphPreset), SwitchToGraph, FExecuteAction::CreateRaw(this, &FMoviePipelineShotItem::OnCreateNewGraphAndAssign), FExecuteAction::CreateRaw(this, &FMoviePipelineShotItem::OnClearGraph) )
```

<a id="sym-514162"></a>

## SQueueShotListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1595 · function

```
void SQueueShotListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1595–1602

```
1597 Записывает в Item значение InArgs._Item
1598 Записывает в OnEditConfigRequested значение InArgs._OnEditConfigRequested
1600 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments();
1601 Вызывает FSuperRowType::Construct(SuperArgs, OwnerTable)
```

<a id="sym-514163"></a>

## SQueueShotListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1604 · function

```
TSharedRef<SWidget> SQueueShotListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1604–1752

```
1606 Если (ColumnName == SQueueJobListRow::NAME_Enabled)
1608   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsFocusable(false) .IsChecked(Item.Get(), &FMoviePipelineShotItem::GetCheckState) .OnCheckStateChanged(Item.Get(), &FMoviePipelineShotItem::SetCheckState) ]
1618 Иначе
1618   Если (ColumnName == SQueueJobListRow::NAME_JobName)
1620     Возвращает SNew(SBox) .Padding(2.0f) [ SNew(SHorizontalBox) .IsEnabled(Item.Get(), &FMoviePipelineShotItem::IsEnabled) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.Tracks.CinematicShot")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Shot Name Label + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item.Get(), &FMoviePipelineShotItem::GetShotLabel) ] ]
1654   Иначе
1654     Если (ColumnName == SQueueJobListRow::NAME_Settings)
1656       Возвращает SNew(SHorizontalBox) .IsEnabled(Item.Get(), &FMoviePipelineShotItem::IsConfigEditingEnabled) // Preset Label + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(SWidgetSwitcher) .WidgetIndex(Item.Get(), &FMoviePipelineShotItem::GetShotConfigLabelWidgetIndex) // Index 0: Basic config — plain text, no hyperlink + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(Item.Get(), &FMoviePipelineShotItem::GetShotConfigLabel))) ] // Index 1: Preset/graph config — hyperlink to open preset picker + SWidgetSwitcher::Slot() [ SNew(SHyperlink) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(Item.Get(), &FMoviePipelineShotItem::GetShotConfigLabelWithModifiedIndicator))) .OnNavigate(Item.Get(), &FMoviePipelineShotItem::OnEditConfigForShot) ] ] // Dropdown Arrow + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4, 0, 4, 0) [ SNew(SComboButton) .ContentPadding(1) .OnGetMenuContent(Item.Get(), &FMoviePipelineShotItem::OnGenerateShotConfigPresetPickerMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SBox) .Padding(FMargin(2, 0)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Caret_Down) ] ] ]
1709     Иначе
1709       Если (ColumnName == SQueueJobListRow::NAME_Output)
1711         Возвращает SNullWidget::NullWidget
1713       Иначе
1713         Если (ColumnName == SQueueJobListRow::NAME_Status)
1715           Возвращает SNew(SBox) .Padding(FMargin(5, 0)) [ SNew(SWidgetSwitcher) .WidgetIndex(Item.Get(), &FMoviePipelineShotItem::GetStatusIndex) .IsEnabled(Item.Get(), &FMoviePipelineShotItem::IsEnabled) // Ready Label + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("PendingJobStatusReady_Label", "Ready")) ] // Progress Bar + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SProgressBar) .Percent(Item.Get(), &FMoviePipelineShotItem::GetProgressPercent) ] // Completed + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("PendingJobStatusCompleted_Label", "Completed!")) ] ]
1751 Возвращает SNullWidget::NullWidget
```

<a id="sym-514164"></a>

## SMoviePipelineQueueEditor::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1756 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void SMoviePipelineQueueEditor::Construct(const FArguments & InArgs)
```

AST · строки 1756–1841

```
1758 Записывает в CachedQueueSerialNumber значение uint32(-1)
1759 Записывает в OnEditConfigRequested значение InArgs._OnEditConfigRequested
1760 Записывает в OnPresetChosen значение InArgs._OnPresetChosen
1761 Записывает в OnJobSelectionChanged значение InArgs._OnJobSelectionChanged
1763 Записывает в TreeView значение SNew(STreeView<TSharedPtr<IMoviePipelineQueueTreeItem>>) .TreeItemsSource(&RootNodes) .ClearSelectionOnClick(false) .OnSelectionChanged(this, &SMoviePipelineQueueEditor::OnJobSelectionChanged_Impl) .OnGenerateRow(this, &SMoviePipelineQueueEditor::OnGenerateRow) .OnGetChildren(this, &SMoviePipelineQueueEditor::OnGetChildren) .OnContextMenuOpening(this, &SMoviePipelineQueueEditor::GetContextMenuContent) .IsEnabled_Lambda([]() { const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>(); check(Subsystem); return !Subsystem->IsRendering(); }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SQueueJobListRow::NAME_Enabled) .FixedWidth(24.f) .DefaultLabel(FText::FromString(TEXT(" "))) + SHeaderRow::Column(SQueueJobListRow::NAME_JobName) .FillWidth(0.25f) .MinSize(80.f) .DefaultLabel(LOCTEXT("QueueHeaderJobName_Text", "Job")) + SHeaderRow::Column(SQueueJobListRow::NAME_Settings) .FillWidth(0.25f) .MinSize(80.f) .DefaultLabel(LOCTEXT("QueueHeaderSettings_Text", "Configuration")) + SHeaderRow::Column(SQueueJobListRow::NAME_Output) .FillWidth(0.45f) .MinSize(80.f) .DefaultLabel(LOCTEXT("QueueHeaderOutput_Text", "Output")) + SHeaderRow::Column(SQueueJobListRow::NAME_Status) .FixedWidth(80) .DefaultLabel(LOCTEXT("QueueHeaderStatus_Text", "Status")) )
1805 Записывает в CommandList значение MakeShared<FUICommandList>()
1806 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMoviePipelineQueueEditor::OnDeleteSelected), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueueEditor::CanDeleteSelected) )
1812 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SMoviePipelineQueueEditor::OnDuplicateSelected), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueueEditor::CanDuplicateSelected) )
1818 Вызывает CommandList->MapAction( FMoviePipelineCommands::Get().ResetStatus, FExecuteAction::CreateSP(this, &SMoviePipelineQueueEditor::OnResetStatus) )
1823 Операция — ChildSlot [ SNew(SDropTarget) .OnDropped(this, &SMoviePipelineQueueEditor::OnDragDropTarget) .OnAllowDrop(this, &SMoviePipelineQueueEditor::CanDragDropTarget) .OnIsRecognized(this, &SMoviePipelineQueueEditor::CanDragDropTarget) [ TreeView.ToSharedRef() ] ]
1835 Вызывает GEditor->RegisterForUndo(this)
1838 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
1839 Вызывает check(Subsystem)
1840 Вызывает Subsystem->OnQueueLoaded.AddSP(this, &SMoviePipelineQueueEditor::OnQueueLoaded)
```

<a id="sym-514165"></a>

## SMoviePipelineQueueEditor::Construct::__anona55ab21a0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1771 · function

```
SMoviePipelineQueueEditor::Construct::__anona55ab21a0602()
```

Лямбда AST · строки 1771–1776

```
1770 Захват лямбды — []
1772 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
1773 Вызывает check(Subsystem)
1775 Возвращает !Subsystem->IsRendering()
```

<a id="sym-514166"></a>

## SMoviePipelineQueueEditor::GetContextMenuContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1844 · function

```
TSharedPtr<SWidget> SMoviePipelineQueueEditor::GetContextMenuContent()
```

AST · строки 1844–1854

```
1846 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
1847 Вызывает MenuBuilder.BeginSection("Edit")
1848 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1849 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1850 Вызывает MenuBuilder.AddMenuEntry(FMoviePipelineCommands::Get().ResetStatus)
1851 Вызывает MenuBuilder.EndSection()
1853 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514167"></a>

## SMoviePipelineQueueEditor::MakeAddSequenceJobButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1856 · function

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::MakeAddSequenceJobButton()
```

AST · строки 1856–1862

```
1858 Возвращает SNew(SPositiveActionButton) .OnGetMenuContent(this, &SMoviePipelineQueueEditor::OnGenerateNewJobFromAssetMenu) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewJob_Text", "Render"))
```

<a id="sym-514168"></a>

## SMoviePipelineQueueEditor::RemoveSelectedJobButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1864 · function

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::RemoveSelectedJobButton()
```

AST · строки 1864–1877

```
1866 Возвращает SNew(SButton) .ContentPadding(MoviePipeline::ButtonPadding) .IsEnabled(this, &SMoviePipelineQueueEditor::CanDeleteSelected) .OnClicked(this, &SMoviePipelineQueueEditor::DeleteSelected) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Minus) ]
```

<a id="sym-514169"></a>

## SMoviePipelineQueueEditor::OnGenerateNewJobFromAssetMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1879 · function

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::OnGenerateNewJobFromAssetMenu()
```

AST · строки 1879–1920

```
1881 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1882 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
1884 Объявляет — FAssetPickerConfig AssetPickerConfig;
1886 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
1887 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1888 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
1889 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1890 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
1891 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
1892 Записывает в AssetPickerConfig.bAllowDragging значение false
1893 Записывает в AssetPickerConfig.bCanShowClasses значение false
1894 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
1895 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
1896 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
1897 Записывает в AssetPickerConfig.ThumbnailScale значение 0.4f
1898 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("MoviePipelineQueueJobAsset")
1900 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoSequences_Warning", "No Level Sequences Found")
1901 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ULevelSequence::StaticClass()->GetClassPathName())
1902 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1903 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SMoviePipelineQueueEditor::OnCreateJobFromAsset)
1906 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("NewJob_MenuSection", "New Render Job"))
1908 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
1915 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
1917 Вызывает MenuBuilder.EndSection()
1919 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514170"></a>

## SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1922 · function

```
void SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(UMoviePipelineExecutorJob * InJob)
```

Передаёт управление UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob с аргументами InJob. Сам вызов записан как отдельная инструкция.

AST · строки 1922–1925

```
1924 Вызывает UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob(InJob)
```

<a id="sym-514171"></a>

## SMoviePipelineQueueEditor::OnCreateJobFromAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1929 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void SMoviePipelineQueueEditor::OnCreateJobFromAsset(const FAssetData & InAsset)
```

AST · строки 1929–1968

```
1932 Вызывает FSlateApplication::Get().DismissAllMenus()
1934 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
1935 Вызывает check(ActiveQueue)
1937 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("CreateJob_Transaction", "Add {0}|plural(one=Job, other=Jobs)"), 1));
1939 Объявляет — TArray<UMoviePipelineExecutorJob*> NewJobs;
1941 Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(InAsset.GetAsset()))
1943   Объявляет — UMoviePipelineExecutorJob* NewJob = UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence(ActiveQueue, LevelSequence);
1944   Если (!NewJob)
1946     Завершает вызов без значения
1949   Вызывает NewJobs.Add(NewJob)
1951 Иначе
1951   Если (UMoviePipelineQueue* Queue = Cast<UMoviePipelineQueue>(InAsset.GetAsset()))
1953     Перебор — for (UMoviePipelineExecutorJob* Job : Queue->GetJobs())
1955       Объявляет — UMoviePipelineExecutorJob* NewJob = ActiveQueue->DuplicateJob(Job);
1956       Если (NewJob)
1958         Вызывает NewJobs.Add(NewJob)
1963 Перебор — for (UMoviePipelineExecutorJob* NewJob : NewJobs)
1965   Вызывает PendingJobsToSelect.Add(NewJob)
1966   Вызывает UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob(NewJob)
```

<a id="sym-514172"></a>

## SMoviePipelineQueueEditor::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1970 · function

```
void SMoviePipelineQueueEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1970–1993

```
1972 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
1973 Вызывает check(ActiveQueue)
1975 Если (ActiveQueue)
1977   Если (CachedQueueSerialNumber != ActiveQueue->GetQueueSerialNumber())
1979     Вызывает ReconstructTree()
1983 Иначе
1983   Если (CachedQueueSerialNumber != uint32(-1))
1985     Вызывает ReconstructTree()
1988 Если (PendingJobsToSelect.Num() > 0)
1990   Вызывает SetSelectedJobs_Impl(PendingJobsToSelect)
1991   Вызывает PendingJobsToSelect.Empty()
```

<a id="sym-514173"></a>

## SMoviePipelineQueueEditor::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 1995 · function

```
void SMoviePipelineQueueEditor::PostUndo(bool bSuccess)
```

AST · строки 1995–1998

```
1997 Операция — CachedQueueSerialNumber++
```

<a id="sym-514174"></a>

## SMoviePipelineQueueEditor::ReconstructTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2000 · function

```
void SMoviePipelineQueueEditor::ReconstructTree()
```

AST · строки 2000–2050

```
2002 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
2003 Вызывает check(ActiveQueue)
2004 Если (!ActiveQueue)
2006   Записывает в CachedQueueSerialNumber значение uint32(-1)
2007   Вызывает RootNodes.Reset()
2008   Завершает вызов без значения
2011 Записывает в CachedQueueSerialNumber значение ActiveQueue->GetQueueSerialNumber()
2024 Вызывает RootNodes.Reset()
2030 Перебор — for (UMoviePipelineExecutorJob* Job : ActiveQueue->GetJobs())
2032   Если (!Job)
2034     Переходит к следующей итерации — continue;
2037   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = MakeShared<FMoviePipelineQueueJobTreeItem>(Job, OnEditConfigRequested, OnPresetChosen);
2040   Перебор — for (UMoviePipelineExecutorShot* ShotInfo : Job->ShotInfo)
2042     Объявляет — TSharedPtr<FMoviePipelineShotItem> Shot = MakeShared<FMoviePipelineShotItem>(Job, ShotInfo, OnEditConfigRequested, OnPresetChosen);
2043     Вызывает JobTreeItem->Children.Add(Shot)
2046   Вызывает RootNodes.Add(JobTreeItem)
2049 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-514175"></a>

## SMoviePipelineQueueEditor::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2052 · function

```
FReply SMoviePipelineQueueEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2052–2060

```
2054 Если (CommandList->ProcessCommandBindings(InKeyEvent))
2056   Возвращает FReply::Handled()
2059 Возвращает FReply::Unhandled()
```

<a id="sym-514176"></a>

## SMoviePipelineQueueEditor::OnGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2062 · function

```
TSharedRef<ITableRow> SMoviePipelineQueueEditor::OnGenerateRow(TSharedPtr<IMoviePipelineQueueTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

AST · строки 2062–2066

```
2065 Возвращает Item->ConstructWidget(SharedThis(this), Tree)
```

<a id="sym-514177"></a>

## SMoviePipelineQueueEditor::OnGetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2068 · function

```
void SMoviePipelineQueueEditor::OnGetChildren(TSharedPtr<IMoviePipelineQueueTreeItem> Item,TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> & OutChildItems)
```

AST · строки 2068–2075

```
2070 Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> Job = Item->AsJob();
2071 Если (Job.IsValid())
2073   Вызывает OutChildItems.Append(Job->Children)
```

<a id="sym-514178"></a>

## SMoviePipelineQueueEditor::OnDragDropTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2077 · function

```
FReply SMoviePipelineQueueEditor::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 2077–2092

```
2079 Если (TSharedPtr<FAssetDragDropOp> AssetDragDrop = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
2081   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("CreateJob_Transaction", "Add {0}|plural(one=Job, other=Jobs)"), AssetDragDrop->GetAssets().Num()));
2083   Перебор — for (const FAssetData& Asset : AssetDragDrop->GetAssets())
2085     Вызывает OnCreateJobFromAsset(Asset)
2088   Возвращает FReply::Handled()
2091 Возвращает FReply::Unhandled()
```

<a id="sym-514179"></a>

## SMoviePipelineQueueEditor::CanDragDropTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2094 · function

```
bool SMoviePipelineQueueEditor::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation)
```

AST · строки 2094–2123

```
2096 Объявляет — bool bIsValid = false;
2097 Если (InOperation)
2099   Если (InOperation->IsOfType<FAssetDragDropOp>())
2101     Объявляет — TSharedPtr<FAssetDragDropOp> AssetDragDrop = StaticCastSharedPtr<FAssetDragDropOp>(InOperation);
2102     Перебор — for (const FAssetData& Asset : AssetDragDrop->GetAssets())
2104       Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(Asset.GetAsset());
2105       Если (LevelSequence)
2108         Записывает в bIsValid значение true
2109         Выходит из ближайшего цикла или switch — break;
2112       Объявляет — UMoviePipelineQueue* QueueAsset = Cast<UMoviePipelineQueue>(Asset.GetAsset());
2113       Если (QueueAsset)
2115         Записывает в bIsValid значение true
2116         Выходит из ближайшего цикла или switch — break;
2122 Возвращает bIsValid
```

<a id="sym-514180"></a>

## SMoviePipelineQueueEditor::DeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2125 · function

```
FReply SMoviePipelineQueueEditor::DeleteSelected()
```

AST · строки 2125–2144

```
2127 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
2128 Вызывает check(ActiveQueue)
2130 Если (ActiveQueue)
2132   Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> Items = TreeView->GetSelectedItems();
2134   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteSelection", "Delete Selected {0}|plural(one=Job, other=Jobs)"), Items.Num()));
2135   Вызывает ActiveQueue->Modify()
2137   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : Items)
2139     Вызывает Item->Delete(ActiveQueue)
2143 Возвращает FReply::Handled()
```

<a id="sym-514181"></a>

## SMoviePipelineQueueEditor::OnDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2146 · function

```
void SMoviePipelineQueueEditor::OnDeleteSelected()
```

Передаёт управление DeleteSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2146–2149

```
2148 Вызывает DeleteSelected()
```

<a id="sym-514182"></a>

## SMoviePipelineQueueEditor::CanDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2151 · function

```
bool SMoviePipelineQueueEditor::CanDeleteSelected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2151–2154

```
2153 Возвращает true
```

<a id="sym-514183"></a>

## SMoviePipelineQueueEditor::OnDuplicateSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2156 · function

```
void SMoviePipelineQueueEditor::OnDuplicateSelected()
```

AST · строки 2156–2180

```
2158 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
2159 Вызывает check(ActiveQueue)
2161 Если (ActiveQueue)
2163   Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> Items = TreeView->GetSelectedItems();
2165   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DuplicateSelection", "Duplicate Selected {0}|plural(one=Job, other=Jobs)"), Items.Num()));
2166   Вызывает ActiveQueue->Modify()
2168   Объявляет — TArray<UMoviePipelineExecutorJob*> NewJobs;
2169   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : Items)
2171     Объявляет — UMoviePipelineExecutorJob* NewJob = Item->Duplicate(ActiveQueue);
2172     Если (NewJob)
2174       Вызывает NewJobs.Add(NewJob)
2178   Записывает в PendingJobsToSelect значение NewJobs
```

<a id="sym-514184"></a>

## SMoviePipelineQueueEditor::CanDuplicateSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2182 · function

```
bool SMoviePipelineQueueEditor::CanDuplicateSelected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2182–2185

```
2184 Возвращает true
```

<a id="sym-514185"></a>

## SMoviePipelineQueueEditor::OnResetStatus

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2187 · function

```
void SMoviePipelineQueueEditor::OnResetStatus()
```

AST · строки 2187–2204

```
2189 Объявляет — UMoviePipelineQueue* ActiveQueue = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>()->GetQueue();
2190 Вызывает check(ActiveQueue)
2192 Если (ActiveQueue)
2194   Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> Items = TreeView->GetSelectedItems();
2196   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ResetStatus", "Reset Status on {0}|plural(one=Job, other=Jobs)"), Items.Num()));
2197   Вызывает ActiveQueue->Modify()
2199   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : Items)
2201     Вызывает Item->ResetStatus()
```

<a id="sym-514186"></a>

## SMoviePipelineQueueEditor::SetSelectedJobs_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2206 · function

```
void SMoviePipelineQueueEditor::SetSelectedJobs_Impl(const TArray<UMoviePipelineExecutorJob * > & InJobs)
```

AST · строки 2206–2234

```
2208 Вызывает TreeView->ClearSelection()
2210 Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> AllTreeItems;
2213 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : RootNodes)
2215   Вызывает AllTreeItems.Add(Item)
2216   Вызывает OnGetChildren(Item, AllTreeItems)
2220 Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> SelectedTreeItems;
2221 Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : AllTreeItems)
2223   Объявляет — TSharedPtr<FMoviePipelineQueueJobTreeItem> JobTreeItem = Item->AsJob();
2224   Если (JobTreeItem.IsValid())
2226     Если (InJobs.Contains(JobTreeItem->WeakJob.Get()))
2228       Вызывает SelectedTreeItems.Add(Item)
2233 Вызывает TreeView->SetItemSelection(SelectedTreeItems, true, ESelectInfo::Direct)
```

<a id="sym-514187"></a>

## SMoviePipelineQueueEditor::OnJobSelectionChanged_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2236 · function

```
void SMoviePipelineQueueEditor::OnJobSelectionChanged_Impl(TSharedPtr<IMoviePipelineQueueTreeItem> TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2236–2260

```
2238 Объявляет — TArray<UMoviePipelineExecutorJob*> SelectedJobs;
2239 Объявляет — TArray<UMoviePipelineExecutorShot*> SelectedShots;
2241 Если (TreeItem.IsValid())
2244   Объявляет — TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> SelectedTreeItems = TreeView->GetSelectedItems();
2245   Перебор — for (TSharedPtr<IMoviePipelineQueueTreeItem> Item : SelectedTreeItems)
2247     Если (UMoviePipelineExecutorJob* Job = Item->GetOwningJob())
2249       Вызывает SelectedJobs.AddUnique(Job)
2252     Если (UMoviePipelineExecutorShot* Shot = Item->GetOwningShot())
2254       Вызывает SelectedShots.AddUnique(Shot)
2259 Вызывает OnJobSelectionChanged.ExecuteIfBound(SelectedJobs, SelectedShots)
```

<a id="sym-514188"></a>

## SMoviePipelineQueueEditor::GetSelectedJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2262 · function

```
TArray<UMoviePipelineExecutorJob * > SMoviePipelineQueueEditor::GetSelectedJobs() const
```

AST · строки 2262–2273

```
2264 Объявляет — TArray<UMoviePipelineExecutorJob*> Jobs;
2265 Перебор — for (const TSharedPtr<IMoviePipelineQueueTreeItem>& Item : TreeView->GetSelectedItems())
2267   Если (UMoviePipelineExecutorJob* Job = Item->GetOwningJob())
2269     Вызывает Jobs.AddUnique(Job)
2272 Возвращает Jobs
```

<a id="sym-514189"></a>

## SMoviePipelineQueueEditor::OnQueueLoaded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.cpp, строка 2275 · function

```
void SMoviePipelineQueueEditor::OnQueueLoaded()
```

AST · строки 2275–2290

```
2277 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
2278 Вызывает check(Subsystem)
2281 Объявляет — TArray<UMoviePipelineExecutorJob*> Jobs;
2282 Если (Subsystem->GetQueue()->GetJobs().Num() > 0)
2284   Вызывает Jobs.Add(Subsystem->GetQueue()->GetJobs()[0])
2289 Вызывает SetSelectedJobs(Jobs)
```

<a id="sym-514190"></a>

## SMoviePipelineQueueEditor::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 38 · function

```
SMoviePipelineQueueEditor::SLATE_BEGIN_ARGS(SMoviePipelineQueueEditor)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-514191"></a>

## SMoviePipelineQueueEditor::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 40 · prototype

```
SMoviePipelineQueueEditor::SLATE_EVENT(FOnMoviePipelineEditConfig,OnEditConfigRequested)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-514192"></a>

## SMoviePipelineQueueEditor::MakeAddSequenceJobButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 47 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::MakeAddSequenceJobButton()
```

[Разбор связанной реализации](symbols-0515.md#sym-514167)

<a id="sym-514193"></a>

## SMoviePipelineQueueEditor::RemoveSelectedJobButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 48 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::RemoveSelectedJobButton()
```

[Разбор связанной реализации](symbols-0515.md#sym-514168)

<a id="sym-514194"></a>

## SMoviePipelineQueueEditor::OnGenerateNewJobFromAssetMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 49 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueueEditor::OnGenerateNewJobFromAssetMenu()
```

[Разбор связанной реализации](symbols-0515.md#sym-514169)

<a id="sym-514195"></a>

## SMoviePipelineQueueEditor::GetSelectedItems

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 51 · function

```
TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> SMoviePipelineQueueEditor::GetSelectedItems() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-514196"></a>

## SMoviePipelineQueueEditor::SetSelectedJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 52 · function

```
void SMoviePipelineQueueEditor::SetSelectedJobs(const TArray<UMoviePipelineExecutorJob * > & InJobs)
```

Выполняет присваивание PendingJobsToSelect из InJobs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в PendingJobsToSelect значение InJobs
```

<a id="sym-514197"></a>

## SMoviePipelineQueueEditor::GetSelectedJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 55 · prototype

```
TArray<UMoviePipelineExecutorJob * > SMoviePipelineQueueEditor::GetSelectedJobs() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514188)

Комментарий исходника

```
Returns the currently selected jobs.
```

<a id="sym-514198"></a>

## SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 58 · prototype

```
void SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0515.md#sym-514170)

Комментарий исходника

```
Get the default graph preset from the project settings and assign it to the given job
```

<a id="sym-514199"></a>

## SMoviePipelineQueueEditor::OnKeyDown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 62 · prototype

```
FReply SMoviePipelineQueueEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514175)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-514200"></a>

## SMoviePipelineQueueEditor::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 63 · prototype

```
void SMoviePipelineQueueEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0515.md#sym-514172)

<a id="sym-514201"></a>

## SMoviePipelineQueueEditor::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 67 · prototype

```
void SMoviePipelineQueueEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0515.md#sym-514173)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-514202"></a>

## SMoviePipelineQueueEditor::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 68 · function

```
void SMoviePipelineQueueEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает PostUndo(bSuccess)
```

<a id="sym-514203"></a>

## SMoviePipelineQueueEditor::OnCreateJobFromAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 73 · prototype

```
void SMoviePipelineQueueEditor::OnCreateJobFromAsset(const FAssetData & InAsset)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2085](symbols-0515.md#sym-514178)

<a id="sym-514204"></a>

## SMoviePipelineQueueEditor::OnGenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 75 · prototype

```
TSharedRef<ITableRow> SMoviePipelineQueueEditor::OnGenerateRow(TSharedPtr<IMoviePipelineQueueTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

[Разбор связанной реализации](symbols-0515.md#sym-514176)

<a id="sym-514205"></a>

## SMoviePipelineQueueEditor::OnGetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 77 · prototype

```
void SMoviePipelineQueueEditor::OnGetChildren(TSharedPtr<IMoviePipelineQueueTreeItem> Item,TArray<TSharedPtr<IMoviePipelineQueueTreeItem>> & OutChildItems)
```

[Разбор связанной реализации](symbols-0515.md#sym-514177)

<a id="sym-514206"></a>

## SMoviePipelineQueueEditor::OnDragDropTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 79 · prototype

```
FReply SMoviePipelineQueueEditor::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0515.md#sym-514178)

<a id="sym-514207"></a>

## SMoviePipelineQueueEditor::CanDragDropTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 81 · prototype

```
bool SMoviePipelineQueueEditor::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation)
```

[Разбор связанной реализации](symbols-0515.md#sym-514179)

<a id="sym-514208"></a>

## SMoviePipelineQueueEditor::GetContextMenuContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 83 · prototype

```
TSharedPtr<SWidget> SMoviePipelineQueueEditor::GetContextMenuContent()
```

[Разбор связанной реализации](symbols-0515.md#sym-514166)

<a id="sym-514209"></a>

## SMoviePipelineQueueEditor::OnDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 85 · prototype

```
void SMoviePipelineQueueEditor::OnDeleteSelected()
```

[Разбор связанной реализации](symbols-0515.md#sym-514181)

<a id="sym-514210"></a>

## SMoviePipelineQueueEditor::CanDeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 86 · prototype

```
bool SMoviePipelineQueueEditor::CanDeleteSelected() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514182)

<a id="sym-514211"></a>

## SMoviePipelineQueueEditor::DeleteSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 87 · prototype

```
FReply SMoviePipelineQueueEditor::DeleteSelected()
```

[Разбор связанной реализации](symbols-0515.md#sym-514180)

<a id="sym-514212"></a>

## SMoviePipelineQueueEditor::OnDuplicateSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 89 · prototype

```
void SMoviePipelineQueueEditor::OnDuplicateSelected()
```

[Разбор связанной реализации](symbols-0515.md#sym-514183)

<a id="sym-514213"></a>

## SMoviePipelineQueueEditor::CanDuplicateSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 90 · prototype

```
bool SMoviePipelineQueueEditor::CanDuplicateSelected() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514184)

<a id="sym-514214"></a>

## SMoviePipelineQueueEditor::OnResetStatus

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 92 · prototype

```
void SMoviePipelineQueueEditor::OnResetStatus()
```

[Разбор связанной реализации](symbols-0515.md#sym-514185)

<a id="sym-514215"></a>

## SMoviePipelineQueueEditor::ReconstructTree

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 94 · prototype

```
void SMoviePipelineQueueEditor::ReconstructTree()
```

[Разбор связанной реализации](symbols-0515.md#sym-514174)

<a id="sym-514216"></a>

## SMoviePipelineQueueEditor::SetSelectedJobs_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 95 · prototype

```
void SMoviePipelineQueueEditor::SetSelectedJobs_Impl(const TArray<UMoviePipelineExecutorJob * > & InJobs)
```

[Разбор связанной реализации](symbols-0515.md#sym-514186)

<a id="sym-514217"></a>

## SMoviePipelineQueueEditor::OnJobSelectionChanged_Impl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 96 · prototype

```
void SMoviePipelineQueueEditor::OnJobSelectionChanged_Impl(TSharedPtr<IMoviePipelineQueueTreeItem> TreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0515.md#sym-514187)

<a id="sym-514218"></a>

## SMoviePipelineQueueEditor::OnQueueLoaded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueEditor.h, строка 99 · prototype

```
void SMoviePipelineQueueEditor::OnQueueLoaded()
```

[Разбор связанной реализации](symbols-0515.md#sym-514189)

Комментарий исходника

```
Called when a new queue is loaded in the queue subsystem.
```

<a id="sym-514219"></a>

## SMoviePipelineQueuePanel::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 57 · function

```
void SMoviePipelineQueuePanel::Construct(const FArguments & InArgs)
```

AST · строки 57–282

```
59 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
61 Объявляет — FDetailsViewArgs DetailsViewArgs;
62 Записывает в DetailsViewArgs.bAllowSearch значение true
63 Записывает в DetailsViewArgs.bLockable значение true
64 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
65 Записывает в DetailsViewArgs.bShowObjectLabel значение true
66 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
67 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
68 Записывает в DetailsViewArgs.bHideSelectionTip значение true
69 Записывает в DetailsViewArgs.ColumnWidth значение 0.7f
72 Объявляет — const TSharedPtr<FExtender> OptionsExtender = MakeShareable(new FExtender);
73 Вызывает OptionsExtender->AddMenuExtension( FName("DetailsViewShowOptions"), EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateLambda([](FMenuBuilder& MenuBuilder) { UMovieRenderGraphEditorSettings* Settings = GetMutableDefault<UMovieRenderGraphEditorSettings>(); MenuBuilder.BeginSection(NAME_None, LOCTEXT("DefaultConfigTypeSection", "Default Configuration Type")); auto AddConfigTypeEntry = [&](const FText& Label, EMoviePipelineDefaultConfigType Type) { MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings, Type]() { Settings->DefaultConfigType = Type; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings, Type]() { return Settings->DefaultConfigType == Type; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); }; AddConfigTypeEntry(LOCTEXT("ConfigType_Basic", "Basic"), EMoviePipelineDefaultConfigType::Basic); AddConfigTypeEntry(LOCTEXT("ConfigType_Graph", "Movie Render Graph"), EMoviePipelineDefaultConfigType::MovieRenderGraph); AddConfigTypeEntry(LOCTEXT("ConfigType_Preset", "Legacy Preset"), EMoviePipelineDefaultConfigType::LegacyPreset); MenuBuilder.EndSection(); }) )
111 Записывает в DetailsViewArgs.OptionsExtender значение OptionsExtender
113 Записывает в JobDetailsPanelWidget значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
115 Вызывает JobDetailsPanelWidget->RegisterInstancedCustomPropertyLayout( UMoviePipelineExecutorJob::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FJobDetailsCustomization::MakeInstance))
119 Вызывает JobDetailsPanelWidget->RegisterInstancedCustomPropertyLayout( UMoviePipelineExecutorShot::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FJobDetailsCustomization::MakeInstance))
123 Вызывает JobDetailsPanelWidget->RegisterInstancedCustomPropertyTypeLayout( FMovieGraphNamedResolution::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMovieGraphNamedResolutionCustomization::MakeInstance))
127 Записывает в PipelineQueueEditorWidget значение SNew(SMoviePipelineQueueEditor) .OnEditConfigRequested(this, &SMoviePipelineQueuePanel::OnEditJobConfigRequested) .OnPresetChosen(this, &SMoviePipelineQueuePanel::OnJobPresetChosen) .OnJobSelectionChanged(this, &SMoviePipelineQueuePanel::OnSelectionChanged)
134 Вызывает GConfig->GetFloat(GQueueSettingsSection, GDetailsSplitterValueKey, DetailsSplitterValue, GEditorPerProjectIni)
135 Записывает в DetailsSplitterValue значение FMath::Clamp(DetailsSplitterValue, 0.05f, 0.95f)
137 Объявляет — const UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
138 Вызывает check(Subsystem)
139 Объявляет — UMoviePipelineQueue* Queue = Subsystem->GetQueue();
140 Вызывает check(Queue)
144 Объявляет — const TArray<UMoviePipelineExecutorJob*> CurrentJobs = Queue->GetJobs();
145 Если (!CurrentJobs.IsEmpty())
147   Вызывает PipelineQueueEditorWidget->SetSelectedJobs({ CurrentJobs[0] })
151 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .Padding(FMargin(0.f, 1.0f)) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) [ SNew(SHorizontalBox) // Toolbar (FToolBarBuilder-generated) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ MakeToolbar() ] // Spacer + SHorizontalBox::Slot() .FillWidth(1.f) [ SNullWidget::NullWidget ] // Queue save/load dropdown (right-aligned, stays outside FToolBarBuilder) + SHorizontalBox::Slot() .Padding(MoviePipeline::ButtonOffset) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ToolTipText(LOCTEXT("QueueManagementButton_Tooltip", "Export the current queue to an asset, or load a previously saved queue.")) .ContentPadding(MoviePipeline::ButtonPadding) .ComboButtonStyle(FMovieRenderPipelineStyle::Get(), "ComboButton") .OnGetMenuContent(this, &SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu) .ForegroundColor(FSlateColor::UseForeground()) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.SaveAsset")) ] + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) [ SNew(STextBlock) .Text(this, &SMoviePipelineQueuePanel::GetQueueMenuButtonText) ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ] // Main queue body + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(QueueDetailsSplitter, SSplitter) .Orientation(EOrientation::Orient_Horizontal) .OnSplitterFinishedResizing(this, &SMoviePipelineQueuePanel::OnDetailsSplitterFinishedResizing) + SSplitter::Slot() .Value(TAttribute<float>::CreateLambda([this](){ return 1.f - DetailsSplitterValue; })) [ PipelineQueueEditorWidget.ToSharedRef() ] + SSplitter::Slot() .Value(TAttribute<float>::CreateLambda([this](){ return DetailsSplitterValue; })) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(1.f, 1.0f)) .Content() [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SMoviePipelineQueuePanel::GetDetailsViewWidgetIndex) .IsEnabled(this, &SMoviePipelineQueuePanel::IsDetailsViewEnabled) + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(6.0f, 2.0f, 2.0f, 0.0f) [ JobDetailsPanelWidget->GetNameAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ JobDetailsPanelWidget->GetFilterAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ JobDetailsPanelWidget.ToSharedRef() ] ] + SWidgetSwitcher::Slot() .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Content() [ SNew(STextBlock) .Text(LOCTEXT("NoJobSelected", "Select a job to view details.")) ] ] ] ] ] ]
```

<a id="sym-514220"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 78 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 78–109

```
77 Захват лямбды — []
79 Объявляет — UMovieRenderGraphEditorSettings* Settings = GetMutableDefault<UMovieRenderGraphEditorSettings>();
81 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DefaultConfigTypeSection", "Default Configuration Type"))
83 Объявляет — auto AddConfigTypeEntry = [&](const FText& Label, EMoviePipelineDefaultConfigType Type) { MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings, Type]() { Settings->DefaultConfigType = Type; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings, Type]() { return Settings->DefaultConfigType == Type; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
104 Вызывает AddConfigTypeEntry(LOCTEXT("ConfigType_Basic", "Basic"), EMoviePipelineDefaultConfigType::Basic)
105 Вызывает AddConfigTypeEntry(LOCTEXT("ConfigType_Graph", "Movie Render Graph"), EMoviePipelineDefaultConfigType::MovieRenderGraph)
106 Вызывает AddConfigTypeEntry(LOCTEXT("ConfigType_Preset", "Legacy Preset"), EMoviePipelineDefaultConfigType::LegacyPreset)
108 Вызывает MenuBuilder.EndSection()
```

<a id="sym-514221"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 84 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302(const FText& Label, EMoviePipelineDefaultConfigType Type)
```

Лямбда AST · строки 84–102

```
83 Захват лямбды — [&]
85 Вызывает MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings, Type]() { Settings->DefaultConfigType = Type; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Settings, Type]() { return Settings->DefaultConfigType == Type; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-514222"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302::__anonecb49f030402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 89 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302::__anonecb49f030402()
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [Settings, Type]
90 Записывает в Settings->DefaultConfigType значение Type
91 Вызывает Settings->SaveConfig()
```

<a id="sym-514223"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302::__anonecb49f030502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 95 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030202::__anonecb49f030302::__anonecb49f030502()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [Settings, Type]
96 Возвращает Settings->DefaultConfigType == Type
```

<a id="sym-514224"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 231 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030602()
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Возвращает 1.f - DetailsSplitterValue
```

<a id="sym-514225"></a>

## SMoviePipelineQueuePanel::Construct::__anonecb49f030702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 236 · function

```
SMoviePipelineQueuePanel::Construct::__anonecb49f030702()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает DetailsSplitterValue
```

<a id="sym-514226"></a>

## SMoviePipelineQueuePanel::MakeToolbar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 284 · function

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::MakeToolbar()
```

AST · строки 284–371

```
286 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
287 Вызывает ToolbarBuilder.SetStyle(&FMovieRenderPipelineStyle::Get(), "MovieRenderPipeline.ToolBar")
288 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
291 Вызывает ToolbarBuilder.BeginSection("SaveFind")
293 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnSaveButtonClicked)), NAME_None, LOCTEXT("SaveQueueButton_Text", "Save"), LOCTEXT("SaveQueueButton_Tooltip", "Save the current queue. If the queue has not been saved before, prompts for a save location."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset"))
300 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnFindInContentBrowserClicked), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::IsFindInContentBrowserEnabled)), NAME_None, LOCTEXT("FindInContentBrowser_Text", "Browse"), LOCTEXT("FindInContentBrowser_Tooltip", "Select the job's level sequence in the Content Browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"))
310 Вызывает ToolbarBuilder.EndSection()
313 Вызывает ToolbarBuilder.BeginSection("AddRender")
315 Объявляет — const FToolBarStyle& ToolBarStyle = ToolbarBuilder.GetStyleSet()->GetWidgetStyle<FToolBarStyle>(ToolbarBuilder.GetStyleName());
317 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Fill) .Padding(ToolBarStyle.ButtonPadding) [ SNew(SPositiveActionButton) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { return PipelineQueueEditorWidget->OnGenerateNewJobFromAssetMenu(); }) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewJob_Text", "Add")) ])
331 Вызывает ToolbarBuilder.AddSeparator()
333 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
334 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnRenderClicked), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::IsRenderEnabled)), NAME_None, TAttribute<FText>::CreateSP(this, &SMoviePipelineQueuePanel::GetRenderButtonLabel), LOCTEXT("RenderQueue_Tooltip", "Render the current queue using the selected render mode."), TAttribute<FSlateIcon>::CreateLambda([this] { return FSlateIcon( FMovieRenderPipelineStyle::Get().GetStyleSetName(), ShouldRenderLocal() ? "MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode" : "MovieRenderPipeline.Icon.RenderRemote"); }))
349 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
351 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SMoviePipelineQueuePanel::OnGenerateRenderMenu), LOCTEXT("RenderOptions_Text", "Options"), LOCTEXT("RenderOptions_Tooltip", "Change the active render mode."), FSlateIcon(), /*bSimpleComboBox*/ true)
360 Вызывает ToolbarBuilder.EndSection()
363 Вызывает ToolbarBuilder.BeginSection("AfterRender")
365 Вызывает ToolbarBuilder.AddWidget( SNew(SMoviePipelineAfterRenderWidget))
368 Вызывает ToolbarBuilder.EndSection()
370 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-514227"></a>

## SMoviePipelineQueuePanel::MakeToolbar::__anonecb49f030802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 324 · function

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::MakeToolbar::__anonecb49f030802()
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [this]
325 Возвращает PipelineQueueEditorWidget->OnGenerateNewJobFromAssetMenu()
```

<a id="sym-514228"></a>

## SMoviePipelineQueuePanel::MakeToolbar::__anonecb49f030902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 342 · function

```
SMoviePipelineQueuePanel::MakeToolbar::__anonecb49f030902
```

Лямбда AST · строки 342–348

```
341 Захват лямбды — [this]
343 Возвращает FSlateIcon( FMovieRenderPipelineStyle::Get().GetStyleSetName(), ShouldRenderLocal() ? "MovieRenderPipeline.QuickRender.Icon.MovieRenderQueueMode" : "MovieRenderPipeline.Icon.RenderRemote")
```

<a id="sym-514229"></a>

## SMoviePipelineQueuePanel::OnDetailsSplitterFinishedResizing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 373 · function

```
void SMoviePipelineQueuePanel::OnDetailsSplitterFinishedResizing()
```

AST · строки 373–383

```
375 Если (!QueueDetailsSplitter.IsValid())
377   Завершает вызов без значения
381 Записывает в DetailsSplitterValue значение QueueDetailsSplitter->SlotAt(1).GetSizeValue()
382 Вызывает GConfig->SetFloat(GQueueSettingsSection, GDetailsSplitterValueKey, DetailsSplitterValue, GEditorPerProjectIni)
```

<a id="sym-514230"></a>

## SMoviePipelineQueuePanel::OnRenderLocalRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 385 · function

```
void SMoviePipelineQueuePanel::OnRenderLocalRequested()
```

Передаёт управление UE::MovieRenderPipelineEditor::Private::PerformLocalRender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает UE::MovieRenderPipelineEditor::Private::PerformLocalRender()
```

<a id="sym-514231"></a>

## SMoviePipelineQueuePanel::IsRenderLocalEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 390 · function

```
bool SMoviePipelineQueuePanel::IsRenderLocalEnabled() const
```

AST · строки 390–394

```
392 Объявляет — const bool bConfigWindowIsOpen = WeakEditorWindow.IsValid();
393 Возвращает UE::MovieRenderPipelineEditor::Private::CanPerformLocalRender() && !bConfigWindowIsOpen
```

<a id="sym-514232"></a>

## SMoviePipelineQueuePanel::OnRenderRemoteRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 396 · function

```
void SMoviePipelineQueuePanel::OnRenderRemoteRequested()
```

AST · строки 396–411

```
398 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
399 Вызывает check(Subsystem)
401 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
402 Объявляет — TSubclassOf<UMoviePipelineExecutorBase> ExecutorClass = ProjectSettings->DefaultRemoteExecutor.TryLoadClass<UMoviePipelineExecutorBase>();
405 Вызывает check(ExecutorClass != nullptr)
407 Вызывает Subsystem->RenderQueueWithExecutor(ExecutorClass)
409 Объявляет — constexpr bool bIsLocal = false;
410 Вызывает FMoviePipelineTelemetry::SendRendersRequestedTelemetry(bIsLocal, Subsystem->GetQueue()->GetJobs())
```

<a id="sym-514233"></a>

## SMoviePipelineQueuePanel::IsRenderRemoteEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 413 · function

```
bool SMoviePipelineQueuePanel::IsRenderRemoteEnabled() const
```

AST · строки 413–434

```
415 Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
416 Вызывает check(Subsystem)
418 Объявляет — const UMovieRenderPipelineProjectSettings* ProjectSettings = GetDefault<UMovieRenderPipelineProjectSettings>();
419 Объявляет — const bool bHasExecutor = ProjectSettings->DefaultRemoteExecutor.TryLoadClass<UMoviePipelineExecutorBase>() != nullptr;
420 Объявляет — const bool bNotRendering = !Subsystem->IsRendering();
421 Объявляет — const bool bConfigWindowIsOpen = WeakEditorWindow.IsValid();
423 Объявляет — bool bAtLeastOneJobAvailable = false;
424 Перебор — for (const UMoviePipelineExecutorJob* Job : Subsystem->GetQueue()->GetJobs())
426   Если (!Job->IsConsumed() && Job->IsEnabled())
428     Записывает в bAtLeastOneJobAvailable значение true
429     Выходит из ближайшего цикла или switch — break;
433 Возвращает bHasExecutor && bNotRendering && bAtLeastOneJobAvailable && !bConfigWindowIsOpen
```

<a id="sym-514234"></a>

## SMoviePipelineQueuePanel::IsRenderEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 436 · function

```
bool SMoviePipelineQueuePanel::IsRenderEnabled() const
```

AST · строки 436–439

```
438 Возвращает IsRenderLocalEnabled() || IsRenderRemoteEnabled()
```

<a id="sym-514235"></a>

## SMoviePipelineQueuePanel::OnGenerateRenderMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 441 · function

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::OnGenerateRenderMenu()
```

AST · строки 441–472

```
443 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
445 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenderLocal_Text", "Render (Local)"), LOCTEXT("RenderLocal_Tooltip", "Renders the current queue in the current process using Play in Editor."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen, /*bIsLocal=*/true), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::IsRenderLocalEnabled), FIsActionChecked::CreateSP(this, &SMoviePipelineQueuePanel::ShouldRenderLocal) ), NAME_None, EUserInterfaceActionType::RadioButton )
458 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenderRemote_Text", "Render (Remote)"), LOCTEXT("RenderRemote_Tooltip", "Renders the current queue in a separate process."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen, /*bIsLocal=*/false), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::IsRenderRemoteEnabled), FIsActionChecked::CreateLambda([this](){ return !ShouldRenderLocal(); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
471 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514236"></a>

## SMoviePipelineQueuePanel::OnGenerateRenderMenu::__anonecb49f030a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 465 · function

```
SMoviePipelineQueuePanel::OnGenerateRenderMenu::__anonecb49f030a02()
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — [this]
465 Возвращает !ShouldRenderLocal()
```

<a id="sym-514237"></a>

## SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 474 · function

```
void SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen(bool bIsLocal)
```

Передаёт управление GConfig->SetBool с аргументами GQueueSettingsSection, GLastQueueRenderWasLocalKey, bIsLocal, GEditorPerProjectIni. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает GConfig->SetBool(GQueueSettingsSection, GLastQueueRenderWasLocalKey, bIsLocal, GEditorPerProjectIni)
```

<a id="sym-514238"></a>

## SMoviePipelineQueuePanel::OnRenderClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 479 · function

```
void SMoviePipelineQueuePanel::OnRenderClicked()
```

AST · строки 479–489

```
481 Если (ShouldRenderLocal())
483   Вызывает OnRenderLocalRequested()
485 Иначе
487   Вызывает OnRenderRemoteRequested()
```

<a id="sym-514239"></a>

## SMoviePipelineQueuePanel::GetRenderButtonLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 491 · function

```
FText SMoviePipelineQueuePanel::GetRenderButtonLabel() const
```

AST · строки 491–496

```
493 Возвращает ShouldRenderLocal() ? LOCTEXT("RenderLocal_Text", "Render (Local)") : LOCTEXT("RenderRemote_Text", "Render (Remote)")
```

<a id="sym-514240"></a>

## SMoviePipelineQueuePanel::ShouldRenderLocal

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 498 · function

```
bool SMoviePipelineQueuePanel::ShouldRenderLocal() const
```

AST · строки 498–514

```
500 Объявляет — bool bLastWasLocal = true;
501 Вызывает GConfig->GetBool(GQueueSettingsSection, GLastQueueRenderWasLocalKey, bLastWasLocal, GEditorPerProjectIni)
504 Если (bLastWasLocal && !IsRenderLocalEnabled() && IsRenderRemoteEnabled())
506   Возвращает false
508 Если (!bLastWasLocal && !IsRenderRemoteEnabled() && IsRenderLocalEnabled())
510   Возвращает true
513 Возвращает bLastWasLocal
```

<a id="sym-514241"></a>

## SMoviePipelineQueuePanel::OnJobPresetChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 516 · function

```
void SMoviePipelineQueuePanel::OnJobPresetChosen(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

AST · строки 516–524

```
518 Объявляет — UMovieRenderPipelineProjectSettings* ProjectSettings = GetMutableDefault<UMovieRenderPipelineProjectSettings>();
519 Если (!InShot.IsValid() && InJob.IsValid())
521   Записывает в ProjectSettings->LastPresetOrigin значение InJob->GetPresetOrigin()
523 Вызывает ProjectSettings->SaveConfig()
```

<a id="sym-514242"></a>

## SMoviePipelineQueuePanel::OnEditJobConfigRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 526 · function

```
void SMoviePipelineQueuePanel::OnEditJobConfigRequested(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

AST · строки 526–609

```
528 Если (!InJob.IsValid())
530   Завершает вызов без значения
534 Если (WeakEditorWindow.IsValid())
536   Объявляет — FWidgetPath ExistingWindowPath;
537   Если (FSlateApplication::Get().FindPathToWidget(WeakEditorWindow.Pin().ToSharedRef(), ExistingWindowPath, EVisibility::All))
539     Вызывает WeakEditorWindow.Pin()->BringToFront()
540     Вызывает FSlateApplication::Get().SetAllUserFocus(ExistingWindowPath, EFocusCause::SetDirectly)
542   Завершает вызов без значения
546 Объявляет — UMovieGraphConfig* GraphToEdit = nullptr;
547 Если (InShot.IsValid() && InShot->IsUsingGraphConfiguration())
549   Записывает в GraphToEdit значение InShot->GetGraphPreset()
550   Если (!GraphToEdit)
552     Записывает в GraphToEdit значение UE::MovieRenderPipelineEditor::Private::GenerateNewShotSubgraph(InJob.Get(), InShot.Get())
553     Если (!GraphToEdit)
555       Завершает вызов без значения
559 Иначе
559   Если (InJob.IsValid() && InJob->IsUsingGraphConfiguration())
561     Записывает в GraphToEdit значение InJob->GetGraphPreset()
564 Если (GraphToEdit)
566   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GraphToEdit)
567   Завершает вызов без значения
571 Объявляет — TSubclassOf<UMoviePipelineConfigBase> ConfigType;
572 Объявляет — UMoviePipelineConfigBase* BasePreset = nullptr;
573 Объявляет — UMoviePipelineConfigBase* BaseConfig = nullptr;
574 Если (InShot.IsValid())
576   Записывает в ConfigType значение UMoviePipelineShotConfig::StaticClass()
577   Записывает в BasePreset значение InShot->GetShotOverridePresetOrigin()
578   Записывает в BaseConfig значение InShot->GetShotOverrideConfiguration()
580 Иначе
582   Записывает в ConfigType значение UMoviePipelinePrimaryConfig::StaticClass()
583   Записывает в BasePreset значение InJob->GetPresetOrigin()
584   Записывает в BaseConfig значение InJob->GetConfiguration()
587 Объявляет — TSharedRef<SWindow> EditorWindow = SNew(SWindow) .ClientSize(FVector2D(700, 600));
591 Объявляет — TSharedRef<SMoviePipelineConfigPanel> ConfigEditorPanel = SNew(SMoviePipelineConfigPanel, ConfigType) .Job(InJob) .Shot(InShot) .OnConfigurationModified(this, &SMoviePipelineQueuePanel::OnConfigUpdatedForJob) .OnConfigurationSetToPreset(this, &SMoviePipelineQueuePanel::OnConfigUpdatedForJobToPreset) .BasePreset(BasePreset) .BaseConfig(BaseConfig);
600 Вызывает EditorWindow->SetContent(ConfigEditorPanel)
602 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
603 Если (ParentWindow.IsValid())
605   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(EditorWindow, ParentWindow.ToSharedRef())
608 Записывает в WeakEditorWindow значение EditorWindow
```

<a id="sym-514243"></a>

## SMoviePipelineQueuePanel::OnConfigWindowClosed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 611 · function

```
void SMoviePipelineQueuePanel::OnConfigWindowClosed()
```

AST · строки 611–617

```
613 Если (WeakEditorWindow.IsValid())
615   Вызывает WeakEditorWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-514244"></a>

## SMoviePipelineQueuePanel::OnConfigUpdatedForJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 619 · function

```
void SMoviePipelineQueuePanel::OnConfigUpdatedForJob(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

AST · строки 619–640

```
621 Если (InJob.IsValid())
623   Если (InShot.IsValid())
625     Если (UMoviePipelineShotConfig* ShotConfig = Cast<UMoviePipelineShotConfig>(InConfig))
627       Вызывает InShot->SetShotOverrideConfiguration(ShotConfig)
630   Иначе
632     Если (UMoviePipelinePrimaryConfig* PrimaryConfig = Cast<UMoviePipelinePrimaryConfig>(InConfig))
634       Вызывает InJob->SetConfiguration(PrimaryConfig)
639 Вызывает OnConfigWindowClosed()
```

<a id="sym-514245"></a>

## SMoviePipelineQueuePanel::OnConfigUpdatedForJobToPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 642 · function

```
void SMoviePipelineQueuePanel::OnConfigUpdatedForJobToPreset(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

AST · строки 642–664

```
644 Если (InJob.IsValid())
646   Если (InShot.IsValid())
648     Если (UMoviePipelineShotConfig* ShotConfig = Cast<UMoviePipelineShotConfig>(InConfig))
650       Вызывает InShot->SetShotOverridePresetOrigin(ShotConfig)
653   Иначе
655     Если (UMoviePipelinePrimaryConfig* PrimaryConfig = Cast<UMoviePipelinePrimaryConfig>(InConfig))
657       Вызывает InJob->SetPresetOrigin(PrimaryConfig)
662 Вызывает OnJobPresetChosen(InJob, InShot)
663 Вызывает OnConfigWindowClosed()
```

<a id="sym-514246"></a>

## SMoviePipelineQueuePanel::OnSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 666 · function

```
void SMoviePipelineQueuePanel::OnSelectionChanged(const TArray<UMoviePipelineExecutorJob * > & InSelectedJobs,const TArray<UMoviePipelineExecutorShot * > & InSelectedShots)
```

AST · строки 666–681

```
669 Объявляет — TArray<UObject*> ObjectsToDisplay;
670 Если (!InSelectedShots.IsEmpty())
672   Вызывает ObjectsToDisplay.Append(InSelectedShots)
674 Иначе
676   Вызывает ObjectsToDisplay.Append(InSelectedJobs)
679 Вызывает JobDetailsPanelWidget->SetObjects(ObjectsToDisplay)
680 Записывает в NumSelectedJobs значение InSelectedJobs.Num()
```

<a id="sym-514247"></a>

## SMoviePipelineQueuePanel::GetDetailsViewWidgetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 683 · function

```
int32 SMoviePipelineQueuePanel::GetDetailsViewWidgetIndex() const
```

Результат определяет оператор == для левого операнда NumSelectedJobs и правого операнда 0.

AST · строки 683–686

```
685 Возвращает NumSelectedJobs == 0
```

<a id="sym-514248"></a>

## SMoviePipelineQueuePanel::IsDetailsViewEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 688 · function

```
bool SMoviePipelineQueuePanel::IsDetailsViewEnabled() const
```

AST · строки 688–702

```
690 Объявляет — TArray<TWeakObjectPtr<UObject>> OutObjects = JobDetailsPanelWidget->GetSelectedObjects();
692 Перебор — for (const TWeakObjectPtr<UObject>& Object : OutObjects)
694   Объявляет — const UMoviePipelineExecutorJob* Job = Cast<UMoviePipelineExecutorJob>(Object);
695   Если (Job && Job->IsConsumed())
697     Возвращает false
701 Возвращает true
```

<a id="sym-514249"></a>

## SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 704 · function

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu()
```

AST · строки 704–781

```
706 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
708 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
711 Объявляет — static const FText NoLoadedQueueText = LOCTEXT("NoLoadedQueue", "None");
712 Объявляет — static const FText LoadedQueueFormatText = LOCTEXT("CurrentQueueFormat", "Current Queue: {0}");
713 Объявляет — const FString QueueName = GetQueueOriginName();
714 Объявляет — const FText LoadedQueueName = FText::Format( LoadedQueueFormatText, !QueueName.IsEmpty() ? FText::FromString(QueueName) : NoLoadedQueueText);
717 Вызывает MenuBuilder.AddMenuEntry( LoadedQueueName, LoadedQueueName, FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::None )
728 Вызывает MenuBuilder.AddMenuSeparator()
730 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveQueue_Text", "Save Queue"), LOCTEXT("SaveQueue_Tip", "Save the current configuration in its existing preset which can be shared between multiple jobs, or imported later as the base of a new configuration."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction( FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnSaveAsset), FCanExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::IsQueueDirty) ) )
740 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsQueue_Text", "Save Queue As"), LOCTEXT("SaveAsQueue_Tip", "Save the current configuration as a new preset that can be shared between multiple jobs, or imported later as the base of a new configuration."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAssetAs"), FUIAction(FExecuteAction::CreateSP(this, &SMoviePipelineQueuePanel::OnSaveAsAsset)) )
747 Объявляет — FAssetPickerConfig AssetPickerConfig;
749 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
750 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
751 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
752 Записывает в AssetPickerConfig.bAllowNullSelection значение false
753 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
754 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
755 Записывает в AssetPickerConfig.bAllowDragging значение false
756 Записывает в AssetPickerConfig.bCanShowClasses значение false
757 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
758 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
759 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
761 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoQueueAssets_Warning", "No Queues Found")
762 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMoviePipelineQueue::StaticClass()->GetClassPathName())
763 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
764 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SMoviePipelineQueuePanel::OnImportSavedQueueAsset)
767 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LoadQueue_MenuSection", "Import Queue"))
769 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
776 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
778 Вызывает MenuBuilder.EndSection()
780 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-514250"></a>

## SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu::__anonecb49f030b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 723 · function

```
SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu::__anonecb49f030b02()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — []
723 Возвращает false
```

<a id="sym-514251"></a>

## SMoviePipelineQueuePanel::GetQueueMenuButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 783 · function

```
FText SMoviePipelineQueuePanel::GetQueueMenuButtonText() const
```

AST · строки 783–793

```
785 Объявляет — FText QueueName = FText::FromString(GetQueueOriginName());
786 Если (QueueName.IsEmpty())
788   Записывает в QueueName значение LOCTEXT("QueueSaveMenuUnsavedConfig_Text", "Unsaved Queue")
790 Возвращает FText::Format(FText::FromString(TEXT("{0}{1}")), QueueName, FText::FromString(IsQueueDirty() ? TEXT(" *") : TEXT("")))
```

<a id="sym-514252"></a>

## SMoviePipelineQueuePanel::OnSaveAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 795 · function

```
void SMoviePipelineQueuePanel::OnSaveAsset()
```

Передаёт управление UE::MovieRenderPipelineEditor::Private::SaveQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает UE::MovieRenderPipelineEditor::Private::SaveQueue()
```

<a id="sym-514253"></a>

## SMoviePipelineQueuePanel::OnSaveAsAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 800 · function

```
void SMoviePipelineQueuePanel::OnSaveAsAsset()
```

Передаёт управление UE::MovieRenderPipelineEditor::Private::SaveQueueAs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает UE::MovieRenderPipelineEditor::Private::SaveQueueAs()
```

<a id="sym-514254"></a>

## SMoviePipelineQueuePanel::OnImportSavedQueueAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 805 · function

```
void SMoviePipelineQueuePanel::OnImportSavedQueueAsset(const FAssetData & InPresetAsset) const
```

AST · строки 805–809

```
807 Вызывает FSlateApplication::Get().DismissAllMenus()
808 Вызывает UE::MovieRenderPipelineEditor::Private::ImportSavedQueueAsset(InPresetAsset)
```

<a id="sym-514255"></a>

## SMoviePipelineQueuePanel::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 811 · function

```
bool SMoviePipelineQueuePanel::IsQueueDirty() const
```

Возвращает результат UE::MovieRenderPipelineEditor::Private::IsQueueDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает UE::MovieRenderPipelineEditor::Private::IsQueueDirty()
```

<a id="sym-514256"></a>

## SMoviePipelineQueuePanel::GetQueueOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 816 · function

```
FString SMoviePipelineQueuePanel::GetQueueOriginName() const
```

Возвращает результат UE::MovieRenderPipelineEditor::Private::GetQueueOriginName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает UE::MovieRenderPipelineEditor::Private::GetQueueOriginName()
```

<a id="sym-514257"></a>

## SMoviePipelineQueuePanel::OnSaveButtonClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 821 · function

```
void SMoviePipelineQueuePanel::OnSaveButtonClicked()
```

Передаёт управление UE::MovieRenderPipelineEditor::Private::SaveQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 821–825

```
824 Вызывает UE::MovieRenderPipelineEditor::Private::SaveQueue()
```

<a id="sym-514258"></a>

## SMoviePipelineQueuePanel::OnFindInContentBrowserClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 827 · function

```
void SMoviePipelineQueuePanel::OnFindInContentBrowserClicked()
```

AST · строки 827–838

```
829 Перебор — for (UMoviePipelineExecutorJob* Job : PipelineQueueEditorWidget->GetSelectedJobs())
831   Если (UObject* SequenceAsset = Job->Sequence.TryLoad())
833     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
834     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ SequenceAsset }))
835     Завершает вызов без значения
```

<a id="sym-514259"></a>

## SMoviePipelineQueuePanel::IsFindInContentBrowserEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.cpp, строка 840 · function

```
bool SMoviePipelineQueuePanel::IsFindInContentBrowserEnabled() const
```

AST · строки 840–850

```
842 Перебор — for (const UMoviePipelineExecutorJob* Job : PipelineQueueEditorWidget->GetSelectedJobs())
844   Если (Job->Sequence.IsValid())
846     Возвращает true
849 Возвращает false
```

<a id="sym-514260"></a>

## SMoviePipelineQueuePanel::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 25 · function

```
SMoviePipelineQueuePanel::SLATE_BEGIN_ARGS(SMoviePipelineQueuePanel)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-514261"></a>

## SMoviePipelineQueuePanel::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 26 · prototype

```
SMoviePipelineQueuePanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-514262"></a>

## SMoviePipelineQueuePanel::OnRenderLocalRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 32 · prototype

```
void SMoviePipelineQueuePanel::OnRenderLocalRequested()
```

[Разбор связанной реализации](symbols-0515.md#sym-514230)

Комментарий исходника

```
Kicks off a local (in-process) render of the queue.
```

<a id="sym-514263"></a>

## SMoviePipelineQueuePanel::IsRenderLocalEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 33 · prototype

```
bool SMoviePipelineQueuePanel::IsRenderLocalEnabled() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514231)

<a id="sym-514264"></a>

## SMoviePipelineQueuePanel::OnRenderRemoteRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 36 · prototype

```
void SMoviePipelineQueuePanel::OnRenderRemoteRequested()
```

[Разбор связанной реализации](symbols-0515.md#sym-514232)

Комментарий исходника

```
Kicks off a remote render of the queue via the configured executor.
```

<a id="sym-514265"></a>

## SMoviePipelineQueuePanel::IsRenderRemoteEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 37 · prototype

```
bool SMoviePipelineQueuePanel::IsRenderRemoteEnabled() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514233)

<a id="sym-514266"></a>

## SMoviePipelineQueuePanel::IsRenderEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 40 · prototype

```
bool SMoviePipelineQueuePanel::IsRenderEnabled() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514234)

Комментарий исходника

```
Returns true if any render option (local or remote) is currently available.
```

<a id="sym-514267"></a>

## SMoviePipelineQueuePanel::OnGenerateRenderMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 43 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::OnGenerateRenderMenu()
```

[Разбор связанной реализации](symbols-0515.md#sym-514235)

Комментарий исходника

```
Builds the render mode dropdown menu (local/remote).
```

<a id="sym-514268"></a>

## SMoviePipelineQueuePanel::OnRenderClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 46 · prototype

```
void SMoviePipelineQueuePanel::OnRenderClicked()
```

[Разбор связанной реализации](symbols-0515.md#sym-514238)

Комментарий исходника

```
Invokes the effective render mode shown on the primary render button.
```

<a id="sym-514269"></a>

## SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 49 · prototype

```
void SMoviePipelineQueuePanel::OnRenderModeMenuEntryChosen(bool bIsLocal)
```

[Разбор связанной реализации](symbols-0515.md#sym-514237)

Комментарий исходника

```
Records the chosen render mode.
```

<a id="sym-514270"></a>

## SMoviePipelineQueuePanel::GetRenderButtonLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 52 · prototype

```
FText SMoviePipelineQueuePanel::GetRenderButtonLabel() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514239)

Комментарий исходника

```
Returns the last-chosen render mode for display on the Render button.
```

<a id="sym-514271"></a>

## SMoviePipelineQueuePanel::ShouldRenderLocal

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 55 · prototype

```
bool SMoviePipelineQueuePanel::ShouldRenderLocal() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514240)

Комментарий исходника

```
Returns whether a render (via the Render button) should perform a local render (vs. a remote render).
```

<a id="sym-514272"></a>

## SMoviePipelineQueuePanel::OnEditJobConfigRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 58 · prototype

```
void SMoviePipelineQueuePanel::OnEditJobConfigRequested(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

[Разбор связанной реализации](symbols-0515.md#sym-514242)

Комментарий исходника

```
Opens the config editor (graph or legacy) for the given job/shot.
```

<a id="sym-514273"></a>

## SMoviePipelineQueuePanel::OnJobPresetChosen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 61 · prototype

```
void SMoviePipelineQueuePanel::OnJobPresetChosen(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot)
```

[Разбор связанной реализации](symbols-0515.md#sym-514241)

Комментарий исходника

```
Called when an existing preset is chosen for a job or shot.
```

<a id="sym-514274"></a>

## SMoviePipelineQueuePanel::OnConfigUpdatedForJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 64 · prototype

```
void SMoviePipelineQueuePanel::OnConfigUpdatedForJob(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0515.md#sym-514244)

Комментарий исходника

```
Applies a modified config back to the owning job/shot.
```

<a id="sym-514275"></a>

## SMoviePipelineQueuePanel::OnConfigUpdatedForJobToPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 67 · prototype

```
void SMoviePipelineQueuePanel::OnConfigUpdatedForJobToPreset(TWeakObjectPtr<UMoviePipelineExecutorJob> InJob,TWeakObjectPtr<UMoviePipelineExecutorShot> InShot,UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0515.md#sym-514245)

Комментарий исходника

```
Applies a preset-based config back to the owning job/shot.
```

<a id="sym-514276"></a>

## SMoviePipelineQueuePanel::OnConfigWindowClosed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 70 · prototype

```
void SMoviePipelineQueuePanel::OnConfigWindowClosed()
```

[Разбор связанной реализации](symbols-0515.md#sym-514243)

Комментарий исходника

```
Destroys the currently open config editor window.
```

<a id="sym-514277"></a>

## SMoviePipelineQueuePanel::OnSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 73 · prototype

```
void SMoviePipelineQueuePanel::OnSelectionChanged(const TArray<UMoviePipelineExecutorJob * > & InSelectedJobs,const TArray<UMoviePipelineExecutorShot * > & InSelectedShots)
```

[Разбор связанной реализации](symbols-0515.md#sym-514246)

Комментарий исходника

```
Responds to job/shot selection changes in the queue editor.
```

<a id="sym-514278"></a>

## SMoviePipelineQueuePanel::GetDetailsViewWidgetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 76 · prototype

```
int32 SMoviePipelineQueuePanel::GetDetailsViewWidgetIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514247)

Комментарий исходника

```
Returns the widget-switcher index: 0 for details view, 1 for "no selection" placeholder.
```

<a id="sym-514279"></a>

## SMoviePipelineQueuePanel::IsDetailsViewEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 77 · prototype

```
bool SMoviePipelineQueuePanel::IsDetailsViewEnabled() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514248)

<a id="sym-514280"></a>

## SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 80 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::OnGenerateSavedQueuesMenu()
```

[Разбор связанной реализации](symbols-0515.md#sym-514249)

Комментарий исходника

```
Builds the save/load queue dropdown menu.
```

<a id="sym-514281"></a>

## SMoviePipelineQueuePanel::GetQueueMenuButtonText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 81 · prototype

```
FText SMoviePipelineQueuePanel::GetQueueMenuButtonText() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514251)

<a id="sym-514282"></a>

## SMoviePipelineQueuePanel::OnSaveButtonClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 84 · prototype

```
void SMoviePipelineQueuePanel::OnSaveButtonClicked()
```

[Разбор связанной реализации](symbols-0515.md#sym-514257)

Комментарий исходника

```
Saves the queue (Save As if unsaved, Save if already saved).
```

<a id="sym-514283"></a>

## SMoviePipelineQueuePanel::OnFindInContentBrowserClicked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 87 · prototype

```
void SMoviePipelineQueuePanel::OnFindInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-0515.md#sym-514258)

Комментарий исходника

```
Selects the selected job's level sequence in the Content Browser.
```

<a id="sym-514284"></a>

## SMoviePipelineQueuePanel::IsFindInContentBrowserEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 90 · prototype

```
bool SMoviePipelineQueuePanel::IsFindInContentBrowserEnabled() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514259)

Комментарий исходника

```
Returns true when a job with a valid sequence is selected.
```

<a id="sym-514285"></a>

## SMoviePipelineQueuePanel::MakeToolbar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 93 · prototype

```
TSharedRef<SWidget> SMoviePipelineQueuePanel::MakeToolbar()
```

[Разбор связанной реализации](symbols-0515.md#sym-514226)

Комментарий исходника

```
Builds the main toolbar using FToolBarBuilder.
```

<a id="sym-514286"></a>

## SMoviePipelineQueuePanel::OnDetailsSplitterFinishedResizing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 96 · prototype

```
void SMoviePipelineQueuePanel::OnDetailsSplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-0515.md#sym-514229)

Комментарий исходника

```
Persists the details splitter slot value to GEditorPerProjectIni when the user finishes dragging.
```

<a id="sym-514287"></a>

## SMoviePipelineQueuePanel::OnSaveAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 99 · prototype

```
void SMoviePipelineQueuePanel::OnSaveAsset()
```

[Разбор связанной реализации](symbols-0515.md#sym-514252)

Комментарий исходника

```
Thin wrappers that delegate to utils and handle Slate-specific concerns (e.g. menu dismissal).
```

<a id="sym-514288"></a>

## SMoviePipelineQueuePanel::OnSaveAsAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 100 · prototype

```
void SMoviePipelineQueuePanel::OnSaveAsAsset()
```

[Разбор связанной реализации](symbols-0515.md#sym-514253)

<a id="sym-514289"></a>

## SMoviePipelineQueuePanel::OnImportSavedQueueAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 101 · prototype

```
void SMoviePipelineQueuePanel::OnImportSavedQueueAsset(const FAssetData & InPresetAsset) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514254)

<a id="sym-514290"></a>

## SMoviePipelineQueuePanel::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 102 · prototype

```
bool SMoviePipelineQueuePanel::IsQueueDirty() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514255)

<a id="sym-514291"></a>

## SMoviePipelineQueuePanel::GetQueueOriginName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueuePanel.h, строка 103 · prototype

```
FString SMoviePipelineQueuePanel::GetQueueOriginName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514256)

<a id="sym-514292"></a>

## SMoviePipelineQueueTabContent::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueTabContent.cpp, строка 12 · function

```
void SMoviePipelineQueueTabContent::Construct(const FArguments & InArgs)
```

AST · строки 12–25

```
14 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, SMoviePipelineQueuePanel) ]
21 Если (FEngineAnalytics::IsAvailable())
23   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MoviePipeline.QueueTabOpened"))
```

<a id="sym-514293"></a>

## SMoviePipelineQueueTabContent::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueTabContent.h, строка 14 · function

```
SMoviePipelineQueueTabContent::SLATE_BEGIN_ARGS(SMoviePipelineQueueTabContent)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-514294"></a>

## SMoviePipelineQueueTabContent::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Widgets/SMoviePipelineQueueTabContent.h, строка 15 · prototype

```
SMoviePipelineQueueTabContent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-514295"></a>

## UMovieGraphConfigFactory::UMovieGraphConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphConfigFactory.h, строка 17 · prototype

```
UE_API UMovieGraphConfigFactory::UMovieGraphConfigFactory()
```

[Разбор связанной реализации](symbols-0514.md#sym-513201)

<a id="sym-514296"></a>

## UMovieGraphConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphConfigFactory.h, строка 20 · prototype

```
UE_API UObject * UMovieGraphConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0514.md#sym-513202)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-514297"></a>

## UMovieGraphConfigFactory::AddSubgraphNodeToGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphConfigFactory.h, строка 28 · prototype

```
UE_API void UMovieGraphConfigFactory::AddSubgraphNodeToGraph(UMovieGraphConfig * InTargetGraph) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513203)

Комментарий исходника

```
If the factory was created with an InitialSubgraphAsset, adds a subgraph node pointing to InitialSubgraphAsset to the target graph, and
connects it up to the Inputs and Outputs nodes.
```

<a id="sym-514298"></a>

## UMovieGraphQuickRenderSubsystem::BeginQuickRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 32 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::BeginQuickRender(const EMovieGraphQuickRenderMode InQuickRenderMode,const UMovieGraphQuickRenderModeSettings * InQuickRenderSettings)
```

[Разбор связанной реализации](symbols-0514.md#sym-513213)

Комментарий исходника

```
Begins a quick render using the provided mode and settings.
```

<a id="sym-514299"></a>

## UMovieGraphQuickRenderSubsystem::PlayLastRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 39 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::PlayLastRender()
```

[Разбор связанной реализации](symbols-0514.md#sym-513216)

Комментарий исходника

```
Plays the last render that Quick Render generated, using the settings specified in Editor Preferences. If no render has been
generated in this editor session yet, this does nothing.
```

<a id="sym-514300"></a>

## UMovieGraphQuickRenderSubsystem::CanPlayLastRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 43 · prototype

```
UE_API bool UMovieGraphQuickRenderSubsystem::CanPlayLastRender()
```

[Разбор связанной реализации](symbols-0514.md#sym-513217)

Комментарий исходника

```
Determines if the last render can be played (ie, whether a render has been performed in the current editor session or not).
```

<a id="sym-514301"></a>

## UMovieGraphQuickRenderSubsystem::OpenOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 50 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::OpenOutputDirectory(const UMovieGraphQuickRenderModeSettings * InQuickRenderSettings)
```

[Разбор связанной реализации](symbols-0514.md#sym-513218)

Комментарий исходника

```
Opens the output directory that Quick Render will save media into. This is sourced from the graph that is used for rendering, which is why
settings need to be provided.
```

<a id="sym-514302"></a>

## UMovieGraphQuickRenderSubsystem::GetQuickRenderGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 104 · prototype

```
UE_API UMovieGraphConfig * UMovieGraphQuickRenderSubsystem::GetQuickRenderGraph(UMovieGraphConfig * InUserSpecifiedGraph,TMap<TObjectPtr<UMovieGraphConfig>,TObjectPtr<UMovieGraphConfig>> & OutOriginalToDupeMap)
```

[Разбор связанной реализации](symbols-0514.md#sym-513219)

Комментарий исходника

```
Gets the graph that should be used for the quick render. This will be a duplicate of either the user-specified graph or the default quick render graph.
OutOriginalToDupeMap will provide a mapping of the pre-duplicate -> duplicate graphs (may contain multiple graphs if subgraphs are involved).
```

<a id="sym-514303"></a>

## UMovieGraphQuickRenderSubsystem::GenerateAndPopulateQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 107 · prototype

```
UE_API bool UMovieGraphQuickRenderSubsystem::GenerateAndPopulateQueue(TObjectPtr<UMoviePipelineQueue> & OutQueue,TObjectPtr<UMoviePipelineExecutorJob> & OutJob,TObjectPtr<const UMovieGraphQuickRenderModeSettings> InQuickRenderSettings)
```

[Разбор связанной реализации](symbols-0514.md#sym-513220)

Комментарий исходника

```
Generates a new queue for use with Quick Render. Adds a job to the queue, specifies the graph, and all other setup required to get the queue operational.
```

<a id="sym-514304"></a>

## UMovieGraphQuickRenderSubsystem::PerformPostRenderCleanup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 110 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::PerformPostRenderCleanup()
```

[Разбор связанной реализации](symbols-0514.md#sym-513221)

Комментарий исходника

```
Performs the required post-render clean-up, mostly clearing out temporary data members.
```

<a id="sym-514305"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 113 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph(const UWorld * InEditorWorld)
```

[Разбор связанной реализации](symbols-0514.md#sym-513222)

Комментарий исходника

```
Applies all necessary updates to the duplicated graph to prepare it for a quick render (adjusting start/end frames, etc).
```

<a id="sym-514306"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 116 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorVisibility(const UWorld * InEditorWorld)
```

[Разбор связанной реализации](symbols-0514.md#sym-513225)

Комментарий исходника

```
Helper for ApplyQuickRenderUpdatesToDuplicateGraph() that applies actor editor visibility (by injecting a visibility modifier into the graph).
```

<a id="sym-514307"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorOnlyActorVisibility

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 119 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyEditorOnlyActorVisibility(const UWorld * InEditorWorld)
```

[Разбор связанной реализации](symbols-0514.md#sym-513226)

Комментарий исходника

```
Helper for ApplyQuickRenderUpdatesToDuplicateGraph() that applies editor-only actor visibility (by injecting a visibility modifier into the graph).
```

<a id="sym-514308"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyOcio

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 122 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_ApplyOcio(const FOpenColorIODisplayConfiguration * InOcioConfiguration)
```

[Разбор связанной реализации](symbols-0514.md#sym-513227)

Комментарий исходника

```
Helper for ApplyQuickRenderUpdatesToDuplicateGraph() that applies viewport OCIO (by injecting overrides to file output and renderer nodes into the graph).
```

<a id="sym-514309"></a>

## UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_Scalability

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 125 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::ApplyQuickRenderUpdatesToDuplicateGraph_Scalability()
```

[Разбор связанной реализации](symbols-0514.md#sym-513228)

Комментарий исходника

```
Helper for ApplyQuickRenderUpdatesToDuplicateGraph() that applies viewport scalability if the graph didn't specify an explicit scalability setting.
```

<a id="sym-514310"></a>

## UMovieGraphQuickRenderSubsystem::AddNewCollectionWithVisibilityModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 133 · prototype

```
QueryType * UMovieGraphQuickRenderSubsystem::AddNewCollectionWithVisibilityModifier(const FString & InOperationName,const bool bModifierShouldHide,const bool bProcessEditorOnlyActors=false)
```

[Разбор связанной реализации](symbols-0514.md#sym-513229)

Комментарий исходника

```
Adds a new collection + visibility modifier to the graph used for Quick Render. The operation name should be unique. The modifier can be
specified to either hide or show the actors in the collection, and can optionally process editor-only actors. Returns the collection query,
which can then be updated to include the actors that should be affected.
```

<a id="sym-514311"></a>

## UMovieGraphQuickRenderSubsystem::InjectNodeIntoBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 136 · prototype

```
UE_API UMovieGraphNode * UMovieGraphQuickRenderSubsystem::InjectNodeIntoBranch(const TSubclassOf<UMovieGraphNode> NodeType,const FName & InBranchName) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513230)

Комментарий исходника

```
Injects a new node in the furthest-downstream position within the specified branch in the duplicated graph.
```

<a id="sym-514312"></a>

## UMovieGraphQuickRenderSubsystem::AreModePrerequisitesMet

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 139 · prototype

```
UE_API bool UMovieGraphQuickRenderSubsystem::AreModePrerequisitesMet() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513231)

Комментарий исходника

```
Determines if the prerequisites for the given mode are met.
```

<a id="sym-514313"></a>

## UMovieGraphQuickRenderSubsystem::CachePrePieData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 142 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::CachePrePieData(UWorld * InEditorWorld)
```

[Разбор связанной реализации](symbols-0514.md#sym-513232)

Комментарий исходника

```
Caches any necessary data before PIE starts. Stored in the CachedPrePieData member variable.
```

<a id="sym-514314"></a>

## UMovieGraphQuickRenderSubsystem::RestorePreRenderState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 145 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::RestorePreRenderState()
```

[Разбор связанной реализации](symbols-0514.md#sym-513233)

Комментарий исходника

```
Handles restoring data after PIE ends.
```

<a id="sym-514315"></a>

## UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 151 · prototype

```
UE_API ULevelSequence * UMovieGraphQuickRenderSubsystem::SetUpRenderingLevelSequence() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513234)

Комментарий исходника

```
Returns the current level sequence active in Sequencer, or sets up a new level sequence for rendering (depending on the mode that
Quick Render is using).
```

<a id="sym-514316"></a>

## UMovieGraphQuickRenderSubsystem::SetUpUtilityLevelSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 157 · prototype

```
UE_API ULevelSequence * UMovieGraphQuickRenderSubsystem::SetUpUtilityLevelSequence() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513236)

Комментарий исходника

```
Returns a new level sequence used for utility purposes (like overriding the camera in use, or changing level
visibility). It will be injected into the rendering level sequence as a subsequence.
```

<a id="sym-514317"></a>

## UMovieGraphQuickRenderSubsystem::SetUpAllLevelSequences

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 163 · prototype

```
UE_API bool UMovieGraphQuickRenderSubsystem::SetUpAllLevelSequences()
```

[Разбор связанной реализации](symbols-0514.md#sym-513237)

Комментарий исходника

```
Populates both the rendering and utility level sequences, and assigns them to the relevant members. Returns true if everything could be set
up, otherwise false.
```

<a id="sym-514318"></a>

## UMovieGraphQuickRenderSubsystem::GetWorldOfType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 166 · prototype

```
UE_API UWorld * UMovieGraphQuickRenderSubsystem::GetWorldOfType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513238)

Комментарий исходника

```
Gets the first world found of the specified type.
```

<a id="sym-514319"></a>

## UMovieGraphQuickRenderSubsystem::GetPlaybackRange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 172 · prototype

```
UE_API TRange<FFrameNumber> UMovieGraphQuickRenderSubsystem::GetPlaybackRange()
```

[Разбор связанной реализации](symbols-0514.md#sym-513239)

Комментарий исходника

```
Gets the explicitly-set playback range of the level sequence being rendered (set either by a selection in Sequencer, or custom start/end
frames). If using the unaltered playback range of the level sequence, this will return an empty range.
```

<a id="sym-514320"></a>

## UMovieGraphQuickRenderSubsystem::ConvertSubSequenceFrameToRootFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 178 · prototype

```
UE_API FFrameNumber UMovieGraphQuickRenderSubsystem::ConvertSubSequenceFrameToRootFrame(const int32 FrameNum) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513240)

Комментарий исходника

```
Converts a frame number in the focused level sequence to the equivalent in the root level sequence. If the focused and root level sequences
are the same, this just returns the provided frame number. The "focused" level sequence might be a subsequence, for example.
```

<a id="sym-514321"></a>

## UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 181 · prototype

```
UE_API void UMovieGraphQuickRenderSubsystem::PerformPreRenderSetup(UWorld * InEditorWorld)
```

[Разбор связанной реализации](symbols-0514.md#sym-513241)

Комментарий исходника

```
Does any setup needed in the PIE world prior to the render starting.
```

<a id="sym-514322"></a>

## UMovieGraphQuickRenderSubsystem::IsViewportLookFlagActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Graph/MovieGraphQuickRender.h, строка 184 · prototype

```
UE_API bool UMovieGraphQuickRenderSubsystem::IsViewportLookFlagActive(const EMovieGraphQuickRenderViewportLookFlags ViewportLookFlag) const
```

[Разбор связанной реализации](symbols-0514.md#sym-513245)

Комментарий исходника

```
Determines if the given viewport look flag is currently active.
```

<a id="sym-514323"></a>

## UMoviePipelinePrimaryConfigFactory::UMoviePipelinePrimaryConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 16 · prototype

```
UE_API UMoviePipelinePrimaryConfigFactory::UMoviePipelinePrimaryConfigFactory()
```

[Разбор связанной реализации](symbols-0514.md#sym-513485)

<a id="sym-514324"></a>

## UMoviePipelinePrimaryConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 18 · prototype

```
UE_API UObject * UMoviePipelinePrimaryConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0514.md#sym-513486)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-514325"></a>

## UMoviePipelinePrimaryConfigFactory::GetMenuCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 19 · prototype

```
UE_API uint32 UMoviePipelinePrimaryConfigFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513487)

<a id="sym-514326"></a>

## UMoviePipelineShotConfigFactory::UMoviePipelineShotConfigFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 29 · prototype

```
UE_API UMoviePipelineShotConfigFactory::UMoviePipelineShotConfigFactory()
```

[Разбор связанной реализации](symbols-0514.md#sym-513488)

<a id="sym-514327"></a>

## UMoviePipelineShotConfigFactory::FactoryCreateNew

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 31 · prototype

```
UE_API UObject * UMoviePipelineShotConfigFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0514.md#sym-513489)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-514328"></a>

## UMoviePipelineShotConfigFactory::GetMenuCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineConfigFactory.h, строка 32 · prototype

```
UE_API uint32 UMoviePipelineShotConfigFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513490)

<a id="sym-514329"></a>

## UMoviePipelineEditorBlueprintLibrary::ExportConfigToAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 29 · prototype

```
UE_API bool UMoviePipelineEditorBlueprintLibrary::ExportConfigToAsset(const UMoviePipelinePrimaryConfig * InConfig,const FString & InPackagePath,const FString & InFileName,const bool bInSaveAsset,UMoviePipelinePrimaryConfig * & OutAsset,FText & OutErrorReason)
```

[Разбор связанной реализации](symbols-0514.md#sym-513491)

<a id="sym-514330"></a>

## UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 33 · prototype

```
UE_API bool UMoviePipelineEditorBlueprintLibrary::IsMapValidForRemoteRender(const TArray<UMoviePipelineExecutorJob * > & InJobs)
```

[Разбор связанной реализации](symbols-0514.md#sym-513492)

Комментарий исходника

```
Checks to see if any of the Jobs try to point to maps that wouldn't be valid on a remote render (ie: unsaved maps)
```

<a id="sym-514331"></a>

## UMoviePipelineEditorBlueprintLibrary::WarnUserOfUnsavedMap

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 37 · prototype

```
UE_API void UMoviePipelineEditorBlueprintLibrary::WarnUserOfUnsavedMap()
```

[Разбор связанной реализации](symbols-0514.md#sym-513493)

Комментарий исходника

```
Pop a dialog box that specifies that they cannot render due to never saved map. Only shows OK button.
```

<a id="sym-514332"></a>

## UMoviePipelineEditorBlueprintLibrary::SaveQueueToManifestFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 41 · prototype

```
UE_API UMoviePipelineQueue * UMoviePipelineEditorBlueprintLibrary::SaveQueueToManifestFile(UMoviePipelineQueue * InPipelineQueue,FString & OutManifestFilePath)
```

[Разбор связанной реализации](symbols-0514.md#sym-513494)

Комментарий исходника

```
Take the specified Queue, duplicate it and write it to disk in the ../Saved/MovieRenderPipeline/ folder. Returns the duplicated queue.
```

<a id="sym-514333"></a>

## UMoviePipelineEditorBlueprintLibrary::ConvertManifestFileToString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 45 · prototype

```
UE_API FString UMoviePipelineEditorBlueprintLibrary::ConvertManifestFileToString(const FString & InManifestFilePath)
```

[Разбор связанной реализации](symbols-0514.md#sym-513495)

Комментарий исходника

```
Loads the specified manifest file and converts it into an FString to be embedded with HTTP REST requests. Use in combination with SaveQueueToManifestFile.
```

<a id="sym-514334"></a>

## UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 49 · prototype

```
UE_API UMoviePipelineExecutorJob * UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence(UMoviePipelineQueue * InPipelineQueue,const ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0514.md#sym-513496)

Комментарий исходника

```
Create a job from a level sequence. Sets the map as the currently editor world, the author, the sequence and the job name as the sequence name on the new job. Returns the newly created job.
```

<a id="sym-514335"></a>

## UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 53 · prototype

```
UE_API void UMoviePipelineEditorBlueprintLibrary::ApplyDefaultConfigurationTypeToJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0514.md#sym-513497)

Комментарий исходника

```
Applies the user's default configuration type to the given job.
```

<a id="sym-514336"></a>

## UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 57 · prototype

```
UE_API void UMoviePipelineEditorBlueprintLibrary::AssignDefaultGraphPresetToJob(UMoviePipelineExecutorJob * InJob,const bool bCreateTransaction=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513498)

Комментарий исходника

```
Assigns the project's default graph configuration to the given job, and switches it to graph configuration mode.
```

<a id="sym-514337"></a>

## UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 66 · prototype

```
UE_API void UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(UMoviePipelineExecutorJob * InJob,bool bForce=false)
```

[Разбор связанной реализации](symbols-0514.md#sym-513499)

Комментарий исходника

```
Ensure the job has the settings specified by the project settings added. Idempotent per-job:
once defaults have been applied, subsequent calls are no-ops so that settings the user has
deliberately removed won't be resurrected. Pass bForce=true to re-apply after an explicit
configuration reset (e.g. SetConfiguration to a fresh empty config).
```

<a id="sym-514338"></a>

## UMoviePipelineEditorBlueprintLibrary::GetDisplayOutputPathFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 70 · prototype

```
UE_API bool UMoviePipelineEditorBlueprintLibrary::GetDisplayOutputPathFromJob(UMoviePipelineExecutorJob * InJob,FString & OutOutputPath)
```

[Разбор связанной реализации](symbols-0514.md#sym-513500)

Комментарий исходника

```
Returns display string for output directory for this job. Does not resolve the full path from tokens.
```

<a id="sym-514339"></a>

## UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 78 · prototype

```
UE_API FString UMoviePipelineEditorBlueprintLibrary::ResolveOutputDirectoryFromJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0514.md#sym-513501)

Комментарий исходника

```
Resolves as much of the output directory for this job into a usable directory path as possible. Cannot
resolve anything that relies on shot name, frame numbers, etc. Returns an empty string upon failure.
@see TryResolveOutputDirectoryFromJob() for the same function which also provides the failure reason
```

<a id="sym-514340"></a>

## UMoviePipelineEditorBlueprintLibrary::TryResolveOutputDirectoryFromJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 85 · prototype

```
UE_API FString UMoviePipelineEditorBlueprintLibrary::TryResolveOutputDirectoryFromJob(UMoviePipelineExecutorJob * InJob,FText & OutError)
```

[Разбор связанной реализации](symbols-0514.md#sym-513502)

Комментарий исходника

```
The same as ResolveOutputDirectoryFromJob: returns the resolved output directory, but reports an error string via
OutError if resolution failed (e.g. graph traversal could not be completed). Returns an empty string on failure.
```

<a id="sym-514341"></a>

## UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineEditorBlueprintLibrary.h, строка 97 · prototype

```
UE_API bool UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0514.md#sym-513503)

Комментарий исходника

```
Generates a UMovieGraphConfig from the job's Basic config.
Prompts the user to choose a save location via a Save Asset dialog, saves the asset to disk, then switches the
job to Graph configuration mode using the newly saved asset.

@param InJob  The job to convert. Must be using Basic configuration mode.
@return true if the graph was saved and the job was switched; false if the job is not in Basic mode,
        graph generation or asset creation failed, the user canceled, or the save failed.
```

<a id="sym-514342"></a>

## UMoviePipelineNewProcessExecutor::Execute_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineNewProcessExecutor.h, строка 22 · prototype

```
UE_API void UMoviePipelineNewProcessExecutor::Execute_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

[Разбор связанной реализации](symbols-0514.md#sym-513524)

Комментарий исходника

```
UMoviePipelineExecutorBase Interface
```

<a id="sym-514343"></a>

## UMoviePipelineNewProcessExecutor::IsRendering_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineNewProcessExecutor.h, строка 23 · function

```
bool UMoviePipelineNewProcessExecutor::IsRendering_Implementation() const
```

Возвращает результат ProcessHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ProcessHandle.IsValid()
```

<a id="sym-514344"></a>

## UMoviePipelineNewProcessExecutor::CancelCurrentJob_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineNewProcessExecutor.h, строка 26 · function

```
void UMoviePipelineNewProcessExecutor::CancelCurrentJob_Implementation()
```

Передаёт управление CancelAllJobs_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает CancelAllJobs_Implementation()
```

<a id="sym-514345"></a>

## UMoviePipelineNewProcessExecutor::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineNewProcessExecutor.h, строка 27 · prototype

```
UE_API void UMoviePipelineNewProcessExecutor::CancelAllJobs_Implementation()
```

[Разбор связанной реализации](symbols-0514.md#sym-513526)

<a id="sym-514346"></a>

## UMoviePipelineNewProcessExecutor::CheckForProcessFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineNewProcessExecutor.h, строка 31 · prototype

```
UE_API void UMoviePipelineNewProcessExecutor::CheckForProcessFinished()
```

[Разбор связанной реализации](symbols-0514.md#sym-513525)

<a id="sym-514347"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineIndividualJobFinishedNative,UMoviePipelineExecutorJob *,bool)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineIndividualJobFinishedNative,UMoviePipelineExecutorJob *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-514348"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineIndividualJobFinished,UMoviePipelineExecutorJob *,FinishedJob,bool,bSuccess)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineIndividualJobFinished,UMoviePipelineExecutorJob *,FinishedJob,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-514349"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMoviePipelineIndividualJobStartedNative,UMoviePipelineExecutorJob *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineIndividualJobStartedNative,UMoviePipelineExecutorJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-514350"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMoviePipelineIndividualJobStarted,UMoviePipelineExecutorJob *,StartedJob)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineIndividualJobStarted,UMoviePipelineExecutorJob *,StartedJob). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-514351"></a>

## UMoviePipelinePIEExecutor::UMoviePipelinePIEExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 34 · prototype

```
UE_API UMoviePipelinePIEExecutor::UMoviePipelinePIEExecutor()
```

[Разбор связанной реализации](symbols-0514.md#sym-513529)

<a id="sym-514352"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 39 · function

```
FOnMoviePipelineIndividualJobFinishedNative & UMoviePipelinePIEExecutor::OnIndividualJobFinished()
```

Границы Ctags · строки 39–42

```
41 Возвращает OnIndividualJobFinishedDelegateNative
```

<a id="sym-514353"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobWorkFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 45 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelinePIEExecutor::OnIndividualJobWorkFinished()
```

Границы Ctags · строки 45–48

```
47 Возвращает OnIndividualJobWorkFinishedDelegateNative
```

<a id="sym-514354"></a>

## UMoviePipelinePIEExecutor::OnIndividualShotWorkFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 51 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelinePIEExecutor::OnIndividualShotWorkFinished()
```

Границы Ctags · строки 51–54

```
53 Возвращает OnIndividualShotWorkFinishedDelegateNative
```

<a id="sym-514355"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobStarted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 57 · function

```
FOnMoviePipelineIndividualJobStartedNative & UMoviePipelinePIEExecutor::OnIndividualJobStarted()
```

Границы Ctags · строки 57–60

```
59 Возвращает OnIndividualJobStartedDelegateNative
```

<a id="sym-514356"></a>

## UMoviePipelinePIEExecutor::SetInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 63 · function

```
void UMoviePipelinePIEExecutor::SetInitializationTime(const FDateTime & InInitializationTime)
```

Выполняет присваивание CustomInitializationTime из InInitializationTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в CustomInitializationTime значение InInitializationTime
```

<a id="sym-514357"></a>

## UMoviePipelinePIEExecutor::SetIsRenderingOffscreen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 67 · function

```
void UMoviePipelinePIEExecutor::SetIsRenderingOffscreen(const bool bInRenderOffscreen)
```

Выполняет присваивание bRenderOffscreen из bInRenderOffscreen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в bRenderOffscreen значение bInRenderOffscreen
```

<a id="sym-514358"></a>

## UMoviePipelinePIEExecutor::IsRenderingOffscreen

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 71 · function

```
bool UMoviePipelinePIEExecutor::IsRenderingOffscreen() const
```

AST · строки 71–71

```
71 Возвращает bRenderOffscreen
```

<a id="sym-514359"></a>

## UMoviePipelinePIEExecutor::SetAllowUsingUnsavedLevels

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 78 · prototype

```
UE_API void UMoviePipelinePIEExecutor::SetAllowUsingUnsavedLevels(const bool bShouldAllow)
```

[Разбор связанной реализации](symbols-0514.md#sym-513530)

Комментарий исходника

```
Set whether the executor should be allowed to use unsaved levels when rendering (by default, this is not permitted). There are some very
specific circumstances where this may be OK. Do not set this unless you're certain it will not cause issues in your use case.
```

<a id="sym-514360"></a>

## UMoviePipelinePIEExecutor::Start

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 82 · prototype

```
UE_API void UMoviePipelinePIEExecutor::Start(const UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0514.md#sym-513531)

Комментарий исходника

```
~ Begin UMoviePipelineLinearExecutorBase interface
```

<a id="sym-514361"></a>

## UMoviePipelinePIEExecutor::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 83 · prototype

```
UE_API void UMoviePipelinePIEExecutor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0514.md#sym-513536)

<a id="sym-514362"></a>

## UMoviePipelinePIEExecutor::OnExecutorFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 84 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnExecutorFinishedImpl()
```

[Разбор связанной реализации](symbols-0514.md#sym-513537)

<a id="sym-514363"></a>

## UMoviePipelinePIEExecutor::GetSupportsPostRenderActions_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 88 · prototype

```
bool UMoviePipelinePIEExecutor::GetSupportsPostRenderActions_Implementation()
```

[Разбор связанной реализации](symbols-0514.md#sym-513538)

Комментарий исходника

```
~ Begin UMoviePipelineExecutorBase interface
```

<a id="sym-514364"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 95 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnIndividualJobFinishedImpl(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513542)

Комментарий исходника

```
This should be called after PIE has been shut down for an individual job and it is generally safer to
make modifications to the editor world.
```

<a id="sym-514365"></a>

## UMoviePipelinePIEExecutor::OnIndividualJobStartedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 99 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnIndividualJobStartedImpl(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0514.md#sym-513541)

Комментарий исходника

```
This is called after PIE starts up but before UMoviePIpeline::Initialize() is called.
```

<a id="sym-514366"></a>

## UMoviePipelinePIEExecutor::OnPIEStartupFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 102 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnPIEStartupFinished(bool)
```

[Разбор связанной реализации](symbols-0514.md#sym-513532)

Комментарий исходника

```
Called when PIE finishes booting up and it is safe for us to spawn an object into that world.
```

<a id="sym-514367"></a>

## UMoviePipelinePIEExecutor::OnTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 105 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnTick()
```

[Разбор связанной реализации](symbols-0514.md#sym-513533)

Комментарий исходника

```
If they're using delayed initialization, this is called each frame to process the countdown until start, also updates Window Title each frame.
```

<a id="sym-514368"></a>

## UMoviePipelinePIEExecutor::OnPIEEnded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 108 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnPIEEnded(bool)
```

[Разбор связанной реализации](symbols-0514.md#sym-513539)

Комментарий исходника

```
Called before PIE tears down the world during shutdown. Used to detect cancel-via-escape/stop PIE.
```

<a id="sym-514369"></a>

## UMoviePipelinePIEExecutor::OnPIEMoviePipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 110 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnPIEMoviePipelineFinished(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513534)

Комментарий исходника

```
Called when the instance of the pipeline in the PIE world has finished.
```

<a id="sym-514370"></a>

## UMoviePipelinePIEExecutor::OnJobShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 111 · prototype

```
UE_API void UMoviePipelinePIEExecutor::OnJobShotFinished(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0514.md#sym-513535)

<a id="sym-514371"></a>

## UMoviePipelinePIEExecutor::DelayedFinishNotification

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 114 · prototype

```
UE_API void UMoviePipelinePIEExecutor::DelayedFinishNotification()
```

[Разбор связанной реализации](symbols-0514.md#sym-513540)

Комментарий исходника

```
Called a short period of time after OnPIEMoviePipelineFinished to allow Editor the time to fully close PIE before we make a new request.
```

<a id="sym-514372"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::FValidationMessageGatherer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 167 · prototype

```
UMoviePipelinePIEExecutor::FValidationMessageGatherer::FValidationMessageGatherer()
```

[Разбор связанной реализации](symbols-0514.md#sym-513527)

<a id="sym-514373"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::StartGathering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 169 · function

```
void UMoviePipelinePIEExecutor::FValidationMessageGatherer::StartGathering()
```

AST · строки 169–174

```
171 Объявляет — FString PageName = FString("High Quality Media Export: ") + FDateTime::Now().ToString();
172 Вызывает ExecutorLog->NewPage(FText::FromString(PageName))
173 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-514374"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::StopGathering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 176 · function

```
void UMoviePipelinePIEExecutor::FValidationMessageGatherer::StopGathering()
```

Передаёт управление GLog->RemoveOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-514375"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 181 · prototype

```
void UMoviePipelinePIEExecutor::FValidationMessageGatherer::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0514.md#sym-513528)

<a id="sym-514376"></a>

## UMoviePipelinePIEExecutor::FValidationMessageGatherer::OpenLog

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelinePIEExecutor.h, строка 183 · function

```
void UMoviePipelinePIEExecutor::FValidationMessageGatherer::OpenLog()
```

Передаёт управление ExecutorLog->Open без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает ExecutorLog->Open()
```

<a id="sym-514377"></a>

## UMoviePipelineQueueSubsystem::UMoviePipelineQueueSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 20 · function

```
UMoviePipelineQueueSubsystem::UMoviePipelineQueueSubsystem()
```

AST · строки 20–23

```
22 Записывает в CurrentQueue значение CreateDefaultSubobject<UMoviePipelineQueue>("EditorMoviePipelineQueue")
```

<a id="sym-514378"></a>

## UMoviePipelineQueueSubsystem::GetQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 27 · function

```
UMoviePipelineQueue * UMoviePipelineQueueSubsystem::GetQueue() const
```

AST · строки 27–30

```
29 Возвращает CurrentQueue
```

<a id="sym-514379"></a>

## UMoviePipelineQueueSubsystem::LoadQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 41 · prototype

```
UE_API bool UMoviePipelineQueueSubsystem::LoadQueue(UMoviePipelineQueue * QueueToLoad,const bool bPromptOnReplacingDirtyQueue=true)
```

[Разбор связанной реализации](symbols-0514.md#sym-513585)

Комментарий исходника

```
Loads a new queue by copying it into the queue subsystem's current transient queue (the one returned by GetQueue()).

If bPromptOnReplacingDirtyQueue is true and the current queue has been modified since being loaded, a dialog will prompt the
user if they want to discard their changes. If this dialog is rejected, or there was an error loading the queue, returns
false, else returns true. Note that bPromptOnReplacingDirtyQueue is effectively ignored if the application is in
"unattended" mode because the dialog is auto-accepted.
```

<a id="sym-514380"></a>

## UMoviePipelineQueueSubsystem::IsQueueDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 48 · prototype

```
UE_API bool UMoviePipelineQueueSubsystem::IsQueueDirty() const
```

[Разбор связанной реализации](symbols-0514.md#sym-513586)

Комментарий исходника

```
Returns true if the current queue has been modified since it was loaded, else returns false. Note that the empty
queue that is in use upon the initial load of MRQ is not considered dirty.
```

<a id="sym-514381"></a>

## UMoviePipelineQueueSubsystem::GetActiveExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 52 · function

```
UMoviePipelineExecutorBase * UMoviePipelineQueueSubsystem::GetActiveExecutor() const
```

AST · строки 52–55

```
54 Возвращает ActiveExecutor
```

<a id="sym-514382"></a>

## UMoviePipelineQueueSubsystem::RenderQueueWithExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 67 · prototype

```
UE_API UMoviePipelineExecutorBase * UMoviePipelineQueueSubsystem::RenderQueueWithExecutor(TSubclassOf<UMoviePipelineExecutorBase> InExecutorType)
```

[Разбор связанной реализации](symbols-0514.md#sym-513588)

Комментарий исходника

```
Starts processing the current queue with the supplied executor class. This starts an async process which
may or may not run in a separate process (or on separate machines), determined by the executor implementation.
The executor should report progress for jobs depending on the implementation.

@param InExecutorType	A subclass of UMoviePipelineExecutorBase. An instance of this class is created and started.
@return A pointer to the instance of the class created. This instance will be kept alive by the Queue Subsystem
until it has finished (or been canceled). Register for progress reports and various callbacks on this instance.
```

<a id="sym-514383"></a>

## UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 71 · prototype

```
UE_API UMoviePipelineExecutorBase * UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutor(UMoviePipelineQueue * InQueue,TSubclassOf<UMoviePipelineExecutorBase> InExecutorType)
```

[Разбор связанной реализации](symbols-0514.md#sym-513587)

Комментарий исходника

```
Like RenderQueueWithExecutor(), but a specific queue instance is used rather than the current queue.
```

<a id="sym-514384"></a>

## UMoviePipelineQueueSubsystem::RenderQueueWithExecutorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 81 · prototype

```
UE_API void UMoviePipelineQueueSubsystem::RenderQueueWithExecutorInstance(UMoviePipelineExecutorBase * InExecutor)
```

[Разбор связанной реализации](symbols-0514.md#sym-513590)

Комментарий исходника

```
Starts processing the current queue with the supplied executor. This starts an async process which
may or may not run in a separate process (or on separate machines), determined by the executor implementation.
The executor should report progress for jobs depending on the implementation.

@param InExecutor	Instance of a subclass of UMoviePipelineExecutorBase.
```

<a id="sym-514385"></a>

## UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 85 · prototype

```
UE_API void UMoviePipelineQueueSubsystem::RenderQueueInstanceWithExecutorInstance(UMoviePipelineQueue * InQueue,UMoviePipelineExecutorBase * InExecutor)
```

[Разбор связанной реализации](symbols-0514.md#sym-513589)

Комментарий исходника

```
Like RenderQueueWithExecutorInstance(), but a specific queue instance is used rather than the current queue.
```

<a id="sym-514386"></a>

## UMoviePipelineQueueSubsystem::IsRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 93 · function

```
bool UMoviePipelineQueueSubsystem::IsRendering() const
```

AST · строки 93–96

```
95 Возвращает ActiveExecutor ? ActiveExecutor->IsRendering() : false
```

<a id="sym-514387"></a>

## UMoviePipelineQueueSubsystem::OnExecutorFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 104 · prototype

```
UE_API void UMoviePipelineQueueSubsystem::OnExecutorFinished(UMoviePipelineExecutorBase * InPipelineExecutor,bool bSuccess)
```

[Разбор связанной реализации](symbols-0514.md#sym-513592)

Комментарий исходника

```
Called when the executor is finished so that we can release it and stop reporting IsRendering() == true.
```

<a id="sym-514388"></a>

## UMoviePipelineQueueSubsystem::OnSequencerContextBinding

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MoviePipelineQueueSubsystem.h, строка 105 · prototype

```
UE_API void UMoviePipelineQueueSubsystem::OnSequencerContextBinding(bool & bAllowBinding)
```

[Разбор связанной реализации](symbols-0514.md#sym-513591)

<a id="sym-514389"></a>

## UMovieRenderPipelineProjectSettings::UMovieRenderPipelineProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MovieRenderPipelineSettings.h, строка 25 · prototype

```
UMovieRenderPipelineProjectSettings::UMovieRenderPipelineProjectSettings()
```

[Разбор связанной реализации](symbols-0514.md#sym-513698)

<a id="sym-514390"></a>

## UMovieRenderPipelineProjectSettings::GetDefaultGraphPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MovieRenderPipelineSettings.h, строка 96 · prototype

```
FSoftObjectPath UMovieRenderPipelineProjectSettings::GetDefaultGraphPath()
```

[Разбор связанной реализации](symbols-0514.md#sym-513699)

Комментарий исходника

```
Gets the path to the default graph asset supplied by MRQ.
```

<a id="sym-514391"></a>

## UMovieRenderPipelineProjectSettings::GetDefaultQuickRenderGraphPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/MovieRenderPipelineSettings.h, строка 99 · prototype

```
FSoftObjectPath UMovieRenderPipelineProjectSettings::GetDefaultQuickRenderGraphPath()
```

[Разбор связанной реализации](symbols-0514.md#sym-513700)

Комментарий исходника

```
Gets the path to the default quick render graph asset supplied by MRQ.
```

<a id="sym-514392"></a>

## SMovieGraphCollectionsHeaderWidget::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SModifierCollectionsHeader.h, строка 16 · prototype

```
SMovieGraphCollectionsHeaderWidget::DECLARE_DELEGATE_OneParam(FOnCollectionPicked,FName)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectionPicked,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-514393"></a>

## SMovieGraphCollectionsHeaderWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SModifierCollectionsHeader.h, строка 18 · function

```
SMovieGraphCollectionsHeaderWidget::SLATE_BEGIN_ARGS(SMovieGraphCollectionsHeaderWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-514394"></a>

## SMovieGraphCollectionsHeaderWidget::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SModifierCollectionsHeader.h, строка 20 · prototype

```
SMovieGraphCollectionsHeaderWidget::SLATE_ATTRIBUTE(TWeakInterfacePtr<IMovieGraphModifierNodeInterface>,WeakModifierInterface)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The modifier node that is associated with the collections.
```

<a id="sym-514395"></a>

## SMovieGraphCollectionsHeaderWidget::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SModifierCollectionsHeader.h, строка 24 · prototype

```
SMovieGraphCollectionsHeaderWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-514396"></a>

## SMovieGraphCollectionPicker::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 15 · prototype

```
SMovieGraphCollectionPicker::DECLARE_DELEGATE_OneParam(FOnCollectionPicked,FName)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectionPicked,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-514397"></a>

## SMovieGraphCollectionPicker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 16 · prototype

```
SMovieGraphCollectionPicker::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilter,FName)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilter,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-514398"></a>

## SMovieGraphCollectionPicker::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 18 · function

```
SMovieGraphCollectionPicker::SLATE_BEGIN_ARGS(SMovieGraphCollectionPicker)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-514399"></a>

## SMovieGraphCollectionPicker::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 21 · prototype

```
SMovieGraphCollectionPicker::SLATE_ATTRIBUTE(UMovieGraphConfig *,Graph)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The graph to begin discovering collections from.
```

<a id="sym-514400"></a>

## SMovieGraphCollectionPicker::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 27 · prototype

```
SMovieGraphCollectionPicker::SLATE_EVENT(FOnFilter,OnFilter)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Optional filter that can prevent discovered collections from showing up in the list.
```

<a id="sym-514401"></a>

## SMovieGraphCollectionPicker::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 28 · prototype

```
SMovieGraphCollectionPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-514402"></a>

## SMovieGraphCollectionPicker::UpdateDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphCollectionPicker.h, строка 34 · prototype

```
void SMovieGraphCollectionPicker::UpdateDataSource()
```

[Разбор связанной реализации](symbols-0514.md#sym-513754)

Комментарий исходника

```
Discovers all available collections, and refreshes the data the list is displaying.
```

<a id="sym-514403"></a>

## SMovieGraphModifierCollectionsList::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphModifierCollectionsList.h, строка 14 · function

```
SMovieGraphModifierCollectionsList::SLATE_BEGIN_ARGS(SMovieGraphModifierCollectionsList)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-514404"></a>

## SMovieGraphModifierCollectionsList::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphModifierCollectionsList.h, строка 16 · prototype

```
SMovieGraphModifierCollectionsList::SLATE_ATTRIBUTE(TWeakInterfacePtr<IMovieGraphModifierNodeInterface>,WeakModifierInterface)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The modifier node that is associated with the collections.
```

<a id="sym-514405"></a>

## SMovieGraphModifierCollectionsList::Refresh

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphModifierCollectionsList.h, строка 22 · prototype

```
void SMovieGraphModifierCollectionsList::Refresh()
```

[Разбор связанной реализации](symbols-0514.md#sym-513866)

Комментарий исходника

```
Refreshes the widget and its internal data source.
```

<a id="sym-514406"></a>

## SMovieGraphModifierCollectionsList::GetCollectionRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphModifierCollectionsList.h, строка 25 · prototype

```
FText SMovieGraphModifierCollectionsList::GetCollectionRowText(const FName CollectionName)
```

[Разбор связанной реализации](symbols-0514.md#sym-513867)

<a id="sym-514407"></a>

## SMovieGraphModifierCollectionsList::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Public/Widgets/Graph/SMovieGraphModifierCollectionsList.h, строка 28 · prototype

```
void SMovieGraphModifierCollectionsList::RefreshListDataSource()
```

[Разбор связанной реализации](symbols-0514.md#sym-513868)

Комментарий исходника

```
Refreshes the list's data source to reflect the data model.
```

<a id="sym-514408"></a>

## FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 18 · function

```
FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder(const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 18–20

```
19 Инициализирует — : Options(InOptions)
20 Пустое тело функции.
```

<a id="sym-514409"></a>

## FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 22 · prototype

```
FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder()
```

[Разбор связанной реализации](symbols-0515.md#sym-514452)

<a id="sym-514410"></a>

## FMoviePipelineMP4Encoder::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 24 · function

```
bool FMoviePipelineMP4Encoder::Initialize()
```

AST с фрагментами · строки 24–28

```
26 Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "MP4 Encoder is unsupported on this platform. Please remove it from your configuration.")
27 Возвращает false
```

<a id="sym-514411"></a>

## FMoviePipelineMP4Encoder::Finalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 29 · function

```
void FMoviePipelineMP4Encoder::Finalize()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-514412"></a>

## FMoviePipelineMP4Encoder::WriteFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 30 · function

```
bool FMoviePipelineMP4Encoder::WriteFrame(const uint8 * InFrameData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-514413"></a>

## FMoviePipelineMP4Encoder::WriteAudioSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 31 · function

```
bool FMoviePipelineMP4Encoder::WriteAudioSample(const TArrayView<int16> & InAudioSamples)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-514414"></a>

## FMoviePipelineMP4Encoder::GetOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 32 · function

```
const FMoviePipelineMP4EncoderOptions & FMoviePipelineMP4Encoder::GetOptions() const
```

Границы Ctags · строки 32–32

```
32 Возвращает Options
```

<a id="sym-514415"></a>

## FMoviePipelineMP4Encoder::IsInitialized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 33 · function

```
bool FMoviePipelineMP4Encoder::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-514416"></a>

## FMoviePipelineMP4Encoder::InitializeEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/GenericPlatform/MoviePipelineMP4Encoder.h, строка 37 · prototype

```
bool FMoviePipelineMP4Encoder::InitializeEncoder()
```

[Разбор связанной реализации](symbols-0515.md#sym-514464)

Комментарий исходника

```
Configure and initialize the output file
```

<a id="sym-514417"></a>

## UMovieGraphMP4EncoderNode::UMovieGraphMP4EncoderNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 21 · function

```
UMovieGraphMP4EncoderNode::UMovieGraphMP4EncoderNode()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-514418"></a>

## UMovieGraphMP4EncoderNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 26 · function

```
FText UMovieGraphMP4EncoderNode::GetNodeTitle(const bool bGetDescriptive) const
```

AST · строки 26–30

```
28 Объявляет — static const FText NodeName = NSLOCTEXT("MovieGraphNodes", "NodeName_MP4", "H.264 MP4");
29 Возвращает NodeName
```

<a id="sym-514419"></a>

## UMovieGraphMP4EncoderNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 32 · function

```
FText UMovieGraphMP4EncoderNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "WMFNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("MovieGraphNodes", "WMFNode_Category", "Output Type")
```

<a id="sym-514420"></a>

## UMovieGraphMP4EncoderNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 37 · function

```
FText UMovieGraphMP4EncoderNode::GetKeywords() const
```

AST · строки 37–41

```
39 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraphNodes", "MP4_Keywords", "mp4 h264 h265 windows mpeg mov movie video");
40 Возвращает Keywords
```

<a id="sym-514421"></a>

## UMovieGraphMP4EncoderNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 43 · function

```
FLinearColor UMovieGraphMP4EncoderNode::GetNodeTitleColor() const
```

AST · строки 43–47

```
45 Объявляет — static const FLinearColor NodeColor = FLinearColor(0.047f, 0.654f, 0.537f);
46 Возвращает NodeColor
```

<a id="sym-514422"></a>

## UMovieGraphMP4EncoderNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 49 · function

```
FSlateIcon UMovieGraphMP4EncoderNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 49–55

```
51 Объявляет — static const FSlateIcon Icon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderMovieFile");
53 Записывает в OutColor значение FLinearColor::White
54 Возвращает Icon
```

<a id="sym-514423"></a>

## UMovieGraphMP4EncoderNode::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 57 · function

```
FText UMovieGraphMP4EncoderNode::GetBasicConfigShortDisplayName() const
```

AST · строки 57–66

```
59 Ветка препроцессора — #if PLATFORM_WINDOWS
60   Возвращает NSLOCTEXT("MovieGraphNodes", "BasicConfigShortName_MP4", "MP4")
61   Ветка препроцессора — #else
64     Возвращает FText::GetEmpty()
```

<a id="sym-514424"></a>

## UMovieGraphMP4EncoderNode::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 69 · function

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphMP4EncoderNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

AST · строки 69–117

```
71 Объявляет — bool bIncludeCDOs = true;
72 Объявляет — constexpr bool bExactMatch = true;
73 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSetting = InInitializationContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
76 Записывает в bIncludeCDOs значение false
77 Объявляет — const UMovieGraphMP4EncoderNode* EvaluatedNode = Cast<UMovieGraphMP4EncoderNode>( InInitializationContext.EvaluatedConfig->GetSettingForBranch(GetClass(), FName(InInitializationContext.PassData->Key.RootBranchName), bIncludeCDOs, bExactMatch));
79 Вызывает checkf(EvaluatedNode, TEXT("MP4 Encoder node could not be found in the graph in branch [%s]."), *InInitializationContext.PassData->Key.RootBranchName.ToString())
81 Объявляет — const FFrameRate SourceFrameRate = InInitializationContext.Pipeline->GetDataSourceInstance()->GetDisplayRate();
82 Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, SourceFrameRate);
84 Объявляет — FMoviePipelineMP4EncoderOptions Options;
85 Записывает в Options.OutputFilename значение InInitializationContext.FileName
86 Записывает в Options.Width значение InInitializationContext.Resolution.X
87 Записывает в Options.Height значение InInitializationContext.Resolution.Y
88 Записывает в Options.FrameRate значение EffectiveFrameRate
89 Записывает в Options.CommonMeanBitRate значение FMath::RoundToInt(EvaluatedNode->AverageBitrateInMbps*1024*1024)
90 Записывает в Options.CommonQualityVsSpeed значение 100
91 Записывает в Options.CommonConstantRateFactor значение EvaluatedNode->ConstantRateFactor
92 Записывает в Options.EncodingRateControl значение EvaluatedNode->EncodingRateControl
93 Записывает в Options.bIncludeAudio значение EvaluatedNode->bIncludeAudio
96 Если (EvaluatedNode->bOverride_MaxBitrateInMbps)
98   Записывает в Options.CommonMaxBitRate значение FMath::RoundToInt(EvaluatedNode->MaxBitrateInMbps*1024*1024)
100 Если (EvaluatedNode->bOverride_EncodingProfile)
102   Записывает в Options.EncodingProfile значение EvaluatedNode->EncodingProfile
104 Если (EvaluatedNode->bOverride_EncodingLevel)
106   Записывает в Options.EncodingLevel значение EvaluatedNode->EncodingLevel
109 Объявляет — TUniquePtr<FMP4CodecWriter> NewWriter = MakeUnique<FMP4CodecWriter>();
110 Записывает в NewWriter->Writer значение MakeUnique<FMoviePipelineMP4Encoder>(Options)
113 Записывает в NewWriter->bSkipColorConversions значение (EvaluatedNode->bOverride_OCIOConfiguration && EvaluatedNode->OCIOConfiguration.bIsEnabled && InInitializationContext.bAllowOCIO)
114 Записывает в CachedPipeline значение InInitializationContext.Pipeline
116 Возвращает NewWriter
```

<a id="sym-514425"></a>

## UMovieGraphMP4EncoderNode::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 119 · function

```
bool UMovieGraphMP4EncoderNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 119–129

```
121 Объявляет — const FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
122 Если (!CodecWriter->Writer->Initialize())
124   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Movie Pipeline MP4 writer. An encoder that supports the render resolution and requested MP4 encode options was not found. Try again with a different resolution and/or encoder settings.")
125   Возвращает false
128 Возвращает true
```

<a id="sym-514426"></a>

## UMovieGraphMP4EncoderNode::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 131 · function

```
void UMovieGraphMP4EncoderNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

AST · строки 131–198

```
133 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
134 Если (!CodecWriter->Writer)
136   Завершает вызов без значения
139 Объявляет — bool bIncludeCDOs = false;
140 Объявляет — constexpr bool bExactMatch = true;
141 Объявляет — const UMovieGraphMP4EncoderNode* EvaluatedNode = Cast<UMovieGraphMP4EncoderNode>( InEvaluatedConfig->GetSettingForBranch(GetClass(), FName(InBranchName), bIncludeCDOs, bExactMatch));
143 Вызывает checkf(EvaluatedNode, TEXT("MP4 Encoder node could not be found in the graph in branch [%s]."), *InBranchName)
145 Записывает в bIncludeCDOs значение true
146 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
149 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* GraphPayload = InPixelData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
151 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
154 Ветка препроцессора — #if WITH_OCIO
155   Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(GraphPayload, CachedPipeline.Get(), InEvaluatedConfig, EvaluatedNode->OCIOConfiguration, EvaluatedNode->OCIOContext, PixelPreProcessors))
157     Вызывает PixelPreProcessors.Pop()(InPixelData)
161 Объявляет — constexpr int32 TargetBitDepth = 8;
162 Объявляет — const bool bConvertToSrgb = !CodecWriter->bSkipColorConversions;
163 Объявляет — const TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, TargetBitDepth, nullptr, bConvertToSrgb);
166 Перебор — for (const FMovieGraphPassData& CompositePass : InCompositePasses)
170   Выбор ветви — switch (QuantizedPixelData->GetType())
172     Ветка EImagePixelType::Color
173       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.Value->MoveImageDataToNew()))
174       Выходит из ближайшего цикла или switch — break;
175     Ветка EImagePixelType::Float16
176       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.Value->MoveImageDataToNew()))
177       Выходит из ближайшего цикла или switch — break;
178     Ветка EImagePixelType::Float32
179       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.Value->MoveImageDataToNew()))
180       Выходит из ближайшего цикла или switch — break;
185 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
186 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
189   Вызывает PreProcessor(PixelData)
192 Объявляет — const void* Data = nullptr;
193 Объявляет — int64 DataSize;
194 Вызывает QuantizedPixelData->GetRawData(Data, DataSize)
197 Вызывает CodecWriter->Writer->WriteFrame((uint8*)Data)
```

<a id="sym-514427"></a>

## UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 200 · function

```
void UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 200–231

```
203 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
204 Если (!CodecWriter->Writer)
206   Завершает вызов без значения
209 Если (!CodecWriter->Writer->IsInitialized())
211   Завершает вызов без значения
216 Если (!FApp::CanEverRenderAudio())
218   Завершает вызов без значения
221 Объявляет — const MoviePipeline::FAudioState& AudioData = CachedPipeline->GetAudioRendererInstance()->GetAudioState();
223 Вызывает MovieRenderGraph::Audio::WriteShotAudioSamples( AudioData, CodecWriter->LightweightSourceData, CodecWriter->Writer->GetOptions().FrameRate, [&](TArrayView<int16> InSamples) { CodecWriter->Writer->WriteAudioSample(InSamples); })
```

<a id="sym-514428"></a>

## UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread::__anon7eb7b2530102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 228 · function

```
UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread::__anon7eb7b2530102(TArrayView<int16> InSamples)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [&]
229 Вызывает CodecWriter->Writer->WriteAudioSample(InSamples)
```

<a id="sym-514429"></a>

## UMovieGraphMP4EncoderNode::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 233 · function

```
void UMovieGraphMP4EncoderNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 233–242

```
236 Объявляет — const FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
237 Если (!CodecWriter->Writer)
239   Завершает вызов без значения
241 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-514430"></a>

## UMovieGraphMP4EncoderNode::GetFilenameExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 244 · function

```
const TCHAR * UMovieGraphMP4EncoderNode::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mp4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает TEXT("mp4")
```

<a id="sym-514431"></a>

## UMovieGraphMP4EncoderNode::IsAudioSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 249 · function

```
bool UMovieGraphMP4EncoderNode::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–252

```
251 Возвращает true
```

<a id="sym-514432"></a>

## UMovieGraphMP4EncoderNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 254 · function

```
void UMovieGraphMP4EncoderNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 254–258

```
256 Записывает в InTelemetry->bUsesMP4 значение true
257 Обновляет InTelemetry->bMovieEncodesAudio операцией |= с bIncludeAudio
```

<a id="sym-514433"></a>

## UMovieGraphMP4EncoderNode::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNode.cpp, строка 260 · function

```
void UMovieGraphMP4EncoderNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

AST · строки 260–280

```
262 Если (bEnableBurnIn)
264   Объявляет — UMovieGraphOutputBurnInNode* BurnInNode = NewObject<UMovieGraphOutputBurnInNode>(InEvaluatedConfig);
265   Записывает в BurnInNode->bOverride_OutputName значение true
266   Записывает в BurnInNode->bOverride_FileNameFormat значение true
267   Записывает в BurnInNode->bOverride_OutputRestriction значение true
268   Записывает в BurnInNode->bOverride_LayerNameFormat значение true
269   Записывает в BurnInNode->bOverride_BurnInClass значение true
270   Записывает в BurnInNode->bOverride_bCompositeOntoFinalImage значение true
271   Записывает в BurnInNode->OutputName значение TEXT("MP4")
272   Записывает в BurnInNode->FileNameFormat значение BurnInFileNameFormat
273   Записывает в BurnInNode->OutputRestriction значение FSoftClassPath(GetClass())
274   Записывает в BurnInNode->LayerNameFormat значение TEXT("")
275   Записывает в BurnInNode->BurnInClass значение BurnInClass
276   Записывает в BurnInNode->bCompositeOntoFinalImage значение bCompositeOntoFinalImage
278   Вызывает OutInjectedNodes.Add(BurnInNode)
```

<a id="sym-514434"></a>

## FMovieGraphMP4EncoderNodeNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNodeCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FMovieGraphMP4EncoderNodeNodeCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMovieGraphMP4EncoderNodeNodeCustomization>()
```

<a id="sym-514435"></a>

## FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNodeCustomization.h, строка 26 · function

```
void FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-514436"></a>

## FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNodeCustomization.h, строка 31 · function

```
void FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–63

```
33 Перебор — for (const TWeakObjectPtr<UMovieGraphMP4EncoderNode>& WeakMP4Node : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphMP4EncoderNode>())
35   Объявляет — const TAttribute<EVisibility> AverageBitrateVisibleAttr = TAttribute<EVisibility>::Create([WeakMP4Node]() { if (const TStrongObjectPtr<UMovieGraphMP4EncoderNode> MP4NodePin = WeakMP4Node.Pin()) { return (MP4NodePin->EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::VariableBitRate) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
45   Объявляет — const TAttribute<EVisibility> ConstantRateFactorVisibleAttr = TAttribute<EVisibility>::Create([WeakMP4Node]() { if (const TStrongObjectPtr<UMovieGraphMP4EncoderNode> MP4NodePin = WeakMP4Node.Pin()) { return (MP4NodePin->EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::Quality) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
55   Объявляет — const TSharedRef<IPropertyHandle> AverageBitrateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphMP4EncoderNode, AverageBitrateInMbps));
56   Вызывает DetailBuilder.EditDefaultProperty(AverageBitrateHandle) ->Visibility(AverageBitrateVisibleAttr)
59   Объявляет — const TSharedRef<IPropertyHandle> ConstantRateFactorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphMP4EncoderNode, ConstantRateFactor));
60   Вызывает DetailBuilder.EditDefaultProperty(ConstantRateFactorHandle) ->Visibility(ConstantRateFactorVisibleAttr)
```

<a id="sym-514437"></a>

## FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails::__anon00a4bad10102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNodeCustomization.h, строка 36 · function

```
FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails::__anon00a4bad10102()
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [WeakMP4Node]
37 Если (const TStrongObjectPtr<UMovieGraphMP4EncoderNode> MP4NodePin = WeakMP4Node.Pin())
39   Возвращает (MP4NodePin->EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::VariableBitRate) ? EVisibility::Visible : EVisibility::Collapsed
42 Возвращает EVisibility::Collapsed
```

<a id="sym-514438"></a>

## FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails::__anon00a4bad10202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Graph/MovieGraphMP4EncoderNodeCustomization.h, строка 46 · function

```
FMovieGraphMP4EncoderNodeNodeCustomization::CustomizeDetails::__anon00a4bad10202()
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [WeakMP4Node]
47 Если (const TStrongObjectPtr<UMovieGraphMP4EncoderNode> MP4NodePin = WeakMP4Node.Pin())
49   Возвращает (MP4NodePin->EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::Quality) ? EVisibility::Visible : EVisibility::Collapsed
52 Возвращает EVisibility::Collapsed
```

<a id="sym-514439"></a>

## FMoviePipelineMP4EncoderOptions::FMoviePipelineMP4EncoderOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderCommon.h, строка 73 · function

```
FMoviePipelineMP4EncoderOptions::FMoviePipelineMP4EncoderOptions()
```

AST · строки 73–89

```
74 Инициализирует — : OutputFilename() , Width(0) , Height(0) , FrameRate(30, 1) , bIncludeAudio(true) , AudioChannelCount(2) , AudioSampleRate(48000) , AudioAverageBitRate(24000) // 192 kbps (bits) , CommonMeanBitRate(12 * 1024 * 1024) // 12 mbps (bits) , CommonMaxBitRate(16 * 1024 * 1024) // 16 mbps (bits) , CommonQualityVsSpeed(100) // 0-33 Low Complexity, 34-66 Medium, 67-100 High (Higher = Slower but Better Quality) , CommonConstantRateFactor(18) // 16-51, Higher is Worse , EncodingProfile(EMoviePipelineMP4EncodeProfile::High) , EncodingLevel(EMoviePipelineMP4EncodeLevel::Auto) , EncodingRateControl(EMoviePipelineMP4EncodeRateControlMode::VariableBitRate)
89 Пустое тело функции.
```

<a id="sym-514440"></a>

## UMoviePipelineMP4EncoderOutput::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 18 · function

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineMP4EncoderOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

AST · строки 18–47

```
20 Объявляет — const UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
21 Если (!OutputSettings)
23   Возвращает nullptr
26 Объявляет — FMoviePipelineMP4EncoderOptions Options;
27 Записывает в Options.OutputFilename значение InFileName
28 Записывает в Options.Width значение InResolution.X
29 Записывает в Options.Height значение InResolution.Y
30 Записывает в Options.FrameRate значение GetPipeline()->GetPipelinePrimaryConfig()->GetEffectiveFrameRate(GetPipeline()->GetTargetSequence())
31 Записывает в Options.CommonMaxBitRate значение FMath::RoundToInt(MaxBitrateInMbps*1024*1024)
32 Записывает в Options.CommonMeanBitRate значение FMath::RoundToInt(AverageBitrateInMbps*1024*1024)
33 Записывает в Options.CommonQualityVsSpeed значение 100
34 Записывает в Options.CommonConstantRateFactor значение ConstantRateFactor
35 Записывает в Options.EncodingProfile значение EncodingProfile
36 Записывает в Options.EncodingLevel значение EncodingLevel
37 Записывает в Options.EncodingRateControl значение EncodingRateControl
38 Записывает в Options.bIncludeAudio значение bIncludeAudio
40 Объявляет — TUniquePtr<FMoviePipelineMP4Encoder> Writer = MakeUnique<FMoviePipelineMP4Encoder>(Options);
42 Объявляет — TUniquePtr<FMP4CodecWriter> OutWriter = MakeUnique<FMP4CodecWriter>();
43 Записывает в OutWriter->Writer значение MoveTemp(Writer)
44 Записывает в OutWriter->FileName значение InFileName
46 Возвращает OutWriter
```

<a id="sym-514441"></a>

## UMoviePipelineMP4EncoderOutput::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 49 · function

```
bool UMoviePipelineMP4EncoderOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 49–59

```
51 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
52 Если (!CodecWriter->Writer->Initialize())
54   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Movie Pipeline MP4 writer. An encoder that supports the render resolution and requested MP4 encode options was not found. Try again with a different resolution and/or encoder settings.")
55   Возвращает false
58 Возвращает true
```

<a id="sym-514442"></a>

## UMoviePipelineMP4EncoderOutput::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 61 · function

```
void UMoviePipelineMP4EncoderOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

AST · строки 61–104

```
63 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
66 Объявляет — const bool bConvertTosRGB = InWriter->bConvertToSrgb;
67 Объявляет — constexpr int32 TargetBitDepth = 8;
68 Объявляет — const TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, TargetBitDepth, nullptr, bConvertTosRGB);
71 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
72 Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : InCompositePasses)
76   Выбор ветви — switch (QuantizedPixelData->GetType())
78     Ветка EImagePixelType::Color
79       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.PixelData->MoveImageDataToNew()))
80       Выходит из ближайшего цикла или switch — break;
81     Ветка EImagePixelType::Float16
82       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.PixelData->MoveImageDataToNew()))
83       Выходит из ближайшего цикла или switch — break;
84     Ветка EImagePixelType::Float32
85       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.PixelData->MoveImageDataToNew()))
86       Выходит из ближайшего цикла или switch — break;
91 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
92 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
95   Вызывает PreProcessor(PixelData)
98 Объявляет — const void* Data = nullptr;
99 Объявляет — int64 DataSize;
100 Вызывает QuantizedPixelData->GetRawData(Data, DataSize)
103 Вызывает CodecWriter->Writer->WriteFrame((uint8*)Data)
```

<a id="sym-514443"></a>

## UMoviePipelineMP4EncoderOutput::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 106 · function

```
void UMoviePipelineMP4EncoderOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 106–156

```
108 Объявляет — const MoviePipeline::FAudioState& AudioData = GetPipeline()->GetAudioState();
109 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
112 Если (!CodecWriter->Writer)
114   Завершает вызов без значения
117 Если (!CodecWriter->Writer->IsInitialized())
119   Завершает вызов без значения
124 Если (!FApp::CanEverRenderAudio())
126   Завершает вызов без значения
129 Перебор — for (const TPair<int32, MovieRenderPipeline::IVideoCodecWriter::FLightweightSourceData>& SourceData : CodecWriter->LightweightSourceData)
131   Если (!AudioData.FinishedSegments.IsValidIndex(SourceData.Key))
133     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid shot index was requested for audio data, skipping audio writes.")
134     Переходит к следующей итерации — continue;
138   Объявляет — const MoviePipeline::FAudioState::FAudioSegment& AudioSegment = AudioData.FinishedSegments[SourceData.Key];
143   Объявляет — const int32 NumFrames = SourceData.Value.SubmittedFrameCount;
147   Объявляет — const int32 SamplesPerFrame = AudioSegment.SampleRate * CodecWriter->Writer->GetOptions().FrameRate.AsInterval();
148   Объявляет — int32 ExpectedSampleCount = NumFrames * SamplesPerFrame * AudioSegment.NumChannels;
150   Записывает в ExpectedSampleCount значение FMath::Min(ExpectedSampleCount, AudioSegment.SegmentData.Num())
151   Объявляет — Audio::TSampleBuffer<int16> SampleBuffer = Audio::TSampleBuffer<int16>(AudioSegment.SegmentData.GetData(), ExpectedSampleCount, AudioSegment.NumChannels, AudioSegment.SampleRate);
153   Объявляет — const TArrayView<int16> SampleData = SampleBuffer.GetArrayView();
154   Вызывает CodecWriter->Writer->WriteAudioSample(SampleData)
```

<a id="sym-514444"></a>

## UMoviePipelineMP4EncoderOutput::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 158 · function

```
void UMoviePipelineMP4EncoderOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 158–168

```
161 Объявляет — FMP4CodecWriter* CodecWriter = static_cast<FMP4CodecWriter*>(InWriter);
162 Если (!CodecWriter->Writer)
164   Завершает вызов без значения
167 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-514445"></a>

## UMoviePipelineMP4EncoderOutput::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MoviePipelineMP4EncoderOutput.cpp, строка 170 · function

```
void UMoviePipelineMP4EncoderOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 170–174

```
172 Записывает в InTelemetry->bUsesMP4 значение true
173 Обновляет InTelemetry->bMovieEncodesAudio операцией |= с bIncludeAudio
```

<a id="sym-514446"></a>

## FMovieRenderPipelineMP4EncoderModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MovieRenderPipelineMP4EncoderModule.cpp, строка 12 · prototype

```
void FMovieRenderPipelineMP4EncoderModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-514447"></a>

## FMovieRenderPipelineMP4EncoderModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MovieRenderPipelineMP4EncoderModule.cpp, строка 13 · prototype

```
void FMovieRenderPipelineMP4EncoderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0515.md#sym-514449)

<a id="sym-514448"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MovieRenderPipelineMP4EncoderModule.cpp, строка 21 · function

```
IMPLEMENT_MODULE(FMovieRenderPipelineMP4EncoderModule,MovieRenderPipelineMP4Encoder)
```

Границы Ctags · строки 21–31

```
25 Ветка препроцессора — #if WITH_EDITOR
26   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28   Вызывает ClassesToUnregisterOnShutdown.Add(UMovieGraphMP4EncoderNode::StaticClass()->GetFName())
29   Вызывает PropertyModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown.Last(), FOnGetDetailCustomizationInstance::CreateStatic(&FMovieGraphMP4EncoderNodeNodeCustomization::MakeInstance))
```

<a id="sym-514449"></a>

## FMovieRenderPipelineMP4EncoderModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/MovieRenderPipelineMP4EncoderModule.cpp, строка 33 · function

```
void FMovieRenderPipelineMP4EncoderModule::ShutdownModule()
```

AST · строки 33–45

```
35 Ветка препроцессора — #if WITH_EDITOR
37   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
39     Перебор — for (const FName& ClassToUnregister : ClassesToUnregisterOnShutdown)
41       Вызывает PropertyModule->UnregisterCustomClassLayout(ClassToUnregister)
```

<a id="sym-514450"></a>

## __anonc5d1e52a0111::GetCodecApiDllPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 30 · function

```
FString __anonc5d1e52a0111::GetCodecApiDllPath(ICodecAPI * InCodecAPI)
```

AST · строки 30–58

```
32 Объявляет — static const FString UnknownDLL(TEXT("Unknown"));
34 Если (!InCodecAPI)
36   Возвращает UnknownDLL
42 Объявляет — void** VtableAddress = *reinterpret_cast<void***>(InCodecAPI);
43 Объявляет — const void* QueryInterfaceAddress = VtableAddress[0];
46 Объявляет — MEMORY_BASIC_INFORMATION MemoryInformation;
47 Если (VirtualQueryEx(GetCurrentProcess(), QueryInterfaceAddress, &MemoryInformation, sizeof(MemoryInformation)))
50   Объявляет — WCHAR DllPath[MAX_PATH] = {};
51   Если (GetModuleFileNameW(static_cast<HMODULE>(MemoryInformation.AllocationBase), DllPath, MAX_PATH))
53     Возвращает FString(DllPath)
57 Возвращает UnknownDLL
```

<a id="sym-514451"></a>

## FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 61 · function

```
FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder(const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 61–72

```
62 Инициализирует — : Options(InOptions) , bInitialized(false) , bFinalized(false) , NumVideoSamplesWritten(0) , NumAudioSamplesWritten(0) , SinkWriter(nullptr) , VideoStreamIndex(0) , AudioStreamIndex(0)
70 Пустое тело функции.
```

<a id="sym-514452"></a>

## FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 74 · function

```
FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder()
```

Передаёт управление Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–78

```
77 Вызывает Finalize()
```

<a id="sym-514453"></a>

## FMoviePipelineMP4Encoder::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 80 · function

```
bool FMoviePipelineMP4Encoder::Initialize()
```

AST · строки 80–106

```
83 Если (!FWindowsPlatformMisc::CoInitialize())
85   Вызывает UE_LOGF(LogTemp, Error, "Failed to initialize COM library.")
86   Возвращает false
90 Объявляет — HRESULT Result = MFStartup(MF_VERSION);
91 Если (!SUCCEEDED(Result))
93   Вызывает UE_LOGF(LogTemp, Error, "Failed to initialize Microsoft Media Foundation.")
94   Возвращает false
97 Объявляет — bool bResult = InitializeEncoder();
98 Если (!bResult)
100   Вызывает UE_LOGF(LogTemp, Error, "Failed to initialize Sink Writer.")
101   Возвращает false
104 Записывает в bInitialized значение true
105 Возвращает true
```

<a id="sym-514454"></a>

## FMoviePipelineMP4Encoder::Finalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 108 · function

```
void FMoviePipelineMP4Encoder::Finalize()
```

AST · строки 108–137

```
110 Если (bFinalized || !bInitialized)
112   Завершает вызов без значения
115 Если (SinkWriter)
117   Объявляет — HRESULT Result = SinkWriter->Finalize();
118   Если (!SUCCEEDED(Result))
120     Вызывает UE_LOGF(LogTemp, Error, "Failed to finalize Sink Writer.")
123   Вызывает SinkWriter->Release()
124   Записывает в SinkWriter значение nullptr
127 Объявляет — HRESULT Result = MFShutdown();
128 Если (!SUCCEEDED(Result))
130   Вызывает UE_LOGF(LogTemp, Error, "Failed to shut down Microsoft Media Foundation.")
134 Вызывает FWindowsPlatformMisc::CoUninitialize()
136 Записывает в bFinalized значение true
```

<a id="sym-514455"></a>

## FMoviePipelineMP4Encoder::WriteFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 140 · function

```
bool FMoviePipelineMP4Encoder::WriteFrame(const uint8 * InFrameData)
```

AST · строки 140–240

```
142 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WMFVideoEncoder_WriteFrame)
143 Если (!ensureMsgf(bInitialized || bFinalized, TEXT("WriteFrame should not be called if not initialized or after finalize! Initialized: %d Finalized: %d"), bInitialized, bFinalized))
145   Возвращает false
148 Объявляет — IMFSample* Sample = nullptr;
149 Объявляет — IMFMediaBuffer* Buffer = nullptr;
150 Объявляет — HRESULT Result;
152 Объявляет — const LONG SourceStride = Options.Width * 4;
153 Объявляет — const LONG BufferSize = SourceStride * Options.Height;
155 Записывает в Result значение MFCreateMemoryBuffer(BufferSize, &Buffer)
157 Если (!SUCCEEDED(Result))
159   Вызывает UE_LOGF(LogTemp, Error, "Failed to allocate Media Foundation Buffer to write frame. Width: %d Height: %d Size: %d", Options.Width, Options.Height, BufferSize)
160   Возвращает false
165 Объявляет — BYTE* DestinationData = nullptr;
167 Записывает в Result значение Buffer->Lock(&DestinationData, NULL, NULL)
171 Если (SUCCEEDED(Result))
173   Записывает в Result значение MFCopyImage(DestinationData, SourceStride, (BYTE*)InFrameData, SourceStride, SourceStride, Options.Height)
186 Если (SUCCEEDED(Result))
188   Записывает в Result значение Buffer->Unlock()
191 Если (SUCCEEDED(Result))
194   Записывает в Result значение Buffer->SetCurrentLength(BufferSize)
198 Если (SUCCEEDED(Result))
200   Записывает в Result значение MFCreateSample(&Sample)
203 Если (SUCCEEDED(Result) && Sample)
205   Записывает в Result значение Sample->AddBuffer(Buffer)
209 Если (SUCCEEDED(Result) && Sample)
212   Объявляет — uint64 FrameDuration = (10 * 1000 * 1000) * Options.FrameRate.AsInterval();
213   Записывает в Result значение Sample->SetSampleTime(FrameDuration * NumVideoSamplesWritten)
214   Операция — NumVideoSamplesWritten++
217 Если (SUCCEEDED(Result) && Sample)
220   Объявляет — uint64 FrameDuration = (10 * 1000 * 1000) * Options.FrameRate.AsInterval();
221   Записывает в Result значение Sample->SetSampleDuration(FrameDuration)
225 Если (SUCCEEDED(Result) && Sample)
227   Записывает в Result значение SinkWriter->WriteSample(VideoStreamIndex, Sample)
230 Если (Sample)
232   Вызывает Sample->Release()
234 Если (Buffer)
236   Вызывает Buffer->Release()
239 Возвращает Result == S_OK
```

<a id="sym-514456"></a>

## FMoviePipelineMP4Encoder::WriteAudioSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 242 · function

```
bool FMoviePipelineMP4Encoder::WriteAudioSample(const TArrayView<int16> & InAudioSamples)
```

AST · строки 242–359

```
244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ_WMFSink_WriteAudioSample)
247 Если (!Options.bIncludeAudio)
249   Возвращает true
253 Если (!ensureMsgf(bInitialized || bFinalized, TEXT("WriteAudioSample should not be called if not initialized or after finalize! Initialized: %d Finalized: %d"), bInitialized, bFinalized))
255   Возвращает false
259 Объявляет — int32 SampleCountPerChannel = InAudioSamples.Num() / Options.AudioChannelCount;
260 Объявляет — int32 SamplesPerFrame = Options.AudioSampleRate * Options.FrameRate.AsInterval();
261 Объявляет — int32 NumFramesOfData = SampleCountPerChannel / SamplesPerFrame;
263 Объявляет — HRESULT Result = S_OK;
265 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumFramesOfData; SampleIndex++)
267   Объявляет — IMFSample* Sample = nullptr;
268   Объявляет — IMFMediaBuffer* Buffer = nullptr;
270   Объявляет — const LONG BufferSize = SamplesPerFrame * sizeof(int16) * Options.AudioChannelCount;
271   Записывает в Result значение MFCreateMemoryBuffer(BufferSize, &Buffer)
273   Если (!SUCCEEDED(Result))
275     Вызывает UE_LOGF(LogTemp, Error, "Failed to allocate Media Foundation Buffer to write audio sample. Buffer Size: %d", BufferSize)
276     Возвращает false
280   Объявляет — BYTE* DestinationData = nullptr;
281   Записывает в Result значение Buffer->Lock(&DestinationData, NULL, NULL)
283   Если (SUCCEEDED(Result))
286     Объявляет — int16* SourceOffset = (int16*)InAudioSamples.GetData() + (SampleIndex * (SamplesPerFrame * Options.AudioChannelCount));
289     Записывает в Result значение MFCopyImage(DestinationData, BufferSize, (BYTE*)SourceOffset, BufferSize, BufferSize, 1)
297   Вызывает Buffer->Unlock()
299   Если (SUCCEEDED(Result))
302     Записывает в Result значение Buffer->SetCurrentLength(BufferSize)
306   Если (SUCCEEDED(Result))
308     Записывает в Result значение MFCreateSample(&Sample)
311   Если (SUCCEEDED(Result) && Sample)
313     Записывает в Result значение Sample->AddBuffer(Buffer)
317   Если (SUCCEEDED(Result) && Sample)
320     Объявляет — uint64 FrameDuration = (10 * 1000 * 1000) * Options.FrameRate.AsInterval();
321     Записывает в Result значение Sample->SetSampleDuration(FrameDuration)
324   Если (SUCCEEDED(Result) && Sample)
326     Объявляет — uint64 FrameDuration = (10 * 1000 * 1000) * Options.FrameRate.AsInterval();
327     Записывает в Result значение Sample->SetSampleTime(NumAudioSamplesWritten * FrameDuration)
331     Операция — NumAudioSamplesWritten++
335   Если (SUCCEEDED(Result) && Sample)
337     Записывает в Result значение SinkWriter->WriteSample(AudioStreamIndex, Sample)
340   Если (Sample)
342     Вызывает Sample->Release()
344   Если (Buffer)
346     Вызывает Buffer->Release()
351   Если (!SUCCEEDED(Result))
353     Возвращает false
358 Возвращает Result == S_OK
```

<a id="sym-514457"></a>

## GetEncodingProfile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 361 · function

```
uint32_t GetEncodingProfile(const EMoviePipelineMP4EncodeProfile InProfile)
```

AST · строки 361–372

```
363 Выбор ветви — switch (InProfile)
365   Ветка EMoviePipelineMP4EncodeProfile::Baseline
365     Возвращает eAVEncH264VProfile_Base
366   Ветка EMoviePipelineMP4EncodeProfile::Main
366     Возвращает eAVEncH264VProfile_Main
367   Ветка EMoviePipelineMP4EncodeProfile::High
367     Возвращает eAVEncH264VProfile_High
368   Ветка default
369     Вызывает check(false)
371 Возвращает 0
```

<a id="sym-514458"></a>

## GetEncodingRateControl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 374 · function

```
uint32_t GetEncodingRateControl(const EMoviePipelineMP4EncodeRateControlMode InProfile)
```

AST · строки 374–387

```
376 Выбор ветви — switch (InProfile)
378   Ветка EMoviePipelineMP4EncodeRateControlMode::ConstantBitRate
378     Возвращает eAVEncCommonRateControlMode_CBR
379   Ветка EMoviePipelineMP4EncodeRateControlMode::VariableBitRate_Constrained
379     Возвращает eAVEncCommonRateControlMode_PeakConstrainedVBR
380   Ветка EMoviePipelineMP4EncodeRateControlMode::VariableBitRate
380     Возвращает eAVEncCommonRateControlMode_UnconstrainedVBR
381   Ветка EMoviePipelineMP4EncodeRateControlMode::Quality
381     Возвращает eAVEncCommonRateControlMode_Quality
382   Ветка EMoviePipelineMP4EncodeRateControlMode::ConstantQP
382     Возвращает eAVEncCommonRateControlMode_PeakConstrainedVBR
383   Ветка default
384     Вызывает check(false)
386 Возвращает 0
```

<a id="sym-514459"></a>

## CreateVideoMediaOutputStream

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 389 · function

```
HRESULT CreateVideoMediaOutputStream(IMFMediaType ** OutVideoMediaTypeOutput,const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 389–504

```
391 Объявляет — HRESULT Result = S_OK;
392 Если (SUCCEEDED(Result))
394   Записывает в Result значение MFCreateMediaType(OutVideoMediaTypeOutput)
397 Если (*OutVideoMediaTypeOutput == nullptr)
399   Возвращает Result
403 Если (SUCCEEDED(Result))
405   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
409 Если (SUCCEEDED(Result))
411   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_H264)
415 Если (SUCCEEDED(Result))
418   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive)
422 Если (SUCCEEDED(Result))
424   Записывает в Result значение MFSetAttributeSize((*OutVideoMediaTypeOutput), MF_MT_FRAME_SIZE, InOptions.Width, InOptions.Height)
428 Если (SUCCEEDED(Result))
430   Записывает в Result значение MFSetAttributeRatio((*OutVideoMediaTypeOutput), MF_MT_FRAME_RATE, InOptions.FrameRate.Numerator, InOptions.FrameRate.Denominator)
434 Если (SUCCEEDED(Result))
437   Записывает в Result значение MFSetAttributeRatio((*OutVideoMediaTypeOutput), MF_MT_PIXEL_ASPECT_RATIO, 1, 1)
441 Если (SUCCEEDED(Result))
443   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709)
447 Если (SUCCEEDED(Result))
449   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_sRGB)
453 Если (SUCCEEDED(Result))
455   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709)
458 Если (SUCCEEDED(Result))
460   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235)
463 Если (SUCCEEDED(Result))
465   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(CODECAPI_AVEncCommonQualityVsSpeed, InOptions.CommonQualityVsSpeed)
476 Если (SUCCEEDED(Result))
478   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_MPEG2_PROFILE, GetEncodingProfile(InOptions.EncodingProfile))
480 Если (SUCCEEDED(Result))
482   Объявляет — EMoviePipelineMP4EncodeLevel Level = InOptions.EncodingLevel;
483   Объявляет — uint32_t LevelValue = Level == EMoviePipelineMP4EncodeLevel::Auto ? -1 : (uint32_t)Level;
484   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_MPEG2_LEVEL, LevelValue)
487 Если (SUCCEEDED(Result))
489   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(CODECAPI_AVEncH264CABACEnable, true)
492 Если (SUCCEEDED(Result))
494   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(CODECAPI_AVEncCommonRateControlMode, GetEncodingRateControl(InOptions.EncodingRateControl))
497 Если (SUCCEEDED(Result))
499   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(CODECAPI_AVEncMPVDefaultBPictureCount, 2)
503 Возвращает Result
```

<a id="sym-514460"></a>

## CreateAudioMediaOutputStream

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 506 · function

```
HRESULT CreateAudioMediaOutputStream(IMFMediaType ** OutVideoMediaTypeOutput,const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 506–555

```
508 Объявляет — HRESULT Result = S_OK;
509 Если (SUCCEEDED(Result))
511   Записывает в Result значение MFCreateMediaType(OutVideoMediaTypeOutput)
514 Если (*OutVideoMediaTypeOutput == nullptr)
516   Возвращает Result
519 Если (SUCCEEDED(Result))
521   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)
525 Если (SUCCEEDED(Result))
527   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_AAC)
531 Если (SUCCEEDED(Result))
533   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
537 Если (SUCCEEDED(Result))
539   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, InOptions.AudioSampleRate)
543 Если (SUCCEEDED(Result))
545   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, InOptions.AudioChannelCount)
549 Если (SUCCEEDED(Result))
551   Записывает в Result значение (*OutVideoMediaTypeOutput)->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, InOptions.AudioAverageBitRate)
554 Возвращает Result
```

<a id="sym-514461"></a>

## CreateVideoMediaTypeIn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 557 · function

```
HRESULT CreateVideoMediaTypeIn(IMFMediaType ** OutVideoMediaTypeIn,const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 557–630

```
559 Объявляет — HRESULT Result = S_OK;
562 Если (SUCCEEDED(Result))
564   Записывает в Result значение MFCreateMediaType(OutVideoMediaTypeIn)
567 Если (*OutVideoMediaTypeIn == nullptr)
569   Возвращает Result
573 Если (SUCCEEDED(Result))
575   Записывает в Result значение (*OutVideoMediaTypeIn)->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
579 Если (SUCCEEDED(Result))
581   Записывает в Result значение (*OutVideoMediaTypeIn)->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_ARGB32)
585 Если (SUCCEEDED(Result))
588   Записывает в Result значение (*OutVideoMediaTypeIn)->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive)
592 Если (SUCCEEDED(Result))
594   Записывает в Result значение MFSetAttributeSize((*OutVideoMediaTypeIn), MF_MT_FRAME_SIZE, InOptions.Width, InOptions.Height)
598 Если (SUCCEEDED(Result))
600   Записывает в Result значение MFSetAttributeRatio((*OutVideoMediaTypeIn), MF_MT_FRAME_RATE, InOptions.FrameRate.Numerator, InOptions.FrameRate.Denominator)
604 Если (SUCCEEDED(Result))
607   Записывает в Result значение MFSetAttributeRatio((*OutVideoMediaTypeIn), MF_MT_PIXEL_ASPECT_RATIO, 1, 1)
611 Если (SUCCEEDED(Result))
613   Записывает в Result значение (*OutVideoMediaTypeIn)->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, true)
618 Объявляет — const uint32 Stride = InOptions.Width * 4;
619 Если (SUCCEEDED(Result))
621   Записывает в Result значение (*OutVideoMediaTypeIn)->SetUINT32(MF_MT_DEFAULT_STRIDE, Stride)
624 Если (SUCCEEDED(Result))
626   Записывает в Result значение (*OutVideoMediaTypeIn)->SetUINT32(MF_MT_SAMPLE_SIZE, Stride * InOptions.Height)
629 Возвращает Result
```

<a id="sym-514462"></a>

## CreateAudioMediaTypeIn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 632 · function

```
HRESULT CreateAudioMediaTypeIn(IMFMediaType ** OutAudioMediaTypeIn,const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 632–696

```
634 Объявляет — HRESULT Result = S_OK;
635 Если (SUCCEEDED(Result))
637   Записывает в Result значение MFCreateMediaType(OutAudioMediaTypeIn)
640 Если (*OutAudioMediaTypeIn == nullptr)
642   Возвращает Result
645 Если (SUCCEEDED(Result))
647   Записывает в Result значение (*OutAudioMediaTypeIn)->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio)
650 Если (SUCCEEDED(Result))
653   Записывает в Result значение (*OutAudioMediaTypeIn)->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM)
656 Объявляет — const int32 BytesPerChannel = 2;
659 Если (SUCCEEDED(Result))
662   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, BytesPerChannel * 8)
666 Если (SUCCEEDED(Result))
668   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, InOptions.AudioSampleRate)
672 Если (SUCCEEDED(Result))
674   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, InOptions.AudioChannelCount)
678 Если (SUCCEEDED(Result))
680   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, true)
684 Если (SUCCEEDED(Result))
686   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_AUDIO_BLOCK_ALIGNMENT, InOptions.AudioChannelCount * BytesPerChannel)
690 Если (SUCCEEDED(Result))
692   Записывает в Result значение (*OutAudioMediaTypeIn)->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, (InOptions.AudioChannelCount * BytesPerChannel) * InOptions.AudioSampleRate)
695 Возвращает Result
```

<a id="sym-514463"></a>

## GetVideoStreamEncoderAttributes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 698 · function

```
HRESULT GetVideoStreamEncoderAttributes(IMFAttributes ** OutEncoderAttributes,const FMoviePipelineMP4EncoderOptions & InOptions)
```

AST · строки 698–783

```
700 Объявляет — HRESULT Result = MFCreateAttributes(OutEncoderAttributes, 1);
702 Если (*OutEncoderAttributes == nullptr)
704   Возвращает Result
709 Если (InOptions.EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::ConstantBitRate)
711   Если (SUCCEEDED(Result))
713     Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonMeanBitRate, InOptions.CommonMeanBitRate)
716   Если (SUCCEEDED(Result))
718     Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonBufferSize, InOptions.CommonMeanBitRate)
722 Иначе
722   Если (InOptions.EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::VariableBitRate_Constrained)
724     Если (SUCCEEDED(Result))
726       Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonBufferSize, InOptions.CommonMeanBitRate)
729     Если (SUCCEEDED(Result))
731       Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonMaxBitRate, InOptions.CommonMaxBitRate)
733     Если (SUCCEEDED(Result))
735       Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonMeanBitRate, InOptions.CommonMeanBitRate)
738   Иначе
738     Если (InOptions.EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::VariableBitRate)
740       Если (SUCCEEDED(Result))
742         Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonMaxBitRate, InOptions.CommonMaxBitRate)
744       Если (SUCCEEDED(Result))
746         Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonMeanBitRate, InOptions.CommonMeanBitRate)
749     Иначе
749       Если (InOptions.EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::Quality)
752         Если (SUCCEEDED(Result))
754           Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonRateControlMode, eAVEncCommonRateControlMode_Quality)
756         Если (SUCCEEDED(Result))
758           Записывает в Result значение (*OutEncoderAttributes)->SetUINT64(CODECAPI_AVEncVideoEncodeQP, InOptions.CommonConstantRateFactor)
760         Если (SUCCEEDED(Result))
762           Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonQuality, 0)
765       Иначе
765         Если (InOptions.EncodingRateControl == EMoviePipelineMP4EncodeRateControlMode::ConstantQP)
767           Если (SUCCEEDED(Result))
769             Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncCommonQuality, InOptions.CommonConstantRateFactor)
771           Если (SUCCEEDED(Result))
773             Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncVideoMinQP, InOptions.CommonConstantRateFactor)
775           Если (SUCCEEDED(Result))
777             Записывает в Result значение (*OutEncoderAttributes)->SetUINT32(CODECAPI_AVEncVideoMaxQP, InOptions.CommonConstantRateFactor)
782 Возвращает Result
```

<a id="sym-514464"></a>

## FMoviePipelineMP4Encoder::InitializeEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.cpp, строка 785 · function

```
bool FMoviePipelineMP4Encoder::InitializeEncoder()
```

AST · строки 785–922

```
787 Записывает в SinkWriter значение nullptr
790 Объявляет — IMFMediaType* VideoMediaTypeOut = nullptr;
791 Объявляет — IMFMediaType* VideoMediaTypeIn = nullptr;
793 Объявляет — IMFMediaType* AudioMediaTypeOut = nullptr;
794 Объявляет — IMFMediaType* AudioMediaTypeIn = nullptr;
796 Объявляет — IMFAttributes* ConfigAttributes = nullptr;
797 Объявляет — HRESULT Result = MFCreateAttributes(&ConfigAttributes, 1);
800 Если (SUCCEEDED(Result))
803   Вызывает ConfigAttributes->SetUINT32(CODECAPI_AVLowLatencyMode, false)
806   Вызывает ConfigAttributes->SetUINT32(MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, true)
809   Вызывает ConfigAttributes->SetUINT32(MF_SINK_WRITER_DISABLE_THROTTLING, true)
812 Если (SUCCEEDED(Result))
815   Записывает в Result значение MFCreateSinkWriterFromURL(*Options.OutputFilename, /*Byte Stream Dest*/ NULL, ConfigAttributes, &SinkWriter)
817 Если (SUCCEEDED(Result))
819   Записывает в Result значение CreateVideoMediaOutputStream(&VideoMediaTypeOut, Options)
823 Если (SUCCEEDED(Result) && SinkWriter)
825   Записывает в Result значение SinkWriter->AddStream(VideoMediaTypeOut, (DWORD*)&VideoStreamIndex)
828 Если (Options.bIncludeAudio)
830   Если (SUCCEEDED(Result))
832     Записывает в Result значение CreateAudioMediaOutputStream(&AudioMediaTypeOut, Options)
836   Если (SUCCEEDED(Result) && SinkWriter)
838     Записывает в Result значение SinkWriter->AddStream(AudioMediaTypeOut, (DWORD*)&AudioStreamIndex)
841   Если (SUCCEEDED(Result))
843     Записывает в Result значение CreateAudioMediaTypeIn(&AudioMediaTypeIn, Options)
847 Если (SUCCEEDED(Result))
849   Записывает в Result значение CreateVideoMediaTypeIn(&VideoMediaTypeIn, Options)
852 Если (SUCCEEDED(Result) && SinkWriter)
854   Объявляет — IMFAttributes* pEncAttrs = nullptr;
855   Записывает в Result значение GetVideoStreamEncoderAttributes(&pEncAttrs, Options)
856   Если (SUCCEEDED(Result))
858     Записывает в Result значение SinkWriter->SetInputMediaType(VideoStreamIndex, VideoMediaTypeIn, pEncAttrs)
861   Если (pEncAttrs)
863     Вызывает pEncAttrs->Release()
867 Если (Options.bIncludeAudio)
869   Если (SUCCEEDED(Result) && SinkWriter)
871     Записывает в Result значение SinkWriter->SetInputMediaType(AudioStreamIndex, AudioMediaTypeIn, NULL)
876 Если (SUCCEEDED(Result) && SinkWriter)
878   Объявляет — ICodecAPI* CodecApi = nullptr;
879   Записывает в Result значение SinkWriter->GetServiceForStream(VideoStreamIndex, GUID_NULL, __uuidof(ICodecAPI), (LPVOID*)&CodecApi)
883   Объявляет — const FString CodecApiDllPath = GetCodecApiDllPath(CodecApi);
884   Вызывает UE_LOGF(LogMovieRenderPipeline, Display, "Using the following encoder for the MP4 encode: %ls", *CodecApiDllPath)
888 Если (SUCCEEDED(Result) && SinkWriter)
890   Вызывает SinkWriter->BeginWriting()
893 Если (SUCCEEDED(Result) && SinkWriter)
895   Вызывает SinkWriter->AddRef()
899 Если (SinkWriter)
901   Вызывает SinkWriter->Release()
904 Если (VideoMediaTypeOut)
906   Вызывает VideoMediaTypeOut->Release()
908 Если (VideoMediaTypeIn)
910   Вызывает VideoMediaTypeIn->Release()
912 Если (AudioMediaTypeOut)
914   Вызывает AudioMediaTypeOut->Release()
916 Если (AudioMediaTypeIn)
918   Вызывает AudioMediaTypeIn->Release()
921 Возвращает Result == S_OK
```

<a id="sym-514465"></a>

## FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 18 · prototype

```
FMoviePipelineMP4Encoder::FMoviePipelineMP4Encoder(const FMoviePipelineMP4EncoderOptions & InOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0515.md#sym-514408) · [вариант 2](symbols-0515.md#sym-514451)

<a id="sym-514466"></a>

## FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 19 · prototype

```
FMoviePipelineMP4Encoder::~FMoviePipelineMP4Encoder()
```

[Разбор связанной реализации](symbols-0515.md#sym-514452)

<a id="sym-514467"></a>

## FMoviePipelineMP4Encoder::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 22 · prototype

```
bool FMoviePipelineMP4Encoder::Initialize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0515.md#sym-514410) · [вариант 2](symbols-0515.md#sym-514453)

Комментарий исходника

```
Call to initialize the Sink Writer. This must be done before attempting to write data to it.
```

<a id="sym-514468"></a>

## FMoviePipelineMP4Encoder::Finalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 25 · prototype

```
void FMoviePipelineMP4Encoder::Finalize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0515.md#sym-514411) · [вариант 2](symbols-0515.md#sym-514454)

Комментарий исходника

```
Finalize the video file and finish writing it to disk. Called by the destructor if not automatically called.
```

<a id="sym-514469"></a>

## FMoviePipelineMP4Encoder::WriteFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 28 · prototype

```
bool FMoviePipelineMP4Encoder::WriteFrame(const uint8 * InFrameData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0515.md#sym-514412) · [вариант 2](symbols-0515.md#sym-514455)

Комментарий исходника

```
Appends a new frame onto the output file.
```

<a id="sym-514470"></a>

## FMoviePipelineMP4Encoder::WriteAudioSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 30 · prototype

```
bool FMoviePipelineMP4Encoder::WriteAudioSample(const TArrayView<int16> & InAudioSamples)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0515.md#sym-514413) · [вариант 2](symbols-0515.md#sym-514456)

Комментарий исходника

```
Appends a new audio sample onto the audio stream.
```

<a id="sym-514471"></a>

## FMoviePipelineMP4Encoder::GetOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 32 · function

```
const FMoviePipelineMP4EncoderOptions & FMoviePipelineMP4Encoder::GetOptions() const
```

Границы Ctags · строки 32–32

```
32 Возвращает Options
```

<a id="sym-514472"></a>

## FMoviePipelineMP4Encoder::IsInitialized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 34 · function

```
bool FMoviePipelineMP4Encoder::IsInitialized() const
```

AST · строки 34–34

```
34 Возвращает bInitialized
```

<a id="sym-514473"></a>

## FMoviePipelineMP4Encoder::InitializeEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Private/Windows/MoviePipelineMP4Encoder.h, строка 38 · prototype

```
bool FMoviePipelineMP4Encoder::InitializeEncoder()
```

[Разбор связанной реализации](symbols-0515.md#sym-514464)

Комментарий исходника

```
Configure and initialize the output file
```

<a id="sym-514474"></a>

## UMovieGraphMP4EncoderNode::UMovieGraphMP4EncoderNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 20 · prototype

```
UE_API UMovieGraphMP4EncoderNode::UMovieGraphMP4EncoderNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514417)

<a id="sym-514475"></a>

## UMovieGraphMP4EncoderNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 23 · prototype

```
UE_API FText UMovieGraphMP4EncoderNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514418)

<a id="sym-514476"></a>

## UMovieGraphMP4EncoderNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 24 · prototype

```
UE_API FText UMovieGraphMP4EncoderNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514419)

<a id="sym-514477"></a>

## UMovieGraphMP4EncoderNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 25 · prototype

```
UE_API FText UMovieGraphMP4EncoderNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514420)

<a id="sym-514478"></a>

## UMovieGraphMP4EncoderNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 26 · prototype

```
UE_API FLinearColor UMovieGraphMP4EncoderNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514421)

<a id="sym-514479"></a>

## UMovieGraphMP4EncoderNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 27 · prototype

```
UE_API FSlateIcon UMovieGraphMP4EncoderNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514422)

<a id="sym-514480"></a>

## UMovieGraphMP4EncoderNode::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 28 · prototype

```
UE_API FText UMovieGraphMP4EncoderNode::GetBasicConfigShortDisplayName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514423)

<a id="sym-514481"></a>

## UMovieGraphMP4EncoderNode::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 33 · prototype

```
UE_API TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphMP4EncoderNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

[Разбор связанной реализации](symbols-0515.md#sym-514424)

Комментарий исходника

```
UMovieGraphVideoOutputNode Interface
```

<a id="sym-514482"></a>

## UMovieGraphMP4EncoderNode::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 34 · prototype

```
UE_API bool UMovieGraphMP4EncoderNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514425)

<a id="sym-514483"></a>

## UMovieGraphMP4EncoderNode::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 35 · prototype

```
UE_API void UMovieGraphMP4EncoderNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0515.md#sym-514426)

<a id="sym-514484"></a>

## UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 36 · prototype

```
UE_API void UMovieGraphMP4EncoderNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514427)

<a id="sym-514485"></a>

## UMovieGraphMP4EncoderNode::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 37 · prototype

```
UE_API void UMovieGraphMP4EncoderNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514429)

<a id="sym-514486"></a>

## UMovieGraphMP4EncoderNode::GetFilenameExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 38 · prototype

```
UE_API const TCHAR * UMovieGraphMP4EncoderNode::GetFilenameExtension() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514430)

<a id="sym-514487"></a>

## UMovieGraphMP4EncoderNode::IsAudioSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 39 · prototype

```
UE_API bool UMovieGraphMP4EncoderNode::IsAudioSupported() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514431)

<a id="sym-514488"></a>

## UMovieGraphMP4EncoderNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 43 · prototype

```
UE_API void UMovieGraphMP4EncoderNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514432)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-514489"></a>

## UMovieGraphMP4EncoderNode::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/Graph/MovieGraphMP4EncoderNode.h, строка 47 · prototype

```
void UMovieGraphMP4EncoderNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0515.md#sym-514433)

Комментарий исходника

```
IMovieGraphEvaluationNodeInjector Interface
```

<a id="sym-514490"></a>

## UMoviePipelineMP4EncoderOutput::UMoviePipelineMP4EncoderOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 18 · function

```
UMoviePipelineMP4EncoderOutput::UMoviePipelineMP4EncoderOutput()
```

AST · строки 18–21

```
19 Инициализирует — : UMoviePipelineVideoOutputBase()
20 Пустое тело функции.
```

<a id="sym-514491"></a>

## UMoviePipelineMP4EncoderOutput::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 25 · prototype

```
UE_API TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineMP4EncoderOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

[Разбор связанной реализации](symbols-0515.md#sym-514440)

Комментарий исходника

```
UMoviePipelineVideoOutputBase Interface
```

<a id="sym-514492"></a>

## UMoviePipelineMP4EncoderOutput::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 26 · prototype

```
UE_API bool UMoviePipelineMP4EncoderOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514441)

<a id="sym-514493"></a>

## UMoviePipelineMP4EncoderOutput::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 27 · prototype

```
UE_API void UMoviePipelineMP4EncoderOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

[Разбор связанной реализации](symbols-0515.md#sym-514442)

<a id="sym-514494"></a>

## UMoviePipelineMP4EncoderOutput::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 28 · prototype

```
UE_API void UMoviePipelineMP4EncoderOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514443)

<a id="sym-514495"></a>

## UMoviePipelineMP4EncoderOutput::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 29 · prototype

```
UE_API void UMoviePipelineMP4EncoderOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0515.md#sym-514444)

<a id="sym-514496"></a>

## UMoviePipelineMP4EncoderOutput::GetFilenameExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 30 · function

```
const TCHAR * UMoviePipelineMP4EncoderOutput::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mp4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("mp4")
```

<a id="sym-514497"></a>

## UMoviePipelineMP4EncoderOutput::IsAudioSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 31 · function

```
bool UMoviePipelineMP4EncoderOutput::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-514498"></a>

## UMoviePipelineMP4EncoderOutput::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 35 · prototype

```
UE_API void UMoviePipelineMP4EncoderOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514445)

Комментарий исходника

```
UMoviePipelineSetting Interface
```

<a id="sym-514499"></a>

## UMoviePipelineMP4EncoderOutput::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineMP4Encoder/Public/MoviePipelineMP4EncoderOutput.h, строка 40 · function

```
FText UMoviePipelineMP4EncoderOutput::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "MP4EncoderNode_DisplayName", "H.264 MP4 [8bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает NSLOCTEXT("MovieRenderPipeline", "MP4EncoderNode_DisplayName", "H.264 MP4 [8bit]")
```

<a id="sym-514500"></a>

## UE::MovieGraph::Private::__anone28076150111::StoreAndSetCvar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 21 · function

```
void UE::MovieGraph::Private::__anone28076150111::StoreAndSetCvar(IConsoleVariable * & OutCVar,int32 & OutPreviousValue,const TCHAR * InName,const int32 InNewValue)
```

AST · строки 21–29

```
23 Записывает в OutCVar значение IConsoleManager::Get().FindConsoleVariable(InName)
24 Если (OutCVar)
26   Записывает в OutPreviousValue значение OutCVar->GetInt()
27   Вызывает OutCVar->SetWithCurrentPriority(InNewValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-514501"></a>

## UE::MovieGraph::Private::__anone28076150111::RestoreCvar

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 31 · function

```
void UE::MovieGraph::Private::__anone28076150111::RestoreCvar(IConsoleVariable * InCVar,int32 InPreviousValue)
```

AST · строки 31–37

```
33 Если (InCVar)
35   Вызывает InCVar->SetWithCurrentPriority(InPreviousValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-514502"></a>

## UE::MovieGraph::Private::__anone28076150111::ResolveSkinnedMeshLOD

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 50 · function

```
int32 UE::MovieGraph::Private::__anone28076150111::ResolveSkinnedMeshLOD(const USkinnedMeshComponent * InSkinnedMeshComponent)
```

AST · строки 50–60

```
52 Если (!InSkinnedMeshComponent || InSkinnedMeshComponent->GetNumLODs() <= 0)
54   Возвращает INDEX_NONE
57 Объявляет — const int32 MinLODIndex = InSkinnedMeshComponent->ComputeMinLOD();
58 Объявляет — const int32 MaxLODIndex = InSkinnedMeshComponent->GetNumLODs() - 1;
59 Возвращает FMath::Clamp(InSkinnedMeshComponent->GetPredictedLODLevel(), MinLODIndex, MaxLODIndex)
```

<a id="sym-514503"></a>

## UE::MovieGraph::Private::__anone28076150111::HasGeometryOutputMeshDeformerForResolvedLOD

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 66 · function

```
bool UE::MovieGraph::Private::__anone28076150111::HasGeometryOutputMeshDeformerForResolvedLOD(const USkinnedMeshComponent * InSkinnedMeshComponent,const int32 InLODIndex)
```

AST · строки 66–81

```
68 Если (!InSkinnedMeshComponent || InLODIndex == INDEX_NONE)
70   Возвращает false
73 Объявляет — const UMeshDeformerInstance* MeshDeformerInstance = InSkinnedMeshComponent->GetMeshDeformerInstanceForLOD(InLODIndex);
74 Если (!MeshDeformerInstance)
76   Возвращает false
79 Объявляет — const EMeshDeformerOutputBuffer OutputBuffers = MeshDeformerInstance->GetOutputBuffers();
80 Возвращает EnumHasAnyFlags(OutputBuffers, EMeshDeformerOutputBuffer::SkinnedMeshPosition | EMeshDeformerOutputBuffer::SkinnedMeshTangents)
```

<a id="sym-514504"></a>

## UE::MovieGraph::Private::__anone28076150111::ShouldClearSkinnedMotionVector

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 90 · function

```
bool UE::MovieGraph::Private::__anone28076150111::ShouldClearSkinnedMotionVector(const USkinnedMeshComponent * InSkinnedMeshComponent)
```

AST · строки 90–106

```
92 Если (!InSkinnedMeshComponent)
94   Возвращает false
97 Объявляет — const int32 LODIndex = ResolveSkinnedMeshLOD(InSkinnedMeshComponent);
98 Объявляет — const bool bHasGeometryOutputMeshDeformerForLOD = HasGeometryOutputMeshDeformerForResolvedLOD(InSkinnedMeshComponent, LODIndex);
100 Если (bHasGeometryOutputMeshDeformerForLOD && CVarMoviePipelineLayerWarmUpSkipMeshDeformerMotionVectorClear.GetValueOnGameThread())
102   Возвращает false
105 Возвращает true
```

<a id="sym-514505"></a>

## UE::MovieGraph::Private::FLumenCvarCache::~FLumenCvarCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 109 · function

```
UE::MovieGraph::Private::FLumenCvarCache::~FLumenCvarCache()
```

Передаёт управление Restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–114

```
113 Вызывает Restore()
```

<a id="sym-514506"></a>

## UE::MovieGraph::Private::FLumenCvarCache::StoreAndOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 116 · function

```
void UE::MovieGraph::Private::FLumenCvarCache::StoreAndOverride()
```

AST · строки 116–123

```
118 Вызывает StoreAndSetCvar(RadiosityUpdateFactor.CVar, RadiosityUpdateFactor.PreviousValue, TEXT("r.LumenScene.Radiosity.UpdateFactor"), 1)
119 Вызывает StoreAndSetCvar(SurfaceCacheCardCaptureFactor.CVar, SurfaceCacheCardCaptureFactor.PreviousValue, TEXT("r.LumenScene.SurfaceCache.CardCaptureFactor"), 1)
120 Вызывает StoreAndSetCvar(SurfaceCacheFeedback.CVar, SurfaceCacheFeedback.PreviousValue, TEXT("r.LumenScene.SurfaceCache.Feedback"), 0)
121 Вызывает StoreAndSetCvar(SurfaceCacheRecaptureEveryFrame.CVar, SurfaceCacheRecaptureEveryFrame.PreviousValue, TEXT("r.LumenScene.SurfaceCache.RecaptureEveryFrame"), 1)
122 Записывает в bHasOverriddenState значение true
```

<a id="sym-514507"></a>

## UE::MovieGraph::Private::FLumenCvarCache::RelaxForConvergence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 125 · function

```
void UE::MovieGraph::Private::FLumenCvarCache::RelaxForConvergence() const
```

AST · строки 125–146

```
132 Если (SurfaceCacheRecaptureEveryFrame.CVar)
134   Вызывает SurfaceCacheRecaptureEveryFrame.CVar->SetWithCurrentPriority(0, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
139 Вызывает RestoreCvar(SurfaceCacheFeedback.CVar, SurfaceCacheFeedback.PreviousValue)
145 Вызывает RestoreCvar(SurfaceCacheCardCaptureFactor.CVar, SurfaceCacheCardCaptureFactor.PreviousValue)
```

<a id="sym-514508"></a>

## UE::MovieGraph::Private::FLumenCvarCache::Restore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 148 · function

```
void UE::MovieGraph::Private::FLumenCvarCache::Restore()
```

AST · строки 148–161

```
150 Если (!bHasOverriddenState)
152   Завершает вызов без значения
155 Вызывает RestoreCvar(RadiosityUpdateFactor.CVar, RadiosityUpdateFactor.PreviousValue)
156 Вызывает RestoreCvar(SurfaceCacheCardCaptureFactor.CVar, SurfaceCacheCardCaptureFactor.PreviousValue)
157 Вызывает RestoreCvar(SurfaceCacheFeedback.CVar, SurfaceCacheFeedback.PreviousValue)
158 Вызывает RestoreCvar(SurfaceCacheRecaptureEveryFrame.CVar, SurfaceCacheRecaptureEveryFrame.PreviousValue)
160 Записывает в bHasOverriddenState значение false
```

<a id="sym-514509"></a>

## UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 163 · function

```
int32 UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames(const UMovieGraphEvaluatedConfig * InEvaluatedConfig,const FName InBranchName)
```

AST · строки 163–183

```
165 Если (!InEvaluatedConfig)
167   Возвращает 0
170 Объявляет — constexpr bool bIncludeCDOs = true;
171 Объявляет — const UMovieGraphWarmUpSettingNode* WarmUpNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphWarmUpSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs);
173 Объявляет — int32 EffectiveFrames = WarmUpNode ? WarmUpNode->LayerWarmUpFrames : 0;
175 Объявляет — const UMovieGraphRenderLayerNode* RenderLayerNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphRenderLayerNode>(InBranchName, bIncludeCDOs);
177 Если (RenderLayerNode && RenderLayerNode->bOverride_LayerWarmUpFrames)
179   Записывает в EffectiveFrames значение RenderLayerNode->LayerWarmUpFrames
182 Возвращает FMath::Max(EffectiveFrames, 0)
```

<a id="sym-514510"></a>

## UE::MovieGraph::Private::PerformLayerWarmUps

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.cpp, строка 185 · function

```
void UE::MovieGraph::Private::PerformLayerWarmUps(const UWorld * InWorld,const int32 InNumLayerWarmUpFrames,FMovieGraphTimeStepData & InOutWarmUpTimeStepData,const FMovieGraphTraversalContext & InFrameTraversalContext,UE::MovieGraph::Rendering::FMovieGraphImagePassBase & InPassInstance,FLumenCvarCache & InOutLumenCvarCache)
```

AST · строки 185–252

```
193 Если (InNumLayerWarmUpFrames <= 0 || !InWorld)
195   Завершает вызов без значения
213 Объявляет — TInlineComponentArray<USkinnedMeshComponent*> SkinnedMeshes;
214 Цикл — for (TActorIterator<AActor> ActorIt(InWorld); ActorIt; ++ActorIt)
216   Вызывает ActorIt->GetComponents(SkinnedMeshes)
218   Перебор — for (USkinnedMeshComponent* SkinnedMeshComponent : SkinnedMeshes)
220     Если (ShouldClearSkinnedMotionVector(SkinnedMeshComponent))
222       Вызывает SkinnedMeshComponent->ClearMotionVector()
228 Объявляет — bool bDidRelaxLumenForConvergence = false;
229 Цикл — for (int32 WarmUpIndex = 0; WarmUpIndex < InNumLayerWarmUpFrames; ++WarmUpIndex)
235   Если (WarmUpIndex == 1)
237     Записывает в bDidRelaxLumenForConvergence значение true
238     Вызывает InOutLumenCvarCache.RelaxForConvergence()
241   Записывает в InOutWarmUpTimeStepData.bIsCameraCut значение (WarmUpIndex == 0)
242   Вызывает InPassInstance.Render(InFrameTraversalContext, InOutWarmUpTimeStepData)
243   Обновляет InOutWarmUpTimeStepData.RenderedFrameNumber операцией += с 1
248 Если (!bDidRelaxLumenForConvergence)
250   Вызывает InOutLumenCvarCache.RelaxForConvergence()
```

<a id="sym-514511"></a>

## UE::MovieGraph::Private::FLumenCvarCache::FLumenCvarCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 33 · prototype

```
UE::MovieGraph::Private::FLumenCvarCache::FLumenCvarCache()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514512"></a>

## UE::MovieGraph::Private::FLumenCvarCache::~FLumenCvarCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 34 · prototype

```
UE::MovieGraph::Private::FLumenCvarCache::~FLumenCvarCache()
```

[Разбор связанной реализации](symbols-0515.md#sym-514505)

<a id="sym-514513"></a>

## UE::MovieGraph::Private::FLumenCvarCache::FLumenCvarCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 36 · prototype

```
UE::MovieGraph::Private::FLumenCvarCache::FLumenCvarCache(const FLumenCvarCache &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-514514"></a>

## UE::MovieGraph::Private::FLumenCvarCache::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 37 · prototype

```
FLumenCvarCache & UE::MovieGraph::Private::FLumenCvarCache::operator =(const FLumenCvarCache &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-514515"></a>

## UE::MovieGraph::Private::FLumenCvarCache::StoreAndOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 40 · prototype

```
void UE::MovieGraph::Private::FLumenCvarCache::StoreAndOverride()
```

[Разбор связанной реализации](symbols-0515.md#sym-514506)

Комментарий исходника

```
Store current cvar values and apply aggressive settings for the first warm-up frame.
```

<a id="sym-514516"></a>

## UE::MovieGraph::Private::FLumenCvarCache::RelaxForConvergence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 52 · prototype

```
void UE::MovieGraph::Private::FLumenCvarCache::RelaxForConvergence() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514507)

Комментарий исходника

```
Relax the first-frame-only settings so Lumen can converge through temporal accumulation.
Intended to be called EXACTLY ONCE per layer warm-up sequence, immediately after the first
layer warm-up render. Calling it more often is not idempotent in practice: every
IConsoleVariable::Set() invokes OnChanged() which enqueues an RT shadow-propagation
command and flags all registered cvar sinks regardless of value equality, which disrupts
Lumen's temporal convergence on subsequent warm-up frames.

RadiosityUpdateFactor remains overridden through the final render (Restore() resets it).
```

<a id="sym-514517"></a>

## UE::MovieGraph::Private::FLumenCvarCache::Restore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 55 · prototype

```
void UE::MovieGraph::Private::FLumenCvarCache::Restore()
```

[Разбор связанной реализации](symbols-0515.md#sym-514508)

Комментарий исходника

```
Restore all cvars to their original values. Safe to call multiple times; only acts if StoreAndOverride was called.
```

<a id="sym-514518"></a>

## UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 75 · prototype

```
int32 UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames(const UMovieGraphEvaluatedConfig * InEvaluatedConfig,FName InBranchName)
```

[Разбор связанной реализации](symbols-0515.md#sym-514509)

Комментарий исходника

```
Computes the number of layer warm-up frames to run for a given layer. The Warm Up Settings node
provides the global value; a Render Layer node on the given branch can optionally override it.
```

<a id="sym-514519"></a>

## UE::MovieGraph::Private::PerformLayerWarmUps

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/DeferredLayerWarmUpHelpers.h, строка 86 · prototype

```
void UE::MovieGraph::Private::PerformLayerWarmUps(const UWorld * InWorld,int32 InNumLayerWarmUpFrames,FMovieGraphTimeStepData & InOutWarmUpTimeStepData,const FMovieGraphTraversalContext & InFrameTraversalContext,UE::MovieGraph::Rendering::FMovieGraphImagePassBase & InPassInstance,FLumenCvarCache & InOutLumenCvarCache)
```

[Разбор связанной реализации](symbols-0515.md#sym-514510)

Комментарий исходника

```
Perform N layer warm-up frames before the layer's final render. The first layer warm-up frame is flagged
as a camera cut to suppress velocity/motion-blur artifacts from stale previous-frame transforms.
Skeletal mesh bone velocity buffers are cleared before warm-ups begin to prevent cross-layer leakage;
mesh deformers that write deformed geometry buffers are skipped by default because those buffers are
managed separately from the skeletal bone-buffer path.
The Lumen cvar cache is relaxed after the first warm-up frame so Lumen can converge through temporal
accumulation on subsequent frames and on the actual render.
```

<a id="sym-514520"></a>

## UMovieGraphDeferredPanoramicNode::UMovieGraphDeferredPanoramicNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 14 · function

```
UMovieGraphDeferredPanoramicNode::UMovieGraphDeferredPanoramicNode()
```

AST · строки 14–29

```
15 Инициализирует — : NumHorizontalSteps(8) , NumVerticalSteps(3) , bFollowCameraOrientation(true) , bAllocateHistoryPerPane(false) , bPageToSystemMemory(false) , SpatialSampleCount(1) , AntiAliasingMethod(EAntiAliasingMethod::AAM_TSR) , Filter(EMoviePipelinePanoramicFilterType::Bilinear) , bWriteAllSamples(false) , bDisableToneCurve(false) , bAllowOCIO(true) , ViewModeIndex(VMI_Lit)
28 Записывает в RendererName значение TEXT("DeferredPanoramic")
```

<a id="sym-514521"></a>

## UMovieGraphDeferredPanoramicNode::~UMovieGraphDeferredPanoramicNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 32 · prototype

```
UMovieGraphDeferredPanoramicNode::~UMovieGraphDeferredPanoramicNode()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514522"></a>

## UMovieGraphDeferredPanoramicNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 34 · function

```
void UMovieGraphDeferredPanoramicNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 34–45

```
40 Записывает в CurrentWarmUpTimeStepData значение InTimeData
41 Записывает в CurrentWarmUpTimeStepData.bDiscardOutput значение true
42 Записывает в CurrentWarmUpTimeStepData.bRequiresAccumulator значение false
44 Вызывает Super::RenderImpl(InFrameTraversalContext, InTimeData)
```

<a id="sym-514523"></a>

## UMovieGraphDeferredPanoramicNode::PreLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 47 · function

```
void UMovieGraphDeferredPanoramicNode::PreLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 47–82

```
53 Объявляет — const bool bIsShotWarmUpFrame = InTimeData.ShotOutputFrameNumber < 0;
54 Если (bIsShotWarmUpFrame)
56   Завершает вызов без значения
59 Объявляет — const int32 EffectiveLayerWarmUpFrames = UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames( InFrameTraversalContext.Time.EvaluatedConfig, InInstance->GetBranchName());
62 Объявляет — TUniquePtr<UE::MovieGraph::Private::FLumenCvarCache> LumenCvarCache = MakeUnique<UE::MovieGraph::Private::FLumenCvarCache>();
64 Если (EffectiveLayerWarmUpFrames > 0)
68   Вызывает LumenCvarCache->StoreAndOverride()
72   Вызывает UE::MovieGraph::Private::PerformLayerWarmUps( InInstance->GetRenderer()->GetWorld(), EffectiveLayerWarmUpFrames, CurrentWarmUpTimeStepData, InFrameTraversalContext, *InInstance, *LumenCvarCache)
81 Вызывает ActiveLayerCaches.Add(InInstance.Get(), MoveTemp(LumenCvarCache))
```

<a id="sym-514524"></a>

## UMovieGraphDeferredPanoramicNode::PostLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 84 · function

```
void UMovieGraphDeferredPanoramicNode::PostLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext &,const FMovieGraphTimeStepData &)
```

AST · строки 84–94

```
89 Если (TUniquePtr<UE::MovieGraph::Private::FLumenCvarCache>* Cache = ActiveLayerCaches.Find(InInstance.Get()))
91   Вызывает (*Cache)->Restore()
92   Вызывает ActiveLayerCaches.Remove(InInstance.Get())
```

<a id="sym-514525"></a>

## UMovieGraphDeferredPanoramicNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 96 · function

```
void UMovieGraphDeferredPanoramicNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 96–120

```
98 Объявляет — FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
100 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("pano_count_h"), FString::FromInt(NumHorizontalSteps))
101 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/paneCountH"), *MetadataPrefix), FString::FromInt(NumHorizontalSteps))
103 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("pano_count_v"), FString::FromInt(NumVerticalSteps))
104 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/paneCountV"), *MetadataPrefix), FString::FromInt(NumVerticalSteps))
106 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("pano_follow_orientation"), FString::FromInt(bFollowCameraOrientation))
107 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/followOrientation"), *MetadataPrefix), FString::FromInt(bFollowCameraOrientation))
109 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("aaMethod"), UEnum::GetValueAsString(AntiAliasingMethod))
110 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/aaMethod"), *MetadataPrefix), UEnum::GetValueAsString(AntiAliasingMethod))
112 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("pano_filter"), UEnum::GetValueAsString(Filter))
113 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/filter"), *MetadataPrefix), UEnum::GetValueAsString(Filter))
115 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("disable_tonecurve"), FString::FromInt(bDisableToneCurve))
116 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/disableTonecurve"), *MetadataPrefix), FString::FromInt(bDisableToneCurve))
118 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("history_per_pane"), FString::FromInt(bAllocateHistoryPerPane))
119 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/historyPerPane"), *MetadataPrefix), FString::FromInt(bAllocateHistoryPerPane))
```

<a id="sym-514526"></a>

## UMovieGraphDeferredPanoramicNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 122 · function

```
FEngineShowFlags UMovieGraphDeferredPanoramicNode::GetShowFlags() const
```

AST · строки 122–131

```
124 Объявляет — FEngineShowFlags Flags = Super::GetShowFlags();
125 Вызывает Flags.SetVignette(false)
126 Вызывает Flags.SetSceneColorFringe(false)
127 Вызывает Flags.SetPhysicalMaterialMasks(false)
128 Вызывает Flags.SetDepthOfField(false)
130 Возвращает Flags
```

<a id="sym-514527"></a>

## UMovieGraphDeferredPanoramicNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 134 · function

```
FText UMovieGraphDeferredPanoramicNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderGraph", "DeferredPanoramicNodeTitle", "Panoramic Deferred Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает NSLOCTEXT("MovieRenderGraph", "DeferredPanoramicNodeTitle", "Panoramic Deferred Renderer")
```

<a id="sym-514528"></a>

## UMovieGraphDeferredPanoramicNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 139 · function

```
FSlateIcon UMovieGraphDeferredPanoramicNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 139–145

```
141 Объявляет — static const FSlateIcon DeferredRendererIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.SizeMap");
142 Записывает в OutColor значение FLinearColor::White
144 Возвращает DeferredRendererIcon
```

<a id="sym-514529"></a>

## UMovieGraphDeferredPanoramicNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 148 · function

```
void UMovieGraphDeferredPanoramicNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 148–154

```
150 Вызывает Super::UpdateTelemetry(InTelemetry)
152 Записывает в InTelemetry->bUsesPanoramic значение true
153 Записывает в InTelemetry->AntiAliasingType значение UEnum::GetValueAsString(UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(bOverride_AntiAliasingMethod, AntiAliasingMethod))
```

<a id="sym-514530"></a>

## UMovieGraphDeferredPanoramicNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 156 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphDeferredPanoramicNode::CreateInstance() const
```

AST · строки 156–159

```
158 Возвращает MakeUnique<UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass>()
```

<a id="sym-514531"></a>

## UMovieGraphDeferredPanoramicNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 161 · function

```
EViewModeIndex UMovieGraphDeferredPanoramicNode::GetViewModeIndex() const
```

AST · строки 161–164

```
163 Возвращает ViewModeIndex
```

<a id="sym-514532"></a>

## UMovieGraphDeferredPanoramicNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 166 · function

```
bool UMovieGraphDeferredPanoramicNode::GetWriteAllSamples() const
```

AST · строки 166–169

```
168 Возвращает bWriteAllSamples
```

<a id="sym-514533"></a>

## UMovieGraphDeferredPanoramicNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 171 · function

```
int32 UMovieGraphDeferredPanoramicNode::GetNumSpatialSamples() const
```

AST · строки 171–174

```
173 Возвращает SpatialSampleCount
```

<a id="sym-514534"></a>

## UMovieGraphDeferredPanoramicNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 176 · function

```
bool UMovieGraphDeferredPanoramicNode::GetDisableToneCurve() const
```

AST · строки 176–179

```
178 Возвращает bDisableToneCurve
```

<a id="sym-514535"></a>

## UMovieGraphDeferredPanoramicNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 181 · function

```
bool UMovieGraphDeferredPanoramicNode::GetAllowOCIO() const
```

AST · строки 181–184

```
183 Возвращает bAllowOCIO
```

<a id="sym-514536"></a>

## UMovieGraphDeferredPanoramicNode::GetAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.cpp, строка 186 · function

```
EAntiAliasingMethod UMovieGraphDeferredPanoramicNode::GetAntiAliasingMethod() const
```

AST · строки 186–189

```
188 Возвращает AntiAliasingMethod
```

<a id="sym-514537"></a>

## UMovieGraphDeferredRenderPassNode::RegisterPassInstanceFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 19 · function

```
void UMovieGraphDeferredRenderPassNode::RegisterPassInstanceFactory(FName InName,FPassInstanceFactory InFactory)
```

AST · строки 19–33

```
21 Объявляет — FScopeLock Lock(&PassInstanceFactoriesCS);
24 Перебор — for (FNamedPassFactory& Existing : PassInstanceFactories)
26   Если (Existing.Name == InName)
28     Записывает в Existing.Factory значение MoveTemp(InFactory)
29     Завершает вызов без значения
32 Вызывает PassInstanceFactories.Add({ InName, MoveTemp(InFactory) })
```

<a id="sym-514538"></a>

## UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 35 · function

```
void UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory(FName InName)
```

AST · строки 35–43

```
37 Объявляет — FScopeLock Lock(&PassInstanceFactoriesCS);
39 Вызывает PassInstanceFactories.RemoveAll([InName](const FNamedPassFactory& Entry) { return Entry.Name == InName; })
```

<a id="sym-514539"></a>

## UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory::__anond14234e00102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 40 · function

```
UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory::__anond14234e00102(const FNamedPassFactory& Entry)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [InName]
41 Возвращает Entry.Name == InName
```

<a id="sym-514540"></a>

## UMovieGraphDeferredRenderPassNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 45 · function

```
void UMovieGraphDeferredRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

AST · строки 45–101

```
47 Перебор — for (const FMovieGraphRenderPassLayerData& LayerData : InSetupData.Layers)
49   Объявляет — TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> RendererInstance;
50   Объявляет — FName WinningFactory;
54   Объявляет — FScopeLock Lock(&PassInstanceFactoriesCS);
56   Перебор — for (const FNamedPassFactory& Entry : PassInstanceFactories)
58     Если (!Entry.Factory)
60       Переходит к следующей итерации — continue;
63     Объявляет — FPassInstanceFactoryContext Context{LayerData, InSetupData.Renderer.Get(), InSetupData.EvaluatedConfig};
64     Объявляет — TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> Override = Entry.Factory(Context);
67     Если (!Override)
69       Переходит к следующей итерации — continue;
72     Если (RendererInstance)
75       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Deferred pass factory conflict for layer '%ls': " "'%ls' was already selected, ignoring '%ls'. " "Multiple plugins are trying to override the deferred renderer for the same layer.", *LayerData.LayerName, *WinningFactory.ToString(), *Entry.Name.ToString())
81     Иначе
83       Записывает в RendererInstance значение MoveTemp(Override)
84       Записывает в WinningFactory значение Entry.Name
90   Если (!RendererInstance)
92     Записывает в RendererInstance значение CreateInstance()
95   Если (RendererInstance)
97     Вызывает RendererInstance->Setup(InSetupData.Renderer, this, LayerData)
98     Вызывает CurrentInstances.Add(MoveTemp(RendererInstance))
```

<a id="sym-514541"></a>

## UMovieGraphDeferredRenderPassNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 103 · function

```
void UMovieGraphDeferredRenderPassNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 103–114

```
109 Записывает в CurrentWarmUpTimeStepData значение InTimeData
110 Записывает в CurrentWarmUpTimeStepData.bDiscardOutput значение true
111 Записывает в CurrentWarmUpTimeStepData.bRequiresAccumulator значение false
113 Вызывает Super::RenderImpl(InFrameTraversalContext, InTimeData)
```

<a id="sym-514542"></a>

## UMovieGraphDeferredRenderPassNode::PreLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 116 · function

```
void UMovieGraphDeferredRenderPassNode::PreLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 116–151

```
122 Объявляет — const bool bIsShotWarmUpFrame = InTimeData.ShotOutputFrameNumber < 0;
123 Если (bIsShotWarmUpFrame)
125   Завершает вызов без значения
128 Объявляет — const int32 EffectiveLayerWarmUpFrames = UE::MovieGraph::Private::ResolveEffectiveLayerWarmUpFrames( InFrameTraversalContext.Time.EvaluatedConfig, InInstance->GetBranchName());
131 Объявляет — TUniquePtr<UE::MovieGraph::Private::FLumenCvarCache> LumenCvarCache = MakeUnique<UE::MovieGraph::Private::FLumenCvarCache>();
133 Если (EffectiveLayerWarmUpFrames > 0)
137   Вызывает LumenCvarCache->StoreAndOverride()
141   Вызывает UE::MovieGraph::Private::PerformLayerWarmUps( InInstance->GetRenderer()->GetWorld(), EffectiveLayerWarmUpFrames, CurrentWarmUpTimeStepData, InFrameTraversalContext, *InInstance, *LumenCvarCache)
150 Вызывает ActiveLayerCaches.Add(InInstance.Get(), MoveTemp(LumenCvarCache))
```

<a id="sym-514543"></a>

## UMovieGraphDeferredRenderPassNode::PostLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 153 · function

```
void UMovieGraphDeferredRenderPassNode::PostLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext &,const FMovieGraphTimeStepData &)
```

AST · строки 153–163

```
158 Если (TUniquePtr<UE::MovieGraph::Private::FLumenCvarCache>* Cache = ActiveLayerCaches.Find(InInstance.Get()))
160   Вызывает (*Cache)->Restore()
161   Вызывает ActiveLayerCaches.Remove(InInstance.Get())
```

<a id="sym-514544"></a>

## UMovieGraphDeferredRenderPassNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 165 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphDeferredRenderPassNode::CreateInstance() const
```

AST · строки 165–168

```
167 Возвращает MakeUnique<UE::MovieGraph::Rendering::FMovieGraphDeferredPass>()
```

<a id="sym-514545"></a>

## UMovieGraphDeferredRenderPassNode::UMovieGraphDeferredRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 170 · function

```
UMovieGraphDeferredRenderPassNode::UMovieGraphDeferredRenderPassNode()
```

AST · строки 170–201

```
171 Инициализирует — : SpatialSampleCount(1) , AntiAliasingMethod(EAntiAliasingMethod::AAM_TSR) , bWriteAllSamples(false) , bDisableToneCurve(false) , bAllowOCIO(true) , ViewModeIndex(VMI_Lit) , bIncludeBeautyRenderInOutput(true) , PPMFileNameFormat(TEXT("{sequence_name}.{layer_name}.{renderer_sub_name}.{frame_number}")) , bEnableHighResolutionTiling(false) , TileCount(1) , OverlapPercentage(0.f) , bAllocateHistoryPerTile(false) , bPageToSystemMemory(false)
185 Записывает в RendererName значение TEXT("Deferred")
188 Объявляет — TArray<FString> DefaultPostProcessMaterials;
189 Вызывает DefaultPostProcessMaterials.Add(DefaultDepthAsset)
190 Вызывает DefaultPostProcessMaterials.Add(DefaultMotionVectorsAsset)
192 Перебор — for (FString& MaterialPath : DefaultPostProcessMaterials)
194   Объявляет — FMoviePipelinePostProcessPass& NewPass = AdditionalPostProcessMaterials.AddDefaulted_GetRef();
195   Записывает в NewPass.Name значение (MaterialPath == DefaultDepthAsset) ? FString(TEXT("depth")) : FString(TEXT("motion"))
196   Записывает в NewPass.Material значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(MaterialPath))
197   Записывает в NewPass.bEnabled значение false
198   Записывает в NewPass.bHighPrecisionOutput значение MaterialPath.Equals(DefaultDepthAsset)
199   Записывает в NewPass.bUseLosslessCompression значение true
```

<a id="sym-514546"></a>

## UMovieGraphDeferredRenderPassNode::~UMovieGraphDeferredRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 204 · prototype

```
UMovieGraphDeferredRenderPassNode::~UMovieGraphDeferredRenderPassNode()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514547"></a>

## UMovieGraphDeferredRenderPassNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 206 · function

```
void UMovieGraphDeferredRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 206–225

```
208 Объявляет — FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
211 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("ss_count"), FString::FromInt(SpatialSampleCount))
212 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/spatialSampleCount"), *MetadataPrefix), FString::FromInt(SpatialSampleCount))
214 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("disable_tonecurve"), FString::FromInt(bDisableToneCurve))
215 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/disableTonecurve"), *MetadataPrefix), FString::FromInt(bDisableToneCurve))
217 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("overlap_percentage"), FString::SanitizeFloat(OverlapPercentage))
218 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/highres/overlapPercentage"), *MetadataPrefix), FString::SanitizeFloat(OverlapPercentage))
220 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("history_per_tile"), FString::FromInt(bAllocateHistoryPerTile))
221 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/highres/historyPerTile"), *MetadataPrefix), FString::FromInt(bAllocateHistoryPerTile))
223 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("aaMethod"), UEnum::GetValueAsString(AntiAliasingMethod))
224 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/aaMethod"), *MetadataPrefix), UEnum::GetValueAsString(AntiAliasingMethod))
```

<a id="sym-514548"></a>

## UMovieGraphDeferredRenderPassNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 227 · function

```
void UMovieGraphDeferredRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 227–238

```
229 Вызывает Super::UpdateTelemetry(InTelemetry)
231 Записывает в InTelemetry->bUsesDeferred значение true
232 Обновляет InTelemetry->bUsesPPMs операцией |= с Algo::AnyOf(AdditionalPostProcessMaterials, [](const FMoviePipelinePostProcessPass& Pass) { return Pass.bEnabled; })
233 Записывает в InTelemetry->SpatialSampleCount значение FMath::Max(InTelemetry->SpatialSampleCount, SpatialSampleCount)
234 Записывает в InTelemetry->AntiAliasingType значение UEnum::GetValueAsString(UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(bOverride_AntiAliasingMethod, AntiAliasingMethod))
235 Записывает в InTelemetry->HighResTileCount значение FMath::Max(InTelemetry->HighResTileCount, TileCount)
236 Записывает в InTelemetry->HighResOverlap значение FMath::Max(InTelemetry->HighResOverlap, OverlapPercentage)
237 Обновляет InTelemetry->bUsesPageToSystemMemory операцией |= с bPageToSystemMemory
```

<a id="sym-514549"></a>

## UMovieGraphDeferredRenderPassNode::UpdateTelemetry::__anond14234e00202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 232 · function

```
UMovieGraphDeferredRenderPassNode::UpdateTelemetry::__anond14234e00202(const FMoviePipelinePostProcessPass& Pass)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает Pass.bEnabled
```

<a id="sym-514550"></a>

## UMovieGraphDeferredRenderPassNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 240 · function

```
void UMovieGraphDeferredRenderPassNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

AST · строки 240–248

```
242 Вызывает Super::ResolveTokenContainingProperties(ResolveFunc, InContext)
244 Перебор — for (FMoviePipelinePostProcessPass& PostProcessPass : AdditionalPostProcessMaterials)
246   Вызывает ResolveFunc(PostProcessPass.Name)
```

<a id="sym-514551"></a>

## UMovieGraphDeferredRenderPassNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 251 · function

```
FText UMovieGraphDeferredRenderPassNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "DeferredRenderPassGraphNode_Description", "Deferred Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает NSLOCTEXT("MovieGraphNodes", "DeferredRenderPassGraphNode_Description", "Deferred Renderer")
```

<a id="sym-514552"></a>

## UMovieGraphDeferredRenderPassNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 256 · function

```
FSlateIcon UMovieGraphDeferredRenderPassNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 256–262

```
258 Объявляет — static const FSlateIcon DeferredRendererIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.HighResScreenshot");
260 Записывает в OutColor значение FLinearColor::White
261 Возвращает DeferredRendererIcon
```

<a id="sym-514553"></a>

## UMovieGraphDeferredRenderPassNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 265 · function

```
EViewModeIndex UMovieGraphDeferredRenderPassNode::GetViewModeIndex() const
```

AST · строки 265–268

```
267 Возвращает ViewModeIndex
```

<a id="sym-514554"></a>

## UMovieGraphDeferredRenderPassNode::GetWriteBeautyPassToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 270 · function

```
bool UMovieGraphDeferredRenderPassNode::GetWriteBeautyPassToDisk() const
```

AST · строки 270–273

```
272 Возвращает bIncludeBeautyRenderInOutput
```

<a id="sym-514555"></a>

## UMovieGraphDeferredRenderPassNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 275 · function

```
bool UMovieGraphDeferredRenderPassNode::GetWriteAllSamples() const
```

AST · строки 275–278

```
277 Возвращает bWriteAllSamples
```

<a id="sym-514556"></a>

## UMovieGraphDeferredRenderPassNode::GetAdditionalPostProcessMaterials

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 280 · function

```
TArray<FMoviePipelinePostProcessPass> UMovieGraphDeferredRenderPassNode::GetAdditionalPostProcessMaterials() const
```

AST · строки 280–283

```
282 Возвращает AdditionalPostProcessMaterials
```

<a id="sym-514557"></a>

## UMovieGraphDeferredRenderPassNode::GetPPMFileNameFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 285 · function

```
FString UMovieGraphDeferredRenderPassNode::GetPPMFileNameFormatString() const
```

AST · строки 285–288

```
287 Возвращает PPMFileNameFormat
```

<a id="sym-514558"></a>

## UMovieGraphDeferredRenderPassNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 290 · function

```
int32 UMovieGraphDeferredRenderPassNode::GetNumSpatialSamples() const
```

AST · строки 290–293

```
292 Возвращает SpatialSampleCount
```

<a id="sym-514559"></a>

## UMovieGraphDeferredRenderPassNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 295 · function

```
bool UMovieGraphDeferredRenderPassNode::GetDisableToneCurve() const
```

AST · строки 295–298

```
297 Возвращает bDisableToneCurve
```

<a id="sym-514560"></a>

## UMovieGraphDeferredRenderPassNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 300 · function

```
bool UMovieGraphDeferredRenderPassNode::GetAllowOCIO() const
```

AST · строки 300–303

```
302 Возвращает bAllowOCIO
```

<a id="sym-514561"></a>

## UMovieGraphDeferredRenderPassNode::GetAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphDeferredPassNode.cpp, строка 305 · function

```
EAntiAliasingMethod UMovieGraphDeferredRenderPassNode::GetAntiAliasingMethod() const
```

AST · строки 305–308

```
307 Возвращает AntiAliasingMethod
```

<a id="sym-514562"></a>

## UMovieGraphImagePassBaseNode::UMovieGraphImagePassBaseNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 31 · function

```
UMovieGraphImagePassBaseNode::UMovieGraphImagePassBaseNode()
```

AST · строки 31–35

```
33 Записывает в RendererName значение TEXT("UnnamedImageRenderPass")
34 Записывает в ShowFlags значение CreateDefaultSubobject<UMovieGraphShowFlags>(TEXT("ShowFlags"))
```

<a id="sym-514563"></a>

## UMovieGraphImagePassBaseNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 37 · function

```
void UMovieGraphImagePassBaseNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

AST · строки 37–52

```
42 Перебор — for (const FMovieGraphRenderPassLayerData& LayerData : InSetupData.Layers)
45   Объявляет — TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> RendererInstance = CreateInstance();
46   Если (RendererInstance)
48     Вызывает RendererInstance->Setup(InSetupData.Renderer, this, LayerData)
49     Вызывает CurrentInstances.Add(MoveTemp(RendererInstance))
```

<a id="sym-514564"></a>

## UMovieGraphImagePassBaseNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 54 · function

```
void UMovieGraphImagePassBaseNode::TeardownImpl()
```

AST · строки 54–64

```
59 Перебор — for (TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& Instance : CurrentInstances)
61   Вызывает Instance->Teardown()
63 Вызывает CurrentInstances.Reset()
```

<a id="sym-514565"></a>

## UMovieGraphImagePassBaseNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 66 · function

```
void UMovieGraphImagePassBaseNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 66–105

```
68 Перебор — for (const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& Instance : CurrentInstances)
70   Объявляет — UMovieGraphRenderLayerSubsystem* LayerSubsystem = Instance->GetRenderer()->GetWorld()->GetSubsystem<UMovieGraphRenderLayerSubsystem>();
74   Если (LayerSubsystem)
76     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ::DeferredRender::ActivateRenderLayer)
77     Вызывает LayerSubsystem->SetActiveRenderLayerByName(Instance->GetBranchName())
84   Если (CVarMoviePipelineFlushRenderingPerLayerHack.GetValueOnGameThread())
86     Вызывает FlushRenderingCommands()
89   Вызывает PreLayerRender(Instance, InFrameTraversalContext, InTimeData)
90   Вызывает Instance->Render(InFrameTraversalContext, InTimeData)
91   Вызывает PostLayerRender(Instance, InFrameTraversalContext, InTimeData)
94   Если (LayerSubsystem)
96     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MRQ::DeferredRender::RevertRenderLayer)
97     Вызывает LayerSubsystem->ClearActiveRenderLayer()
100   Если (CVarMoviePipelineFlushRenderingPerLayerHack.GetValueOnGameThread())
102     Вызывает FlushRenderingCommands()
```

<a id="sym-514566"></a>

## UMovieGraphImagePassBaseNode::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 107 · function

```
void UMovieGraphImagePassBaseNode::GatherOutputPassesImpl(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

AST · строки 107–113

```
109 Перебор — for (const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& Instance : CurrentInstances)
111   Вызывает Instance->GatherOutputPasses(InConfig, OutExpectedPasses)
```

<a id="sym-514567"></a>

## UMovieGraphImagePassBaseNode::GatherRenderCameraSourcesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 115 · function

```
void UMovieGraphImagePassBaseNode::GatherRenderCameraSourcesImpl(TArray<TSharedRef<FMovieGraphRenderCameraSource>> & InOutSources) const
```

AST · строки 115–129

```
119 Перебор — for (const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& InstanceIt : CurrentInstances)
121   Объявляет — const TSharedPtr<FMovieGraphRenderCameraSource> CameraSource = InstanceIt.IsValid() ? InstanceIt->GetRenderCameraSource() : nullptr;
124   Если (CameraSource)
126     Вызывает InOutSources.AddUnique(CameraSource.ToSharedRef())
```

<a id="sym-514568"></a>

## UMovieGraphImagePassBaseNode::UpdateRenderPassTelemetryImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 131 · function

```
void UMovieGraphImagePassBaseNode::UpdateRenderPassTelemetryImpl(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

AST · строки 131–140

```
133 Перебор — for (const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& InstanceIt : CurrentInstances)
135   Если (InstanceIt.IsValid())
137     Вызывает InstanceIt->UpdateRenderPassTelemetry(InOutTelemetry)
```

<a id="sym-514569"></a>

## UMovieGraphImagePassBaseNode::GetPreviewBannerMessagesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 142 · function

```
void UMovieGraphImagePassBaseNode::GetPreviewBannerMessagesImpl(const FMovieGraphRenderDataIdentifier & InIdentifier,TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

AST · строки 142–155

```
146 Перебор — for (const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& InstanceIt : CurrentInstances)
148   Если (InstanceIt.IsValid() && InstanceIt->GetBranchName() == InIdentifier.RootBranchName && InstanceIt->GetCameraName() == InIdentifier.CameraName)
152     Вызывает InstanceIt->GetPreviewBannerMessages(OutMessages)
```

<a id="sym-514570"></a>

## UMovieGraphImagePassBaseNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 157 · function

```
EViewModeIndex UMovieGraphImagePassBaseNode::GetViewModeIndex() const
```

AST · строки 157–160

```
159 Возвращает VMI_Lit
```

<a id="sym-514571"></a>

## UMovieGraphImagePassBaseNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 162 · function

```
FEngineShowFlags UMovieGraphImagePassBaseNode::GetShowFlags() const
```

Возвращает результат ShowFlags->GetShowFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает ShowFlags->GetShowFlags()
```

<a id="sym-514572"></a>

## UMovieGraphImagePassBaseNode::GetDefaultShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 167 · function

```
TArray<uint32> UMovieGraphImagePassBaseNode::GetDefaultShowFlags() const
```

AST · строки 167–170

```
169 Возвращает TArray<uint32>()
```

<a id="sym-514573"></a>

## UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 172 · function

```
int32 UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

AST · строки 172–183

```
174 Если (InFrameTraversalContext.Shot)
176   Если (InFrameTraversalContext.Shot->ShotInfo.NumEngineWarmUpFramesRemaining > CVarMoviePipelineNumWarmUpFramesWithSpatialSampling.GetValueOnGameThread())
178     Возвращает 1
182 Возвращает GetNumSpatialSamples()
```

<a id="sym-514574"></a>

## UMovieGraphImagePassBaseNode::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphImagePassBaseNode.cpp, строка 185 · function

```
void UMovieGraphImagePassBaseNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 185–194

```
187 Вызывает Super::AddReferencedObjects(InThis, Collector)
189 Объявляет — UMovieGraphImagePassBaseNode* This = CastChecked<UMovieGraphImagePassBaseNode>(InThis);
190 Перебор — for (TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase>& Instance : This->CurrentInstances)
192   Вызывает Instance->AddReferencedObjects(Collector)
```

<a id="sym-514575"></a>

## UMovieGraphPathTracerRenderPassNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 15 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphPathTracerRenderPassNode::CreateInstance() const
```

AST · строки 15–18

```
17 Возвращает MakeUnique<UE::MovieGraph::Rendering::FMovieGraphPathTracerPass>()
```

<a id="sym-514576"></a>

## UMovieGraphPathTracerRenderPassNode::UMovieGraphPathTracerRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 20 · function

```
UMovieGraphPathTracerRenderPassNode::UMovieGraphPathTracerRenderPassNode()
```

AST · строки 20–53

```
21 Инициализирует — : SpatialSampleCount(1) , SeedOffset(0) , bEnableReferenceMotionBlur(true) , bEnableDenoiser(true) , DenoiserType(EMovieGraphPathTracerDenoiserType::Spatial) , FrameCount(2) , bWriteAllSamples(false) , bDisableToneCurve(false) , bAllowOCIO(true) , bIncludeBeautyRenderInOutput(true) , PPMFileNameFormat(TEXT("{sequence_name}.{layer_name}.{renderer_sub_name}.{frame_number}")) , TileCount(1)
34 Записывает в RendererName значение TEXT("PathTraced")
36 Вызывает ShowFlags->ApplyDefaultShowFlagValue(VMI_PathTracing, true)
40 Объявляет — TArray<FString> DefaultPostProcessMaterials;
41 Вызывает DefaultPostProcessMaterials.Add(DefaultDepthAsset)
42 Вызывает DefaultPostProcessMaterials.Add(DefaultMotionVectorsAsset)
44 Перебор — for (FString& MaterialPath : DefaultPostProcessMaterials)
46   Объявляет — FMoviePipelinePostProcessPass& NewPass = AdditionalPostProcessMaterials.AddDefaulted_GetRef();
47   Записывает в NewPass.Name значение (MaterialPath == DefaultDepthAsset) ? FString(TEXT("depth")) : FString(TEXT("motion"))
48   Записывает в NewPass.Material значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(MaterialPath))
49   Записывает в NewPass.bEnabled значение false
50   Записывает в NewPass.bHighPrecisionOutput значение MaterialPath.Equals(DefaultDepthAsset)
51   Записывает в NewPass.bUseLosslessCompression значение true
```

<a id="sym-514577"></a>

## UMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 55 · function

```
void UMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 55–67

```
57 Объявляет — FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
59 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("ss_count"), FString::FromInt(SpatialSampleCount))
60 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/spatialSampleCount"), *MetadataPrefix), FString::FromInt(SpatialSampleCount))
62 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("path_tracer_seed_offset"), FString::FromInt(SeedOffset))
63 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/seedOffset"), *MetadataPrefix), FString::FromInt(SeedOffset))
65 Вызывает OutMergedFormatArgs.FilenameArguments.Add(TEXT("disable_tonecurve"), FString::FromInt(bDisableToneCurve))
66 Вызывает OutMergedFormatArgs.FileMetadata.Add(FString::Printf(TEXT("%s/disableTonecurve"), *MetadataPrefix), FString::FromInt(bDisableToneCurve))
```

<a id="sym-514578"></a>

## UMovieGraphPathTracerRenderPassNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 70 · function

```
FText UMovieGraphPathTracerRenderPassNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "PathTracedRenderPassGraphNode_Description", "Path Traced Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает NSLOCTEXT("MovieGraphNodes", "PathTracedRenderPassGraphNode_Description", "Path Traced Renderer")
```

<a id="sym-514579"></a>

## UMovieGraphPathTracerRenderPassNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 75 · function

```
FSlateIcon UMovieGraphPathTracerRenderPassNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 75–81

```
77 Объявляет — static const FSlateIcon PathTracerRendererIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.PathTracingMode");
79 Записывает в OutColor значение FLinearColor::White
80 Возвращает PathTracerRendererIcon
```

<a id="sym-514580"></a>

## UMovieGraphPathTracerRenderPassNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 84 · function

```
void UMovieGraphPathTracerRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

AST · строки 84–168

```
86 Вызывает Super::SetupImpl(InSetupData)
89 Если (IConsoleVariable* ProgressDisplayCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing.ProgressDisplay")))
91   Записывает в bOriginalProgressDisplayCvarValue значение ProgressDisplayCvar->GetBool()
92   Вызывает ProgressDisplayCvar->SetWithCurrentPriority(false, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
96 Объявляет — int32 MaxFrameCount = 0;
97 Объявляет — int32 MaxDenoiserType = 0;
98 Объявляет — FString WarningLayerName = TEXT("None");
100 Перебор — for (const FMovieGraphRenderPassLayerData& LayerData : InSetupData.Layers)
102   Объявляет — UMovieGraphRenderPassNode* RenderPassNode = LayerData.RenderPassNode.Get();
103   Объявляет — UMovieGraphPathTracerRenderPassNode* PathTracerNode = CastChecked<UMovieGraphPathTracerRenderPassNode>(RenderPassNode);
104   Если (PathTracerNode)
106     Записывает в MaxFrameCount значение FMath::Max(MaxFrameCount, PathTracerNode->GetCoolingDownFrameCount())
107     Записывает в MaxDenoiserType значение FMath::Max(MaxDenoiserType, static_cast<int32>(PathTracerNode->DenoiserType))
110     Если (PathTracerNode->DenoiserType == EMovieGraphPathTracerDenoiserType::Temporal)
112       Записывает в WarningLayerName значение LayerData.LayerName
119 Объявляет — const EMovieGraphPathTracerDenoiserType EffectiveDenoiserType = static_cast<EMovieGraphPathTracerDenoiserType>(MaxDenoiserType);
121 Если (EffectiveDenoiserType == EMovieGraphPathTracerDenoiserType::Spatial)
123   Записывает в MaxFrameCount значение 0
126 Если (IConsoleVariable* FrameCountCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.NFOR.FrameCount")))
128   Записывает в OriginalFrameCountCvarValue значение FrameCountCvar->GetInt()
129   Вызывает FrameCountCvar->SetWithCurrentPriority(MaxFrameCount, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
132 Если (IConsoleVariable* DenoiserTypeCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing.SpatialDenoiser.Type")))
134   Записывает в OriginalDenoiserType значение DenoiserTypeCvar->GetInt()
135   Вызывает DenoiserTypeCvar->SetWithCurrentPriority(static_cast<int32>(MaxDenoiserType), NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
139 Если (!HasTemporalDenoiser())
141   Объявляет — bool bShouldPerformTemporalDenoising = EMovieGraphPathTracerDenoiserType::Temporal == EffectiveDenoiserType;
143   Если (bShouldPerformTemporalDenoising)
145     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "The Path Traced Renderer node of Layer `%ls` enables temporal denoising but no temporal denoiser plugin is enabled." "Fallback to the first available spatial denoiser. Please enable at least one denoiser plugin " "with temporal denoising capability to fully apply the node setting.", *WarningLayerName)
151 Объявляет — bool bSupportsPathTracing = false;
152 Если (IsRayTracingEnabled())
154   Если (const IConsoleVariable* PathTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing")))
156     Записывает в bSupportsPathTracing значение PathTracingCVar->GetInt() != 0
161 Если (!bSupportsPathTracing)
164   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "An active Path Traced Renderer node was found, but path tracing support is not enabled. To get " "renders with path tracing, enable 'Support Hardware Ray Tracing' and 'Path Tracing' in the " "project's Rendering settings.")
```

<a id="sym-514581"></a>

## UMovieGraphPathTracerRenderPassNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 170 · function

```
void UMovieGraphPathTracerRenderPassNode::TeardownImpl()
```

AST · строки 170–189

```
172 Вызывает Super::TeardownImpl()
175 Если (IConsoleVariable* ProgressDisplayCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing.ProgressDisplay")))
177   Вызывает ProgressDisplayCvar->SetWithCurrentPriority(bOriginalProgressDisplayCvarValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
180 Если (IConsoleVariable* FrameCountCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.NFOR.FrameCount")))
182   Вызывает FrameCountCvar->SetWithCurrentPriority(OriginalFrameCountCvarValue, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
185 Если (IConsoleVariable* DenoiserTypeCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing.SpatialDenoiser.Type")))
187   Вызывает DenoiserTypeCvar->SetWithCurrentPriority(OriginalDenoiserType, NAME_None, ECVF_SetByConsole, ECVF_SetByScalability)
```

<a id="sym-514582"></a>

## UMovieGraphPathTracerRenderPassNode::GetCoolingDownFrameCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 191 · function

```
int32 UMovieGraphPathTracerRenderPassNode::GetCoolingDownFrameCount() const
```

AST · строки 191–196

```
193 Возвращает ((DenoiserType == EMovieGraphPathTracerDenoiserType::Temporal) && GetAllowDenoiser() && HasTemporalDenoiser()) ? FrameCount : 0
```

<a id="sym-514583"></a>

## UMovieGraphPathTracerRenderPassNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 198 · function

```
EViewModeIndex UMovieGraphPathTracerRenderPassNode::GetViewModeIndex() const
```

AST · строки 198–201

```
200 Возвращает VMI_PathTracing
```

<a id="sym-514584"></a>

## UMovieGraphPathTracerRenderPassNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 203 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetWriteAllSamples() const
```

AST · строки 203–206

```
205 Возвращает bWriteAllSamples
```

<a id="sym-514585"></a>

## UMovieGraphPathTracerRenderPassNode::GetAdditionalPostProcessMaterials

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 208 · function

```
TArray<FMoviePipelinePostProcessPass> UMovieGraphPathTracerRenderPassNode::GetAdditionalPostProcessMaterials() const
```

AST · строки 208–211

```
210 Возвращает AdditionalPostProcessMaterials
```

<a id="sym-514586"></a>

## UMovieGraphPathTracerRenderPassNode::GetPPMFileNameFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 213 · function

```
FString UMovieGraphPathTracerRenderPassNode::GetPPMFileNameFormatString() const
```

AST · строки 213–216

```
215 Возвращает PPMFileNameFormat
```

<a id="sym-514587"></a>

## UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 218 · function

```
int32 UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamples() const
```

AST · строки 218–221

```
220 Возвращает SpatialSampleCount
```

<a id="sym-514588"></a>

## UMovieGraphPathTracerRenderPassNode::GetSeedOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 223 · function

```
int32 UMovieGraphPathTracerRenderPassNode::GetSeedOffset() const
```

AST · строки 223–226

```
225 Возвращает SeedOffset
```

<a id="sym-514589"></a>

## UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 228 · function

```
int32 UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

AST · строки 228–233

```
232 Возвращает 1
```

<a id="sym-514590"></a>

## UMovieGraphPathTracerRenderPassNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 235 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetDisableToneCurve() const
```

AST · строки 235–238

```
237 Возвращает bDisableToneCurve
```

<a id="sym-514591"></a>

## UMovieGraphPathTracerRenderPassNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 240 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetAllowOCIO() const
```

AST · строки 240–243

```
242 Возвращает bAllowOCIO
```

<a id="sym-514592"></a>

## UMovieGraphPathTracerRenderPassNode::GetAllowDenoiser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 245 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetAllowDenoiser() const
```

AST · строки 245–248

```
247 Возвращает bEnableDenoiser
```

<a id="sym-514593"></a>

## UMovieGraphPathTracerRenderPassNode::GetWriteBeautyPassToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 250 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetWriteBeautyPassToDisk() const
```

AST · строки 250–253

```
252 Возвращает bIncludeBeautyRenderInOutput
```

<a id="sym-514594"></a>

## UMovieGraphPathTracerRenderPassNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 255 · function

```
FEngineShowFlags UMovieGraphPathTracerRenderPassNode::GetShowFlags() const
```

AST · строки 255–262

```
257 Объявляет — FEngineShowFlags OutShowFlags = Super::GetShowFlags();
258 Вызывает OutShowFlags.SetPathTracing(true)
259 Вызывает OutShowFlags.SetMotionBlur(!bEnableReferenceMotionBlur)
261 Возвращает OutShowFlags
```

<a id="sym-514595"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnableHighResolutionTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 264 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetEnableHighResolutionTiling() const
```

AST · строки 264–267

```
266 Возвращает bEnableHighResolutionTiling
```

<a id="sym-514596"></a>

## UMovieGraphPathTracerRenderPassNode::GetTileCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 269 · function

```
FIntPoint UMovieGraphPathTracerRenderPassNode::GetTileCount() const
```

AST · строки 269–272

```
271 Возвращает bEnableHighResolutionTiling ? FIntPoint(TileCount, TileCount) : FIntPoint(1, 1)
```

<a id="sym-514597"></a>

## UMovieGraphPathTracerRenderPassNode::GetTileOverlapPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 274 · function

```
float UMovieGraphPathTracerRenderPassNode::GetTileOverlapPercentage() const
```

Выбирает возвращаемое выражение по условию bEnableHighResolutionTiling. При истинном условии вычисляется OverlapPercentage, при ложном — 0.

AST · строки 274–277

```
276 Возвращает bEnableHighResolutionTiling ? OverlapPercentage : 0
```

<a id="sym-514598"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnablePageToSystemMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 279 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetEnablePageToSystemMemory() const
```

AST · строки 279–282

```
281 Возвращает bPageToSystemMemory
```

<a id="sym-514599"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnableHistoryPerTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 284 · function

```
bool UMovieGraphPathTracerRenderPassNode::GetEnableHistoryPerTile() const
```

AST · строки 284–287

```
286 Возвращает bAllocateHistoryPerTile
```

<a id="sym-514600"></a>

## UMovieGraphPathTracerRenderPassNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 289 · function

```
void UMovieGraphPathTracerRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 289–296

```
291 Вызывает Super::UpdateTelemetry(InTelemetry)
293 Записывает в InTelemetry->bUsesPathTracer значение true
294 Обновляет InTelemetry->bUsesPPMs операцией |= с Algo::AnyOf(AdditionalPostProcessMaterials, [](const FMoviePipelinePostProcessPass& Pass) { return Pass.bEnabled; })
295 Записывает в InTelemetry->SpatialSampleCount значение FMath::Max(InTelemetry->SpatialSampleCount, SpatialSampleCount)
```

<a id="sym-514601"></a>

## UMovieGraphPathTracerRenderPassNode::UpdateTelemetry::__anon71d94dcd0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 294 · function

```
UMovieGraphPathTracerRenderPassNode::UpdateTelemetry::__anon71d94dcd0102(const FMoviePipelinePostProcessPass& Pass)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает Pass.bEnabled
```

<a id="sym-514602"></a>

## UMovieGraphPathTracerRenderPassNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Nodes/MovieGraphPathTracerPassNode.cpp, строка 298 · function

```
void UMovieGraphPathTracerRenderPassNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

AST · строки 298–306

```
300 Вызывает Super::ResolveTokenContainingProperties(ResolveFunc, InContext)
302 Перебор — for (FMoviePipelinePostProcessPass& PostProcessPass : AdditionalPostProcessMaterials)
304   Вызывает ResolveFunc(PostProcessPass.Name)
```

<a id="sym-514603"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoSampleState::Copy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 24 · function

```
TSharedRef<FMovieGraphSampleState> UE::MovieGraph::Rendering::FMovieGraphPanoSampleState::Copy() const
```

AST · строки 24–27

```
26 Возвращает MakeShared<FMovieGraphPanoSampleState>(*this)
```

<a id="sym-514604"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::FMovieGraphPanoramicBlender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 38 · function

```
UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::FMovieGraphPanoramicBlender(TSharedPtr<UE::MovieGraph::IMovieGraphOutputMerger> InOutputMerger,const FIntPoint InOutputResolution)
```

AST · строки 38–42

```
40 Записывает в OutputMerger значение InOutputMerger
41 Записывает в OutputResolution значение InOutputResolution
```

<a id="sym-514605"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::AllocateNewOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 47 · function

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::AllocateNewOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Границы Ctags · строки 47–53

```
51 Вызывает check(0)
52 Возвращает MovieGraphDummyOutputFrame
```

<a id="sym-514606"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 55 · function

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Границы Ctags · строки 55–60

```
58 Вызывает check(0)
59 Возвращает MovieGraphDummyOutputFrame
```

<a id="sym-514607"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 61 · function

```
void UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 61–189

```
66 Объявляет — TSharedRef<FMovieGraphPanoSampleState> DataPayload = StaticCastSharedRef<FMovieGraphPanoSampleState>(InData->GetPayload<FMovieGraphPanoSampleState>()->Copy());
71 Объявляет — FPoolEntry* TargetBlender = nullptr;
75 Объявляет — FScopeLock ScopeLock(&GlobalQueueDataMutex);
77 Перебор — for (TUniquePtr<FPoolEntry>& Item : PendingData)
79   Если (Item->OutputFrameNumber == DataPayload->TraversalContext.Time.OutputFrameNumber && Item->bActive)
81     Записывает в TargetBlender значение Item.Get()
82     Выходит из ближайшего цикла или switch — break;
86 Если (!TargetBlender)
91   Перебор — for (TUniquePtr<FPoolEntry>& Item : PendingData)
93     Если (!Item->bActive)
95       Записывает в TargetBlender значение Item.Get()
100   Если (!TargetBlender)
102     Объявляет — TUniquePtr<FPoolEntry> NewEntry = MakeUnique<FPoolEntry>();
103     Объявляет — int32 NewIndex = PendingData.Add(MoveTemp(NewEntry));
104     Записывает в TargetBlender значение PendingData[NewIndex].Get()
107   Вызывает check(TargetBlender)
111   Записывает в TargetBlender->OutputFrameNumber значение DataPayload->TraversalContext.Time.OutputFrameNumber
112   Записывает в TargetBlender->bActive значение true
113   Записывает в TargetBlender->NumCompletedAccumulations значение 0
114   Вызывает TargetBlender->Blender.Initialize(OutputResolution)
119 Объявляет — auto OnDebugSampleAvailable = [ DataPayloadCopy = DataPayload->Copy(), WeakOutputMerger = OutputMerger](FLinearColor* Data, FIntPoint Resolution) { TSharedRef<FMovieGraphPanoSampleState> PayloadAsPano = StaticCastSharedRef<FMovieGraphPanoSampleState>(DataPayloadCopy); if(!PayloadAsPano->bWriteSampleToDisk) { return; } if (PayloadAsPano->Pane.EyeIndex >= 0) { PayloadAsPano->Debug_OverrideFilename = FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%dEye_%d-Blended.%d"), *PayloadAsPano->TraversalContext.RenderDataIdentifier.LayerName, PayloadAsPano->Pane.HorizontalStepIndex, PayloadAsPano->Pane.VerticalStepIndex, PayloadAsPano->Pane.EyeIndex, PayloadAsPano->TraversalContext.Time.OutputFrameNumber); } else { PayloadAsPano->Debug_OverrideFilename = FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%d-Blended.%d"), *PayloadAsPano->TraversalContext.RenderDataIdentifier.LayerName, PayloadAsPano->Pane.HorizontalStepIndex, PayloadAsPano->Pane.VerticalStepIndex, PayloadAsPano->TraversalContext.Time.OutputFrameNumber); } // We have to copy the memory because the blender is going to re-use it. TArray64<FLinearColor> BlendDataCopy = TArray64<FLinearColor>(Data, Resolution.X * Resolution.Y); TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(Resolution, MoveTemp(BlendDataCopy), PayloadAsPano->Copy()); if (ensure(WeakOutputMerger.IsValid())) { WeakOutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(FinalPixelData)); } };
154 Вызывает TargetBlender->Blender.BlendSample_AnyThread(MoveTemp(InData), DataPayload->Pane, OnDebugSampleAvailable)
163 Объявляет — FScopeLock ScopeLock(&GlobalQueueDataMutex);
164 Операция — TargetBlender->NumCompletedAccumulations++
166 Объявляет — int32 NumCompletedAccumulations = TargetBlender->NumCompletedAccumulations;
167 Объявляет — const bool bLastSample = NumCompletedAccumulations == DataPayload->Pane.NumHorizontalSteps * DataPayload->Pane.NumVerticalSteps;
169 Если (bLastSample)
174   Вызывает TargetBlender->Blender.TaskConcurrencyLimiter->Wait()
177   Если (ensure(OutputMerger.IsValid()))
179     Объявляет — TUniquePtr<TImagePixelData<FLinearColor> > FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(OutputResolution, DataPayload->Copy());
180     Вызывает TargetBlender->Blender.FetchFinalPixelDataLinearColor(FinalPixelData->Pixels)
182     Вызывает OutputMerger.Pin()->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
186   Записывает в TargetBlender->bActive значение false
```

<a id="sym-514608"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread::__anonecc586450102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 122 · function

```
UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnCompleteRenderPassDataAvailable_AnyThread::__anonecc586450102(FLinearColor* Data, FIntPoint Resolution)
```

Лямбда AST · строки 122–150

```
119 Захват лямбды — [ DataPayloadCopy = DataPayload->Copy(), WeakOutputMerger = OutputMerger]
123 Объявляет — TSharedRef<FMovieGraphPanoSampleState> PayloadAsPano = StaticCastSharedRef<FMovieGraphPanoSampleState>(DataPayloadCopy);
124 Если (!PayloadAsPano->bWriteSampleToDisk)
126   Завершает вызов без значения
129 Если (PayloadAsPano->Pane.EyeIndex >= 0)
131   Записывает в PayloadAsPano->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%dEye_%d-Blended.%d"), *PayloadAsPano->TraversalContext.RenderDataIdentifier.LayerName, PayloadAsPano->Pane.HorizontalStepIndex, PayloadAsPano->Pane.VerticalStepIndex, PayloadAsPano->Pane.EyeIndex, PayloadAsPano->TraversalContext.Time.OutputFrameNumber)
135 Иначе
137   Записывает в PayloadAsPano->Debug_OverrideFilename значение FString::Printf(TEXT("/%s_PaneX_%d_PaneY_%d-Blended.%d"), *PayloadAsPano->TraversalContext.RenderDataIdentifier.LayerName, PayloadAsPano->Pane.HorizontalStepIndex, PayloadAsPano->Pane.VerticalStepIndex, PayloadAsPano->TraversalContext.Time.OutputFrameNumber)
143 Объявляет — TArray64<FLinearColor> BlendDataCopy = TArray64<FLinearColor>(Data, Resolution.X * Resolution.Y);
144 Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(Resolution, MoveTemp(BlendDataCopy), PayloadAsPano->Copy());
146 Если (ensure(WeakOutputMerger.IsValid()))
148   Вызывает WeakOutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(FinalPixelData))
```

<a id="sym-514609"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 190 · function

```
void UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

AST · строки 190–195

```
193 Вызывает ensure(OutputMerger.IsValid())
194 Вызывает OutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(InData))
```

<a id="sym-514610"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 196 · function

```
void UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::AbandonOutstandingWork()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 196–200

```
199 Вызывает check(0)
```

<a id="sym-514611"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetNumOutstandingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 201 · function

```
int32 UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetNumOutstandingFrames() const
```

AST · строки 201–205

```
204 Возвращает 0
```

<a id="sym-514612"></a>

## UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 206 · function

```
TQueue<FMovieGraphOutputMergerFrame> & UE::MovieGraph::Rendering::FMovieGraphPanoramicBlender::GetFinishedFrames()
```

Границы Ctags · строки 206–211

```
209 Вызывает check(0)
210 Возвращает MovieGraphDummyOutputQueue
```

<a id="sym-514613"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::FMovieGraphDeferredPanoramicPass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 236 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::FMovieGraphDeferredPanoramicPass()
```

AST · строки 236–238

```
237 Пустое тело функции.
```

<a id="sym-514614"></a>

## UE::MovieGraph::Rendering::GetFieldOfView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 240 · function

```
void UE::MovieGraph::Rendering::GetFieldOfView(float & OutHorizontal,float & OutVertical)
```

AST · строки 240–245

```
243 Записывает в OutHorizontal значение 90.f
244 Записывает в OutVertical значение 90.f
```

<a id="sym-514615"></a>

## UE::MovieGraph::Rendering::GetPaneResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 247 · function

```
FIntPoint UE::MovieGraph::Rendering::GetPaneResolution(const FIntPoint & InSize)
```

AST · строки 247–261

```
250 Объявляет — float HorizontalFoV;
251 Объявляет — float VerticalFoV;
252 Вызывает GetFieldOfView(HorizontalFoV, VerticalFoV)
256 Объявляет — float HorizontalRes = (HorizontalFoV / 360.0f) * InSize.X;
257 Объявляет — float Intermediate = FMath::Tan(FMath::DegreesToRadians(VerticalFoV) * 0.5f) / FMath::Tan(FMath::DegreesToRadians(HorizontalFoV) * 0.5f);
258 Объявляет — float VerticalRes = HorizontalRes * Intermediate;
260 Возвращает FIntPoint(FMath::CeilToInt(HorizontalRes), FMath::CeilToInt(VerticalRes))
```

<a id="sym-514616"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 263 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

AST · строки 263–317

```
265 Вызывает FMovieGraphImagePassBase::Setup(InRenderer, InRenderPassNode, InLayer)
267 Записывает в RenderDataIdentifier.RootBranchName значение InLayer.BranchName
268 Записывает в RenderDataIdentifier.LayerName значение InLayer.LayerName
269 Записывает в RenderDataIdentifier.RendererName значение InLayer.RenderPassNode->GetRendererName()
270 Записывает в RenderDataIdentifier.SubResourceName значение InLayer.RenderPassNode->GetRendererSubName()
271 Записывает в RenderDataIdentifier.CameraName значение InLayer.CameraName
272 Записывает в LayerData значение InLayer
274 Объявляет — UMovieGraphDeferredPanoramicNode* ParentNode = Cast<UMovieGraphDeferredPanoramicNode>(InLayer.RenderPassNode);
275 Объявляет — int32 NumHorizontalSteps = FMath::Max(0, ParentNode->NumHorizontalSteps);
276 Объявляет — int32 NumVerticalSteps = FMath::Max(0, ParentNode->NumVerticalSteps);
277 Объявляет — int32 NumPanoramicPanes = NumHorizontalSteps * NumVerticalSteps;
279 Если (ParentNode->bAllocateHistoryPerPane)
281   Если (ParentNode->bPageToSystemMemory)
283     Записывает в SystemMemoryMirror значение FSceneViewStateInterface::SystemMemoryMirrorAllocate()
286   Вызывает PaneViewStates.SetNum(NumPanoramicPanes)
288   Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo& CameraInfo = GetRenderCameraInfo();
291   Объявляет — const bool bUsesAutoExposure = CameraInfo.ViewInfo.PostProcessSettings.bOverride_AutoExposureMethod && CameraInfo.ViewInfo.PostProcessSettings.AutoExposureMethod != EAutoExposureMethod::AEM_Manual;
293   Если (bUsesAutoExposure)
295     Вызывает AutoExposureViewStates.SetNum(CubeFace_MAX)
299     Цикл — for (int32 Index = 1; Index < CubeFace_MAX; Index++)
301       Вызывает AutoExposureViewStates[Index].ShareOrigin(&AutoExposureViewStates[0])
304     Цикл — for (int32 Index = 0; Index < CubeFace_MAX; Index++)
306       Вызывает AutoExposureViewStates[Index].Allocate(InRenderer->GetWorld()->GetFeatureLevel())
311   Цикл — for (int32 Index = 0; Index < PaneViewStates.Num(); Index++)
313     Вызывает PaneViewStates[Index].Allocate(InRenderer->GetWorld()->GetFeatureLevel())
```

<a id="sym-514617"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 319 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Teardown()
```

AST с фрагментами · строки 319–350

```
321 Цикл — for (int32 Index = 0; Index < PaneViewStates.Num(); Index++)
323   Объявляет — FSceneViewStateInterface* Ref = PaneViewStates[Index].GetReference();
324   Если (Ref)
326     Вызывает Ref->ClearMIDPool()
328   Вызывает PaneViewStates[Index].Destroy()
330 Вызывает PaneViewStates.Reset()
332 Если (AutoExposureViewStates.Num() > 0)
334   Вызывает check(AutoExposureViewStates.Num() == CubeFace_MAX)
335   Цикл — for (int32 Index = 0; Index < CubeFace_MAX; Index++)
337     Объявляет — FSceneViewStateInterface* Ref = AutoExposureViewStates[Index].GetReference();
338     Если (Ref)
340       Вызывает Ref->ClearMIDPool()
345   Вызывает AutoExposureViewStates.RemoveAt(1, CubeFace_MAX - 1)
346   Вызывает AutoExposureViewStates.Reset()
349 Вызывает FMovieGraphImagePassBase::Teardown()
```

<a id="sym-514618"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 352 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 352–373

```
354 Вызывает FMovieGraphImagePassBase::AddReferencedObjects(Collector)
356 Цикл — for (int32 Index = 0; Index < PaneViewStates.Num(); Index++)
358   Объявляет — FSceneViewStateInterface* Ref = PaneViewStates[Index].GetReference();
359   Если (Ref)
361     Вызывает Ref->AddReferencedObjects(Collector)
365 Цикл — for (int32 Index = 0; Index < AutoExposureViewStates.Num(); Index++)
367   Объявляет — FSceneViewStateInterface* Ref = AutoExposureViewStates[Index].GetReference();
368   Если (Ref)
370     Вызывает Ref->AddReferencedObjects(Collector)
```

<a id="sym-514619"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 375 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

Передаёт управление OutExpectedPasses.Add с аргументами RenderDataIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает OutExpectedPasses.Add(RenderDataIdentifier)
```

<a id="sym-514620"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 381 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 381–391

```
383 Объявляет — constexpr bool bIncludeCDOs = true;
384 Объявляет — UMovieGraphDeferredPanoramicNode* ParentNode = InConfig->GetSettingForBranch<UMovieGraphDeferredPanoramicNode>(GetBranchName(), bIncludeCDOs);
385 Если (!ensureMsgf(ParentNode, TEXT("DeferredPanoramicPass should not exist without parent node in graph.")))
387   Возвращает nullptr
390 Возвращает ParentNode
```

<a id="sym-514621"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 393 · function

```
bool UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 393–408

```
395 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
396 Если (!GraphRenderer)
398   Возвращает false
401 Если (UMovieGraphPipeline* Pipeline = GraphRenderer->GetOwningGraph())
405   Возвращает Pipeline->GetActiveShotList()[Pipeline->GetCurrentShotIndex()]->ShotInfo.State != EMovieRenderShotState::Rendering
407 Возвращает false
```

<a id="sym-514622"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetSceneViewState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 410 · function

```
FSceneViewStateInterface * UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetSceneViewState(UMovieGraphDeferredPanoramicNode * ParentNodeThisFrame,int32_t PaneX,int32_t PaneY)
```

AST · строки 410–426

```
412 Вызывает check(ParentNodeThisFrame)
415 Объявляет — FIntPoint PaneIndex = ParentNodeThisFrame->GetEnableHistoryPerTile() ? FIntPoint(PaneX, PaneY) : FIntPoint(0, 0);
416 Объявляет — uint32 PaneIndex1D = (PaneIndex.Y * ParentNodeThisFrame->NumHorizontalSteps) + PaneIndex.X;
419 Если (PaneViewStates.Num() > 0)
422   Возвращает PaneViewStates[PaneIndex1D].GetReference()
425 Возвращает nullptr
```

<a id="sym-514623"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetBranchName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 428 · function

```
FName UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetBranchName() const
```

AST · строки 428–431

```
430 Возвращает LayerData.BranchName
```

<a id="sym-514624"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 433 · function

```
FString UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetCameraName() const
```

AST · строки 433–436

```
435 Возвращает LayerData.CameraName
```

<a id="sym-514625"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetRenderCameraIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 438 · function

```
int32 UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetRenderCameraIndex() const
```

AST · строки 438–441

```
440 Возвращает LayerData.CameraIndex
```

<a id="sym-514626"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 443 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 443–744

```
445 Вызывает FMovieGraphImagePassBase::Render(InFrameTraversalContext, InTimeData)
447 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
448 Если (!GraphRenderer)
450   Завершает вызов без значения
454 Объявляет — FIntPoint DesiredOutputResolution = UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(InTimeData.EvaluatedConfig, 0.f);
455 Объявляет — const FIntPoint PaneResolution = GetPaneResolution(DesiredOutputResolution);
460 Если (!PanoramicOutputBlender)
464   Записывает в PanoramicOutputBlender значение MakeShared<FMovieGraphPanoramicBlender>(GraphRenderer->GetOwningGraph()->GetOutputMerger(), DesiredOutputResolution)
467 Объявляет — UMovieGraphDeferredPanoramicNode* ParentNodeThisFrame = CastChecked<UMovieGraphDeferredPanoramicNode>(GetParentNode(InTimeData.EvaluatedConfig));
471 Объявляет — const bool bIncludeCDOs = false;
472 Объявляет — bool bRenderAllCameras = false;
473 Объявляет — const UMovieGraphCameraSettingNode* CameraNode = InTimeData.EvaluatedConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(LayerData.BranchName, bIncludeCDOs);
474 Если (CameraNode)
476   Записывает в bRenderAllCameras значение CameraNode->bRenderAllCameras
480 Объявляет — const bool bWriteAllSamples = ParentNodeThisFrame->GetWriteAllSamples() && InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::Rendering;
481 Объявляет — const bool bIsRenderingState = InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::Rendering || InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::CoolingDown;
485 Объявляет — int32 NumSpatialSamples = FMath::Max(1, bIsRenderingState ? ParentNodeThisFrame->GetNumSpatialSamples() : ParentNodeThisFrame->GetNumSpatialSamplesDuringWarmUp(InFrameTraversalContext, InTimeData));
486 Объявляет — const ESceneCaptureSource SceneCaptureSource = ParentNodeThisFrame->GetDisableToneCurve() ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR;
487 Объявляет — const EAntiAliasingMethod AntiAliasingMethod = UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(ParentNodeThisFrame->GetOverrideAntiAliasing(), ParentNodeThisFrame->GetAntiAliasingMethod());
489 Если (!bHasPrintedRenderingInfo)
491   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Set-up Deferred Panoramic Renderer: %ls Layer: %ls OutputRes: [%d, %d] PaneRes: [%d, %d] PaneCount: [%d, %d] bPageToSystemMemory: %d bAutoExposurePass: %d", *RenderDataIdentifier.RendererName, *RenderDataIdentifier.LayerName, DesiredOutputResolution.X, DesiredOutputResolution.Y, PaneResolution.X, PaneResolution.Y, ParentNodeThisFrame->NumHorizontalSteps, ParentNodeThisFrame->NumVerticalSteps, ParentNodeThisFrame->GetEnablePageToSystemMemory(), AutoExposureViewStates.Num() > 0)
497   Записывает в bHasPrintedRenderingInfo значение true
502 Объявляет — DefaultRenderer::FRenderTargetInitParams RenderTargetInitParams = GetRenderTargetInitParams(InTimeData, PaneResolution);
504 Объявляет — FIntPoint PaneCount = FIntPoint(ParentNodeThisFrame->NumHorizontalSteps, ParentNodeThisFrame->NumVerticalSteps);
506 Цикл — for (int32 PaneY = 0; PaneY < PaneCount.Y; PaneY++)
508   Цикл — for (int32 PaneX = 0; PaneX < PaneCount.X; PaneX++)
510     Цикл — for (int32 SpatialIndex = 0; SpatialIndex < NumSpatialSamples; SpatialIndex++)
512       Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
514       Объявляет — UE::MoviePipeline::FPanoramicPane Data;
518       Записывает в Data.OriginalCameraLocation значение CameraInfo.ViewInfo.Location
519       Записывает в Data.OriginalCameraRotation значение CameraInfo.ViewInfo.Rotation
521       Объявляет — FTransform PrevTransform = CameraInfo.ViewInfo.PreviousViewTransform.Get(FTransform(CameraInfo.ViewInfo.Rotation, CameraInfo.ViewInfo.Location, FVector::OneVector));
522       Записывает в Data.PrevOriginalCameraLocation значение PrevTransform.GetLocation()
523       Записывает в Data.PrevOriginalCameraRotation значение FRotator(PrevTransform.GetRotation())
525       Объявляет — constexpr int32 StereoIndex = -1;
526       Записывает в Data.EyeIndex значение StereoIndex
527       Записывает в Data.VerticalStepIndex значение PaneY
528       Записывает в Data.HorizontalStepIndex значение PaneX
529       Записывает в Data.NumHorizontalSteps значение PaneCount.X
530       Записывает в Data.NumVerticalSteps значение PaneCount.Y
531       Записывает в Data.EyeSeparation значение 0.f
532       Записывает в Data.EyeConvergenceDistance значение 0.f
533       Записывает в Data.bUseLocalRotation значение ParentNodeThisFrame->bFollowCameraOrientation
534       Записывает в Data.Resolution значение PaneResolution
535       Записывает в Data.FilterType значение ParentNodeThisFrame->Filter
538       Объявляет — bool bInPrevPos = false;
539       Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(Data.CameraLocation, Data.CameraRotation, Data.CameraLocalRotation, Data, StereoIndex, bInPrevPos)
541       Записывает в bInPrevPos значение true
542       Объявляет — FRotator DummyPrevLocalRot;
543       Вызывает UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(Data.PrevCameraLocation, Data.PrevCameraRotation, DummyPrevLocalRot, Data, StereoIndex, bInPrevPos)
545       Вызывает GetFieldOfView(Data.HorizontalFieldOfView, Data.VerticalFieldOfView)
548       Объявляет — UTextureRenderTarget2D* RenderTarget = GraphRenderer->GetOrCreateViewRenderTarget(RenderTargetInitParams, RenderDataIdentifier);
549       Объявляет — FRenderTarget* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
550       Вызывает check(RenderTargetResource)
555       Объявляет — const bool bWorldIsPaused = !(SpatialIndex == (NumSpatialSamples - 1));
556       Объявляет — const int32 FrameIndex = (InTimeData.RenderedFrameNumber * InTimeData.TemporalSampleCount * NumSpatialSamples) + (InTimeData.TemporalSampleIndex * NumSpatialSamples) + SpatialIndex;
560       Объявляет — EAntiAliasingMethod EffectiveAntiAliasingMethod = AntiAliasingMethod;
561       Объявляет — const bool bRequiresHistory = IsTemporalAccumulationBasedMethod(EffectiveAntiAliasingMethod);
562       Если (!ParentNodeThisFrame->bAllocateHistoryPerPane && bRequiresHistory)
564         Если (!bHasPrintedWarnings)
566           Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Panoramic Renders do not support TAA/TSR without enabling bAllocateHistoryPerPane! Forcing AntiAliasing off.")
567           Записывает в bHasPrintedWarnings значение true
570         Записывает в EffectiveAntiAliasingMethod значение EAntiAliasingMethod::AAM_None
574       Объявляет — FVector2f SpatialShiftAmount = FVector2f(0.f, 0.f);
575       Объявляет — const bool bAntiAliasingAllowsJitter = EffectiveAntiAliasingMethod == EAntiAliasingMethod::AAM_None;
576       Объявляет — const bool bSampleCountsAllowsJitter = NumSpatialSamples > 1 || InTimeData.TemporalSampleCount > 1;
577       Если (bAntiAliasingAllowsJitter && bSampleCountsAllowsJitter)
579         Объявляет — const int32 NumSamplesPerOutputFrame = NumSpatialSamples * InTimeData.TemporalSampleCount;
580         Записывает в SpatialShiftAmount значение UE::MoviePipeline::GetSubPixelJitter(FrameIndex, NumSamplesPerOutputFrame)
583       Записывает в CameraInfo.bAllowCameraAspectRatio значение false
584       Записывает в CameraInfo.TilingParams.TileSize значение PaneResolution
585       Записывает в CameraInfo.TilingParams.OverlapPad значение FIntPoint(0, 0)
586       Записывает в CameraInfo.TilingParams.TileCount значение FIntPoint(1, 1)
587       Записывает в CameraInfo.TilingParams.TileIndexes значение FIntPoint(0, 0)
588       Записывает в CameraInfo.SamplingParams.TemporalSampleIndex значение InTimeData.TemporalSampleIndex
589       Записывает в CameraInfo.SamplingParams.TemporalSampleCount значение InTimeData.TemporalSampleCount
590       Записывает в CameraInfo.SamplingParams.SpatialSampleIndex значение SpatialIndex
591       Записывает в CameraInfo.SamplingParams.SpatialSampleCount значение NumSpatialSamples
592       Записывает в CameraInfo.SamplingParams.SeedOffset значение 0
593       Записывает в CameraInfo.ProjectionMatrixJitterAmount значение FVector2D((SpatialShiftAmount.X) * 2.0f / (float)PaneResolution.X, SpatialShiftAmount.Y * -2.0f / (float)PaneResolution.Y)
594       Записывает в CameraInfo.bUseCameraManagerPostProcess значение !bRenderAllCameras
595       Вызывает CameraInfo.ViewInfo.ClearOverscan()
599       Записывает в CameraInfo.ViewInfo.Location значение Data.CameraLocation
600       Записывает в CameraInfo.ViewInfo.Rotation значение Data.CameraRotation
601       Записывает в CameraInfo.ViewInfo.PreviousViewTransform значение FTransform(Data.PrevCameraRotation, Data.PrevCameraLocation, FVector::OneVector)
602       Записывает в CameraInfo.ViewInfo.bConstrainAspectRatio значение false
606       Объявляет — UE::MovieGraph::Rendering::FViewFamilyInitData ViewFamilyInitData;
607       Записывает в ViewFamilyInitData.RenderTarget значение RenderTargetResource
608       Записывает в ViewFamilyInitData.World значение GraphRenderer->GetWorld()
609       Записывает в ViewFamilyInitData.TimeData значение InTimeData
610       Записывает в ViewFamilyInitData.SceneCaptureSource значение SceneCaptureSource
611       Записывает в ViewFamilyInitData.bWorldIsPaused значение bWorldIsPaused
612       Записывает в ViewFamilyInitData.FrameIndex значение FrameIndex
613       Записывает в ViewFamilyInitData.AntiAliasingMethod значение EffectiveAntiAliasingMethod
614       Записывает в ViewFamilyInitData.ShowFlags значение ParentNodeThisFrame->GetShowFlags()
615       Записывает в ViewFamilyInitData.ViewModeIndex значение ParentNodeThisFrame->GetViewModeIndex()
616       Записывает в ViewFamilyInitData.ProjectionMode значение CameraInfo.ViewInfo.ProjectionMode
618       Объявляет — FSceneViewStateInterface* ViewState = GetSceneViewState(ParentNodeThisFrame, PaneX, PaneY);
619       Если (ViewState && ParentNodeThisFrame->bAllocateHistoryPerPane && ParentNodeThisFrame->bPageToSystemMemory)
623         Вызывает ViewState->SystemMemoryMirrorRestore(SystemMemoryMirror.Get())
626       Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = CreateSceneViewFamily(ViewFamilyInitData);
627       Объявляет — FSceneViewInitOptions SceneViewInitOptions = CreateViewInitOptions(CameraInfo, ViewFamily.ToSharedPtr().Get(), ViewState);
629       Вызывает CalculateProjectionMatrix(CameraInfo, SceneViewInitOptions, PaneResolution, PaneResolution)
631       Объявляет — float MinZ = GNearClippingPlane;
632       Объявляет — const float MaxZ = MinZ;
634       Объявляет — const float MatrixFOV = FMath::Max(0.001f, Data.HorizontalFieldOfView) * (float)PI / 360.0f;
636       Записывает в Data.NearClippingPlane значение MinZ
638       Объявляет — float XAxisMultiplier = 1.f;
639       Объявляет — float YAxisMultiplier = 1.f;
640       Записывает в SceneViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ )
650       Объявляет — FSceneView* NewView = CreateSceneView(SceneViewInitOptions, ViewFamily, CameraInfo);
653       Ветка препроцессора — #if WITH_EDITOR
654         Объявляет — constexpr bool bExactMatch = true;
655         Если (const UMovieGraphApplyViewportLookNode* ViewportLookNode = InTimeData.EvaluatedConfig->GetSettingForBranch<UMovieGraphApplyViewportLookNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch))
657           Вызывает ViewportLookNode->UpdateSceneView(NewView)
662       Вызывает ApplyMovieGraphOverridesToViewFamily(ViewFamily, ViewFamilyInitData)
663       Вызывает ApplyMovieGraphOverridesToSceneView(ViewFamily, ViewFamilyInitData, CameraInfo)
665       Объявляет — FHitProxyConsumer* HitProxyConsumer = nullptr;
666       Объявляет — const float DPIScale = 1.0f;
667       Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, HitProxyConsumer, GraphRenderer->GetWorld(), GraphRenderer->GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, DPIScale);
670       Объявляет — FMovieGraphPanoSampleState SampleState;
673       Объявляет — FMovieGraphTraversalContext UpdatedTraversalContext = InFrameTraversalContext;
674       Записывает в UpdatedTraversalContext.Time значение InTimeData
675       Записывает в UpdatedTraversalContext.Time.SpatialSampleIndex значение SpatialIndex
676       Записывает в UpdatedTraversalContext.Time.SpatialSampleCount значение NumSpatialSamples
677       Записывает в UpdatedTraversalContext.RenderDataIdentifier значение RenderDataIdentifier
679       Записывает в SampleState.TraversalContext значение MoveTemp(UpdatedTraversalContext)
680       Записывает в SampleState.OverscannedResolution значение DesiredOutputResolution
681       Записывает в SampleState.UnpaddedTileSize значение PaneResolution
682       Записывает в SampleState.BackbufferResolution значение PaneResolution
683       Записывает в SampleState.AccumulatorResolution значение PaneResolution
684       Записывает в SampleState.bWriteSampleToDisk значение bWriteAllSamples
685       Записывает в SampleState.bRequiresAccumulator значение InTimeData.bRequiresAccumulator || (NumSpatialSamples > 1)
686       Записывает в SampleState.bFetchFromAccumulator значение InTimeData.bIsLastTemporalSampleForFrame && (SpatialIndex == (NumSpatialSamples - 1))
687       Записывает в SampleState.OverlappedPad значение FIntPoint(0, 0)
688       Записывает в SampleState.OverlappedOffset значение FIntPoint(0, 0)
689       Записывает в SampleState.OverlappedSubpixelShift значение FVector2D(0.5f - SpatialShiftAmount.X, 0.5f - SpatialShiftAmount.Y)
690       Записывает в SampleState.OverscanFraction значение 0.f
691       Записывает в SampleState.CropRectangle значение FIntRect(0, 0, DesiredOutputResolution.X, DesiredOutputResolution.Y)
692       Записывает в SampleState.bAllowOCIO значение ParentNodeThisFrame->GetAllowOCIO()
693       Записывает в SampleState.bForceLosslessCompression значение ParentNodeThisFrame->GetForceLosslessCompression()
694       Записывает в SampleState.bAllowsCompositing значение ParentNodeThisFrame->GetAllowsCompositing()
695       Записывает в SampleState.bIsBeautyPass значение true
696       Записывает в SampleState.SceneCaptureSource значение SceneCaptureSource
697       Записывает в SampleState.CompositingSortOrder значение 10
698       Записывает в SampleState.RenderLayerIndex значение LayerData.LayerIndex
699       Записывает в SampleState.Pane значение Data
702       Записывает в SampleState.Debug_OverrideFilename значение FString::Printf(TEXT("/%s_SS_%d_TS_%d_TileX_0_TileY_0_PaneX_%d_PaneY_%d.%d"), *SampleState.TraversalContext.RenderDataIdentifier.LayerName, SpatialIndex, InTimeData.TemporalSampleIndex, PaneX, PaneY, InTimeData.OutputFrameNumber)
707       Вызывает ApplyMovieGraphOverridesToSampleState(SampleState)
710       Объявляет — bool bDiscardOutput = (InTimeData.bDiscardOutput || ShouldDiscardOutput(ViewFamily, CameraInfo)) && !SampleState.bWriteSampleToDisk;
713       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
715       Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
723       Если (ViewState && ParentNodeThisFrame->bAllocateHistoryPerPane && ParentNodeThisFrame->bPageToSystemMemory)
725         Вызывает ViewState->SystemMemoryMirrorBackup(SystemMemoryMirror.Get())
729       Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadAndDeleteResources)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources); })
735       Если (bDiscardOutput)
737         Переходит к следующей итерации — continue;
740       Вызывает PostRendererSubmission(SampleState, RenderTargetInitParams, Canvas, CameraInfo)
```

<a id="sym-514627"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render::__anonecc586450202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 717 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render::__anonecc586450202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 717–720

```
716 Захват лямбды — [RenderTargetResource]
719 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-514628"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render::__anonecc586450302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 730 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render::__anonecc586450302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — []
731 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources)
```

<a id="sym-514629"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetOrCreateAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 748 · function

```
TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetOrCreateAccumulator(const TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const FMovieGraphSampleState & InSampleState) const
```

AST · строки 748–766

```
750 Объявляет — const FMoviePipelineAccumulatorPoolPtr SampleAccumulatorPool = InGraphRenderer->GetOrCreateAccumulatorPool<FImageOverlappedAccumulator>();
753 Объявляет — TSharedRef<FMovieGraphPanoSampleState> PanoSampleState = StaticCastSharedRef<FMovieGraphPanoSampleState>(InSampleState.Copy());
755 Объявляет — FMovieGraphRenderDataIdentifier RenderDataIdentifierCopy = RenderDataIdentifier;
756 Записывает в RenderDataIdentifierCopy.SubResourceName значение FString::Printf(TEXT("%s_x%d_y%d"), *RenderDataIdentifier.SubResourceName, PanoSampleState->Pane.HorizontalStepIndex, PanoSampleState->Pane.VerticalStepIndex)
759 Объявляет — const DefaultRenderer::FSurfaceAccumulatorPool::FInstancePtr AccumulatorInstance = SampleAccumulatorPool->GetAccumulatorInstance_GameThread<FImageOverlappedAccumulator>(InSampleState.TraversalContext.Time.OutputFrameNumber, RenderDataIdentifierCopy);
760 Объявляет — TSharedRef<FMovieGraphRenderDataAccumulationArgs> AccumulationArgs = MakeShared<FMovieGraphRenderDataAccumulationArgs>();
761 Записывает в AccumulationArgs->OutputMerger значение PanoramicOutputBlender
762 Записывает в AccumulationArgs->ImageAccumulator значение StaticCastSharedPtr<FImageOverlappedAccumulator>(AccumulatorInstance->Accumulator)
763 Записывает в AccumulationArgs->AccumulatorInstance значение AccumulatorInstance
765 Возвращает AccumulationArgs
```

<a id="sym-514630"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetAccumulateSampleFunction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPanoramicPass.cpp, строка 768 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::FAccumulatorSampleFunc UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetAccumulateSampleFunction() const
```

Возвращает результат FMovieGraphImagePassBase::GetAccumulateSampleFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает FMovieGraphImagePassBase::GetAccumulateSampleFunction()
```

<a id="sym-514631"></a>

## FMovieGraphDepthDecompressExtension::~FMovieGraphDepthDecompressExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 48 · prototype

```
FMovieGraphDepthDecompressExtension::~FMovieGraphDepthDecompressExtension()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514632"></a>

## FMovieGraphDepthDecompressExtension::PrePostProcessPass_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 50 · function

```
void FMovieGraphDepthDecompressExtension::PrePostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessingInputs & Inputs)
```

AST · строки 50–66

```
52 Если (Inputs.SceneTextures)
54   Если (const FRDGTextureRef SceneDepthTexture = (*Inputs.SceneTextures)->SceneDepthTexture)
56     Объявляет — FBufferVisDepthDecompressParameters* DecompressParams = GraphBuilder.AllocParameters<FBufferVisDepthDecompressParameters>();
57     Записывает в DecompressParams->SceneDepth значение SceneDepthTexture
58     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MRG_DecompressDepthForBufferVisualization"), DecompressParams, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [](FRDGAsyncTask, FRHICommandList&) {} )
```

<a id="sym-514633"></a>

## FMovieGraphDepthDecompressExtension::PrePostProcessPass_RenderThread::__anon48751acb0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 62 · function

```
FMovieGraphDepthDecompressExtension::PrePostProcessPass_RenderThread::__anon48751acb0102(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Пустое тело функции.
```

<a id="sym-514634"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::WritePerViewMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 71 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::WritePerViewMetadata(TMap<FString,FString> & InOutMetadata,const FSceneView & InView,const FSceneViewInitOptions & InViewInitOptions,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,const FMovieGraphRenderDataIdentifier & InIdentifier)
```

AST · строки 71–100

```
78 Объявляет — const FString Prefix = UE::MoviePipeline::GetMetadataPrefixPath(InIdentifier);
80 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/matrix/worldToCamera"), *Prefix), InViewInitOptions.ViewRotationMatrix.ToString())
81 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/matrix/worldToUEClip"), *Prefix), InViewInitOptions.ProjectionMatrix.ToString())
83 Вызывает UE::MoviePipeline::GetMetadataFromCameraLocRot( InCameraInfo.ViewInfo.Location, InCameraInfo.ViewInfo.Rotation, InCameraInfo.ViewInfo.PreviousViewTransform.Get(FTransform::Identity).GetLocation(), InCameraInfo.ViewInfo.PreviousViewTransform.Get(FTransform::Identity).GetRotation().Rotator(), Prefix, InOutMetadata)
90 Вызывает UE::MoviePipeline::GetMetadataFromCineCamera( InCameraInfo.ViewActor ? InCameraInfo.ViewActor->GetComponentByClass<UCineCameraComponent>() : nullptr, Prefix, InOutMetadata)
95 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/fstop"), *Prefix), FString::SanitizeFloat(InView.FinalPostProcessSettings.DepthOfFieldFstop))
96 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/fov"), *Prefix), FString::SanitizeFloat(InViewInitOptions.FOV))
97 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/focalDistance"), *Prefix), FString::SanitizeFloat(InView.FinalPostProcessSettings.DepthOfFieldFocalDistance))
98 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/sensorWidth"), *Prefix), FString::SanitizeFloat(InView.FinalPostProcessSettings.DepthOfFieldSensorWidth))
99 Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/overscanPercent"), *Prefix), FString::SanitizeFloat(InCameraInfo.ViewInfo.GetOverscan()))
```

<a id="sym-514635"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetRenderCameraIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 102 · function

```
int32 UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetRenderCameraIndex() const
```

AST · строки 102–105

```
104 Возвращает LayerData.CameraIndex
```

<a id="sym-514636"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetSceneViewState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 107 · function

```
FSceneViewStateInterface * UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetSceneViewState(UMovieGraphImagePassBaseNode * ParentNodeThisFrame,int32_t TileX,int32_t TileY)
```

AST · строки 107–116

```
109 Вызывает check(ParentNodeThisFrame)
112 Объявляет — FIntPoint TileIndex = ParentNodeThisFrame->GetEnableHistoryPerTile() ? FIntPoint(TileX, TileY) : FIntPoint(0, 0);
115 Возвращает SceneViewStates[TileIndex].GetReference()
```

<a id="sym-514637"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetResolutionAndCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 118 · function

```
FMovieGraphDeferredPass::FResolutionAndCameraInfo UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetResolutionAndCameraInfo(UMovieGraphEvaluatedConfig * InEvaluatedConfig) const
```

AST · строки 118–207

```
120 Объявляет — FResolutionAndCameraInfo Info;
122 Объявляет — const UMovieGraphImagePassBaseNode* ParentNodeThisFrame = GetParentNode(InEvaluatedConfig);
123 Если (!ParentNodeThisFrame)
126   Возвращает Info
129 Объявляет — constexpr bool bIncludeCDOs = false;
130 Объявляет — const UMovieGraphCameraSettingNode* CameraNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphCameraSettingNode>(LayerData.BranchName, bIncludeCDOs);
132 Записывает в Info.CameraInfo значение GetRenderCameraInfo()
135 Объявляет — bool bOverscanFromMRGOverride = false;
138 Записывает в Info.OverscanFraction значение GetRenderCameraOverscan()
141 Если (CameraNode)
143   Записывает в Info.bRenderAllCameras значение CameraNode->bRenderAllCameras
145   Если (CameraNode->bOverride_OverscanPercentage)
147     Записывает в Info.OverscanFraction значение FMath::Clamp(CameraNode->OverscanPercentage / 100.f, 0.f, 1.f)
148     Записывает в bOverscanFromMRGOverride значение true
153 Записывает в Info.CameraAspectRatio значение (Info.CameraInfo.bAllowCameraAspectRatio && Info.CameraInfo.ViewInfo.bConstrainAspectRatio) ? Info.CameraInfo.ViewInfo.AspectRatio : 0.f
160 Объявляет — const bool bCameraRequestsNoCrop = !bOverscanFromMRGOverride && !FMath::IsNearlyZero(Info.OverscanFraction) && FMath::IsNearlyEqual(Info.CameraInfo.ViewInfo.CropFraction, 1.0f);
165 Объявляет — const float OverscanFractionForAccumulator = bCameraRequestsNoCrop ? 0.0f : Info.OverscanFraction;
166 Записывает в Info.AccumulatorResolution значение UMovieGraphBlueprintLibrary::GetOverscannedResolution(InEvaluatedConfig, OverscanFractionForAccumulator, Info.CameraAspectRatio)
168 Если (bCameraRequestsNoCrop)
170   Записывает в Info.AccumulatorResolutionCropRect значение FIntRect(FIntPoint::ZeroValue, Info.AccumulatorResolution)
172 Иначе
175   Записывает в Info.AccumulatorResolutionCropRect значение UMovieGraphBlueprintLibrary::GetOverscanCropRectangle(InEvaluatedConfig, Info.OverscanFraction, Info.CameraAspectRatio)
180 Объявляет — const TSharedPtr<const FMovieGraphRenderCameraSource> CameraSource = GetRenderCameraSource();
181 Если (CameraSource && CameraSource->GetCameraOverscannedResolution(GetRenderCameraIndex(), Info.AccumulatorResolution, Info.AccumulatorResolutionCropRect, Info.OverscanFraction))
186   Записывает в Info.bRenderAllCameras значение true
190 Объявляет — const FIntPoint TileCount = ParentNodeThisFrame->GetTileCount();
191 Записывает в Info.BackbufferResolution значение FIntPoint( FMath::CeilToInt(static_cast<float>(Info.AccumulatorResolution.X) / static_cast<float>(TileCount.X)), FMath::CeilToInt(static_cast<float>(Info.AccumulatorResolution.Y) / static_cast<float>(TileCount.Y)) )
197 Записывает в Info.TileSize значение Info.BackbufferResolution
200 Объявляет — const float TileOverlapFraction = ParentNodeThisFrame->GetTileOverlapPercentage() / 100.f;
204 Записывает в Info.BackbufferResolution значение UE::MoviePipeline::ScaleResolutionByOverscan(TileOverlapFraction * 2, Info.BackbufferResolution)
206 Возвращает Info
```

<a id="sym-514638"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 209 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

AST с фрагментами · строки 209–293

```
211 Вызывает FMovieGraphImagePassBase::Setup(InRenderer, InRenderPassNode, InLayer)
213 Записывает в LayerData значение InLayer
215 Записывает в RenderDataIdentifier.RootBranchName значение LayerData.BranchName
216 Записывает в RenderDataIdentifier.LayerName значение LayerData.LayerName
217 Записывает в RenderDataIdentifier.RendererName значение InLayer.RenderPassNode->GetRendererName()
218 Записывает в RenderDataIdentifier.SubResourceName значение InLayer.RenderPassNode->GetRendererSubName()
219 Записывает в RenderDataIdentifier.CameraName значение InLayer.CameraName
221 Объявляет — UMovieGraphImagePassBaseNode* ParentNode = Cast< UMovieGraphImagePassBaseNode>(LayerData.RenderPassNode);
222 Вызывает check(ParentNode)
224 Объявляет — FIntPoint TileCountWithHistory = ParentNode->GetTileCount();
225 Объявляет — int32 NumSceneViewStateReferencesAllocated = 0;
227 Если (!ParentNode->GetEnableHistoryPerTile())
229   Записывает в TileCountWithHistory значение FIntPoint(1, 1)
231 Цикл — for (int32 TileX = 0; TileX < TileCountWithHistory.X; TileX++)
233   Цикл — for (int32 TileY = 0; TileY < TileCountWithHistory.Y; TileY++)
235     Вызывает SceneViewStates.Add(FIntPoint(TileX, TileY))
236     Операция — NumSceneViewStateReferencesAllocated++
243 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneViewState.Allocate(InRenderer->GetWorld()->GetFeatureLevel());
245 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ParentNode->GetEnableHistoryPerTile())
249 Если (ParentNode->GetEnablePageToSystemMemory())
251   Записывает в SystemMemoryMirror значение FSceneViewStateInterface::SystemMemoryMirrorAllocate()
255 Объявляет — const UE::MovieGraph::DefaultRenderer::FCameraInfo& CameraInfo = GetRenderCameraInfo();
256 Объявляет — const bool bUsesAutoExposure = CameraInfo.ViewInfo.PostProcessSettings.bOverride_AutoExposureMethod && CameraInfo.ViewInfo.PostProcessSettings.AutoExposureMethod != EAutoExposureMethod::AEM_Manual;
258 Объявляет — const bool bHighRes = ParentNode->GetEnableHighResolutionTiling();
259 Объявляет — const bool bHasTiles = (TileCountWithHistory.X * TileCountWithHistory.Y) > 1;
265 Записывает в bHasAutoExposurePass значение bUsesAutoExposure && bHighRes && bHasTiles
266 Если (bHasAutoExposurePass)
269   Вызывает SceneViewStates.Add(FIntPoint(-1, -1))
270   Операция — NumSceneViewStateReferencesAllocated++
274 Перебор — for (TPair<FIntPoint, FSceneViewStateReference>& Pair : SceneViewStates)
278   Вызывает Pair.Value.Allocate(InRenderer->GetWorld()->GetFeatureLevel())
283 Объявляет — UMovieGraphRenderPassNode* RenderPassNode = InLayer.RenderPassNode.Get();
284 Записывает в FramesToDelayPostSubmission значение RenderPassNode ? RenderPassNode->GetCoolingDownFrameCount() : 0
285 Записывает в RemainingCooldownReadbackFrames значение FramesToDelayPostSubmission
288 Записывает в bWriteBeautyPassToDisk значение ParentNode->GetWriteBeautyPassToDisk()
290 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Initialized Renderer: %ls Layer: %ls TileCount[%d, %d]/[%d, %d] AutoExposurePass: %d HighRes: %d PageToSystem: %d TotalSceneViewStateReferences: %d", *RenderDataIdentifier.RendererName, *RenderDataIdentifier.LayerName, ParentNode->GetTileCount().X, ParentNode->GetTileCount().Y, TileCountWithHistory.X, TileCountWithHistory.Y, bHasAutoExposurePass, ParentNode->GetEnableHighResolutionTiling(), ParentNode->GetEnablePageToSystemMemory(), NumSceneViewStateReferencesAllocated)
```

<a id="sym-514639"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 295 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Teardown()
```

AST с фрагментами · строки 295–315

```
297 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FSceneViewStateInterface* SceneViewRef = SceneViewState.GetReference();
299 Если (SceneViewRef)
301   Вызывает SceneViewRef->ClearMIDPool()
303 Вызывает SceneViewState.Destroy()
304 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (TPair<FIntPoint, FSceneViewStateReference>& ViewState : SceneViewStates)
308 Объявляет — FSceneViewStateInterface* SceneViewInterface = ViewState.Value.GetReference();
309 Если (SceneViewInterface)
311   Вызывает SceneViewInterface->ClearMIDPool()
313 Вызывает ViewState.Value.Destroy()
```

<a id="sym-514640"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 317 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

AST · строки 317–342

```
319 Вызывает FMovieGraphImagePassBase::GatherOutputPasses(InConfig,OutExpectedPasses)
322 Если (bWriteBeautyPassToDisk)
324   Вызывает OutExpectedPasses.Add(RenderDataIdentifier)
327 Если (const UMovieGraphImagePassBaseNode* ParentNode = GetParentNode(InConfig))
329   Перебор — for (const FMoviePipelinePostProcessPass& AdditionalPass : ParentNode->GetAdditionalPostProcessMaterials())
331     Если (AdditionalPass.bEnabled)
333       Если (const UMaterialInterface* Material = AdditionalPass.Material.LoadSynchronous())
335         Объявляет — FMovieGraphRenderDataIdentifier Identifier = RenderDataIdentifier;
336         Записывает в Identifier.SubResourceName значение AdditionalPass.Name.IsEmpty() ? Material->GetName() : AdditionalPass.Name
337         Вызывает OutExpectedPasses.Add(Identifier)
```

<a id="sym-514641"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 344 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::AddReferencedObjects(FReferenceCollector & Collector)
```

AST с фрагментами · строки 344–364

```
346 Вызывает FMovieGraphImagePassBase::AddReferencedObjects(Collector)
348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FSceneViewStateInterface* SceneViewRef = SceneViewState.GetReference();
350 Если (SceneViewRef)
352   Вызывает SceneViewRef->AddReferencedObjects(Collector)
354 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (TPair<FIntPoint, FSceneViewStateReference>& ViewState : SceneViewStates)
358 Объявляет — FSceneViewStateInterface* SceneViewInterface = ViewState.Value.GetReference();
359 Если (SceneViewInterface)
361   Вызывает SceneViewInterface->AddReferencedObjects(Collector)
```

<a id="sym-514642"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetBranchName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 366 · function

```
FName UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetBranchName() const
```

AST · строки 366–369

```
368 Возвращает LayerData.BranchName
```

<a id="sym-514643"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 371 · function

```
FString UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetCameraName() const
```

AST · строки 371–374

```
373 Возвращает LayerData.CameraName
```

<a id="sym-514644"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 376 · function

```
bool UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 376–391

```
378 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
379 Если (!GraphRenderer)
381   Возвращает false
384 Если (UMovieGraphPipeline* Pipeline = GraphRenderer->GetOwningGraph())
388   Возвращает Pipeline->GetActiveShotList()[Pipeline->GetCurrentShotIndex()]->ShotInfo.State != EMovieRenderShotState::Rendering
390 Возвращает false
```

<a id="sym-514645"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 394 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 394–407

```
399 Объявляет — const bool bIncludeCDOs = true;
400 Объявляет — UMovieGraphDeferredRenderPassNode* ParentNode = InConfig->GetSettingForBranch<UMovieGraphDeferredRenderPassNode>(GetBranchName(), bIncludeCDOs);
401 Если (!ensureMsgf(ParentNode, TEXT("DeferredPass should not exist without parent node in graph.")))
403   Возвращает nullptr
406 Возвращает ParentNode
```

<a id="sym-514646"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::FCreateViewResult::FCreateViewResult

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 409 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPass::FCreateViewResult::FCreateViewResult(const TSharedRef<FSceneViewFamilyContext> InViewFamily)
```

Границы Ctags · строки 409–412

```
411 Пустое тело функции.
```

<a id="sym-514647"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::HasRenderResourceParametersChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 414 · function

```
bool UE::MovieGraph::Rendering::FMovieGraphDeferredPass::HasRenderResourceParametersChanged(const FIntPoint & AccumulatorResolution,const FIntPoint & BackbufferResolution) const
```

AST · строки 414–417

```
416 Возвращает (PrevAccumulatorResolution != AccumulatorResolution) || (PrevBackbufferResolution != BackbufferResolution)
```

<a id="sym-514648"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::CreateConfiguredView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 419 · function

```
FMovieGraphDeferredPass::FCreateViewResult UE::MovieGraph::Rendering::FMovieGraphDeferredPass::CreateConfiguredView(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,const FViewFamilyInitData & InViewFamilyInitData,const FIntPoint & InBackbufferResolution,const FIntPoint & InAccumulatorResolution,UMovieGraphImagePassBaseNode * InParentNode,const int32 TileX,const int32 TileY)
```

AST · строки 419–484

```
428 Объявляет — FSceneViewStateInterface* ViewState = GetSceneViewState(InParentNode, TileX, TileY);
432 Если (bAutoRestoreViewStateMirror && ViewState && InParentNode->GetEnableHistoryPerTile() && InParentNode->GetEnablePageToSystemMemory())
434   Вызывает ViewState->SystemMemoryMirrorRestore(SystemMemoryMirror.Get())
437 Объявляет — const TSharedRef<FSceneViewFamilyContext> ViewFamily = CreateSceneViewFamily(InViewFamilyInitData);
439 Объявляет — FSceneViewInitOptions SceneViewInitOptions = CreateViewInitOptions(InOutCameraInfo, ViewFamily.ToSharedPtr().Get(), ViewState);
441 Вызывает CalculateProjectionMatrix(InOutCameraInfo, SceneViewInitOptions, InBackbufferResolution, InAccumulatorResolution)
444 Объявляет — const bool bOrthographic = InOutCameraInfo.ViewInfo.ProjectionMode == ECameraProjectionMode::Type::Orthographic;
445 Вызывает ModifyProjectionMatrixForTiling(InOutCameraInfo.TilingParams, bOrthographic, SceneViewInitOptions.ProjectionMatrix, InOutCameraInfo.DoFSensorScale)
449 Обновляет InOutCameraInfo.DoFSensorScale операцией *= с 1.0 + InOutCameraInfo.ViewInfo.GetOverscan()
452 Объявляет — FSceneView* NewView = CreateSceneView(SceneViewInitOptions, ViewFamily, InOutCameraInfo);
456 Объявляет — const FIntPoint TileCount = InOutCameraInfo.TilingParams.TileCount;
457 Если (TileCount.X > 1 || TileCount.Y > 1)
459   Записывает в NewView->bForceCameraVisibilityReset значение true
464 Ветка препроцессора — #if WITH_EDITOR
465   Объявляет — constexpr bool bIncludeCDOs = false;
466   Объявляет — constexpr bool bExactMatch = true;
467   Если (const UMovieGraphApplyViewportLookNode* ViewportLookNode = InViewFamilyInitData.TimeData.EvaluatedConfig->GetSettingForBranch<UMovieGraphApplyViewportLookNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch))
469     Вызывает ViewportLookNode->UpdateSceneView(NewView)
474 Вызывает ApplyMovieGraphOverridesToViewFamily(ViewFamily, InViewFamilyInitData)
476 Вызывает ApplyMovieGraphOverridesToSceneView(ViewFamily, InViewFamilyInitData, InOutCameraInfo)
478 Объявляет — FCreateViewResult Result(ViewFamily);
479 Записывает в Result.View значение NewView
480 Записывает в Result.ViewFamilyInitData значение InViewFamilyInitData
481 Записывает в Result.SceneViewInitOptions значение SceneViewInitOptions
483 Возвращает Result
```

<a id="sym-514649"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 486 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 486–829

```
490 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
491 Если (!GraphRenderer)
493   Завершает вызов без значения
496 Объявляет — UMovieGraphImagePassBaseNode* ParentNodeThisFrame = GetParentNode(InTimeData.EvaluatedConfig);
499 Объявляет — const bool bWriteAllSamples = ParentNodeThisFrame->GetWriteAllSamples() && InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::Rendering;
500 Объявляет — const bool bIsRenderingState = InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::Rendering || InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::CoolingDown;
502 Объявляет — int32 NumSpatialSamples = FMath::Max(1, bIsRenderingState ? ParentNodeThisFrame->GetNumSpatialSamples() : ParentNodeThisFrame->GetNumSpatialSamplesDuringWarmUp(InFrameTraversalContext, InTimeData));
503 Объявляет — const int32 SeedOffset = ParentNodeThisFrame->GetSeedOffset();
504 Объявляет — const FIntPoint TileCount = ParentNodeThisFrame->GetTileCount();
505 Объявляет — const float TileOverlapFraction = ParentNodeThisFrame->GetTileOverlapPercentage() / 100.f;
507 Объявляет — const ESceneCaptureSource SceneCaptureSource = ParentNodeThisFrame->GetDisableToneCurve() ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR;
508 Объявляет — const EAntiAliasingMethod AntiAliasingMethod = UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(ParentNodeThisFrame->GetOverrideAntiAliasing(), ParentNodeThisFrame->GetAntiAliasingMethod());
510 Объявляет — const FResolutionAndCameraInfo ResolutionAndCameraInfo = GetResolutionAndCameraInfo(InTimeData.EvaluatedConfig.Get());
511 Объявляет — const FIntPoint AccumulatorResolution = ResolutionAndCameraInfo.AccumulatorResolution;
512 Объявляет — const FIntPoint BackbufferResolution = ResolutionAndCameraInfo.BackbufferResolution;
513 Если (HasRenderResourceParametersChanged(AccumulatorResolution, BackbufferResolution))
515   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Set-up Renderer: %ls Layer: %ls AccumulatorResolution: [%d, %d] BackbufferResolution: [%d, %d]", *RenderDataIdentifier.RendererName, *RenderDataIdentifier.LayerName, AccumulatorResolution.X, AccumulatorResolution.Y, BackbufferResolution.X, BackbufferResolution.Y)
518   Записывает в PrevAccumulatorResolution значение AccumulatorResolution
519   Записывает в PrevBackbufferResolution значение BackbufferResolution
522 Объявляет — DefaultRenderer::FRenderTargetInitParams RenderTargetInitParams = GetRenderTargetInitParams(InTimeData, BackbufferResolution);
524 Цикл — for (int32 TileY = 0; TileY < TileCount.Y; TileY++)
526   Цикл — for (int32 TileX = 0; TileX < TileCount.X; TileX++)
529     Цикл — for (int32 SpatialIndex = 0; SpatialIndex < NumSpatialSamples; SpatialIndex++)
531       Объявляет — UTextureRenderTarget2D* RenderTarget = GraphRenderer->GetOrCreateViewRenderTarget(RenderTargetInitParams, RenderDataIdentifier);
532       Объявляет — FRenderTarget* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
533       Вызывает check(RenderTargetResource)
538       Объявляет — const bool bIsLastTile = FIntPoint(TileX, TileY) == FIntPoint(TileCount.X - 1, TileCount.Y - 1);
539       Объявляет — const bool bHasTiles = (TileCount.X * TileCount.Y) > 1;
540       Объявляет — const bool bWorldIsPaused = !(SpatialIndex == (NumSpatialSamples - 1));
541       Объявляет — const int32 FrameIndex = (InTimeData.RenderedFrameNumber * InTimeData.TemporalSampleCount * NumSpatialSamples) + (InTimeData.TemporalSampleIndex * NumSpatialSamples) + SpatialIndex;
544       Объявляет — FVector2f SpatialShiftAmount = FVector2f(0.f, 0.f);
545       Объявляет — const bool bAntiAliasingAllowsJitter = AntiAliasingMethod == EAntiAliasingMethod::AAM_None;
546       Объявляет — const bool bSampleCountsAllowsJitter = NumSpatialSamples > 1 || InTimeData.TemporalSampleCount > 1;
547       Если (bAntiAliasingAllowsJitter && bSampleCountsAllowsJitter)
549         Объявляет — const int32 NumSamplesPerOutputFrame = NumSpatialSamples * InTimeData.TemporalSampleCount;
550         Записывает в SpatialShiftAmount значение UE::MoviePipeline::GetSubPixelJitter(FrameIndex, NumSamplesPerOutputFrame)
554       Объявляет — UE::MovieGraph::DefaultRenderer::FCameraInfo CameraInfo = GetRenderCameraInfo();
556       Объявляет — FIntPoint TileSize = ResolutionAndCameraInfo.TileSize;
557       Объявляет — FIntPoint OverlappedPad = FIntPoint(FMath::CeilToInt(TileSize.X * TileOverlapFraction), FMath::CeilToInt(TileSize.Y * TileOverlapFraction));
559       Записывает в CameraInfo.bAllowCameraAspectRatio значение true
560       Записывает в CameraInfo.TilingParams.TileSize значение TileSize
561       Записывает в CameraInfo.TilingParams.OverlapPad значение OverlappedPad
562       Записывает в CameraInfo.TilingParams.TileCount значение TileCount
563       Записывает в CameraInfo.TilingParams.TileIndexes значение FIntPoint(TileX, TileY)
564       Записывает в CameraInfo.SamplingParams.TemporalSampleIndex значение InTimeData.TemporalSampleIndex
565       Записывает в CameraInfo.SamplingParams.TemporalSampleCount значение InTimeData.TemporalSampleCount
566       Записывает в CameraInfo.SamplingParams.SpatialSampleIndex значение SpatialIndex
567       Записывает в CameraInfo.SamplingParams.SpatialSampleCount значение NumSpatialSamples
568       Записывает в CameraInfo.SamplingParams.SeedOffset значение SeedOffset
569       Объявляет — FVector2D DefaultJitter = FVector2D( SpatialShiftAmount.X * 2.0f / static_cast<float>(BackbufferResolution.X), SpatialShiftAmount.Y * -2.0f / static_cast<float>(BackbufferResolution.Y));
572       Записывает в CameraInfo.ProjectionMatrixJitterAmount значение ComputeProjectionMatrixJitter(DefaultJitter, BackbufferResolution)
573       Записывает в CameraInfo.bUseCameraManagerPostProcess значение !ResolutionAndCameraInfo.bRenderAllCameras
577       Объявляет — const FIntPoint OutputResolution = UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(InTimeData.EvaluatedConfig.Get(), ResolutionAndCameraInfo.CameraAspectRatio);
578       Вызывает ReapplyOverscanPreservingEngineScaling(CameraInfo, ResolutionAndCameraInfo.OverscanFraction, ResolutionAndCameraInfo.AccumulatorResolution, OutputResolution)
581       Объявляет — FIntPoint OverlappedOffset = FIntPoint(CameraInfo.TilingParams.TileIndexes.X * TileSize.X - OverlappedPad.X, CameraInfo.TilingParams.TileIndexes.Y * TileSize.Y - OverlappedPad.Y);
585       Объявляет — FVector2D OverlappedSubpixelShift = FVector2D(0.5f - SpatialShiftAmount.X, 0.5f - SpatialShiftAmount.Y);
588       Объявляет — UE::MovieGraph::Rendering::FViewFamilyInitData ViewFamilyInitData;
589       Записывает в ViewFamilyInitData.RenderTarget значение RenderTargetResource
590       Записывает в ViewFamilyInitData.World значение GraphRenderer->GetWorld()
591       Записывает в ViewFamilyInitData.TimeData значение InTimeData
592       Записывает в ViewFamilyInitData.SceneCaptureSource значение SceneCaptureSource
593       Записывает в ViewFamilyInitData.bWorldIsPaused значение bWorldIsPaused
594       Записывает в ViewFamilyInitData.FrameIndex значение FrameIndex
595       Записывает в ViewFamilyInitData.AntiAliasingMethod значение AntiAliasingMethod
596       Записывает в ViewFamilyInitData.ShowFlags значение ParentNodeThisFrame->GetShowFlags()
597       Записывает в ViewFamilyInitData.ViewModeIndex значение ParentNodeThisFrame->GetViewModeIndex()
598       Записывает в ViewFamilyInitData.ProjectionMode значение CameraInfo.ViewInfo.ProjectionMode
599       Записывает в ViewFamilyInitData.bIsCameraCut значение InTimeData.bIsCameraCut
601       Объявляет — FCreateViewResult ViewResult = CreateConfiguredView(CameraInfo, ViewFamilyInitData, BackbufferResolution, AccumulatorResolution, ParentNodeThisFrame, TileX, TileY);
602       Объявляет — TSharedRef<FSceneViewFamilyContext> ViewFamily = ViewResult.ViewFamily;
603       Объявляет — FSceneView* NewView = ViewResult.View;
605       Объявляет — FHitProxyConsumer* HitProxyConsumer = nullptr;
606       Объявляет — const float DPIScale = 1.0f;
607       Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, HitProxyConsumer, GraphRenderer->GetWorld(), GraphRenderer->GetWorld()->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, DPIScale);
610       Объявляет — UE::MovieGraph::FMovieGraphSampleState SampleState;
613       Объявляет — FMovieGraphTraversalContext UpdatedTraversalContext = InFrameTraversalContext;
614       Записывает в UpdatedTraversalContext.Time значение InTimeData
615       Записывает в UpdatedTraversalContext.Time.SpatialSampleIndex значение SpatialIndex
616       Записывает в UpdatedTraversalContext.Time.SpatialSampleCount значение NumSpatialSamples
617       Записывает в UpdatedTraversalContext.RenderDataIdentifier значение RenderDataIdentifier
619       Записывает в SampleState.TraversalContext значение MoveTemp(UpdatedTraversalContext)
620       Записывает в SampleState.OverscannedResolution значение AccumulatorResolution
621       Записывает в SampleState.UnpaddedTileSize значение TileSize
622       Записывает в SampleState.BackbufferResolution значение BackbufferResolution
623       Записывает в SampleState.AccumulatorResolution значение AccumulatorResolution
624       Записывает в SampleState.bWriteSampleToDisk значение bWriteAllSamples
625       Записывает в SampleState.bRequiresAccumulator значение InTimeData.bRequiresAccumulator || (NumSpatialSamples > 1) || bHasTiles
626       Записывает в SampleState.bFetchFromAccumulator значение InTimeData.bIsLastTemporalSampleForFrame && (SpatialIndex == (NumSpatialSamples - 1)) && bIsLastTile
627       Записывает в SampleState.OverlappedPad значение OverlappedPad
628       Записывает в SampleState.OverlappedOffset значение OverlappedOffset
629       Записывает в SampleState.OverlappedSubpixelShift значение OverlappedSubpixelShift
630       Записывает в SampleState.OverscanFraction значение CameraInfo.ViewInfo.GetOverscan()
631       Записывает в SampleState.CropRectangle значение ResolutionAndCameraInfo.AccumulatorResolutionCropRect
632       Записывает в SampleState.bAllowOCIO значение ParentNodeThisFrame->GetAllowOCIO()
633       Записывает в SampleState.bForceLosslessCompression значение ParentNodeThisFrame->GetForceLosslessCompression()
634       Записывает в SampleState.bAllowsCompositing значение ParentNodeThisFrame->GetAllowsCompositing()
635       Записывает в SampleState.bIsBeautyPass значение true
636       Записывает в SampleState.SceneCaptureSource значение SceneCaptureSource
637       Записывает в SampleState.CompositingSortOrder значение 10
638       Записывает в SampleState.RenderLayerIndex значение LayerData.LayerIndex
641       Вызывает ApplyMovieGraphOverridesToSampleState(SampleState)
643       Вызывает WritePerViewMetadata(SampleState.AdditionalFileMetadata, *NewView, ViewResult.SceneViewInitOptions, CameraInfo, RenderDataIdentifier)
646       Объявляет — bool bRenderPass = (!InTimeData.bDiscardOutput && !ShouldDiscardOutput(ViewFamily, CameraInfo)) || SampleState.bWriteSampleToDisk;
648       Если (UMovieGraphImagePassBaseNode* ParentNode = GetParentNode(InFrameTraversalContext.Time.EvaluatedConfig))
650         Объявляет — TSet<UMaterialInterface*> HighPrecisionMaterials;
652         Перебор — for (const FMoviePipelinePostProcessPass& PostProcessPass : ParentNode->GetAdditionalPostProcessMaterials())
654           Объявляет — UMaterialInterface* Material = PostProcessPass.Material.LoadSynchronous();
656           Если (!PostProcessPass.bEnabled || !Material)
658             Переходит к следующей итерации — continue;
663           Если (!bRenderPass)
665             Переходит к следующей итерации — continue;
668           Объявляет — auto BufferPipe = MakeShared<FImagePixelPipe, ESPMode::ThreadSafe>();
670           Вызывает NewView->FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(Material)
672           Если (PostProcessPass.bHighPrecisionOutput)
674             Вызывает HighPrecisionMaterials.Add(Material)
675             Записывает в BufferPipe->bIsExpecting32BitPixelData значение true
678           Объявляет — FMovieGraphRenderDataIdentifier Identifier = RenderDataIdentifier;
679           Записывает в Identifier.SubResourceName значение PostProcessPass.Name.IsEmpty() ? Material->GetName() : PostProcessPass.Name
681           Объявляет — FMovieGraphSampleState PassSampleState = SampleState;
682           Записывает в PassSampleState.TraversalContext.RenderDataIdentifier значение Identifier
686           Записывает в PassSampleState.bAllowsCompositing значение false
687           Записывает в PassSampleState.bAllowOCIO значение false
690           Записывает в PassSampleState.bForceLosslessCompression значение PostProcessPass.bUseLosslessCompression
693           Записывает в PassSampleState.bIsBeautyPass значение false
698           Объявляет — UMaterial* BaseMaterial = Material->GetMaterial();
699           Записывает в PassSampleState.bForceOpaqueAlpha значение !(BaseMaterial && BaseMaterial->IsPostProcessMaterialOutputingAlpha())
702           Записывает в PassSampleState.FilenameFormatOverride значение ParentNode->GetPPMFileNameFormatString()
705           Записывает в PassSampleState.CompositingSortOrder значение SampleState.CompositingSortOrder + 1
706           Вызывает BufferPipe->AddEndpoint(MakeForwardingEndpoint(PassSampleState, InTimeData))
708           Вызывает NewView->FinalPostProcessSettings.BufferVisualizationPipes.Add(Material->GetFName(), BufferPipe)
712       Объявляет — int32 NumValidMaterials = NewView->FinalPostProcessSettings.BufferVisualizationPipes.Num();
713       Записывает в NewView->FinalPostProcessSettings.bBufferVisualizationDumpRequired значение NumValidMaterials > 0
714       Записывает в NewView->FinalPostProcessSettings.bOverride_PathTracingEnableDenoiser значение true
717       Записывает в NewView->FinalPostProcessSettings.PathTracingEnableDenoiser значение bIsRenderingState && ParentNodeThisFrame->GetAllowDenoiser()
723       Если (NumValidMaterials > 0)
725         Вызывает ViewFamily->ViewExtensions.Add(MakeShareable(new FMovieGraphDepthDecompressExtension()))
729       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.ToSharedPtr().Get())
731       Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
739       Если (ParentNodeThisFrame->GetEnableHistoryPerTile() && ParentNodeThisFrame->GetEnablePageToSystemMemory())
741         Если (FSceneViewStateInterface* ViewState = GetSceneViewState(ParentNodeThisFrame, TileX, TileY))
743           Вызывает ViewState->SystemMemoryMirrorBackup(SystemMemoryMirror.Get())
748       Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadAndDeleteResources)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources); })
754       Объявляет — const bool bDiscardOutput = !bRenderPass || !bWriteBeautyPassToDisk;
755       Если (bDiscardOutput)
757         Переходит к следующей итерации — continue;
767       Если (InFrameTraversalContext.Shot->ShotInfo.State == EMovieRenderShotState::CoolingDown)
773         Если (RemainingCooldownReadbackFrames == 0)
775           Переходит к следующей итерации — continue;
777         Операция — RemainingCooldownReadbackFrames--
795       Объявляет — FMovieGraphPostRendererSubmissionParams Params;
796       Записывает в Params.SampleState значение SampleState
797       Записывает в Params.RenderTargetInitParams значение RenderTargetInitParams
798       Записывает в Params.CameraInfo значение CameraInfo
801       Вызывает SubmissionQueue.Enqueue(Params)
808       Если (FramesToDelayPostSubmission == 0)
811         Объявляет — FMovieGraphPostRendererSubmissionParams PostParamsToUse;
812         Если (SubmissionQueue.Dequeue(PostParamsToUse))
815           Вызывает PostRendererSubmission(PostParamsToUse.SampleState, PostParamsToUse.RenderTargetInitParams, Canvas, PostParamsToUse.CameraInfo)
817         Иначе
819           Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "De-queue post-submission parameters failed. Attempted to send a frame to post-render submission, but no frames were available in the FIFO queue.")
822       Иначе
824         Операция — FramesToDelayPostSubmission--
```

<a id="sym-514650"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render::__anon48751acb0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 733 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render::__anon48751acb0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — [RenderTargetResource]
735 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-514651"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render::__anon48751acb0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 749 · function

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render::__anon48751acb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — []
750 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources)
```

<a id="sym-514652"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 831 · function

```
void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 831–902

```
835 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
836 Если (!GraphRenderer)
838   Завершает вызов без значения
843 Если (InCameraInfo.ViewInfo.bConstrainAspectRatio)
845   Объявляет — const FMinimalViewInfo CameraCache = InCameraInfo.ViewInfo;
848   Объявляет — const FIntPoint FullOutputSize = InSampleState.AccumulatorResolution;
850   Объявляет — const float OutputSizeAspectRatio = FullOutputSize.X / (float)FullOutputSize.Y;
851   Объявляет — const float CameraAspectRatio = InCameraInfo.bAllowCameraAspectRatio ? CameraCache.AspectRatio : OutputSizeAspectRatio;
854   Объявляет — const FIntPoint ConstrainedFullSize = CameraAspectRatio > OutputSizeAspectRatio ? FIntPoint(FullOutputSize.X, FMath::RoundToInt((double)FullOutputSize.X / (double)CameraAspectRatio)) : FIntPoint(FMath::RoundToInt(CameraAspectRatio * FullOutputSize.Y), FullOutputSize.Y);
858   Объявляет — const FIntPoint TileViewMin = InSampleState.OverlappedOffset;
859   Объявляет — const FIntPoint TileViewMax = TileViewMin + InSampleState.BackbufferResolution;
862   Объявляет — FIntPoint ConstrainedViewMin = (FullOutputSize - ConstrainedFullSize) / 2;
863   Объявляет — FIntPoint ConstrainedViewMax = ConstrainedViewMin + ConstrainedFullSize;
864   Записывает в ConstrainedViewMin значение FIntPoint(FMath::Clamp(ConstrainedViewMin.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMin.Y, TileViewMin.Y, TileViewMax.Y))
866   Записывает в ConstrainedViewMax значение FIntPoint(FMath::Clamp(ConstrainedViewMax.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMax.Y, TileViewMin.Y, TileViewMax.Y))
870   Объявляет — const FIntPoint OffsetMin = ConstrainedViewMin - TileViewMin;
871   Объявляет — const FIntPoint OffsetMax = TileViewMax - ConstrainedViewMax;
874   Если (OffsetMin.X > 0)
876     Вызывает InCanvas.DrawTile(0, 0, OffsetMin.X, InSampleState.BackbufferResolution.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
880   Если (OffsetMax.X > 0)
882     Вызывает InCanvas.DrawTile(InSampleState.BackbufferResolution.X - OffsetMax.X, 0, InSampleState.BackbufferResolution.X, InSampleState.BackbufferResolution.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
886   Если (OffsetMin.Y > 0)
888     Вызывает InCanvas.DrawTile(0, 0, InSampleState.BackbufferResolution.X, OffsetMin.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
892   Если (OffsetMax.Y > 0)
894     Вызывает InCanvas.DrawTile(0, InSampleState.BackbufferResolution.Y - OffsetMax.Y, InSampleState.BackbufferResolution.X, InSampleState.BackbufferResolution.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
898   Вызывает InCanvas.Flush_GameThread(true)
901 Вызывает FMovieGraphImagePassBase::PostRendererSubmission(InSampleState, InRenderTargetInitParams, InCanvas, InCameraInfo)
```

<a id="sym-514653"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ComputeProjectionMatrixJitter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphDeferredPass.cpp, строка 904 · function

```
FVector2D UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ComputeProjectionMatrixJitter(const FVector2D & InDefaultJitter,const FIntPoint & InBackbufferResolution) const
```

AST · строки 904–907

```
906 Возвращает InDefaultJitter
```

<a id="sym-514654"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 32 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

AST · строки 32–42

```
35 Записывает в WeakGraphRenderer значение InRenderer
38 Если (ensureMsgf(InLayer.RenderPassNode.IsValid(), TEXT("FMovieGraphImagePassBase::Setup called with an invalid RenderPassNode.")))
40   Записывает в RenderCameraSource значение InLayer.RenderPassNode.Get()->GetRenderCameraSource()
```

<a id="sym-514655"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 44 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::Teardown()
```

Передаёт управление RenderCameraSource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–49

```
48 Вызывает RenderCameraSource.Reset()
```

<a id="sym-514656"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::UpdateRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 51 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-514657"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 55 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 55–61

```
57 Если (RenderCameraSource.IsValid())
59   Вызывает RenderCameraSource->AddReferencedObjects(Collector)
```

<a id="sym-514658"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 63 · function

```
UE::MovieGraph::DefaultRenderer::FCameraInfo UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraInfo() const
```

AST · строки 63–72

```
65 Объявляет — const TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
66 Если (!GraphRenderer)
68   Возвращает UE::MovieGraph::DefaultRenderer::FCameraInfo()
71 Возвращает GraphRenderer->GetCameraInfo(GetRenderCameraIndex(), GetRenderCameraSource().Get())
```

<a id="sym-514659"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 74 · function

```
float UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderCameraOverscan() const
```

AST · строки 74–83

```
76 Объявляет — const TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
77 Если (!GraphRenderer)
79   Возвращает 0.f
82 Возвращает GraphRenderer->GetCameraOverscan(GetRenderCameraIndex(), GetRenderCameraSource().Get())
```

<a id="sym-514660"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 85 · function

```
FSceneViewInitOptions UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateReference & InViewStateRef) const
```

AST · строки 85–88

```
87 Возвращает CreateViewInitOptions(InCameraInfo, InViewFamily, InViewStateRef.GetReference())
```

<a id="sym-514661"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 90 · function

```
FSceneViewInitOptions UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateViewInitOptions(const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,FSceneViewFamilyContext * InViewFamily,FSceneViewStateInterface * InViewStateInterface) const
```

AST · строки 90–120

```
92 Вызывает check(InViewFamily)
94 Объявляет — FIntPoint RenderResolution = InViewFamily->RenderTarget->GetSizeXY();
96 Объявляет — FSceneViewInitOptions ViewInitOptions;
97 Записывает в ViewInitOptions.ViewFamily значение InViewFamily
98 Записывает в ViewInitOptions.ViewOrigin значение InCameraInfo.ViewInfo.Location
99 Записывает в ViewInitOptions.ViewLocation значение InCameraInfo.ViewInfo.Location
100 Записывает в ViewInitOptions.ViewRotation значение InCameraInfo.ViewInfo.Rotation
101 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint(0, 0), RenderResolution))
102 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(InCameraInfo.ViewInfo.Rotation)
103 Записывает в ViewInitOptions.ViewActor значение InCameraInfo.ViewActor
106 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
112 Записывает в ViewInitOptions.SceneViewStateInterface значение InViewStateInterface
113 Записывает в ViewInitOptions.FOV значение InCameraInfo.ViewInfo.FOV
114 Записывает в ViewInitOptions.DesiredFOV значение InCameraInfo.ViewInfo.FOV
117 Записывает в ViewInitOptions.OverscanResolutionFraction значение InCameraInfo.ViewInfo.OverscanResolutionFraction
119 Возвращает ViewInitOptions
```

<a id="sym-514662"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ReapplyOverscanPreservingEngineScaling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 122 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ReapplyOverscanPreservingEngineScaling(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,float InOverscanMagnitude,const FIntPoint & InAccumulatorResolution,const FIntPoint & InOutputResolution)
```

AST · строки 122–140

```
132 Объявляет — const bool bAccumulatorIsEnlarged = InAccumulatorResolution.X > InOutputResolution.X || InAccumulatorResolution.Y > InOutputResolution.Y;
134 Объявляет — const float OverscanResolutionFraction = bAccumulatorIsEnlarged ? 1.0f : 1.0f + InOverscanMagnitude;
136 Вызывает InOutCameraInfo.ViewInfo.ClearOverscan()
137 Вызывает InOutCameraInfo.ViewInfo.ApplyOverscan(InOverscanMagnitude)
139 Записывает в InOutCameraInfo.ViewInfo.OverscanResolutionFraction значение OverscanResolutionFraction
```

<a id="sym-514663"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 142 · function

```
FSceneView * UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneView(const FSceneViewInitOptions & InInitOptions,TSharedRef<FSceneViewFamilyContext> InViewFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 142–166

```
145 Объявляет — FSceneView* View = new FSceneView(InInitOptions);
146 Вызывает InViewFamily->Views.Add(View)
148 Вызывает View->StartFinalPostprocessSettings(InInitOptions.ViewLocation)
149 Вызывает ApplyCameraManagerPostProcessBlends(View, InCameraInfo.ViewInfo, InCameraInfo.bUseCameraManagerPostProcess)
153 Обновляет View->FinalPostProcessSettings.DepthOfFieldSensorWidth операцией *= с InCameraInfo.DoFSensorScale
155 Записывает в View->LensPrincipalPointOffsetScale значение CalculatePrinciplePointOffsetForTiling(InCameraInfo.TilingParams)
156 Вызывает View->EndFinalPostprocessSettings(InInitOptions)
158 Вызывает UE::MovieRenderPipeline::UpdateSceneViewForShowFlags(View)
160 Цикл — for (int ViewExt = 0; ViewExt < InViewFamily->ViewExtensions.Num(); ViewExt++)
162   Вызывает InViewFamily->ViewExtensions[ViewExt]->SetupView(*InViewFamily, *View)
165 Возвращает View
```

<a id="sym-514664"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderTargetInitParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 168 · function

```
DefaultRenderer::FRenderTargetInitParams UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetRenderTargetInitParams(const FMovieGraphTimeStepData & InTimeData,const FIntPoint & InResolution)
```

AST · строки 168–181

```
170 Объявляет — DefaultRenderer::FRenderTargetInitParams InitParams;
172 Записывает в InitParams.Size значение InResolution
177 Записывает в InitParams.TargetGamma значение UTextureRenderTarget::GetDefaultDisplayGamma()
178 Записывает в InitParams.PixelFormat значение PF_FloatRGBA
180 Возвращает InitParams
```

<a id="sym-514665"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyCameraManagerPostProcessBlends

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 183 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyCameraManagerPostProcessBlends(FSceneView * InView,const FMinimalViewInfo & InViewInfo,bool bUseCameraManagerPostProcess) const
```

AST · строки 183–228

```
185 Вызывает check(InView)
187 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
188 Если (!GraphRenderer)
190   Завершает вызов без значения
193 Если (bUseCameraManagerPostProcess)
195   Объявляет — APlayerController* LocalPlayerController = GraphRenderer->GetWorld()->GetFirstPlayerController();
197   Если (LocalPlayerController->PlayerCameraManager)
199     Объявляет — TArray<FPostProcessSettings> const* CameraAnimPPSettings;
200     Объявляет — TArray<float> const* CameraAnimPPBlendWeights;
201     Вызывает LocalPlayerController->PlayerCameraManager->GetCachedPostProcessBlends(CameraAnimPPSettings, CameraAnimPPBlendWeights)
203     Если (LocalPlayerController->PlayerCameraManager->bEnableFading)
205       Записывает в InView->OverlayColor значение LocalPlayerController->PlayerCameraManager->FadeColor
206       Записывает в InView->OverlayColor.A значение FMath::Clamp(LocalPlayerController->PlayerCameraManager->FadeAmount, 0.f, 1.f)
209     Если (LocalPlayerController->PlayerCameraManager->bEnableColorScaling)
211       Объявляет — FVector ColorScale = LocalPlayerController->PlayerCameraManager->ColorScale;
212       Записывает в InView->ColorScale значение FLinearColor(ColorScale.X, ColorScale.Y, ColorScale.Z)
215     Объявляет — FMinimalViewInfo ViewInfo = LocalPlayerController->PlayerCameraManager->GetCameraCacheView();
216     Цикл — for (int32 PPIdx = 0; PPIdx < CameraAnimPPBlendWeights->Num(); ++PPIdx)
218       Вызывает InView->OverridePostProcessSettings((*CameraAnimPPSettings)[PPIdx], (*CameraAnimPPBlendWeights)[PPIdx])
221     Вызывает InView->OverridePostProcessSettings(ViewInfo.PostProcessSettings, ViewInfo.PostProcessBlendWeight)
224 Иначе
226   Вызывает UE::MoviePipeline::DoPostProcessBlend(InViewInfo.Location, GraphRenderer->GetWorld(), InViewInfo, InView)
```

<a id="sym-514666"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 230 · function

```
TSharedRef<FSceneViewFamilyContext> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CreateSceneViewFamily(const FViewFamilyInitData & InInitData) const
```

AST · строки 230–303

```
232 Объявляет — EViewModeIndex ViewModeIndex = InInitData.ViewModeIndex;
233 Объявляет — FEngineShowFlags ShowFlags = InInitData.ShowFlags;
236 Объявляет — bool bIsViewportLook = false;
237 Объявляет — TOptional<FExposureSettings> ExposureSettings;
238 Ветка препроцессора — #if WITH_EDITOR
239   Если (InInitData.TimeData.EvaluatedConfig)
241     Объявляет — constexpr bool bIncludeCDOs = false;
242     Объявляет — constexpr bool bExactMatch = true;
243     Если (const UMovieGraphApplyViewportLookNode* ViewportLookNode = InInitData.TimeData.EvaluatedConfig->GetSettingForBranch<UMovieGraphApplyViewportLookNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch))
245       Объявляет — EViewModeIndex ViewportViewModeIndex;
246       Объявляет — FEngineShowFlags ViewportShowFlags(ESFIM_Editor);
247       Записывает в bIsViewportLook значение true
249       Если (ViewportLookNode->GetViewportInfo(ViewportShowFlags, ViewportViewModeIndex))
251         Если (ViewportLookNode->bOverride_bViewMode && ViewportLookNode->bViewMode)
253           Записывает в ViewModeIndex значение ViewportViewModeIndex
256         Если (ViewportLookNode->bOverride_bShowFlags && ViewportLookNode->bShowFlags)
258           Записывает в ShowFlags значение ViewportShowFlags
262       Если (const FLevelEditorViewportClient* ViewportClient = UMovieGraphApplyViewportLookNode::GetViewportClient())
264         Записывает в ExposureSettings значение ViewportClient->ExposureSettings
270 Объявляет — const bool bIsPerspective = InInitData.ProjectionMode == ECameraProjectionMode::Type::Perspective;
274 Вызывает ApplyViewMode(/*In*/ ViewModeIndex, bIsPerspective, /*InOut*/ShowFlags)
277 Вызывает EngineShowFlagOverride(bIsViewportLook ? ESFIM_Editor : ESFIM_Game, ViewModeIndex, ShowFlags, false)
279 Объявляет — TSharedRef<FSceneViewFamilyContext> OutViewFamily = MakeShared<FSceneViewFamilyContext>(FSceneViewFamily::ConstructionValues( InInitData.RenderTarget, InInitData.World->Scene, ShowFlags) .SetTime(FGameTime::CreateUndilated(InInitData.TimeData.WorldSeconds, InInitData.TimeData.FrameDeltaTime)) .SetRealtimeUpdate(true));
286 Если (ExposureSettings.IsSet())
288   Записывает в OutViewFamily->ExposureSettings значение ExposureSettings.GetValue()
292 Вызывает OutViewFamily->ViewExtensions.Append(GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(InInitData.World->Scene)))
294 Перебор — for (FSceneViewExtensionRef& ViewExt : OutViewFamily->ViewExtensions)
296   Вызывает ViewExt->SetupViewFamily(*OutViewFamily)
300 Записывает в OutViewFamily->bIsMainViewFamily значение true
302 Возвращает OutViewFamily
```

<a id="sym-514667"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 305 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToViewFamily(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData) const
```

AST · строки 305–347

```
308 Записывает в InOutFamily->SceneCaptureSource значение InInitData.SceneCaptureSource
309 Записывает в InOutFamily->bWorldIsPaused значение InInitData.bWorldIsPaused
310 Записывает в InOutFamily->bOverrideVirtualTextureThrottle значение true
315 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
316 Если (GraphRenderer)
318   Если (!GraphRenderer->GetHasRenderedFirstViewThisFrame())
321     Вызывает GraphRenderer->SetHasRenderedFirstViewThisFrame(true)
323     Записывает в InOutFamily->bIsFirstViewInMultipleViewFamily значение true
324     Записывает в InOutFamily->bAdditionalViewFamily значение false
326   Иначе
328     Записывает в InOutFamily->bIsFirstViewInMultipleViewFamily значение false
329     Записывает в InOutFamily->bAdditionalViewFamily значение true
334 Если (FMath::IsNearlyZero(InInitData.TimeData.MotionBlurFraction))
336   Вызывает InOutFamily->EngineShowFlags.SetMotionBlur(false)
343 Если (InOutFamily->GetScreenPercentageInterface() == nullptr)
345   Вызывает InOutFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(*InOutFamily, FLegacyScreenPercentageDriver::GetCVarResolutionFraction()))
```

<a id="sym-514668"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 349 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 349–424

```
353 Объявляет — FSceneView* View = const_cast<FSceneView*>(InOutFamily->Views[0]);
354 Записывает в View->OverrideFrameIndexValue значение InInitData.FrameIndex
355 Записывает в View->OverrideOutputFrameIndexValue значение InInitData.TimeData.OutputFrameNumber
359 Записывает в View->bCameraCut значение InInitData.bIsCameraCut
360 Записывает в View->AntiAliasingMethod значение InInitData.AntiAliasingMethod
361 Записывает в View->bIsOfflineRender значение true
367 Записывает в View->FinalPostProcessSettings.MotionBlurTargetFPS значение FMath::RoundToInt(InInitData.TimeData.FrameRate.AsDecimal() / FMath::Max(SMALL_NUMBER, InInitData.TimeData.WorldTimeDilation))
368 Записывает в View->FinalPostProcessSettings.MotionBlurAmount значение InInitData.TimeData.MotionBlurFraction
369 Записывает в View->FinalPostProcessSettings.MotionBlurMax значение 100.f
370 Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurAmount значение true
371 Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurTargetFPS значение true
372 Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurMax значение true
378 Объявляет — const bool bAutoExposureAllowed = true;
381 Если (!bAutoExposureAllowed && (View->FinalPostProcessSettings.AutoExposureMethod != EAutoExposureMethod::AEM_Manual))
384   Объявляет — const URendererSettings* RenderSettings = GetDefault<URendererSettings>();
385   Если (RenderSettings->bDefaultFeatureAutoExposure != false)
387     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Camera Auto Exposure Method not supported by one or more render passes. Change the Auto Exposure Method to Manual!")
388     Записывает в View->FinalPostProcessSettings.AutoExposureMethod значение EAutoExposureMethod::AEM_Manual
394 Объявляет — bool bMethodWasUnsupported = false;
395 Если (View->AntiAliasingMethod == AAM_TemporalAA && !SupportsGen4TAA(View->GetShaderPlatform()))
397   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "TAA was requested but this hardware does not support it.")
398   Записывает в bMethodWasUnsupported значение true
400 Иначе
400   Если (View->AntiAliasingMethod == AAM_TSR && !SupportsTSR(View->GetShaderPlatform()))
402     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "TSR was requested but this hardware does not support it.")
403     Записывает в bMethodWasUnsupported значение true
406 Если (bMethodWasUnsupported)
408   Записывает в View->AntiAliasingMethod значение AAM_None
416 Объявляет — bool bApplyProjectionJitter = !InOutFamily->EngineShowFlags.PathTracing && !IsTemporalAccumulationBasedMethod(View->AntiAliasingMethod);
419 Если (bApplyProjectionJitter)
421   Вызывает View->ViewMatrices.HackAddTemporalAAProjectionJitter(InCameraInfo.ProjectionMatrixJitterAmount)
```

<a id="sym-514669"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculateProjectionMatrix

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 426 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculateProjectionMatrix(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,FSceneViewProjectionData & InOutProjectionData,const FIntPoint InBackbufferResolution,const FIntPoint InAccumulatorResolution) const
```

AST · строки 426–487

```
429 Объявляет — float ViewRectWidth = InBackbufferResolution.X;
430 Объявляет — float ViewRectHeight = InBackbufferResolution.Y;
431 Объявляет — FIntRect ViewRect = FIntRect(FIntPoint(0, 0), InBackbufferResolution);
433 Объявляет — const float DestAspectRatio = ViewRectWidth / ViewRectHeight;
434 Объявляет — const float CameraAspectRatio = InOutCameraInfo.bAllowCameraAspectRatio ? InOutCameraInfo.ViewInfo.AspectRatio : DestAspectRatio;
436 Объявляет — const int TotalTileCount = InOutCameraInfo.TilingParams.TileCount.X * InOutCameraInfo.TilingParams.TileCount.Y;
441 Объявляет — TEnumAsByte<EAspectRatioAxisConstraint> AspectRatioAxisConstraint = InOutCameraInfo.ViewInfo.AspectRatioAxisConstraint.Get(EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV);
442 Если (TotalTileCount > 1 && InOutCameraInfo.ViewInfo.bConstrainAspectRatio)
444   Если (CameraAspectRatio < DestAspectRatio)
446     Записывает в AspectRatioAxisConstraint значение EAspectRatioAxisConstraint::AspectRatio_MaintainYFOV
447     Обновляет InOutCameraInfo.ViewInfo.OrthoWidth операцией *= с (DestAspectRatio / CameraAspectRatio)
459     Объявляет — const double Ratio = CameraAspectRatio / DestAspectRatio;
460     Обновляет InOutCameraInfo.ViewInfo.OffCenterProjectionOffset.X операцией *= с Ratio
462   Иначе
462     Если (CameraAspectRatio > DestAspectRatio)
465       Записывает в AspectRatioAxisConstraint значение EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV
468       Объявляет — const double Ratio = DestAspectRatio / CameraAspectRatio;
469       Обновляет InOutCameraInfo.ViewInfo.OffCenterProjectionOffset.Y операцией *= с Ratio
471   Записывает в InOutCameraInfo.ViewInfo.bConstrainAspectRatio значение false
474 Объявляет — FIntRect ViewExtents = FViewport::CalculateViewExtents(InOutCameraInfo.ViewInfo.AspectRatio, DestAspectRatio, ViewRect, InAccumulatorResolution);
480 Вызывает FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle(InOutCameraInfo.ViewInfo, AspectRatioAxisConstraint, ViewExtents, InOutProjectionData)
483 Если (const TSharedPtr<const FMovieGraphRenderCameraSource> CameraSource = GetRenderCameraSource())
485   Вызывает CameraSource->SetupCameraViewProjectionData(GetRenderCameraIndex(), InOutProjectionData)
```

<a id="sym-514670"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculatePrinciplePointOffsetForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 489 · function

```
FVector4f UE::MovieGraph::Rendering::FMovieGraphImagePassBase::CalculatePrinciplePointOffsetForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams) const
```

AST · строки 489–514

```
493 Объявляет — FVector2f TilePrincipalPointOffset;
495 Записывает в TilePrincipalPointOffset.X значение (float(InTilingParams.TileIndexes.X) + 0.5f - (0.5f * float(InTilingParams.TileCount.X))) * 2.0f
496 Записывает в TilePrincipalPointOffset.Y значение (float(InTilingParams.TileIndexes.Y) + 0.5f - (0.5f * float(InTilingParams.TileCount.Y))) * 2.0f
499 Объявляет — FVector2D OverlapScale;
500 Записывает в OverlapScale.X значение (1.0f + float(2 * InTilingParams.OverlapPad.X) / float(InTilingParams.TileSize.X))
501 Записывает в OverlapScale.Y значение (1.0f + float(2 * InTilingParams.OverlapPad.Y) / float(InTilingParams.TileSize.Y))
503 Обновляет TilePrincipalPointOffset.X операцией /= с OverlapScale.X
504 Обновляет TilePrincipalPointOffset.Y операцией /= с OverlapScale.Y
506 Объявляет — FVector2D TilePrincipalPointScale;
507 Записывает в TilePrincipalPointScale.X значение OverlapScale.X / float(InTilingParams.TileCount.X)
508 Записывает в TilePrincipalPointScale.Y значение OverlapScale.Y / float(InTilingParams.TileCount.Y)
510 Обновляет TilePrincipalPointOffset.X операцией *= с TilePrincipalPointScale.X
511 Обновляет TilePrincipalPointOffset.Y операцией *= с TilePrincipalPointScale.Y
513 Возвращает FVector4f(TilePrincipalPointOffset.X, -TilePrincipalPointOffset.Y, TilePrincipalPointScale.X, TilePrincipalPointScale.Y)
```

<a id="sym-514671"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ModifyProjectionMatrixForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 516 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

AST · строки 516–555

```
518 Объявляет — float PadRatioX = 1.0f;
519 Объявляет — float PadRatioY = 1.0f;
521 Если (InTilingParams.OverlapPad.X > 0 && InTilingParams.OverlapPad.Y > 0)
523   Записывает в PadRatioX значение float(InTilingParams.OverlapPad.X * 2 + InTilingParams.TileSize.X) / float(InTilingParams.TileSize.X)
524   Записывает в PadRatioY значение float(InTilingParams.OverlapPad.Y * 2 + InTilingParams.TileSize.Y) / float(InTilingParams.TileSize.Y)
527 Объявляет — float ScaleX = PadRatioX / float(InTilingParams.TileCount.X);
528 Объявляет — float ScaleY = PadRatioY / float(InTilingParams.TileCount.Y);
530 Обновляет InOutProjectionMatrix.M[0][0] операцией /= с ScaleX
531 Обновляет InOutProjectionMatrix.M[1][1] операцией /= с ScaleY
532 Записывает в OutDoFSensorScale значение ScaleX
535 Объявляет — float OffsetX = -((float(InTilingParams.TileIndexes.X) + 0.5f - float(InTilingParams.TileCount.X) / 2.0f) * 2.0f);
536 Объявляет — float OffsetY = ((float(InTilingParams.TileIndexes.Y) + 0.5f - float(InTilingParams.TileCount.Y) / 2.0f) * 2.0f);
538 Если (bInOrthographic)
541   Обновляет InOutProjectionMatrix.M[3][0] операцией /= с ScaleX
542   Обновляет InOutProjectionMatrix.M[3][1] операцией /= с ScaleY
543   Обновляет InOutProjectionMatrix.M[3][0] операцией += с OffsetX / PadRatioX
544   Обновляет InOutProjectionMatrix.M[3][1] операцией += с OffsetY / PadRatioY
546 Иначе
549   Обновляет InOutProjectionMatrix.M[2][0] операцией /= с ScaleX
550   Обновляет InOutProjectionMatrix.M[2][1] операцией /= с ScaleY
552   Обновляет InOutProjectionMatrix.M[2][0] операцией += с OffsetX / PadRatioX
553   Обновляет InOutProjectionMatrix.M[2][1] операцией += с OffsetY / PadRatioY
```

<a id="sym-514672"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 558 · function

```
void UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 558–625

```
566 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
567 Если (!GraphRenderer)
569   Завершает вызов без значения
572 Объявляет — FMoviePipelineSurfaceQueuePtr LocalSurfaceQueue = GraphRenderer->GetOrCreateSurfaceQueue(InRenderTargetInitParams);
573 Вызывает LocalSurfaceQueue->BlockUntilAnyAvailable()
575 Объявляет — TSharedRef<FMovieGraphRenderDataAccumulationArgs> AccumulationArgs = StaticCastSharedRef<FMovieGraphRenderDataAccumulationArgs>(GetOrCreateAccumulator(GraphRenderer, InSampleState));
579 Объявляет — TSharedRef<UE::MovieGraph::FMovieGraphSampleState> SampleStateCopy = InSampleState.Copy();
581 Объявляет — auto OnSurfaceReadbackFinished = [this, SampleStateCopy, AccumulationArgs](TUniquePtr<FImagePixelData>&& InPixelData) { FAccumulatorSampleFunc AccumulateFunction = GetAccumulateSampleFunction(); const UE::Tasks::TTask<void> Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [PixelData = MoveTemp(InPixelData), SampleStateCopy, AccumulationArgs, AccumulateFunction]() mutable { // Enqueue a encode for this frame onto our worker thread. AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs); // We have to defer clearing the accumulator until after sample accumulation has finished if (SampleStateCopy->bFetchFromAccumulator) { // Final sample has now been executed, free the accumulator for reuse. AccumulationArgs->AccumulatorInstance->SetIsActive(false); } }, AccumulationArgs->AccumulatorInstance->TaskPrereq); // Make the next accumulation task that uses this accumulator use the task we just created as a pre-req. AccumulationArgs->AccumulatorInstance->TaskPrereq = Task; // Because we're run on a separate thread, we need to check validity differently. The standard
		// TWeakObjectPtr will report non-valid during GC (even if the object it's pointing to isn't being
		// GC'd). const bool bEvenIfPendingKill = false; const bool bThreadsafeTest = true; const bool bValid = this->WeakGraphRenderer.IsValid(bEvenIfPendingKill, bThreadsafeTest); if (ensureMsgf(bValid, TEXT("Renderer was garbage collected while outstanding tasks existed, outstanding tasks were not flushed properly during shutdown!"))) { // The regular Get() will fail during GC so we use the above check to see if it's valid // before ignoring it and directly getting the object. this->WeakGraphRenderer.GetEvenIfUnreachable()->AddOutstandingRenderTask_AnyThread(Task); } };
615 Объявляет — FRenderTarget* RenderTarget = InCanvas.GetRenderTarget();
617 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetResolveCommand)( [LocalSurfaceQueue, OnSurfaceReadbackFinished, RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // The legacy surface reader takes the payload just so it can shuffle it into our callback, but we can just include the data // directly in the callback, so this is just a dummy payload. TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>(); LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(OnSurfaceReadbackFinished)); })
```

<a id="sym-514673"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 582 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480102(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 582–613

```
581 Захват лямбды — [this, SampleStateCopy, AccumulationArgs]
583 Объявляет — FAccumulatorSampleFunc AccumulateFunction = GetAccumulateSampleFunction();
585 Объявляет — const UE::Tasks::TTask<void> Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [PixelData = MoveTemp(InPixelData), SampleStateCopy, AccumulationArgs, AccumulateFunction]() mutable { // Enqueue a encode for this frame onto our worker thread. AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs); // We have to defer clearing the accumulator until after sample accumulation has finished if (SampleStateCopy->bFetchFromAccumulator) { // Final sample has now been executed, free the accumulator for reuse. AccumulationArgs->AccumulatorInstance->SetIsActive(false); } }, AccumulationArgs->AccumulatorInstance->TaskPrereq);
599 Записывает в AccumulationArgs->AccumulatorInstance->TaskPrereq значение Task
604 Объявляет — const bool bEvenIfPendingKill = false;
605 Объявляет — const bool bThreadsafeTest = true;
606 Объявляет — const bool bValid = this->WeakGraphRenderer.IsValid(bEvenIfPendingKill, bThreadsafeTest);
607 Если (ensureMsgf(bValid, TEXT("Renderer was garbage collected while outstanding tasks existed, outstanding tasks were not flushed properly during shutdown!")))
611   Вызывает this->WeakGraphRenderer.GetEvenIfUnreachable()->AddOutstandingRenderTask_AnyThread(Task)
```

<a id="sym-514674"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480102::__anon675c88480202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 586 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480102::__anon675c88480202()
```

Лямбда AST · строки 586–596

```
585 Захват лямбды — [PixelData = MoveTemp(InPixelData), SampleStateCopy, AccumulationArgs, AccumulateFunction]
588 Вызывает AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs)
591 Если (SampleStateCopy->bFetchFromAccumulator)
594   Вызывает AccumulationArgs->AccumulatorInstance->SetIsActive(false)
```

<a id="sym-514675"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 619 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::PostRendererSubmission::__anon675c88480302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 619–624

```
618 Захват лямбды — [LocalSurfaceQueue, OnSurfaceReadbackFinished, RenderTarget]
622 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
623 Вызывает LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(OnSurfaceReadbackFinished))
```

<a id="sym-514676"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 627 · function

```
TFunction<void (TUniquePtr<FImagePixelData> &&)> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint(const FMovieGraphSampleState & InSampleState,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 627–709

```
634 Объявляет — TObjectPtr<UMovieGraphDefaultRenderer> GraphRenderer = GetRenderer().Get();
635 Если (!GraphRenderer)
637   Возвращает nullptr
641 Объявляет — TSharedRef<FMovieGraphRenderDataAccumulationArgs> AccumulationArgs = StaticCastSharedRef<FMovieGraphRenderDataAccumulationArgs>(GetOrCreateAccumulator(GraphRenderer, InSampleState));
643 Объявляет — TSharedRef<FMovieGraphSampleState> SampleStateCopy = InSampleState.Copy();
647 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
648 Объявляет — auto Callback = [this, SampleStateCopy, FramePayload, AccumulationArgs](TUniquePtr<FImagePixelData>&& InPixelData) { // Transfer the framePayload to the returned data TUniquePtr<FImagePixelData> PixelDataWithPayload = nullptr; switch (InPixelData->GetType()) { case EImagePixelType::Color: { TImagePixelData<FColor>* SourceData = static_cast<TImagePixelData<FColor>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } case EImagePixelType::Float16: { TImagePixelData<FFloat16Color>* SourceData = static_cast<TImagePixelData<FFloat16Color>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FFloat16Color>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } case EImagePixelType::Float32: { TImagePixelData<FLinearColor>* SourceData = static_cast<TImagePixelData<FLinearColor>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FLinearColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } default: checkNoEntry(); } FAccumulatorSampleFunc AccumulateFunction = GetAccumulateSampleFunction(); UE::Tasks::TTask<void> Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [PixelData = MoveTemp(PixelDataWithPayload), SampleStateCopy, AccumulationArgs, AccumulateFunction]() mutable { // Enqueue a encode for this frame onto our worker thread. AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs); // We have to defer clearing the accumulator until after sample accumulation has finished if (SampleStateCopy->bFetchFromAccumulator) { // Final sample has now been executed, free the accumulator for reuse. AccumulationArgs->AccumulatorInstance->SetIsActive(false); } }, AccumulationArgs->AccumulatorInstance->TaskPrereq); // Make the next accumulation task that uses this accumulator use the task we just created as a pre-req. AccumulationArgs->AccumulatorInstance->TaskPrereq = Task; // Because we're run on a separate thread, we need to check validity differently. The standard
		// TWeakObjectPtr will report non-valid during GC (even if the object it's pointing to isn't being
		// GC'd). constexpr bool bEvenIfPendingKill = false; constexpr bool bThreadsafeTest = true; const bool bValid = this->WeakGraphRenderer.IsValid(bEvenIfPendingKill, bThreadsafeTest); if (ensureMsgf(bValid, TEXT("Renderer was garbage collected while outstanding PPM tasks existed, outstanding tasks were not flushed properly during shutdown!"))) { // The regular Get() will fail during GC so we use the above check to see if it's valid // before ignoring it and directly getting the object. this->WeakGraphRenderer.GetEvenIfUnreachable()->AddOutstandingRenderTask_AnyThread(Task); } };
708 Возвращает Callback
```

<a id="sym-514677"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint::__anon675c88480402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 649 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint::__anon675c88480402(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 649–706

```
648 Захват лямбды — [this, SampleStateCopy, FramePayload, AccumulationArgs]
651 Объявляет — TUniquePtr<FImagePixelData> PixelDataWithPayload = nullptr;
652 Выбор ветви — switch (InPixelData->GetType())
654   Ветка EImagePixelType::Color
656     Объявляет — TImagePixelData<FColor>* SourceData = static_cast<TImagePixelData<FColor>*>(InPixelData.Get());
657     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
658     Выходит из ближайшего цикла или switch — break;
660   Ветка EImagePixelType::Float16
662     Объявляет — TImagePixelData<FFloat16Color>* SourceData = static_cast<TImagePixelData<FFloat16Color>*>(InPixelData.Get());
663     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FFloat16Color>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
664     Выходит из ближайшего цикла или switch — break;
666   Ветка EImagePixelType::Float32
668     Объявляет — TImagePixelData<FLinearColor>* SourceData = static_cast<TImagePixelData<FLinearColor>*>(InPixelData.Get());
669     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FLinearColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
670     Выходит из ближайшего цикла или switch — break;
672   Ветка default
673     Вызывает checkNoEntry()
676 Объявляет — FAccumulatorSampleFunc AccumulateFunction = GetAccumulateSampleFunction();
678 Объявляет — UE::Tasks::TTask<void> Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [PixelData = MoveTemp(PixelDataWithPayload), SampleStateCopy, AccumulationArgs, AccumulateFunction]() mutable { // Enqueue a encode for this frame onto our worker thread. AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs); // We have to defer clearing the accumulator until after sample accumulation has finished if (SampleStateCopy->bFetchFromAccumulator) { // Final sample has now been executed, free the accumulator for reuse. AccumulationArgs->AccumulatorInstance->SetIsActive(false); } }, AccumulationArgs->AccumulatorInstance->TaskPrereq);
692 Записывает в AccumulationArgs->AccumulatorInstance->TaskPrereq значение Task
697 Объявляет — constexpr bool bEvenIfPendingKill = false;
698 Объявляет — constexpr bool bThreadsafeTest = true;
699 Объявляет — const bool bValid = this->WeakGraphRenderer.IsValid(bEvenIfPendingKill, bThreadsafeTest);
700 Если (ensureMsgf(bValid, TEXT("Renderer was garbage collected while outstanding PPM tasks existed, outstanding tasks were not flushed properly during shutdown!")))
704   Вызывает this->WeakGraphRenderer.GetEvenIfUnreachable()->AddOutstandingRenderTask_AnyThread(Task)
```

<a id="sym-514678"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint::__anon675c88480402::__anon675c88480502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 679 · function

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::MakeForwardingEndpoint::__anon675c88480402::__anon675c88480502()
```

Лямбда AST · строки 679–689

```
678 Захват лямбды — [PixelData = MoveTemp(PixelDataWithPayload), SampleStateCopy, AccumulationArgs, AccumulateFunction]
681 Вызывает AccumulateFunction(MoveTemp(PixelData), SampleStateCopy, AccumulationArgs)
684 Если (SampleStateCopy->bFetchFromAccumulator)
687   Вызывает AccumulationArgs->AccumulatorInstance->SetIsActive(false)
```

<a id="sym-514679"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetOrCreateAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 711 · function

```
TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetOrCreateAccumulator(const TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const FMovieGraphSampleState & InSampleState) const
```

AST · строки 711–722

```
713 Объявляет — const FMoviePipelineAccumulatorPoolPtr SampleAccumulatorPool = InGraphRenderer->GetOrCreateAccumulatorPool<FImageOverlappedAccumulator>();
714 Объявляет — const DefaultRenderer::FSurfaceAccumulatorPool::FInstancePtr AccumulatorInstance = SampleAccumulatorPool->GetAccumulatorInstance_GameThread<FImageOverlappedAccumulator>(InSampleState.TraversalContext.Time.OutputFrameNumber, InSampleState.TraversalContext.RenderDataIdentifier);
716 Объявляет — TSharedRef<FMovieGraphRenderDataAccumulationArgs> AccumulationArgs = MakeShared<FMovieGraphRenderDataAccumulationArgs>();
717 Записывает в AccumulationArgs->OutputMerger значение InGraphRenderer->GetOwningGraph()->GetOutputMerger()
718 Записывает в AccumulationArgs->ImageAccumulator значение StaticCastSharedPtr<FImageOverlappedAccumulator>(AccumulatorInstance->Accumulator)
719 Записывает в AccumulationArgs->AccumulatorInstance значение SampleAccumulatorPool->GetAccumulatorInstance_GameThread<FImageOverlappedAccumulator>(InSampleState.TraversalContext.Time.OutputFrameNumber, InSampleState.TraversalContext.RenderDataIdentifier)
721 Возвращает AccumulationArgs
```

<a id="sym-514680"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetAccumulateSampleFunction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 724 · function

```
FMovieGraphImagePassBase::FAccumulatorSampleFunc UE::MovieGraph::Rendering::FMovieGraphImagePassBase::GetAccumulateSampleFunction() const
```

AST · строки 724–727

```
726 Возвращает AccumulateSample_TaskThread
```

<a id="sym-514681"></a>

## UE::MovieGraph::Rendering::AccumulateSample_TaskThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphImagePassBase.cpp, строка 729 · function

```
void UE::MovieGraph::Rendering::AccumulateSample_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const TSharedRef<::UE::MovieGraph::FMovieGraphSampleState> InSampleState,const TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> InAccumulatorArgs)
```

AST · строки 729–939

```
731 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline_AccumulateSample)
733 Объявляет — TUniquePtr<FImagePixelData> SamplePixelData = MoveTemp(InPixelData);
737 Объявляет — TSharedPtr<FMovieGraphSampleState> SampleStatePayload = InSampleState->Copy();
738 Вызывает SamplePixelData->SetPayload(StaticCastSharedPtr<IImagePixelDataPayload>(SampleStatePayload))
740 Объявляет — const TSharedRef<FMovieGraphRenderDataAccumulationArgs, ESPMode::ThreadSafe> AccumulatorArgs = StaticCastSharedRef<FMovieGraphRenderDataAccumulationArgs>(InAccumulatorArgs);
742 Объявляет — const TSharedPtr<IMovieGraphOutputMerger, ESPMode::ThreadSafe> OutputMergerPin = AccumulatorArgs->OutputMerger.Pin();
743 Если (!OutputMergerPin.IsValid())
745   Завершает вызов без значения
748 Объявляет — const bool bIsWellFormed = SamplePixelData->IsDataWellFormed();
749 Вызывает check(bIsWellFormed)
751 Если (SampleStatePayload->bWriteSampleToDisk)
755   Объявляет — TUniquePtr<FImagePixelData> SampleData = SamplePixelData->CopyImageData();
756   Вызывает OutputMergerPin->OnSingleSampleDataAvailable_AnyThread(MoveTemp(SampleData))
761 Если (!SampleStatePayload->bRequiresAccumulator)
766   Если (SampleStatePayload->bForceOpaqueAlpha)
768     Вызывает SamplePixelData->SetAlphaOpaque()
771   Вызывает OutputMergerPin->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(SamplePixelData))
772   Завершает вызов без значения
775 Объявляет — const TSharedPtr<FImageOverlappedAccumulator> AccumulatorPin = StaticCastWeakPtr<FImageOverlappedAccumulator>(AccumulatorArgs->ImageAccumulator).Pin();
776 Если (AccumulatorPin->NumChannels == 0)
778   Вызывает LLM_SCOPE_BYNAME(TEXT("MoviePipeline/ImageAccumulatorInitMemory"))
783   Объявляет — const int32 ChannelCount = SampleStatePayload->bForceOpaqueAlpha ? 3 : 4;
785   Вызывает AccumulatorPin->InitMemory(SampleStatePayload->AccumulatorResolution, ChannelCount)
786   Вызывает AccumulatorPin->ZeroPlanes()
787   Записывает в AccumulatorPin->AccumulationGamma значение 1.f
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline_AccumulatePixelData)
800 Объявляет — FIntPoint RawSize = SamplePixelData->GetSize();
801 Объявляет — const bool bCorrectSize = RawSize == SampleStatePayload->BackbufferResolution;
803 Если (!bCorrectSize)
805   Объявляет — const double ResizeConvertBeginTime = FPlatformTime::Seconds();
808   Объявляет — TArray64<FLinearColor> FullSizeData;
809   Вызывает FullSizeData.AddUninitialized(RawSize.X * RawSize.Y)
811   Если (SamplePixelData->GetType() == EImagePixelType::Float32)
813     Объявляет — const void* RawDataPtr = nullptr;
814     Объявляет — int64 RawDataSize;
816     Если (SamplePixelData->GetRawData(RawDataPtr, RawDataSize) == true)
818       Вызывает FMemory::Memcpy(FullSizeData.GetData(), RawDataPtr, RawDataSize)
820     Иначе
822       Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
823       Завершает вызов без значения
826   Иначе
826     Если (SamplePixelData->GetType() == EImagePixelType::Float16)
828       Объявляет — const void* RawDataPtr = nullptr;
829       Объявляет — int64 RawDataSize;
831       Если (SamplePixelData->GetRawData(RawDataPtr, RawDataSize) == true)
833         Объявляет — const FFloat16Color* DataAsColor = reinterpret_cast<const FFloat16Color*>(RawDataPtr);
834         Цикл — for (int64 Index = 0; Index < RawSize.X * RawSize.Y; Index++)
836           Записывает в FullSizeData[Index] значение FLinearColor(DataAsColor[Index])
839       Иначе
841         Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
842         Завершает вызов без значения
846     Иначе
848       Вызывает check(0)
850   Объявляет — const double ResizeConvertEndTime = FPlatformTime::Seconds();
853   Объявляет — FIntPoint TargetSize = SampleStatePayload->BackbufferResolution;
855   Объявляет — TArray64<FLinearColor> NewPixelData;
856   Вызывает NewPixelData.SetNumUninitialized(TargetSize.X * TargetSize.Y)
858   Вызывает FImageUtils::ImageResize(RawSize.X, RawSize.Y, MakeArrayView<FLinearColor>(FullSizeData.GetData(), FullSizeData.Num()), TargetSize.X, TargetSize.Y, MakeArrayView<FLinearColor>(NewPixelData.GetData(), NewPixelData.Num()))
860   Объявляет — const float ElapsedConvertMs = float((ResizeConvertEndTime - ResizeConvertBeginTime) * 1000.0f);
861   Объявляет — const float ElapsedResizeMs = float((FPlatformTime::Seconds() - ResizeConvertEndTime) * 1000.0f);
863   Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Resize Convert Time: %8.2fms Resize Time: %8.2fms", ElapsedConvertMs, ElapsedResizeMs)
865   Записывает в SamplePixelData значение MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(TargetSize.X, TargetSize.Y), MoveTemp(NewPixelData), SampleStatePayload)
868   Записывает в RawSize значение SamplePixelData->GetSize()
871   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "'Additional Post Process Materials' do not support 'Aspect Ratio Constraint' or 'Screen Percentage'. The resulting data has been resized to match which may result in a stretched/squashed image.")
874 Объявляет — const FIntPoint TileSize = SampleStatePayload->UnpaddedTileSize;
875 Объявляет — const FIntPoint OverlappedPad = SampleStatePayload->OverlappedPad;
876 Объявляет — const FIntPoint OverlappedOffset = SampleStatePayload->OverlappedOffset;
877 Объявляет — const FVector2D OverlappedSubpixelShift = SampleStatePayload->OverlappedSubpixelShift;
878 Объявляет — ::MoviePipeline::FTileWeight1D WeightFunctionX;
879 Объявляет — ::MoviePipeline::FTileWeight1D WeightFunctionY;
880 Вызывает WeightFunctionX.InitHelper(OverlappedPad.X, TileSize.X, OverlappedPad.X)
881 Вызывает WeightFunctionY.InitHelper(OverlappedPad.Y, TileSize.Y, OverlappedPad.Y)
883 Вызывает AccumulatorPin->AccumulatePixelData(*SamplePixelData, OverlappedOffset, OverlappedSubpixelShift, WeightFunctionX, WeightFunctionY)
888 Если (SampleStatePayload->bFetchFromAccumulator)
890   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline_FetchAccumulatedPixelData)
891   Объявляет — int32 FullSizeX = AccumulatorPin->PlaneSize.X;
892   Объявляет — int32 FullSizeY = AccumulatorPin->PlaneSize.Y;
896   Если (SamplePixelData->GetType() == EImagePixelType::Float32)
899     Объявляет — TUniquePtr<TImagePixelData<FLinearColor> > FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(FullSizeX, FullSizeY), SampleStatePayload);
900     Вызывает AccumulatorPin->FetchFinalPixelDataLinearColor(FinalPixelData->Pixels)
903     Вызывает OutputMergerPin->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
905   Иначе
905     Если (SamplePixelData->GetType() == EImagePixelType::Float16)
908       Объявляет — TUniquePtr<TImagePixelData<FFloat16Color> > FinalPixelData = MakeUnique<TImagePixelData<FFloat16Color>>(FIntPoint(FullSizeX, FullSizeY), SampleStatePayload);
909       Вызывает AccumulatorPin->FetchFinalPixelDataHalfFloat(FinalPixelData->Pixels)
912       Вызывает OutputMergerPin->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
914     Иначе
914       Если (SamplePixelData->GetType() == EImagePixelType::Color)
917         Объявляет — TUniquePtr<TImagePixelData<FColor>> FinalPixelData = MakeUnique<TImagePixelData<FColor>>(FIntPoint(FullSizeX, FullSizeY), SampleStatePayload);
918         Вызывает AccumulatorPin->FetchFinalPixelDataByte(FinalPixelData->Pixels)
921         Вызывает OutputMergerPin->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
923       Иначе
925         Вызывает check(0)
929   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline_FreeAccumulatedPixelData)
931   Вызывает AccumulatorPin->Reset()
936 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReleaseSampleData)
937 Вызывает SamplePixelData.Reset()
```

<a id="sym-514682"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphPathTracerPass.cpp, строка 9 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 9–22

```
14 Объявляет — const bool bIncludeCDOs = true;
15 Объявляет — UMovieGraphPathTracerRenderPassNode* ParentNode = InConfig->GetSettingForBranch<UMovieGraphPathTracerRenderPassNode>(GetBranchName(), bIncludeCDOs);
16 Если (!ensureMsgf(ParentNode, TEXT("PathTracerPass should not exist without parent node in graph.")))
18   Возвращает nullptr
21 Возвращает ParentNode
```

<a id="sym-514683"></a>

## UE::MovieGraph::Rendering::Private::GetSampleData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphPathTracerPass.cpp, строка 25 · function

```
void UE::MovieGraph::Rendering::Private::GetSampleData(TSharedRef<FSceneViewFamilyContext> InOutFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,int32 & OutSampleCount,int32 & OutSampleIndex)
```

AST · строки 25–41

```
36 Объявляет — const bool bHasTiles = InCameraInfo.TilingParams.TileCount.X * InCameraInfo.TilingParams.TileCount.Y > 1;
37 Объявляет — const bool bAccumulateSpatialSamplesOnly = InOutFamily->EngineShowFlags.MotionBlur || bHasTiles;
39 Записывает в OutSampleCount значение bAccumulateSpatialSamplesOnly ? InCameraInfo.SamplingParams.SpatialSampleCount : InCameraInfo.SamplingParams.TemporalSampleCount * InCameraInfo.SamplingParams.SpatialSampleCount
40 Записывает в OutSampleIndex значение bAccumulateSpatialSamplesOnly ? InCameraInfo.SamplingParams.SpatialSampleIndex : InCameraInfo.SamplingParams.TemporalSampleIndex * InCameraInfo.SamplingParams.SpatialSampleCount + InCameraInfo.SamplingParams.SpatialSampleIndex
```

<a id="sym-514684"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphPathTracerPass.cpp, строка 44 · function

```
bool UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 44–54

```
49 Объявляет — int32 SampleCount, SampleIndex;
50 Вызывает Private::GetSampleData(InFamily, InCameraInfo, SampleCount, SampleIndex)
53 Возвращает !(SampleIndex == SampleCount - 1)
```

<a id="sym-514685"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphPathTracerPass.cpp, строка 56 · function

```
void UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSceneView(TSharedRef<FSceneViewFamilyContext> InOutFamily,const FViewFamilyInitData & InInitData,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 56–106

```
58 Вызывает FMovieGraphImagePassBase::ApplyMovieGraphOverridesToSceneView(InOutFamily, InInitData, InCameraInfo)
61 Объявляет — int32 SampleCount, SampleIndex;
62 Вызывает Private::GetSampleData(InOutFamily, InCameraInfo, SampleCount, SampleIndex)
67 Объявляет — FSceneView* View = const_cast<FSceneView*>(InOutFamily->Views[0]);
68 Записывает в View->FinalPostProcessSettings.bOverride_PathTracingSamplesPerPixel значение true
69 Записывает в View->FinalPostProcessSettings.PathTracingSamplesPerPixel значение SampleCount
73 Объявляет — const bool bHasTiles = InCameraInfo.TilingParams.TileCount.X * InCameraInfo.TilingParams.TileCount.Y > 1;
74 Объявляет — const bool bAccumulateSpatialSamplesOnly = InOutFamily->EngineShowFlags.MotionBlur || bHasTiles;
75 Если (!bAccumulateSpatialSamplesOnly)
77   Записывает в View->FinalPostProcessSettings.bOverride_PathTracingEnableReferenceDOF значение true
78   Записывает в View->FinalPostProcessSettings.PathTracingEnableReferenceDOF значение true
82 Если (const UMovieGraphPathTracerRenderPassNode* PathTracerNode = Cast<UMovieGraphPathTracerRenderPassNode>(GetParentNode(InInitData.TimeData.EvaluatedConfig)))
84   Операция — #define OVERRIDE_COMPONENT(ComponentName) \ if (PathTracerNode->bOverride_bLightingComponents_Include##ComponentName) \ { \ View->FinalPostProcessSettings.bOverride_PathTracingInclude##ComponentName = true; \ View->FinalPostProcessSettings.PathTracingInclude##ComponentName = PathTracerNode->bLightingComponents_Include##ComponentName; \ } \
91   Вызывает OVERRIDE_COMPONENT(Emissive)
92   Вызывает OVERRIDE_COMPONENT(Diffuse)
93   Вызывает OVERRIDE_COMPONENT(IndirectDiffuse)
94   Вызывает OVERRIDE_COMPONENT(Specular)
95   Вызывает OVERRIDE_COMPONENT(IndirectSpecular)
96   Вызывает OVERRIDE_COMPONENT(Volume)
97   Вызывает OVERRIDE_COMPONENT(IndirectVolume)
99   Операция — #undef OVERRIDE_COMPONENT
103 Записывает в View->bForcePathTracerReset значение SampleIndex == 0
105 Записывает в View->PathTracerSeedOffset значение InCameraInfo.SamplingParams.SeedOffset
```

<a id="sym-514686"></a>

## UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/Graph/Renderers/MovieGraphPathTracerPass.cpp, строка 108 · function

```
void UE::MovieGraph::Rendering::FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

AST · строки 108–112

```
111 Записывает в SampleState.OverlappedSubpixelShift значение FVector2D(0.5, 0.5)
```

<a id="sym-514687"></a>

## UE::MovieGraph::UpdateMetadataLayerNamesToMatchExrLayerNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 94 · function

```
void UE::MovieGraph::UpdateMetadataLayerNamesToMatchExrLayerNames(const FMovieGraphRenderDataIdentifier & InIdentifier,const FString & LayerName,TMap<FString,FStringFormatArg> & InOutMetadata,const bool bRemoveOldMetadataKeys=true)
```

AST · строки 94–134

```
103 Объявляет — TMap<FString, FStringFormatArg> NewMetadataNames;
104 Объявляет — TArray<FString> OldMetadataKeys;
106 Объявляет — const FString MetadataPrefixForLayer = UE::MoviePipeline::GetMetadataPrefixPath(InIdentifier);
108 Перебор — for (const TPair<FString, FStringFormatArg>& KVP : InOutMetadata)
110   Если (KVP.Key.StartsWith(MetadataPrefixForLayer))
112     Объявляет — const FString NewMetadataPrefix = FString::Printf(TEXT("unreal/layerData/%s"), LayerName.IsEmpty() ? TEXT("rgba") : *LayerName);
113     Объявляет — const FString OldMetadataPostfix = KVP.Key.RightChop(MetadataPrefixForLayer.Len());
114     Объявляет — const FString NewKey = NewMetadataPrefix + OldMetadataPostfix;
116     Вызывает NewMetadataNames.Add(NewKey, KVP.Value)
118     Если (bRemoveOldMetadataKeys)
121       Вызывает OldMetadataKeys.Add(KVP.Key)
127 Перебор — for (const FString& OldKey : OldMetadataKeys)
129   Вызывает InOutMetadata.Remove(OldKey)
133 Вызывает InOutMetadata.Append(NewMetadataNames)
```

<a id="sym-514688"></a>

## UMovieGraphImageSequenceOutputNode::UMovieGraphImageSequenceOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 137 · function

```
UMovieGraphImageSequenceOutputNode::UMovieGraphImageSequenceOutputNode()
```

AST · строки 137–140

```
139 Записывает в ImageWriteQueue значение &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
```

<a id="sym-514689"></a>

## UMovieGraphImageSequenceOutputNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 142 · function

```
void UMovieGraphImageSequenceOutputNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 142–145

```
144 Записывает в FinalizeFence значение ImageWriteQueue->CreateFence()
```

<a id="sym-514690"></a>

## UMovieGraphImageSequenceOutputNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 147 · function

```
bool UMovieGraphImageSequenceOutputNode::IsFinishedWritingToDiskImpl() const
```

AST · строки 147–151

```
150 Возвращает Super::IsFinishedWritingToDiskImpl() && (!FinalizeFence.IsValid() || FinalizeFence.WaitFor(0))
```

<a id="sym-514691"></a>

## UMovieGraphImageSequenceOutputNode::CreateFileName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 153 · function

```
FString UMovieGraphImageSequenceOutputNode::CreateFileName(UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const UMovieGraphImageSequenceOutputNode * InParentNode,const UMovieGraphPipeline * InPipeline,const TPair<FMovieGraphRenderDataIdentifier,TUniquePtr<FImagePixelData>> & InRenderData,const EImageFormat InImageFormat,FMovieGraphResolveArgs & OutMergedFormatArgs,FString & OutFrameTemplatedFileName) const
```

AST · строки 153–216

```
162 Объявляет — const TCHAR* Extension = TEXT("");
163 Выбор ветви — switch (InImageFormat)
165   Ветка EImageFormat::PNG
165     Записывает в Extension значение TEXT("png")
165     Выходит из ближайшего цикла или switch — break;
166   Ветка EImageFormat::JPEG
166     Записывает в Extension значение TEXT("jpeg")
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EImageFormat::BMP
167     Записывает в Extension значение TEXT("bmp")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EImageFormat::EXR
168     Записывает в Extension значение TEXT("exr")
168     Выходит из ближайшего цикла или switch — break;
171 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InRawFrameData->EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName);
172 Если (!OutputSettingNode)
174   Возвращает FString()
177 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = InRenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
178 Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
180   Возвращает FString()
184 Объявляет — const FString FinalFileNameFormat = !Payload->FilenameFormatOverride.IsEmpty() ? Payload->FilenameFormatOverride : InParentNode->FileNameFormat;
187 Объявляет — FString FileNameFormatString = OutputSettingNode->OutputDirectory.Path / FinalFileNameFormat;
190 Вызывает DisambiguateFilename(FileNameFormatString, InRawFrameData, InParentNode, InRenderData)
193 Объявляет — constexpr bool bIncludeRenderPass = false;
194 Объявляет — constexpr bool bTestFrameNumber = true;
195 Объявляет — constexpr bool bIncludeCameraName = false;
196 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber, bIncludeCameraName)
199 Объявляет — TMap<FString, FString> AdditionalFormatArgs;
200 Вызывает AdditionalFormatArgs.Add(TEXT("ext"), Extension)
202 Объявляет — FMovieGraphFilenameResolveParams Params = FMovieGraphFilenameResolveParams::MakeResolveParams( InRenderData.Key, InPipeline, InRawFrameData->EvaluatedConfig.Get(), Payload->TraversalContext, AdditionalFormatArgs, Payload);
211 Объявляет — const FString ResolvedFileName = UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FileNameFormatString, Params, OutMergedFormatArgs);
213 Записывает в OutFrameTemplatedFileName значение GetFrameTemplatedFileName(Params, FileNameFormatString, OutMergedFormatArgs)
215 Возвращает ResolvedFileName
```

<a id="sym-514692"></a>

## UMovieGraphImageSequenceOutputNode::GetFrameTemplatedFileName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 218 · function

```
FString UMovieGraphImageSequenceOutputNode::GetFrameTemplatedFileName(const FMovieGraphFilenameResolveParams & InParams,const FString & InFileNameFormatString,FMovieGraphResolveArgs & OutMergedFormatArgs) const
```

AST · строки 218–230

```
221 Объявляет — const FString FrameTemplatedFormatString = MoviePipeline::GetFrameTemplatedFilePath(InFileNameFormatString);
226 Объявляет — FMovieGraphFilenameResolveParams ParamsCopy = InParams;
227 Записывает в ParamsCopy.bForceRelativeFrameNumbers значение false
229 Возвращает UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FrameTemplatedFormatString, ParamsCopy, OutMergedFormatArgs)
```

<a id="sym-514693"></a>

## UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 232 · function

```
void UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

AST · строки 232–449

```
238 Вызывает check(InRawFrameData)
240 Объявляет — TArray<TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>> CompositedPasses = GetCompositedPasses(InRawFrameData);
256 Объявляет — TMap<const UMovieGraphFileOutputNode*, TArray<UE::MovieGraph::FMovieGraphSampleState*>> PayloadsToWrite;
257 Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderData : InRawFrameData->ImageOutputData)
259   Вызывает checkf(RenderData.Value.IsValid(), TEXT("Unexpected empty image data: incorrectly moved or its production failed?"))
260   Объявляет — UE::MovieGraph::FMovieGraphSampleState* Payload = RenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
261   Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
263     Переходит к следующей итерации — continue;
267   Если (!Payload->OutputTypeRestrictions.IsEmpty() && !Payload->OutputTypeRestrictions.Contains(FSoftClassPath(GetClass())))
269     Переходит к следующей итерации — continue;
273   Если (CompositedPasses.ContainsByPredicate([&RenderData](const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass) { return CompositedPass.Key == RenderData.Key; }))
278     Переходит к следующей итерации — continue;
282   Если (!InMask.Contains(RenderData.Key))
284     Переходит к следующей итерации — continue;
287   Объявляет — constexpr bool bIncludeCDOs = false;
288   Объявляет — constexpr bool bExactMatch = true;
289   Объявляет — const UMovieGraphImageSequenceOutputNode* ParentNode = Cast<UMovieGraphImageSequenceOutputNode>( InRawFrameData->EvaluatedConfig->GetSettingForBranch(GetClass(), RenderData.Key.RootBranchName, bIncludeCDOs, bExactMatch));
291   Вызывает checkf(ParentNode, TEXT("Image sequence output should not exist without a parent node in the graph."))
293   Вызывает PayloadsToWrite.FindOrAdd(ParentNode).Add(Payload)
297 Вызывает InRawFrameData->NodeInstanceToPayloads.Append(PayloadsToWrite)
300 Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderData : InRawFrameData->ImageOutputData)
302   Объявляет — constexpr bool bIncludeCDOs = false;
303   Объявляет — constexpr bool bExactMatch = true;
304   Объявляет — const UMovieGraphImageSequenceOutputNode* ParentNode = Cast<UMovieGraphImageSequenceOutputNode>( InRawFrameData->EvaluatedConfig->GetSettingForBranch(GetClass(), RenderData.Key.RootBranchName, bIncludeCDOs, bExactMatch));
306   Если (!IsValid(ParentNode))
308     Переходит к следующей итерации — continue;
311   Объявляет — TArray<UE::MovieGraph::FMovieGraphSampleState*>* EligiblePayloads = PayloadsToWrite.Find(ParentNode);
312   Если (!EligiblePayloads)
314     Переходит к следующей итерации — continue;
318   Объявляет — UE::MovieGraph::FMovieGraphSampleState* Payload = RenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
319   Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
321     Переходит к следующей итерации — continue;
324   Если (!EligiblePayloads->Contains(Payload))
326     Переходит к следующей итерации — continue;
329   Объявляет — FMovieGraphResolveArgs FinalResolvedKVPs;
330   Объявляет — FString FrameTemplatedFileName;
331   Объявляет — FString FileName = CreateFileName(InRawFrameData, ParentNode, InPipeline, RenderData, OutputFormat, FinalResolvedKVPs, FrameTemplatedFileName);
332   Если (!ensureMsgf(!FileName.IsEmpty(), TEXT("Unexpected empty file name, skipping frame.")))
334     Переходит к следующей итерации — continue;
337   Объявляет — TUniquePtr<FImageWriteTask> TileImageTask = MakeUnique<FImageWriteTask>();
338   Записывает в TileImageTask->Format значение OutputFormat
339   Записывает в TileImageTask->CompressionQuality значение 100
340   Записывает в TileImageTask->Filename значение FileName
343   Если (GetNumFileOutputNodes(*InRawFrameData->EvaluatedConfig, RenderData.Key.RootBranchName) > 1)
345     Записывает в TileImageTask->PixelData значение RenderData.Value->CopyImageData()
347   Иначе
349     Записывает в TileImageTask->PixelData значение RenderData.Value->MoveImageDataToNew()
353   Объявляет — FIntPoint CompositeOffset = FIntPoint::ZeroValue;
354   Объявляет — const bool bIsCropRectValid = !Payload->CropRectangle.IsEmpty();
355   Объявляет — const bool bCanCropResolution = RenderData.Value->GetSize() == Payload->OverscannedResolution;
356   Если (ShouldCropOverscanImpl() && bIsCropRectValid && bCanCropResolution)
358     Выбор ветви — switch (RenderData.Value->GetType())
360       Ветка EImagePixelType::Color
361         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FColor>(TileImageTask.Get(), Payload->CropRectangle))
362         Выходит из ближайшего цикла или switch — break;
364       Ветка EImagePixelType::Float16
365         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FFloat16Color>(TileImageTask.Get(), Payload->CropRectangle))
366         Выходит из ближайшего цикла или switch — break;
368       Ветка EImagePixelType::Float32
369         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FLinearColor>(TileImageTask.Get(), Payload->CropRectangle))
370         Выходит из ближайшего цикла или switch — break;
373   Иначе
375     Записывает в CompositeOffset значение Payload->CropRectangle.Min
378   Объявляет — bool bQuantizationEncodeSRGB = true;
379   Ветка препроцессора — #if WITH_OCIO
380     Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(Payload, InPipeline, InRawFrameData->EvaluatedConfig.Get(), ParentNode->OCIOConfiguration, ParentNode->OCIOContext, TileImageTask->PixelPreProcessors))
383       Записывает в bQuantizationEncodeSRGB значение false
387   Объявляет — EImagePixelType PixelType = TileImageTask->PixelData->GetType();
389   Если (bQuantizeTo8Bit && TileImageTask->PixelData->GetBitDepth() > 8u)
391     Вызывает TileImageTask->PixelPreProcessors.Emplace(UE::MoviePipeline::FAsyncImageQuantization(TileImageTask.Get(), bQuantizationEncodeSRGB))
392     Записывает в PixelType значение EImagePixelType::Color
396   Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass : CompositedPasses)
399     Если (!Payload->bAllowsCompositing)
401       Переходит к следующей итерации — continue;
405     Если (!CompositedPass.Key.IsBranchAndCameraEqual(RenderData.Key))
407       Переходит к следующей итерации — continue;
410     Объявляет — UE::MovieGraph::FMovieGraphSampleState* CompositePayload = CompositedPass.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
411     Если (!ensureMsgf(CompositePayload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
413       Переходит к следующей итерации — continue;
417     Если (!CompositePayload->OutputTypeRestrictions.IsEmpty() && !CompositePayload->OutputTypeRestrictions.Contains(FSoftClassPath(GetClass())))
419       Переходит к следующей итерации — continue;
423     Выбор ветви — switch (PixelType)
425       Ветка EImagePixelType::Color
426         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositedPass.Value->CopyImageData(), CompositeOffset))
427         Выходит из ближайшего цикла или switch — break;
428       Ветка EImagePixelType::Float16
429         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositedPass.Value->CopyImageData(), CompositeOffset))
430         Выходит из ближайшего цикла или switch — break;
431       Ветка EImagePixelType::Float32
432         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositedPass.Value->CopyImageData(), CompositeOffset))
433         Выходит из ближайшего цикла или switch — break;
437   Объявляет — UE::MovieGraph::FMovieGraphOutputFutureData OutputData;
438   Записывает в OutputData.Shot значение InPipeline->GetActiveShotList()[Payload->TraversalContext.ShotIndex]
439   Записывает в OutputData.FilePath значение FileName
440   Записывает в OutputData.FrameTemplatedFilePath значение FrameTemplatedFileName
441   Записывает в OutputData.DataIdentifier значение RenderData.Key
442   Записывает в OutputData.OriginNodeClass значение GetClass()
443   Записывает в OutputData.RenderLayerIndex значение Payload->RenderLayerIndex
445   Объявляет — TFuture<bool> Future = ImageWriteQueue->Enqueue(MoveTemp(TileImageTask));
447   Вызывает InPipeline->AddOutputFuture(MoveTemp(Future), OutputData)
```

<a id="sym-514694"></a>

## UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl::__anon5f29252c0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 274 · function

```
UMovieGraphImageSequenceOutputNode::OnReceiveImageDataImpl::__anon5f29252c0102(const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [&RenderData]
275 Возвращает CompositedPass.Key == RenderData.Key
```

<a id="sym-514695"></a>

## UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 452 · function

```
TUniquePtr<FEXRImageWriteTask> UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask(FString InFileName,EEXRCompressionFormat InCompression,bool bMultiPart,int32 InCompressionLevel) const
```

AST · строки 452–473

```
455 Вызывает UE_CALL_ONCE([] { check(IsInGameThread()); FModuleManager::Get().LoadModule(TEXT("UEOpenExrRTTI")); })
463 Объявляет — const bool bPadToDataWindowSize = !bMultiPart || UE::MoviePipeline::CVarMoviePipelinePadLayersForMultiPartEXR.GetValueOnGameThread();
465 Объявляет — TUniquePtr<FEXRImageWriteTask> ImageWriteTask = MakeUnique<FEXRImageWriteTask>();
466 Записывает в ImageWriteTask->Filename значение MoveTemp(InFileName)
467 Записывает в ImageWriteTask->bMultipart значение bMultiPart
468 Записывает в ImageWriteTask->bPadToDataWindowSize значение bPadToDataWindowSize
469 Записывает в ImageWriteTask->Compression значение InCompression
470 Записывает в ImageWriteTask->CompressionLevel значение InCompressionLevel
472 Возвращает MoveTemp(ImageWriteTask)
```

<a id="sym-514696"></a>

## UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask::__anon5f29252c0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 456 · function

```
UMovieGraphImageSequenceOutputNode_EXR::CreateImageWriteTask::__anon5f29252c0202
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — []
457 Вызывает check(IsInGameThread())
458 Вызывает FModuleManager::Get().LoadModule(TEXT("UEOpenExrRTTI"))
```

<a id="sym-514697"></a>

## UMovieGraphImageSequenceOutputNode_EXR::PrepareTaskGlobalMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 475 · function

```
void UMovieGraphImageSequenceOutputNode_EXR::PrepareTaskGlobalMetadata(FEXRImageWriteTask & InOutImageTask,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,TMap<FString,FString> & InMetadata) const
```

AST · строки 475–493

```
478 Объявляет — constexpr bool bIsGraph = true;
479 Вызывает UE::MoviePipeline::GetHardwareUsageMetadata(InMetadata, FPaths::GetPath(InOutImageTask.Filename))
480 Вызывает UE::MoviePipeline::GetDiagnosticMetadata(InMetadata, bIsGraph)
483 Перебор — for (const TPair<FString, FString>& Metadata : InMetadata)
485   Вызывает InOutImageTask.FileMetadata.Emplace(Metadata.Key, Metadata.Value)
489 Перебор — for (const TPair<FString, FString>& Metadata : InRawFrameData->FileMetadata)
491   Вызывает InOutImageTask.FileMetadata.Add(Metadata.Key, Metadata.Value)
```

<a id="sym-514698"></a>

## UMovieGraphImageSequenceOutputNode_EXR::UpdateTaskPerLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 495 · function

```
void UMovieGraphImageSequenceOutputNode_EXR::UpdateTaskPerLayer(FEXRImageWriteTask & InOutImageTask,const UMovieGraphImageSequenceOutputNode * InParentNode,TUniquePtr<FImagePixelData> InImageData,int32 InLayerIndex,const FString & InLayerName,const TMap<FString,FString> & InResolvedOCIOContext) const
```

AST с фрагментами · строки 495–549

```
503 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = InImageData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
504 Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
506   Завершает вызов без значения
509 Объявляет — bool bEnabledOCIO = false;
510 Ветка препроцессора — #if WITH_OCIO
511   Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessorWithContext(Payload, InParentNode->OCIOConfiguration, InResolvedOCIOContext, InOutImageTask.PixelPreprocessors.FindOrAdd(InLayerIndex)))
513     Записывает в bEnabledOCIO значение true
517 Если (InLayerIndex == 0)
521   Вызывает InOutImageTask.FileMetadata.Add("owner", UE::MoviePipeline::GetJobAuthor(Payload->TraversalContext.Job))
522   Вызывает InOutImageTask.FileMetadata.Add("comments", Payload->TraversalContext.Job->Comment)
524   Объявляет — const FIntPoint& Resolution = InImageData->GetSize();
525   Записывает в InOutImageTask.Width значение Resolution.X
526   Записывает в InOutImageTask.Height значение Resolution.Y
528   Записывает в InOutImageTask.OverscanPercentage значение Payload->OverscanFraction
529   Записывает в InOutImageTask.CropRectangle значение Payload->CropRectangle
531   Ветка препроцессора — #if WITH_OCIO
532     Если (bEnabledOCIO)
534       Вызывает UE::MoviePipeline::UpdateColorSpaceMetadata(InParentNode->OCIOConfiguration.ColorConfiguration, InOutImageTask)
536     Фрагмент с неоднозначным синтаксисом — else
539   Вызывает UE::MoviePipeline::UpdateColorSpaceMetadata(Payload->SceneCaptureSource, InOutImageTask)
543 Если (!InLayerName.IsEmpty())
545   Вызывает InOutImageTask.LayerNames.FindOrAdd(InImageData.Get(), InLayerName)
548 Вызывает InOutImageTask.Layers.Add(MoveTemp(InImageData))
```

<a id="sym-514699"></a>

## UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 553 · function

```
void UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

AST · строки 553–732

```
555 Вызывает check(InRawFrameData)
557 Объявляет — TArray<TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>> CompositedPasses = GetCompositedPasses(InRawFrameData);
561 Объявляет — TMap<const UMovieGraphFileOutputNode*, TArray<UE::MovieGraph::FMovieGraphSampleState*>> PayloadsToWrite;
562 Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderData : InRawFrameData->ImageOutputData)
564   Вызывает checkf(RenderData.Value.IsValid(), TEXT("Unexpected empty image data: incorrectly moved or its production failed?"))
565   Объявляет — UE::MovieGraph::FMovieGraphSampleState* Payload = RenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
566   Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
568     Переходит к следующей итерации — continue;
572   Если (!Payload->OutputTypeRestrictions.IsEmpty() && !Payload->OutputTypeRestrictions.Contains(FSoftClassPath(GetClass())))
574     Переходит к следующей итерации — continue;
578   Если (CompositedPasses.ContainsByPredicate([&RenderData](const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass) { return RenderData.Key == CompositedPass.Key; }))
583     Переходит к следующей итерации — continue;
587   Если (!InMask.Contains(RenderData.Key))
589     Переходит к следующей итерации — continue;
592   Объявляет — constexpr bool bIncludeCDOs = false;
593   Объявляет — constexpr bool bExactMatch = true;
594   Объявляет — const UMovieGraphImageSequenceOutputNode* ParentNode = Cast<UMovieGraphImageSequenceOutputNode>( InRawFrameData->EvaluatedConfig->GetSettingForBranch(GetClass(), RenderData.Key.RootBranchName, bIncludeCDOs, bExactMatch));
596   Вызывает checkf(ParentNode, TEXT("Image sequence output should not exist without a parent node in the graph."))
598   Вызывает PayloadsToWrite.FindOrAdd(ParentNode).Add(Payload)
602 Вызывает InRawFrameData->NodeInstanceToPayloads.Append(PayloadsToWrite)
604 Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderData : InRawFrameData->ImageOutputData)
606   Объявляет — constexpr bool bIncludeCDOs = false;
607   Объявляет — constexpr bool bExactMatch = true;
608   Объявляет — const UMovieGraphImageSequenceOutputNode_EXR* ParentNode = InRawFrameData->EvaluatedConfig->GetSettingForBranch<UMovieGraphImageSequenceOutputNode_EXR>( RenderData.Key.RootBranchName, bIncludeCDOs, bExactMatch);
610   Если (!IsValid(ParentNode))
612     Переходит к следующей итерации — continue;
615   Объявляет — TArray<UE::MovieGraph::FMovieGraphSampleState*>* EligiblePayloads = PayloadsToWrite.Find(ParentNode);
616   Если (!EligiblePayloads)
618     Переходит к следующей итерации — continue;
622   Объявляет — UE::MovieGraph::FMovieGraphSampleState* Payload = RenderData.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
623   Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
625     Переходит к следующей итерации — continue;
628   Если (!EligiblePayloads->Contains(Payload))
630     Переходит к следующей итерации — continue;
633   Объявляет — FMovieGraphResolveArgs ResolvedFormatArgs;
634   Объявляет — FString FrameTemplatedFileName;
635   Объявляет — FString FileName = CreateFileName(InRawFrameData, ParentNode, InPipeline, RenderData, OutputFormat, ResolvedFormatArgs, FrameTemplatedFileName);
636   Если (!ensureMsgf(!FileName.IsEmpty(), TEXT("Unexpected empty file name, skipping frame.")))
638     Переходит к следующей итерации — continue;
642   Объявляет — const EEXRCompressionFormat CompressionType = Payload->bForceLosslessCompression ? ParentNode->LosslessCompression : ParentNode->Compression;
644   Объявляет — constexpr bool bMultiPart = false;
645   Объявляет — TUniquePtr<FEXRImageWriteTask> ImageWriteTask = CreateImageWriteTask(FileName, CompressionType, bMultiPart, ParentNode->CompressionLevel);
647   Вызывает PrepareTaskGlobalMetadata(*ImageWriteTask, InRawFrameData, ResolvedFormatArgs.FileMetadata)
650   Объявляет — constexpr int32 LayerIndex = 0;
651   Объявляет — TUniquePtr<FImagePixelData> PixelData;
652   Если (GetNumFileOutputNodes(*InRawFrameData->EvaluatedConfig, RenderData.Key.RootBranchName) > 1)
654     Записывает в PixelData значение RenderData.Value->CopyImageData()
656   Иначе
658     Записывает в PixelData значение RenderData.Value->MoveImageDataToNew()
661   Объявляет — TMap<FString, FString> ResolvedOCIOContext = {};
662   Ветка препроцессора — #if WITH_OCIO
663     Записывает в ResolvedOCIOContext значение FMovieGraphOCIOHelper::ResolveOpenColorIOContext( ParentNode->OCIOContext, RenderData.Key, InPipeline, InRawFrameData->EvaluatedConfig.Get(), Payload->TraversalContext )
672   Вызывает UpdateTaskPerLayer(*ImageWriteTask, ParentNode, MoveTemp(PixelData), LayerIndex, FString(), ResolvedOCIOContext)
675   Перебор — for (TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass : CompositedPasses)
678     Если (!Payload->bAllowsCompositing)
680       Переходит к следующей итерации — continue;
683     Объявляет — UE::MovieGraph::FMovieGraphSampleState* CompositePayload = CompositedPass.Value->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
684     Если (!ensureMsgf(CompositePayload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
686       Переходит к следующей итерации — continue;
690     Если (!CompositePayload->OutputTypeRestrictions.IsEmpty() && !CompositePayload->OutputTypeRestrictions.Contains(FSoftClassPath(GetClass())))
692       Переходит к следующей итерации — continue;
696     Если (CompositedPass.Key.IsBranchAndCameraEqual(RenderData.Key))
698       Объявляет — EImagePixelType PixelType = RenderData.Value->GetType();
701       Выбор ветви — switch (PixelType)
703         Ветка EImagePixelType::Color
704           Вызывает ImageWriteTask->PixelPreprocessors.FindOrAdd(LayerIndex).Add(TAsyncCompositeImage<FColor>(CompositedPass.Value->CopyImageData(), Payload->CropRectangle.Min))
705           Выходит из ближайшего цикла или switch — break;
706         Ветка EImagePixelType::Float16
707           Вызывает ImageWriteTask->PixelPreprocessors.FindOrAdd(LayerIndex).Add(TAsyncCompositeImage<FFloat16Color>(CompositedPass.Value->CopyImageData(), Payload->CropRectangle.Min))
708           Выходит из ближайшего цикла или switch — break;
709         Ветка EImagePixelType::Float32
710           Вызывает ImageWriteTask->PixelPreprocessors.FindOrAdd(LayerIndex).Add(TAsyncCompositeImage<FLinearColor>(CompositedPass.Value->CopyImageData(), Payload->CropRectangle.Min))
711           Выходит из ближайшего цикла или switch — break;
718   Вызывает UE::MovieGraph::UpdateMetadataLayerNamesToMatchExrLayerNames(RenderData.Key, TEXT(""), ImageWriteTask->FileMetadata)
720   Объявляет — UE::MovieGraph::FMovieGraphOutputFutureData OutputFutureData;
721   Записывает в OutputFutureData.Shot значение InPipeline->GetActiveShotList()[Payload->TraversalContext.ShotIndex]
722   Записывает в OutputFutureData.FilePath значение FileName
723   Записывает в OutputFutureData.FrameTemplatedFilePath значение FrameTemplatedFileName
724   Записывает в OutputFutureData.DataIdentifier значение RenderData.Key
725   Записывает в OutputFutureData.OriginNodeClass значение GetClass()
726   Записывает в OutputFutureData.RenderLayerIndex значение Payload->RenderLayerIndex
728   Объявляет — TFuture<bool> Future = ImageWriteQueue->Enqueue(MoveTemp(ImageWriteTask));
730   Вызывает InPipeline->AddOutputFuture(MoveTemp(Future), OutputFutureData)
```

<a id="sym-514700"></a>

## UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl::__anon5f29252c0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 579 · function

```
UMovieGraphImageSequenceOutputNode_EXR::OnReceiveImageDataImpl::__anon5f29252c0302(const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& CompositedPass)
```

Лямбда AST · строки 579–581

```
578 Захват лямбды — [&RenderData]
580 Возвращает RenderData.Key == CompositedPass.Key
```

<a id="sym-514701"></a>

## UMovieGraphImageSequenceOutputNode_EXR::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 735 · function

```
void UMovieGraphImageSequenceOutputNode_EXR::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

Текст тела в диапазоне Ctags · строки 735–738

```
737 Строка реализации — INJECT_BURN_IN_NODE(TEXT("EXR"))
```

<a id="sym-514702"></a>

## UMovieGraphImageSequenceOutputNode_EXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 740 · function

```
void UMovieGraphImageSequenceOutputNode_EXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesEXR из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 740–743

```
742 Записывает в InTelemetry->bUsesEXR значение true
```

<a id="sym-514703"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 746 · function

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

AST · строки 746–1045

```
748 Объявляет — auto GetPayloadCompressionType = []( const UE::MovieGraph::FMovieGraphSampleState* InPayload, const UMovieGraphImageSequenceOutputNode_MultiLayerEXR* InParentNode) -> EEXRCompressionFormat { return InPayload->bForceLosslessCompression ? InParentNode->LosslessCompression : InParentNode->Compression; };
755 Объявляет — const FSoftClassPath SelfClassPath(GetClass());
758 Объявляет — auto GetValidatedPayload = [InRawFrameData, SelfClassPath]( const FMovieGraphRenderDataIdentifier& RenderID) -> const UE::MovieGraph::FMovieGraphSampleState* { const TUniquePtr<FImagePixelData>& ImageData = InRawFrameData->ImageOutputData[RenderID]; checkf(ImageData.IsValid(), TEXT("Unexpected empty image data: incorrectly moved or its production failed?")); const UE::MovieGraph::FMovieGraphSampleState* Payload = ImageData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>(); if (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload."))) { return nullptr; } // This payload may have opted out of being written by this output type. if (!Payload->OutputTypeRestrictions.IsEmpty() && !Payload->OutputTypeRestrictions.Contains(SelfClassPath)) { return nullptr; } return Payload; };
779 Вызывает check(InRawFrameData)
781 Объявляет — constexpr bool bIncludeCDOs = false;
782 Объявляет — constexpr bool bExactMatch = true;
783 Объявляет — const UMovieGraphImageSequenceOutputNode_MultiLayerEXR* ParentNode = InRawFrameData->EvaluatedConfig->GetSettingForBranch<UMovieGraphImageSequenceOutputNode_MultiLayerEXR>( UMovieGraphNode::GlobalsPinName, bIncludeCDOs, bExactMatch);
785 Вызывает checkf(ParentNode, TEXT("Multi-Layer EXR should not exist without a parent node in the graph."))
789 Объявляет — TMap<FString, FEXROutputConfigForFilename> FilenameToRenderConfig;
790 Вызывает GetFilenameToEXROutputConfigMappings(ParentNode, InPipeline, InRawFrameData, FilenameToRenderConfig)
793 Перебор — for (TPair<FString, FEXROutputConfigForFilename>& RenderConfigForFilename : FilenameToRenderConfig)
795   Объявляет — const FString& Filename = RenderConfigForFilename.Key;
796   Объявляет — FEXROutputConfigForFilename& RenderConfig = RenderConfigForFilename.Value;
799   Объявляет — bool bUseMultipart = ParentNode->bMultipart;
800   Если (!bUseMultipart)
802     Объявляет — EEXRCompressionFormat LastCompressionType = EEXRCompressionFormat::Max;
804     Перебор — for (const FMovieGraphRenderDataIdentifier& RenderID : RenderConfig.RenderIDs)
806       Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = GetValidatedPayload(RenderID);
807       Если (!Payload)
809         Переходит к следующей итерации — continue;
812       Объявляет — const EEXRCompressionFormat CompressionType = GetPayloadCompressionType(Payload, ParentNode);
813       Если (LastCompressionType == EEXRCompressionFormat::Max)
815         Записывает в LastCompressionType значение CompressionType
817       Иначе
817         Если (CompressionType != LastCompressionType)
819           Вызывает MRG_LOG_ONCE_PER_RENDER(ForceMultiPart, LogMovieRenderPipeline, Warning, TEXT("An EXR is being generated that containins layers with differing compression types (can happen especially when generating Object IDs or using PPMs). Forcing EXR multipart ON."))
820           Записывает в bUseMultipart значение true
821           Выходит из ближайшего цикла или switch — break;
826   Объявляет — TUniquePtr<FEXRImageWriteTask> MultiLayerImageTask = CreateImageWriteTask(Filename, ParentNode->Compression, bUseMultipart, ParentNode->CompressionLevel);
827   Вызывает PrepareTaskGlobalMetadata(*MultiLayerImageTask, InRawFrameData, RenderConfig.ResolveArgs.FileMetadata)
831   Объявляет — static const TCHAR* const GAutoGenerateLayerNameToken = TEXT("@autolayer");
834   Объявляет — TArray<FMovieGraphRenderDataIdentifier> RenderIdsToWrite = RenderConfig.RenderIDs;
839   Объявляет — int32 PrimaryLayerSourceIndex = INDEX_NONE;
840   Если (GMoviePipelineForcePrimaryRGBALayer && !RenderConfig.RenderIDs.IsEmpty())
842     Цикл — for (int32 RenderIdIndex = 0; RenderIdIndex < RenderConfig.RenderIDs.Num(); RenderIdIndex++)
844       Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = GetValidatedPayload(RenderConfig.RenderIDs[RenderIdIndex]);
845       Если (!Payload)
847         Переходит к следующей итерации — continue;
853       Если (Payload->LayerNameOverride.IsEmpty())
855         Записывает в PrimaryLayerSourceIndex значение INDEX_NONE
856         Выходит из ближайшего цикла или switch — break;
861       Если ((PrimaryLayerSourceIndex == INDEX_NONE) && (Payload->LayerNameOverride == GAutoGenerateLayerNameToken))
863         Записывает в PrimaryLayerSourceIndex значение RenderIdIndex
869   Объявляет — const bool bInjectPrimaryRGBALayer = PrimaryLayerSourceIndex != INDEX_NONE;
873   Если (bInjectPrimaryRGBALayer)
875     Объявляет — const FMovieGraphRenderDataIdentifier& PrimaryLayerRenderId = RenderConfig.RenderIDs[PrimaryLayerSourceIndex];
876     Вызывает RenderIdsToWrite.Insert(PrimaryLayerRenderId, 0)
882   Объявляет — int32 LowestRenderLayerIndex = 100000;
885   Объявляет — bool bHasGeneratedPrimaryRGBALayer = false;
886   Объявляет — int32 LayerIndex = 0;
887   Объявляет — int32 ShotIndex = 0;
888   Цикл — for (int32 RenderIdIndex = 0; RenderIdIndex < RenderIdsToWrite.Num(); RenderIdIndex++)
890     Объявляет — const FMovieGraphRenderDataIdentifier& RenderID = RenderIdsToWrite[RenderIdIndex];
892     Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = GetValidatedPayload(RenderID);
893     Если (!Payload)
895       Переходит к следующей итерации — continue;
897     Объявляет — const TUniquePtr<FImagePixelData>& ImageData = InRawFrameData->ImageOutputData[RenderID];
899     Записывает в ShotIndex значение Payload->TraversalContext.ShotIndex
901     Записывает в LowestRenderLayerIndex значение FMath::Min(LowestRenderLayerIndex, Payload->RenderLayerIndex)
904     Если (bUseMultipart)
906       Объявляет — const EEXRCompressionFormat LayerCompressionType = GetPayloadCompressionType(Payload, ParentNode);
907       Вызывает MultiLayerImageTask->CompressionByLayer.Add(LayerCompressionType)
913     Объявляет — FString LayerName = Payload->LayerNameOverride;
917     Объявляет — const bool bIsInjectedPrimaryRGBALayer = bInjectPrimaryRGBALayer && RenderIdIndex == 0;
918     Если (bIsInjectedPrimaryRGBALayer)
921       Вызывает LayerName.Empty()
924     Объявляет — const bool bGenerateLayerName = bHasGeneratedPrimaryRGBALayer && LayerName.IsEmpty();
925     Если (bGenerateLayerName || LayerName == GAutoGenerateLayerNameToken)
927       Вызывает LayerName.Empty()
933       Объявляет — UMoviePipelineExecutorShot* CurrentShot = InPipeline->GetActiveShotList()[ShotIndex];
934       Объявляет — int32 NumCameras = CurrentShot->SidecarCameras.Num();
936       Объявляет — UE::MovieGraph::FMovieGraphRenderDataValidationInfo ValidationInfo = InRawFrameData->GetValidationInfo(RenderID, /*bInDiscardCompositedRenders*/ false);
937       Объявляет — TArray<FString> Tokens;
939       Если (ValidationInfo.BranchCount > 1)
941         Если (ValidationInfo.LayerCount < ValidationInfo.BranchCount)
943           Вызывает Tokens.Add(RenderID.RootBranchName.ToString())
945         Иначе
947           Вызывает Tokens.Add(RenderID.LayerName)
951       Если (ValidationInfo.ActiveBranchRendererCount > 1)
953         Вызывает Tokens.Add(RenderID.RendererName)
956       Если (ValidationInfo.ActiveRendererSubresourceCount > 1)
958         Вызывает Tokens.Add(RenderID.SubResourceName)
961       Объявляет — const bool bTreatAsMultiCamera = !Payload->CameraNameTokenOverrides.IsEmpty();
962       Если (NumCameras > 1 || bTreatAsMultiCamera)
964         Вызывает Tokens.Add(RenderID.CameraName)
968       Вызывает Tokens.RemoveAll([](const FString& Token) { return Token.IsEmpty(); })
974       Записывает в LayerName значение FString::Join(Tokens, TEXT("_"))
977       Если (LayerName.IsEmpty())
979         Записывает в LayerName значение RenderID.LayerName
982       Вызывает ensureMsgf(!LayerName.IsEmpty(), TEXT("Failed to generate a non-empty EXR layer name."))
984     Иначе
987       Записывает в bHasGeneratedPrimaryRGBALayer значение true
992     Объявляет — TUniquePtr<FImagePixelData> PixelData;
993     Если (bIsInjectedPrimaryRGBALayer || GetNumFileOutputNodes(*InRawFrameData->EvaluatedConfig, RenderID.RootBranchName) > 1)
995       Записывает в PixelData значение ImageData->CopyImageData()
997     Иначе
999       Записывает в PixelData значение ImageData->MoveImageDataToNew()
1002     Объявляет — TMap<FString, FString> ResolvedOCIOContext = {};
1003     Ветка препроцессора — #if WITH_OCIO
1004       Записывает в ResolvedOCIOContext значение FMovieGraphOCIOHelper::ResolveOpenColorIOContext( ParentNode->OCIOContext, RenderID, InPipeline, InRawFrameData->EvaluatedConfig.Get(), Payload->TraversalContext )
1012     Вызывает UpdateTaskPerLayer(*MultiLayerImageTask, ParentNode, MoveTemp(PixelData), LayerIndex, LayerName, ResolvedOCIOContext)
1015     Записывает в MultiLayerImageTask->Width значение RenderConfig.MaximumResolution.X
1016     Записывает в MultiLayerImageTask->Height значение RenderConfig.MaximumResolution.Y
1022     Объявляет — const bool bRemoveOldMetadataKeys = !bIsInjectedPrimaryRGBALayer;
1025     Вызывает UE::MovieGraph::UpdateMetadataLayerNamesToMatchExrLayerNames(RenderID, LayerName, MultiLayerImageTask->FileMetadata, bRemoveOldMetadataKeys)
1027     Операция — LayerIndex++
1030   Если (MultiLayerImageTask->Layers.IsEmpty())
1032     Переходит к следующей итерации — continue;
1035   Объявляет — UE::MovieGraph::FMovieGraphOutputFutureData OutputFutureData;
1036   Записывает в OutputFutureData.Shot значение InPipeline->GetActiveShotList()[ShotIndex]
1037   Записывает в OutputFutureData.FilePath значение Filename
1038   Записывает в OutputFutureData.FrameTemplatedFilePath значение RenderConfig.FrameTemplatedFilename
1039   Записывает в OutputFutureData.DataIdentifier значение FMovieGraphRenderDataIdentifier()
1040   Записывает в OutputFutureData.OriginNodeClass значение GetClass()
1041   Записывает в OutputFutureData.RenderLayerIndex значение LowestRenderLayerIndex
1043   Вызывает InPipeline->AddOutputFuture(ImageWriteQueue->Enqueue(MoveTemp(MultiLayerImageTask)), OutputFutureData)
```

<a id="sym-514704"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 750 · function

```
EEXRCompressionFormat UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0402( const UE::MovieGraph::FMovieGraphSampleState* InPayload, const UMovieGraphImageSequenceOutputNode_MultiLayerEXR* InParentNode)
```

Лямбда AST · строки 750–752

```
748 Захват лямбды — []
751 Возвращает InPayload->bForceLosslessCompression ? InParentNode->LosslessCompression : InParentNode->Compression
```

<a id="sym-514705"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 760 · function

```
const UE::MovieGraph::FMovieGraphSampleState * UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0502( const FMovieGraphRenderDataIdentifier& RenderID)
```

Лямбда AST · строки 760–777

```
758 Захват лямбды — [InRawFrameData, SelfClassPath]
761 Объявляет — const TUniquePtr<FImagePixelData>& ImageData = InRawFrameData->ImageOutputData[RenderID];
762 Вызывает checkf(ImageData.IsValid(), TEXT("Unexpected empty image data: incorrectly moved or its production failed?"))
764 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = ImageData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
765 Если (!ensureMsgf(Payload, TEXT("Image data is missing the expected FMovieGraphSampleState payload.")))
767   Возвращает nullptr
771 Если (!Payload->OutputTypeRestrictions.IsEmpty() && !Payload->OutputTypeRestrictions.Contains(SelfClassPath))
773   Возвращает nullptr
776 Возвращает Payload
```

<a id="sym-514706"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 969 · function

```
UMovieGraphImageSequenceOutputNode_MultiLayerEXR::OnReceiveImageDataImpl::__anon5f29252c0602(const FString& Token)
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — []
970 Возвращает Token.IsEmpty()
```

<a id="sym-514707"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1048 · function

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

Текст тела в диапазоне Ctags · строки 1048–1051

```
1050 Строка реализации — INJECT_BURN_IN_MULTILAYER_NODE(TEXT("MULTI_EXR"))
```

<a id="sym-514708"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1053 · function

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesMultiEXR из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1053–1056

```
1055 Записывает в InTelemetry->bUsesMultiEXR значение true
```

<a id="sym-514709"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1058 · function

```
void UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings(const UMovieGraphImageSequenceOutputNode_MultiLayerEXR * InParentNode,UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,TMap<FString,FEXROutputConfigForFilename> & OutFilenameToOutputConfigs) const
```

AST · строки 1058–1117

```
1063 Объявляет — auto MergeResolveArgs = [](FMovieGraphResolveArgs& InNewResolveArgs, FMovieGraphResolveArgs& InExistingResolveArgs) { // Covert the filename arguments to FormatNamedArguments once; this is needed by FString::Format() in the loop FStringFormatNamedArguments NamedArguments; for (const TPair<FString, FString>& FilenameArgument : InNewResolveArgs.FilenameArguments) { NamedArguments.Add(FilenameArgument.Key, FilenameArgument.Value); } for (TPair<FString, FString>& MetadataPair : InNewResolveArgs.FileMetadata) { // The metadata key and/or value may contain filename format {tokens}; resolve any of them BEFORE merging in with existing metadata. This // is important because the metadata may contain a {token} that, once resolved, prevents a collision with an existing key. MetadataPair.Key = FString::Format(*MetadataPair.Key, NamedArguments); MetadataPair.Value = FString::Format(*MetadataPair.Value, NamedArguments); // Merge in the resolved metadata into the existing metadata InExistingResolveArgs.FileMetadata.Add(MetadataPair.Key, MetadataPair.Value); } // The filename arguments are not needed after merging + resolving; however, the last set of arguments is passed along anyway if they are needed. // They aren't merged though, because they differ too much between layers to make merging of any practical usefulness (eg, {layer_name}). InExistingResolveArgs.FilenameArguments = InNewResolveArgs.FilenameArguments; };
1100 Перебор — for (const TPair<FMovieGraphRenderDataIdentifier, TUniquePtr<FImagePixelData>>& RenderPassData : InRawFrameData->ImageOutputData)
1102   Объявляет — FString FrameTemplatedFilename;
1103   Объявляет — constexpr int32 ResolutionIndex = 0;
1104   Объявляет — FMovieGraphResolveArgs ResolveArgs;
1105   Объявляет — const FString PreliminaryFileName = ResolveOutputFilename(InParentNode, InPipeline, InRawFrameData, RenderPassData.Key, ResolveArgs, FrameTemplatedFilename);
1107   Объявляет — FEXROutputConfigForFilename& OutputConfig = OutFilenameToOutputConfigs.FindOrAdd(PreliminaryFileName);
1109   Вызывает OutputConfig.RenderIDs.Add(RenderPassData.Key)
1110   Записывает в OutputConfig.FrameTemplatedFilename значение FrameTemplatedFilename
1112   Записывает в OutputConfig.MaximumResolution.X значение FMath::Max(OutputConfig.MaximumResolution.X, RenderPassData.Value->GetSize().X)
1113   Записывает в OutputConfig.MaximumResolution.Y значение FMath::Max(OutputConfig.MaximumResolution.Y, RenderPassData.Value->GetSize().Y)
1115   Вызывает MergeResolveArgs(ResolveArgs, OutputConfig.ResolveArgs)
```

<a id="sym-514710"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings::__anon5f29252c0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1064 · function

```
UMovieGraphImageSequenceOutputNode_MultiLayerEXR::GetFilenameToEXROutputConfigMappings::__anon5f29252c0702(FMovieGraphResolveArgs& InNewResolveArgs, FMovieGraphResolveArgs& InExistingResolveArgs)
```

Лямбда AST · строки 1064–1086

```
1063 Захват лямбды — []
1066 Объявляет — FStringFormatNamedArguments NamedArguments;
1067 Перебор — for (const TPair<FString, FString>& FilenameArgument : InNewResolveArgs.FilenameArguments)
1069   Вызывает NamedArguments.Add(FilenameArgument.Key, FilenameArgument.Value)
1072 Перебор — for (TPair<FString, FString>& MetadataPair : InNewResolveArgs.FileMetadata)
1076   Записывает в MetadataPair.Key значение FString::Format(*MetadataPair.Key, NamedArguments)
1077   Записывает в MetadataPair.Value значение FString::Format(*MetadataPair.Value, NamedArguments)
1080   Вызывает InExistingResolveArgs.FileMetadata.Add(MetadataPair.Key, MetadataPair.Value)
1085 Записывает в InExistingResolveArgs.FilenameArguments значение InNewResolveArgs.FilenameArguments
```

<a id="sym-514711"></a>

## UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ResolveOutputFilename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1119 · function

```
FString UMovieGraphImageSequenceOutputNode_MultiLayerEXR::ResolveOutputFilename(const UMovieGraphImageSequenceOutputNode_MultiLayerEXR * InParentNode,const UMovieGraphPipeline * InPipeline,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,FMovieGraphResolveArgs & OutResolveArgs,FString & OutFrameTemplatedFilename) const
```

AST · строки 1119–1179

```
1127 Если (!ensure(InRawFrameData))
1129   Возвращает FString()
1131 Вызывает CA_ASSUME(InRawFrameData != nullptr)
1133 Объявляет — const TCHAR* Extension = TEXT("exr");
1135 Объявляет — constexpr bool bIncludeCDOs = true;
1136 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettings = InRawFrameData->EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(InRenderDataIdentifier.RootBranchName, bIncludeCDOs);
1137 Если (!ensure(OutputSettings))
1139   Возвращает FString()
1142 Объявляет — FString FileNameFormatString = InParentNode->FileNameFormat;
1146 Объявляет — constexpr bool bIncludeRenderPass = false;
1147 Объявляет — constexpr bool bTestFrameNumber = true;
1148 Объявляет — constexpr bool bIncludeCameraName = false;
1149 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber, bIncludeCameraName)
1151 Объявляет — const TUniquePtr<FImagePixelData>* ImageData = InRawFrameData->ImageOutputData.Find(InRenderDataIdentifier);
1152 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = ImageData ? (*ImageData)->GetPayload<UE::MovieGraph::FMovieGraphSampleState>() : nullptr;
1155 Объявляет — TMap<FString, FString> FormatOverrides;
1156 Вызывает FormatOverrides.Add(TEXT("render_pass"), TEXT(""))
1157 Вызывает FormatOverrides.Add(TEXT("ext"), Extension)
1164 Объявляет — const FMovieGraphFilenameResolveParams Params = FMovieGraphFilenameResolveParams::MakeResolveParams( InRenderDataIdentifier, InPipeline, InRawFrameData->EvaluatedConfig.Get(), InRawFrameData->TraversalContext, FormatOverrides, Payload);
1167 Объявляет — const FString FilePathFormatString = OutputSettings->OutputDirectory.Path / FileNameFormatString;
1169 Объявляет — FString FinalFilePath = UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(FilePathFormatString, Params, OutResolveArgs);
1171 Записывает в OutFrameTemplatedFilename значение GetFrameTemplatedFileName(Params, FilePathFormatString, OutResolveArgs)
1173 Если (FPaths::IsRelative(FinalFilePath))
1175   Записывает в FinalFilePath значение FPaths::ConvertRelativePathToFull(FinalFilePath)
1178 Возвращает FinalFilePath
```

<a id="sym-514712"></a>

## UMovieGraphImageSequenceOutputNode_BMP::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1181 · function

```
void UMovieGraphImageSequenceOutputNode_BMP::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

Текст тела в диапазоне Ctags · строки 1181–1184

```
1183 Строка реализации — INJECT_BURN_IN_NODE(TEXT("BMP"))
```

<a id="sym-514713"></a>

## UMovieGraphImageSequenceOutputNode_BMP::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1186 · function

```
void UMovieGraphImageSequenceOutputNode_BMP::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesBMP из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1186–1189

```
1188 Записывает в InTelemetry->bUsesBMP значение true
```

<a id="sym-514714"></a>

## UMovieGraphImageSequenceOutputNode_JPG::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1191 · function

```
void UMovieGraphImageSequenceOutputNode_JPG::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

Текст тела в диапазоне Ctags · строки 1191–1194

```
1193 Строка реализации — INJECT_BURN_IN_NODE(TEXT("JPG"))
```

<a id="sym-514715"></a>

## UMovieGraphImageSequenceOutputNode_JPG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1196 · function

```
void UMovieGraphImageSequenceOutputNode_JPG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesJPG из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1196–1199

```
1198 Записывает в InTelemetry->bUsesJPG значение true
```

<a id="sym-514716"></a>

## UMovieGraphImageSequenceOutputNode_PNG::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1201 · function

```
void UMovieGraphImageSequenceOutputNode_PNG::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

Текст тела в диапазоне Ctags · строки 1201–1204

```
1203 Строка реализации — INJECT_BURN_IN_NODE(TEXT("PNG"))
```

<a id="sym-514717"></a>

## UMovieGraphImageSequenceOutputNode_PNG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieGraphImageSequenceOutputNode.cpp, строка 1206 · function

```
void UMovieGraphImageSequenceOutputNode_PNG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesPNG из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1206–1209

```
1208 Записывает в InTelemetry->bUsesPNG значение true
```

<a id="sym-514718"></a>

## UMoviePipelineDeferredPassBase::UMoviePipelineDeferredPassBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 51 · function

```
UMoviePipelineDeferredPassBase::UMoviePipelineDeferredPassBase()
```

AST · строки 51–69

```
52 Инициализирует — : UMoviePipelineImagePassBase()
54 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier("FinalImage")
57 Объявляет — TArray<FString> DefaultPostProcessMaterials;
58 Вызывает DefaultPostProcessMaterials.Add(DefaultDepthAsset)
59 Вызывает DefaultPostProcessMaterials.Add(DefaultMotionVectorsAsset)
61 Перебор — for (FString& MaterialPath : DefaultPostProcessMaterials)
63   Объявляет — FMoviePipelinePostProcessPass& NewPass = AdditionalPostProcessMaterials.AddDefaulted_GetRef();
64   Записывает в NewPass.Material значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(MaterialPath))
65   Записывает в NewPass.bEnabled значение false
66   Записывает в NewPass.bHighPrecisionOutput значение MaterialPath.Equals(DefaultDepthAsset)
68 Записывает в bRenderMainPass значение true
```

<a id="sym-514719"></a>

## UMoviePipelineDeferredPassBase::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 71 · function

```
void UMoviePipelineDeferredPassBase::PostLoad()
```

AST с фрагментами · строки 71–86

```
73 Вызывает Super::PostLoad()
75 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
84   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-514720"></a>

## UMoviePipelineDeferredPassBase::GetEffectiveOutputResolutionForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 88 · function

```
FIntPoint UMoviePipelineDeferredPassBase::GetEffectiveOutputResolutionForCamera(const int32 InCameraIndex) const
```

Возвращает результат GetOverscannedResolutionForCamera с аргументами InCameraIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetOverscannedResolutionForCamera(InCameraIndex)
```

<a id="sym-514721"></a>

## UMoviePipelineDeferredPassBase::GetOverscannedResolutionForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 93 · function

```
FIntPoint UMoviePipelineDeferredPassBase::GetOverscannedResolutionForCamera(const int32 InCameraIndex) const
```

AST · строки 93–124

```
95 Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = GetPipeline()->GetPipelinePrimaryConfig();
96 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
99 Объявляет — float CameraOverscan = 0.0f;
100 Если (GetPipeline()->HasCachedCameraOverscan(InCameraIndex))
102   Записывает в CameraOverscan значение GetPipeline()->GetCachedCameraOverscan(InCameraIndex)
104 Иначе
107   Объявляет — FMinimalViewInfo CameraViewInfo;
109   Если (GetNumCamerasToRender() == 1)
111     Записывает в CameraViewInfo значение GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager->GetCameraCacheView()
113   Иначе
115     Объявляет — UCameraComponent* CameraComponent;
116     Вызывает GetPipeline()->GetSidecarCameraData(CurrentShot, InCameraIndex, CameraViewInfo, &CameraComponent)
119   Записывает в CameraOverscan значение CameraViewInfo.GetOverscan()
120   Вызывает GetPipeline()->CacheCameraOverscan(InCameraIndex, CameraOverscan)
123 Возвращает UMoviePipelineBlueprintLibrary::GetOverscannedResolution(PrimaryConfig, CurrentShot, CameraOverscan)
```

<a id="sym-514722"></a>

## UMoviePipelineDeferredPassBase::GetManualExposureEnabledForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 126 · function

```
bool UMoviePipelineDeferredPassBase::GetManualExposureEnabledForCamera(const int32 InCameraIndex) const
```

AST · строки 126–159

```
128 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
130 Если (GetNumCamerasToRender() == 1)
132   Объявляет — APlayerCameraManager* PlayerCameraManager = GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager;
137   Если (PlayerCameraManager->ViewTarget.Target)
139     Объявляет — UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromActor(PlayerCameraManager->ViewTarget.Target);
140     Если (CameraComponent && CameraComponent->PostProcessBlendWeight > 0.0f && CameraComponent->PostProcessSettings.bOverride_AutoExposureMethod)
142       Возвращает CameraComponent->PostProcessSettings.AutoExposureMethod == AEM_Manual
146 Иначе
148   Объявляет — FMinimalViewInfo CameraViewInfo;
149   Объявляет — UCameraComponent* CameraComponent;
150   Вызывает GetPipeline()->GetSidecarCameraData(CurrentShot, InCameraIndex, CameraViewInfo, &CameraComponent)
152   Если (CameraViewInfo.PostProcessBlendWeight > 0.0f && CameraViewInfo.PostProcessSettings.bOverride_AutoExposureMethod)
154     Возвращает CameraViewInfo.PostProcessSettings.AutoExposureMethod == AEM_Manual
158 Возвращает false
```

<a id="sym-514723"></a>

## UMoviePipelineDeferredPassBase::GetRenderPassMetricsForCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 161 · function

```
FMoviePipelineRenderPassMetrics UMoviePipelineDeferredPassBase::GetRenderPassMetricsForCamera(const int32 InCameraIndex,const FMoviePipelineRenderPassMetrics & InSampleState) const
```

AST · строки 161–170

```
164 Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = GetPipeline()->GetPipelinePrimaryConfig();
165 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
166 Вызывает check(PrimaryConfig)
167 Вызывает check(CurrentShot)
169 Возвращает UE::MoviePipeline::GetRenderPassMetrics(PrimaryConfig, CurrentShot, InSampleState, GetOverscannedResolutionForCamera(InCameraIndex))
```

<a id="sym-514724"></a>

## UMoviePipelineDeferredPassBase::GetNumCamerasToRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 172 · function

```
int32 UMoviePipelineDeferredPassBase::GetNumCamerasToRender() const
```

AST · строки 172–178

```
174 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
175 Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
177 Возвращает CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1
```

<a id="sym-514725"></a>

## UMoviePipelineDeferredPassBase::GetCameraIndexForRenderPass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 180 · function

```
int32 UMoviePipelineDeferredPassBase::GetCameraIndexForRenderPass(const int32 InCameraIndex) const
```

AST · строки 180–187

```
182 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
183 Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
186 Возвращает CameraSettings->bRenderAllCameras ? InCameraIndex : -1
```

<a id="sym-514726"></a>

## UMoviePipelineDeferredPassBase::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 189 · function

```
FString UMoviePipelineDeferredPassBase::GetCameraName(const int32 InCameraIndex) const
```

AST · строки 189–198

```
191 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
192 Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
195 Объявляет — const int32 LocalCameraIndex = CameraSettings->bRenderAllCameras ? InCameraIndex : -1;
197 Возвращает CurrentShot->GetCameraName(LocalCameraIndex)
```

<a id="sym-514727"></a>

## UMoviePipelineDeferredPassBase::GetCameraNameOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 200 · function

```
FString UMoviePipelineDeferredPassBase::GetCameraNameOverride(const int32 InCameraIndex) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–204

```
203 Возвращает TEXT("")
```

<a id="sym-514728"></a>

## UMoviePipelineDeferredPassBase::MoviePipelineRenderShowFlagOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 206 · function

```
void UMoviePipelineDeferredPassBase::MoviePipelineRenderShowFlagOverride(FEngineShowFlags & OutShowFlag)
```

AST · строки 206–216

```
208 Если (bDisableMultisampleEffects)
210   Вызывает OutShowFlag.SetAntiAliasing(false)
211   Вызывает OutShowFlag.SetDepthOfField(false)
212   Вызывает OutShowFlag.SetMotionBlur(false)
213   Вызывает OutShowFlag.SetBloom(false)
214   Вызывает OutShowFlag.SetSceneColorFringe(false)
```

<a id="sym-514729"></a>

## UMoviePipelineDeferredPassBase::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 218 · function

```
void UMoviePipelineDeferredPassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 218–399

```
220 Вызывает Super::SetupImpl(InPassInitSettings)
221 Вызывает LLM_SCOPE_BYNAME(TEXT("MoviePipeline/DeferredPassSetup"))
223 Если (bAddDefaultLayer && (GetNumStencilLayers() == 0))
225   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "The 'Add Default Layer' deferred rendering option requires at least one Actor or Data Layer to be specified.")
226   Вызывает GetPipeline()->Shutdown(true)
227   Завершает вызов без значения
231 Объявляет — TSoftObjectPtr<UMaterialInterface> StencilMatRef = TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(StencilLayerMaterialAsset));
232 Записывает в StencilLayerMaterial значение StencilMatRef.LoadSynchronous()
233 Если (!StencilLayerMaterial)
235   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to load Stencil Mask material, stencil layers will be incorrect. Path: %ls", *StencilMatRef.ToString())
239 Перебор — for (FMoviePipelinePostProcessPass& AdditionalPass : AdditionalPostProcessMaterials)
241   Если (AdditionalPass.bEnabled)
243     Объявляет — UMaterialInterface* Material = AdditionalPass.Material.LoadSynchronous();
244     Если (Material)
246       Вызывает ActivePostProcessMaterials.Add(Material)
248       Если (AdditionalPass.bHighPrecisionOutput)
250         Вызывает ActiveHighPrecisionPostProcessMaterials.Add(Material)
257 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
258 Объявляет — UMoviePipelineHighResSetting* HighResSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineHighResSetting>(CurrentShot);
259 Объявляет — const int32 NumCameras = GetNumCamerasToRender();
261 Объявляет — int32 TotalNumberOfAccumulators = 0;
262 Цикл — for (int32 CamIndex = 0; CamIndex < NumCameras; CamIndex++)
264   Объявляет — const FIntPoint CameraResolution = GetOverscannedResolutionForCamera(CamIndex);
267   Объявляет — FIntPoint BackbufferResolution = FIntPoint( FMath::CeilToInt((float)CameraResolution.X / (float)HighResSettings->TileCount), FMath::CeilToInt((float)CameraResolution.Y / (float)HighResSettings->TileCount));
272   Записывает в BackbufferResolution значение HighResSettings->CalculatePaddedBackbufferSize(BackbufferResolution)
275   Вызывает GetOrCreateViewRenderTarget(BackbufferResolution)
276   Вызывает CreateSurfaceQueueImpl(BackbufferResolution)
278   Объявляет — FMultiCameraViewStateData& CameraData = CameraViewStateData.AddDefaulted_GetRef();
282   Объявляет — int32 HighResTileCount = HighResSettings->bAllocateHistoryPerTile ? HighResSettings->TileCount : 1;
284   Если (HighResTileCount > 1 && HighResSettings->bPageToSystemMemory)
286     Записывает в CameraData.SystemMemoryMirror значение FSceneViewStateInterface::SystemMemoryMirrorAllocate()
289   Если (HighResTileCount > 1 && bRenderMainPass && !GetManualExposureEnabledForCamera(CamIndex))
292     Объявляет — FMultiCameraViewStateData::FPerTile& PerTile = CameraData.TileData.FindOrAdd(FIntPoint(-1, -1));
293     Вызывает PerTile.SceneViewStates.AddDefaulted()
296   Цикл — for (int32 TileIndexX = 0; TileIndexX < HighResTileCount; TileIndexX++)
298     Цикл — for (int32 TileIndexY = 0; TileIndexY < HighResTileCount; TileIndexY++)
300       Объявляет — FMultiCameraViewStateData::FPerTile& PerTile = CameraData.TileData.FindOrAdd(FIntPoint(TileIndexX, TileIndexY));
302       Если (bRenderMainPass)
304         Вызывает PerTile.SceneViewStates.AddDefaulted()
308       Если (GetNumStencilLayers() > 0 && bAddDefaultLayer)
310         Вызывает PerTile.SceneViewStates.AddDefaulted()
314       Цикл — for (int32 Index = 0; Index < GetNumStencilLayers(); Index++)
316         Вызывает PerTile.SceneViewStates.AddDefaulted()
323   Если (bRenderMainPass)
325     Операция — TotalNumberOfAccumulators++
327   Если (GetNumStencilLayers() > 0 && bAddDefaultLayer)
329     Операция — TotalNumberOfAccumulators++
331   Цикл — for (int32 Index = 0; Index < GetNumStencilLayers(); Index++)
333     Операция — TotalNumberOfAccumulators++
337   Перебор — for (TPair<FIntPoint, FMultiCameraViewStateData::FPerTile>& Pair : CameraData.TileData)
339     Цикл — for (int32 Index = 0; Index < Pair.Value.SceneViewStates.Num(); Index++)
341       Вызывает Pair.Value.SceneViewStates[Index].Allocate(InPassInitSettings.FeatureLevel)
349 Объявляет — int32 PoolSize = (TotalNumberOfAccumulators + (ActivePostProcessMaterials.Num()*NumCameras) + 1) * 3;
350 Записывает в AccumulatorPool значение MakeShared<TAccumulatorPool<FImageOverlappedAccumulator>, ESPMode::ThreadSafe>(PoolSize)
352 Вызывает PreviousCustomDepthValue.Reset()
356 Записывает в OCIOSceneViewExtension значение FSceneViewExtensions::NewExtension<FOpenColorIODisplayExtension>()
358 Объявляет — const bool bEnableStencilPass = bAddDefaultLayer || GetNumStencilLayers() > 0;
359 Если (bEnableStencilPass)
361   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.CustomDepth"));
362   Если (CVar)
364     Записывает в PreviousCustomDepthValue значение CVar->GetInt()
365     Объявляет — const int32 CustomDepthWithStencil = 3;
366     Если (PreviousCustomDepthValue != CustomDepthWithStencil)
368       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Overriding project custom depth/stencil value to support a stencil pass.")
372       Вызывает CVar->Set(CustomDepthWithStencil, EConsoleVariableFlags::ECVF_SetByProjectSetting)
379 Если (IsUsingDataLayers())
381   Перебор — for (FSoftObjectPath DataLayerAssetPath : DataLayers)
383     Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
384     Если (DataLayerAsset)
386       Вызывает UniqueStencilLayerNames.Add(DataLayerAsset->GetName())
390 Иначе
392   Перебор — for (const FActorLayer& Layer : ActorLayers)
394     Вызывает UniqueStencilLayerNames.Add(Layer.Name.ToString())
398 Вызывает UE::MoviePipeline::DeduplicateNameArray(UniqueStencilLayerNames)
```

<a id="sym-514730"></a>

## UMoviePipelineDeferredPassBase::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 401 · function

```
void UMoviePipelineDeferredPassBase::TeardownImpl()
```

AST · строки 401–442

```
403 Вызывает ActivePostProcessMaterials.Reset()
404 Вызывает ActiveHighPrecisionPostProcessMaterials.Reset()
405 Вызывает UniqueStencilLayerNames.Reset()
407 Перебор — for (FMultiCameraViewStateData& CameraData : CameraViewStateData)
409   Перебор — for (TPair<FIntPoint, FMultiCameraViewStateData::FPerTile>& Pair : CameraData.TileData)
411     Цикл — for (int32 Index = 0; Index < Pair.Value.SceneViewStates.Num(); Index++)
413       Объявляет — FSceneViewStateInterface* Ref = Pair.Value.SceneViewStates[Index].GetReference();
414       Если (Ref)
416         Вызывает Ref->ClearMIDPool()
418       Вызывает Pair.Value.SceneViewStates[Index].Destroy()
422 Вызывает CameraViewStateData.Reset()
424 Вызывает OCIOSceneViewExtension.Reset()
425 Записывает в OCIOSceneViewExtension значение nullptr
427 Если (PreviousCustomDepthValue.IsSet())
429   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.CustomDepth"));
430   Если (CVar)
432     Если (CVar->GetInt() != PreviousCustomDepthValue.GetValue())
434       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Restoring custom depth/stencil value to: %d", PreviousCustomDepthValue.GetValue())
435       Вызывает CVar->Set(PreviousCustomDepthValue.GetValue(), EConsoleVariableFlags::ECVF_SetByProjectSetting)
441 Вызывает Super::TeardownImpl()
```

<a id="sym-514731"></a>

## UMoviePipelineDeferredPassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 444 · function

```
void UMoviePipelineDeferredPassBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 444–464

```
446 Вызывает Super::AddReferencedObjects(InThis, Collector)
448 Объявляет — UMoviePipelineDeferredPassBase& This = *CastChecked<UMoviePipelineDeferredPassBase>(InThis);
450 Перебор — for (FMultiCameraViewStateData& CameraData : This.CameraViewStateData)
452   Перебор — for (TPair<FIntPoint, FMultiCameraViewStateData::FPerTile>& Pair : CameraData.TileData)
454     Цикл — for (int32 Index = 0; Index < Pair.Value.SceneViewStates.Num(); Index++)
456       Объявляет — FSceneViewStateInterface* Ref = Pair.Value.SceneViewStates[Index].GetReference();
457       Если (Ref)
459         Вызывает Ref->AddReferencedObjects(Collector)
```

<a id="sym-514732"></a>

## UMoviePipelineDeferredPassBase::GetSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 480 · function

```
FSceneViewStateInterface * UMoviePipelineDeferredPassBase::GetSceneViewStateInterface(IViewCalcPayload * OptPayload)
```

AST · строки 480–496

```
482 Объявляет — UE::MoviePipeline::FDeferredPassRenderStatePayload* Payload = (UE::MoviePipeline::FDeferredPassRenderStatePayload*)OptPayload;
483 Вызывает check(Payload)
486 Объявляет — int32 LocalCameraIndex = FMath::Clamp(Payload->CameraIndex, 0, Payload->CameraIndex);
488 Объявляет — FMultiCameraViewStateData& CameraData = CameraViewStateData[LocalCameraIndex];
489 Объявляет — FIntPoint TileIndex = CameraData.TileData.Num() == 1 ? FIntPoint(0, 0) : Payload->TileIndex;
490 Если (FMultiCameraViewStateData::FPerTile* TileData = CameraData.TileData.Find(TileIndex))
492   Возвращает TileData->SceneViewStates[Payload->SceneViewIndex].GetReference()
495 Возвращает nullptr
```

<a id="sym-514733"></a>

## UMoviePipelineDeferredPassBase::GetExposureSceneViewStateInterface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 498 · function

```
FSceneViewStateInterface * UMoviePipelineDeferredPassBase::GetExposureSceneViewStateInterface(IViewCalcPayload * OptPayload,int32 CubeFaceIndex)
```

AST · строки 498–516

```
500 Объявляет — UE::MoviePipeline::FDeferredPassRenderStatePayload* Payload = (UE::MoviePipeline::FDeferredPassRenderStatePayload*)OptPayload;
501 Вызывает check(Payload)
504 Объявляет — int32 LocalCameraIndex = FMath::Clamp(Payload->CameraIndex, 0, Payload->CameraIndex);
507 Объявляет — FMultiCameraViewStateData& CameraData = CameraViewStateData[LocalCameraIndex];
508 Если (FMultiCameraViewStateData::FPerTile* TileData = CameraData.TileData.Find(FIntPoint(-1,-1)))
510   Возвращает TileData->SceneViewStates[0].GetReference()
512 Иначе
514   Возвращает nullptr
```

<a id="sym-514734"></a>

## UMoviePipelineDeferredPassBase::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 518 · function

```
void UMoviePipelineDeferredPassBase::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

AST · строки 518–564

```
523 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
525 Объявляет — const int32 NumCameras = GetNumCamerasToRender();
526 Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
528   Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
529   Записывает в PassIdentifierForCurrentCamera.Name значение PassIdentifier.Name
530   Записывает в PassIdentifierForCurrentCamera.CameraName значение GetCameraName(CameraIndex)
533   Если (bRenderMainPass)
535     Вызывает ExpectedRenderPasses.Add(PassIdentifierForCurrentCamera)
539   Объявляет — TArray<FString> RenderPasses;
540   Перебор — for (UMaterialInterface* Material : ActivePostProcessMaterials)
542     Если (Material)
544       Вызывает RenderPasses.Add(GetNameForPostProcessMaterial(Material))
548   Перебор — for (const FString& Pass : RenderPasses)
550     Вызывает ExpectedRenderPasses.Add(FMoviePipelinePassIdentifier(PassIdentifierForCurrentCamera.Name + Pass, PassIdentifierForCurrentCamera.CameraName))
554   Если (GetNumStencilLayers() > 0 && bAddDefaultLayer)
556     Вызывает ExpectedRenderPasses.Add(FMoviePipelinePassIdentifier(PassIdentifierForCurrentCamera.Name + TEXT("DefaultLayer"), PassIdentifierForCurrentCamera.CameraName))
559   Перебор — for (const FString& StencilLayerName : GetStencilLayerNames())
561     Вызывает ExpectedRenderPasses.Add(FMoviePipelinePassIdentifier(PassIdentifierForCurrentCamera.Name + StencilLayerName, PassIdentifierForCurrentCamera.CameraName))
```

<a id="sym-514735"></a>

## UMoviePipelineDeferredPassBase::AddViewExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 566 · function

```
void UMoviePipelineDeferredPassBase::AddViewExtensions(FSceneViewFamilyContext & InContext,FMoviePipelineRenderPassMetrics & InOutSampleState)
```

AST · строки 566–582

```
569 Если (InOutSampleState.OCIOConfiguration && InOutSampleState.OCIOConfiguration->bIsEnabled)
571   Объявляет — FOpenColorIODisplayConfiguration* OCIOConfigNew = const_cast<FMoviePipelineRenderPassMetrics&>(InOutSampleState).OCIOConfiguration;
572   Объявляет — FOpenColorIODisplayConfiguration& OCIOConfigCurrent = OCIOSceneViewExtension->GetDisplayConfiguration();
575   Если (OCIOConfigNew->ColorConfiguration.ConfigurationSource && OCIOConfigNew->ColorConfiguration.ConfigurationSource != OCIOConfigCurrent.ColorConfiguration.ConfigurationSource)
577     Вызывает OCIOSceneViewExtension->SetDisplayConfiguration(*OCIOConfigNew)
580   Вызывает InContext.ViewExtensions.Add(OCIOSceneViewExtension.ToSharedRef())
```

<a id="sym-514736"></a>

## UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 584 · function

```
void UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 584–846

```
587 Вызывает Super::RenderSample_GameThreadImpl(InSampleState)
589 Объявляет — const int32 NumCameras = GetNumCamerasToRender();
590 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
592 Цикл — for (int32 CameraIndex = 0; CameraIndex < NumCameras; CameraIndex++)
594   Объявляет — FMoviePipelinePassIdentifier PassIdentifierForCurrentCamera;
595   Записывает в PassIdentifierForCurrentCamera.Name значение PassIdentifier.Name
598   Объявляет — const int32 CameraIndexForRenderPass = GetCameraIndexForRenderPass(CameraIndex);
599   Записывает в PassIdentifierForCurrentCamera.CameraName значение GetCameraName(CameraIndex)
602   Если (bRenderMainPass)
605     Объявляет — bool bHasAutoExposurePass = CameraViewStateData.Num() && CameraViewStateData[0].TileData.Contains(FIntPoint(-1, -1));
608     Объявляет — bool bAutoExposurePass = bHasAutoExposurePass && InSampleState.TileIndexes.X == 0 && InSampleState.TileIndexes.Y == 0 && InSampleState.TemporalSampleIndex == 0 && InSampleState.SpatialSampleIndex == 0;
609     Объявляет — bool bActualPass = true;
611     Цикл с условием — while (bAutoExposurePass || bActualPass)
613       Объявляет — FMoviePipelineRenderPassMetrics InOutSampleState = GetRenderPassMetricsForCamera(CameraIndexForRenderPass, InSampleState);
615       Записывает в InOutSampleState.OutputState.CameraIndex значение CameraIndexForRenderPass
616       Записывает в InOutSampleState.OutputState.CameraNameOverride значение GetCameraNameOverride(CameraIndex)
618       Если (bAutoExposurePass)
621         Записывает в InOutSampleState.TileIndexes значение FIntPoint(-1, -1)
624       Объявляет — UE::MoviePipeline::FDeferredPassRenderStatePayload Payload;
625       Записывает в Payload.CameraIndex значение CameraIndexForRenderPass
626       Записывает в Payload.TileIndex значение InOutSampleState.TileIndexes
629       Записывает в Payload.SceneViewIndex значение 0
631       Объявляет — TSharedPtr<FSceneViewFamilyContext> ViewFamily = CalculateViewFamily(InOutSampleState, &Payload);
634       Объявляет — FSceneView* View = const_cast<FSceneView*>(ViewFamily->Views[0]);
635       Вызывает View->FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Empty()
636       Вызывает View->FinalPostProcessSettings.BufferVisualizationPipes.Empty()
638       Перебор — for (UMaterialInterface* Material : ActivePostProcessMaterials)
640         Если (Material)
642           Вызывает View->FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(Material)
646       Перебор — for (UMaterialInterface* VisMaterial : View->FinalPostProcessSettings.BufferVisualizationOverviewMaterials)
649         Если (InOutSampleState.bDiscardResult)
651           Переходит к следующей итерации — continue;
654         Объявляет — FMoviePipelinePassIdentifier LayerPassIdentifier = FMoviePipelinePassIdentifier(PassIdentifier.Name + GetNameForPostProcessMaterial(VisMaterial), PassIdentifierForCurrentCamera.CameraName);
656         Объявляет — auto BufferPipe = MakeShared<FImagePixelPipe, ESPMode::ThreadSafe>();
657         Записывает в BufferPipe->bIsExpecting32BitPixelData значение ActiveHighPrecisionPostProcessMaterials.Contains(VisMaterial)
658         Вызывает BufferPipe->AddEndpoint(MakeForwardingEndpoint(LayerPassIdentifier, InOutSampleState))
660         Вызывает View->FinalPostProcessSettings.BufferVisualizationPipes.Add(VisMaterial->GetFName(), BufferPipe)
664       Объявляет — int32 NumValidMaterials = View->FinalPostProcessSettings.BufferVisualizationPipes.Num();
665       Записывает в View->FinalPostProcessSettings.bBufferVisualizationDumpRequired значение NumValidMaterials > 0
668       Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(InOutSampleState.BackbufferSize, (IViewCalcPayload*)(&Payload));
669       Вызывает check(ViewRenderTarget.IsValid())
671       Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
672       Вызывает check(RenderTarget)
674       Объявляет — FCanvas Canvas = FCanvas(RenderTarget, nullptr, GetPipeline()->GetWorld(), View->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
675       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.Get())
677       Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
684       Если (bAutoExposurePass)
687         Записывает в bAutoExposurePass значение false
689       Иначе
692         Вызывает PostRendererSubmission(InOutSampleState, PassIdentifierForCurrentCamera, GetOutputFileSortingOrder(), Canvas)
695         Записывает в bActualPass значение false
704   Объявляет — FMoviePipelineRenderPassMetrics InOutSampleState = GetRenderPassMetricsForCamera(CameraIndexForRenderPass, InSampleState);
705   Записывает в InOutSampleState.OutputState.CameraIndex значение CameraIndexForRenderPass
706   Записывает в InOutSampleState.OutputState.CameraNameOverride значение GetCameraNameOverride(CameraIndex)
708   Операция — struct FStencilValues { FStencilValues() : bRenderCustomDepth(false) , StencilMask(ERendererStencilMask::ERSM_Default) , CustomStencil(0) { } bool bRenderCustomDepth; ERendererStencilMask StencilMask; int32 CustomStencil; }
723   Объявляет — TArray<FString> AllStencilLayerNames = GetStencilLayerNames();
724   Если (bAddDefaultLayer)
726     Вызывает AllStencilLayerNames.Add(TEXT("DefaultLayer"))
731   Объявляет — TMap<UPrimitiveComponent*, FStencilValues> PreviousValues;
732   Если (AllStencilLayerNames.Num() > 0)
734     Цикл — for (TActorIterator<AActor> ActorItr(GetWorld()); ActorItr; ++ActorItr)
736       Объявляет — AActor* Actor = *ActorItr;
737       Если (Actor)
739         Перебор — for (UActorComponent* Component : Actor->GetComponents())
741           Если (Component && Component->IsA<UPrimitiveComponent>())
743             Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
744             Объявляет — FStencilValues& Values = PreviousValues.Add(PrimitiveComponent);
745             Записывает в Values.StencilMask значение PrimitiveComponent->CustomDepthStencilWriteMask
746             Записывает в Values.CustomStencil значение PrimitiveComponent->CustomDepthStencilValue
747             Записывает в Values.bRenderCustomDepth значение PrimitiveComponent->bRenderCustomDepth
755   Цикл — for (int32 StencilLayerIndex = 0; StencilLayerIndex < AllStencilLayerNames.Num(); StencilLayerIndex++)
757     Объявляет — const FString& LayerName = AllStencilLayerNames[StencilLayerIndex];
758     Объявляет — FMoviePipelinePassIdentifier LayerPassIdentifier = FMoviePipelinePassIdentifier(PassIdentifierForCurrentCamera.Name + LayerName);
759     Записывает в LayerPassIdentifier.CameraName значение PassIdentifierForCurrentCamera.CameraName
762     Цикл — for (TActorIterator<AActor> ActorItr(GetWorld()); ActorItr; ++ActorItr)
764       Объявляет — AActor* Actor = *ActorItr;
765       Если (Actor)
771         Объявляет — bool bInLayer = true;
772         Если (bAddDefaultLayer && LayerName == TEXT("DefaultLayer"))
776           Записывает в bInLayer значение IsActorInAnyStencilLayer(Actor)
779         Иначе
782           Записывает в bInLayer значение IsActorInLayer(Actor, StencilLayerIndex)
785         Перебор — for (UActorComponent* Component : Actor->GetComponents())
787           Если (Component && Component->IsA<UPrimitiveComponent>())
789             Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
791             Вызывает PrimitiveComponent->SetCustomDepthStencilValue(bInLayer ? 1 : 0)
792             Вызывает PrimitiveComponent->SetCustomDepthStencilWriteMask(ERendererStencilMask::ERSM_Default)
793             Вызывает PrimitiveComponent->SetRenderCustomDepth(true)
800     Если (StencilLayerMaterial)
802       Объявляет — UE::MoviePipeline::FDeferredPassRenderStatePayload Payload;
803       Записывает в Payload.CameraIndex значение CameraIndexForRenderPass
804       Записывает в Payload.TileIndex значение InOutSampleState.TileIndexes
805       Записывает в Payload.SceneViewIndex значение StencilLayerIndex + (bRenderMainPass ? 1 : 0)
806       Объявляет — TSharedPtr<FSceneViewFamilyContext> ViewFamily = CalculateViewFamily(InOutSampleState, &Payload);
807       Объявляет — FSceneView* View = const_cast<FSceneView*>(ViewFamily->Views[0]);
810       Вызывает View->FinalPostProcessSettings.AddBlendable(StencilLayerMaterial, 1.0f)
811       Объявляет — IBlendableInterface* BlendableInterface = Cast<IBlendableInterface>(StencilLayerMaterial);
812       Вызывает BlendableInterface->OverrideBlendableSettings(*View, 1.f)
815       Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(InOutSampleState.BackbufferSize, (IViewCalcPayload*)(&Payload));
816       Вызывает check(ViewRenderTarget.IsValid())
818       Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
819       Вызывает check(RenderTarget)
821       Объявляет — FCanvas Canvas = FCanvas(RenderTarget, nullptr, GetPipeline()->GetWorld(), View->GetFeatureLevel(), FCanvas::CDM_DeferDrawing, 1.0f);
822       Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, ViewFamily.Get())
824       Вызывает ENQUEUE_RENDER_COMMAND(TransitionTextureSRVState)( [RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Transition our render target from a render target view to a shader resource view to allow the UMG preview material to read from this Render Target. RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel)); })
832       Вызывает PostRendererSubmission(InOutSampleState, LayerPassIdentifier, GetOutputFileSortingOrder() + 1, Canvas)
838   Перебор — for (TPair<UPrimitiveComponent*, FStencilValues>& KVP : PreviousValues)
840     Вызывает KVP.Key->SetCustomDepthStencilValue(KVP.Value.CustomStencil)
841     Вызывает KVP.Key->SetCustomDepthStencilWriteMask(KVP.Value.StencilMask)
842     Вызывает KVP.Key->SetRenderCustomDepth(KVP.Value.bRenderCustomDepth)
```

<a id="sym-514737"></a>

## UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::__anoneab2382d0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 679 · function

```
UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::__anoneab2382d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 679–682

```
678 Захват лямбды — [RenderTarget]
681 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-514738"></a>

## UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::FStencilValues::FStencilValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 710 · function

```
UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::FStencilValues::FStencilValues()
```

AST · строки 710–715

```
711 Инициализирует — : bRenderCustomDepth(false) , StencilMask(ERendererStencilMask::ERSM_Default) , CustomStencil(0)
714 Пустое тело функции.
```

<a id="sym-514739"></a>

## UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::__anoneab2382d0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 826 · function

```
UMoviePipelineDeferredPassBase::RenderSample_GameThreadImpl::__anoneab2382d0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 826–829

```
825 Захват лямбды — [RenderTarget]
828 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVGraphicsPixel))
```

<a id="sym-514740"></a>

## UMoviePipelineDeferredPassBase::OnTileStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 848 · function

```
void UMoviePipelineDeferredPassBase::OnTileStartImpl(FIntPoint TileIndexes)
```

AST · строки 848–861

```
850 Перебор — for (FMultiCameraViewStateData& CameraData : CameraViewStateData)
852   Если (CameraData.SystemMemoryMirror && bRenderMainPass)
854     Объявляет — FMultiCameraViewStateData::FPerTile* TileData = CameraData.TileData.Find(TileIndexes);
855     Если (TileData && TileData->SceneViewStates.Num())
857       Вызывает TileData->SceneViewStates[0].GetReference()->SystemMemoryMirrorRestore(CameraData.SystemMemoryMirror.Get())
```

<a id="sym-514741"></a>

## UMoviePipelineDeferredPassBase::OnTileEndImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 863 · function

```
void UMoviePipelineDeferredPassBase::OnTileEndImpl(FIntPoint TileIndexes)
```

AST · строки 863–876

```
865 Перебор — for (FMultiCameraViewStateData& CameraData : CameraViewStateData)
867   Если (CameraData.SystemMemoryMirror && bRenderMainPass)
869     Объявляет — FMultiCameraViewStateData::FPerTile* TileData = CameraData.TileData.Find(TileIndexes);
870     Если (TileData && TileData->SceneViewStates.Num())
872       Вызывает TileData->SceneViewStates[0].GetReference()->SystemMemoryMirrorBackup(CameraData.SystemMemoryMirror.Get())
```

<a id="sym-514742"></a>

## UMoviePipelineDeferredPassBase::MakeForwardingEndpoint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 878 · function

```
TFunction<void (TUniquePtr<FImagePixelData> &&)> UMoviePipelineDeferredPassBase::MakeForwardingEndpoint(const FMoviePipelinePassIdentifier InPassIdentifier,const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 878–953

```
884 Объявляет — TSharedPtr<FAccumulatorPool::FAccumulatorInstance, ESPMode::ThreadSafe> SampleAccumulator = nullptr;
886 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_WaitForAvailableAccumulator)
887 Записывает в SampleAccumulator значение AccumulatorPool->BlockAndGetAccumulator_GameThread(InSampleState.OutputState.OutputFrameNumber, InPassIdentifier)
890 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
891 Записывает в FramePayload->PassIdentifier значение InPassIdentifier
892 Записывает в FramePayload->SampleState значение InSampleState
893 Записывает в FramePayload->SortingOrder значение GetOutputFileSortingOrder() + 1
895 Объявляет — MoviePipeline::FImageSampleAccumulationArgs AccumulationArgs;
897 Записывает в AccumulationArgs.OutputMerger значение GetPipeline()->OutputBuilder
898 Записывает в AccumulationArgs.ImageAccumulator значение StaticCastSharedPtr<FImageOverlappedAccumulator>(SampleAccumulator->Accumulator)
899 Записывает в AccumulationArgs.bAccumulateAlpha значение bAccumulatorIncludesAlpha
902 Объявляет — auto Callback = [this, FramePayload, AccumulationArgs, SampleAccumulator](TUniquePtr<FImagePixelData>&& InPixelData) { // Transfer the framePayload to the returned data TUniquePtr<FImagePixelData> PixelDataWithPayload = nullptr; switch (InPixelData->GetType()) { case EImagePixelType::Color: { TImagePixelData<FColor>* SourceData = static_cast<TImagePixelData<FColor>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } case EImagePixelType::Float16: { TImagePixelData<FFloat16Color>* SourceData = static_cast<TImagePixelData<FFloat16Color>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FFloat16Color>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } case EImagePixelType::Float32: { TImagePixelData<FLinearColor>* SourceData = static_cast<TImagePixelData<FLinearColor>*>(InPixelData.Get()); PixelDataWithPayload = MakeUnique<TImagePixelData<FLinearColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload); break; } default: checkNoEntry(); } bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample(); bool bFirstSample = FramePayload->IsFirstTile() && FramePayload->IsFirstTemporalSample(); FMoviePipelineBackgroundAccumulateTask Task; // There may be other accumulations for this accumulator which need to be processed first Task.LastCompletionEvent = SampleAccumulator->TaskPrereq; FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(PixelDataWithPayload), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { SampleAccumulator->TaskPrereq = nullptr; SampleAccumulator->bIsActive = false; } }); SampleAccumulator->TaskPrereq = Event; this->OutstandingTasks.Add(Event); };
952 Возвращает Callback
```

<a id="sym-514743"></a>

## UMoviePipelineDeferredPassBase::MakeForwardingEndpoint::__anoneab2382d0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 903 · function

```
UMoviePipelineDeferredPassBase::MakeForwardingEndpoint::__anoneab2382d0302(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 903–950

```
902 Захват лямбды — [this, FramePayload, AccumulationArgs, SampleAccumulator]
905 Объявляет — TUniquePtr<FImagePixelData> PixelDataWithPayload = nullptr;
906 Выбор ветви — switch (InPixelData->GetType())
908   Ветка EImagePixelType::Color
910     Объявляет — TImagePixelData<FColor>* SourceData = static_cast<TImagePixelData<FColor>*>(InPixelData.Get());
911     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
912     Выходит из ближайшего цикла или switch — break;
914   Ветка EImagePixelType::Float16
916     Объявляет — TImagePixelData<FFloat16Color>* SourceData = static_cast<TImagePixelData<FFloat16Color>*>(InPixelData.Get());
917     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FFloat16Color>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
918     Выходит из ближайшего цикла или switch — break;
920   Ветка EImagePixelType::Float32
922     Объявляет — TImagePixelData<FLinearColor>* SourceData = static_cast<TImagePixelData<FLinearColor>*>(InPixelData.Get());
923     Записывает в PixelDataWithPayload значение MakeUnique<TImagePixelData<FLinearColor>>(InPixelData->GetSize(), MoveTemp(SourceData->Pixels), FramePayload)
924     Выходит из ближайшего цикла или switch — break;
926   Ветка default
927     Вызывает checkNoEntry()
930 Объявляет — bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample();
931 Объявляет — bool bFirstSample = FramePayload->IsFirstTile() && FramePayload->IsFirstTemporalSample();
933 Объявляет — FMoviePipelineBackgroundAccumulateTask Task;
935 Записывает в Task.LastCompletionEvent значение SampleAccumulator->TaskPrereq
937 Объявляет — FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(PixelDataWithPayload), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { SampleAccumulator->TaskPrereq = nullptr; SampleAccumulator->bIsActive = false; } });
947 Записывает в SampleAccumulator->TaskPrereq значение Event
949 Вызывает this->OutstandingTasks.Add(Event)
```

<a id="sym-514744"></a>

## UMoviePipelineDeferredPassBase::MakeForwardingEndpoint::__anoneab2382d0302::__anoneab2382d0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 938 · function

```
UMoviePipelineDeferredPassBase::MakeForwardingEndpoint::__anoneab2382d0302::__anoneab2382d0402()
```

Лямбда AST · строки 938–946

```
937 Захват лямбды — [PixelData = MoveTemp(PixelDataWithPayload), AccumulationArgs, bFinalSample, SampleAccumulator]
940 Вызывает MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs)
941 Если (bFinalSample)
943   Записывает в SampleAccumulator->TaskPrereq значение nullptr
944   Записывает в SampleAccumulator->bIsActive значение false
```

<a id="sym-514745"></a>

## UMoviePipelineDeferredPassBase::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 955 · function

```
UE::MoviePipeline::FImagePassCameraViewData UMoviePipelineDeferredPassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload) const
```

AST · строки 955–1004

```
957 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
958 Объявляет — const int32 NumCameras = GetNumCamerasToRender();
960 Если (NumCameras == 1)
963   Возвращает Super::GetCameraInfo(InOutSampleState, OptPayload)
965 Иначе
967   Объявляет — UE::MoviePipeline::FImagePassCameraViewData OutCameraData;
970   Объявляет — UCameraComponent* OutCamera = nullptr;
972   Вызывает GetPipeline()->GetSidecarCameraData(CurrentShot, InOutSampleState.OutputState.CameraIndex, OutCameraData.ViewInfo, &OutCamera)
973   Если (OutCamera)
976     Записывает в OutCameraData.ViewActor значение GetPipeline()->GetWorld()->GetFirstPlayerController()->GetViewTarget()
979     Объявляет — UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(OutCamera);
980     Если (CineCameraComponent)
983       Вызывает UE::MoviePipeline::GetMetadataFromCineCamera(CineCameraComponent, PassIdentifier.CameraName, PassIdentifier.Name, OutCameraData.FileMetadata)
986       Объявляет — FVector PreviousLocation = OutCameraData.ViewInfo.Location;
987       Объявляет — FRotator PreviousRotation = OutCameraData.ViewInfo.Rotation;
988       Если (OutCameraData.ViewInfo.PreviousViewTransform.IsSet())
990         Записывает в PreviousLocation значение OutCameraData.ViewInfo.PreviousViewTransform->GetLocation()
991         Записывает в PreviousRotation значение FRotator(OutCameraData.ViewInfo.PreviousViewTransform->GetRotation())
994       Вызывает UE::MoviePipeline::GetMetadataFromCameraLocRot(PassIdentifier.CameraName, PassIdentifier.Name, OutCameraData.ViewInfo.Location, OutCameraData.ViewInfo.Rotation, PreviousLocation, PreviousRotation, OutCameraData.FileMetadata)
997   Иначе
999     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to find Camera Component for Shot: %d CameraIndex: %d", GetPipeline()->GetCurrentShotIndex(), InOutSampleState.OutputState.CameraIndex)
1002   Возвращает OutCameraData
```

<a id="sym-514746"></a>

## UMoviePipelineDeferredPassBase::BlendPostProcessSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1006 · function

```
void UMoviePipelineDeferredPassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 1006–1033

```
1008 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
1009 Объявляет — const int32 NumCameras = GetNumCamerasToRender();
1012 Если (NumCameras == 1)
1015   Вызывает Super::BlendPostProcessSettings(InView, InOutSampleState, OptPayload)
1017 Иначе
1019   Объявляет — UCameraComponent* OutCamera = nullptr;
1020   Объявляет — FMinimalViewInfo OutViewInfo;
1022   Вызывает GetPipeline()->GetSidecarCameraData(CurrentShot, InOutSampleState.OutputState.CameraIndex, OutViewInfo, &OutCamera)
1023   Если (!OutCamera)
1026     Завершает вызов без значения
1030   Объявляет — FVector ViewLocation = OutCamera->GetComponentLocation();
1031   Вызывает UE::MoviePipeline::DoPostProcessBlend(ViewLocation, GetWorld(), OutViewInfo, InView)
```

<a id="sym-514747"></a>

## UMoviePipelineDeferredPassBase::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1036 · function

```
void UMoviePipelineDeferredPassBase::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState,const FMoviePipelinePassIdentifier InPassIdentifier,const int32 InSortingOrder,FCanvas & InCanvas)
```

AST · строки 1036–1199

```
1039 Если (InSampleState.bDiscardResult)
1041   Завершает вызов без значения
1047 Объявляет — MoviePipeline::FLetterboxData LetterboxData;
1049 Объявляет — APlayerCameraManager* PlayerCameraManager = GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager;
1050 Если (PlayerCameraManager && PlayerCameraManager->GetCameraCacheView().bConstrainAspectRatio)
1052   Объявляет — const FMinimalViewInfo CameraCache = PlayerCameraManager->GetCameraCacheView();
1053   Объявляет — UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
1054   Вызывает check(OutputSettings)
1057   Объявляет — const FIntPoint FullOutputSize = InSampleState.OverscannedResolution;
1059   Объявляет — const float OutputSizeAspectRatio = FullOutputSize.X / (float)FullOutputSize.Y;
1060   Объявляет — const float CameraAspectRatio = bAllowCameraAspectRatio ? CameraCache.AspectRatio : OutputSizeAspectRatio;
1063   Объявляет — const FIntPoint ConstrainedFullSize = CameraAspectRatio > OutputSizeAspectRatio ? FIntPoint(FullOutputSize.X, FMath::RoundToInt((double)FullOutputSize.X / (double)CameraAspectRatio)) : FIntPoint(FMath::RoundToInt(CameraAspectRatio * FullOutputSize.Y), FullOutputSize.Y);
1067   Объявляет — const FIntPoint TileViewMin = InSampleState.OverlappedOffset;
1068   Объявляет — const FIntPoint TileViewMax = TileViewMin + InSampleState.BackbufferSize;
1072   Объявляет — FIntPoint ConstrainedViewMin = (FullOutputSize - ConstrainedFullSize) / 2;
1073   Объявляет — FIntPoint ConstrainedViewMax = ConstrainedViewMin + ConstrainedFullSize;
1078   Записывает в LetterboxData.bDrawLetterboxBorder значение InSampleState.OverlappedPad != FIntPoint::ZeroValue
1079   Записывает в LetterboxData.FrameActiveArea значение FIntRect(ConstrainedViewMin, ConstrainedViewMax)
1083   Записывает в ConstrainedViewMin значение FIntPoint(FMath::Clamp(ConstrainedViewMin.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMin.Y, TileViewMin.Y, TileViewMax.Y))
1086   Записывает в ConstrainedViewMax значение FIntPoint(FMath::Clamp(ConstrainedViewMax.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMax.Y, TileViewMin.Y, TileViewMax.Y))
1091   Объявляет — const FIntPoint OffsetMin = ConstrainedViewMin - TileViewMin;
1092   Объявляет — const FIntPoint OffsetMax = TileViewMax - ConstrainedViewMax;
1094   Объявляет — const int32 AntiAliasMargin = LetterboxData.bDrawLetterboxBorder ? 1 : 0;
1096   Объявляет — const int32 LeftThickness = FMath::Max(OffsetMin.X - AntiAliasMargin, 0);
1097   Объявляет — const int32 RightThickness = FMath::Max(OffsetMax.X - AntiAliasMargin, 0);
1098   Объявляет — const int32 TopThickness = FMath::Max(OffsetMin.Y - AntiAliasMargin, 0);
1099   Объявляет — const int32 BottomThickness = FMath::Max(OffsetMax.Y - AntiAliasMargin, 0);
1103   Записывает в LetterboxData.LeftSamplePixelsClearedBeforeAccumulation значение LeftThickness
1104   Записывает в LetterboxData.RightSamplePixelsClearedBeforeAccumulation значение RightThickness
1105   Записывает в LetterboxData.TopSamplePixelsClearedBeforeAccumulation значение TopThickness
1106   Записывает в LetterboxData.BottomSamplePixelsClearedBeforeAccumulation значение BottomThickness
1109   Если (LeftThickness > 0)
1111     Вызывает InCanvas.DrawTile(0, 0, LeftThickness, InSampleState.BackbufferSize.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
1116   Если (RightThickness > 0)
1118     Вызывает InCanvas.DrawTile(InSampleState.BackbufferSize.X - RightThickness, 0, InSampleState.BackbufferSize.X, InSampleState.BackbufferSize.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
1123   Если (TopThickness > 0)
1125     Вызывает InCanvas.DrawTile(0, 0, InSampleState.BackbufferSize.X, TopThickness, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
1130   Если (BottomThickness > 0)
1132     Вызывает InCanvas.DrawTile(0, InSampleState.BackbufferSize.Y - BottomThickness, InSampleState.BackbufferSize.X, InSampleState.BackbufferSize.Y, 0.0f, 0.0f, 1.0f, 1.0f, FLinearColor::Black, nullptr, false)
1136   Вызывает InCanvas.Flush_GameThread(true)
1143 Объявляет — TSharedPtr<FAccumulatorPool::FAccumulatorInstance, ESPMode::ThreadSafe> SampleAccumulator = nullptr;
1145 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_WaitForAvailableAccumulator)
1146 Записывает в SampleAccumulator значение AccumulatorPool->BlockAndGetAccumulator_GameThread(InSampleState.OutputState.OutputFrameNumber, InPassIdentifier)
1149 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> FramePayload = MakeShared<FImagePixelDataPayload, ESPMode::ThreadSafe>();
1150 Записывает в FramePayload->PassIdentifier значение InPassIdentifier
1151 Записывает в FramePayload->SampleState значение InSampleState
1152 Записывает в FramePayload->SortingOrder значение InSortingOrder
1154 Объявляет — TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> LocalSurfaceQueue = GetOrCreateSurfaceQueue(InSampleState.BackbufferSize, (IViewCalcPayload*)(&FramePayload.Get()));
1156 Объявляет — MoviePipeline::FImageSampleAccumulationArgs AccumulationArgs;
1158 Записывает в AccumulationArgs.OutputMerger значение GetPipeline()->OutputBuilder
1159 Записывает в AccumulationArgs.ImageAccumulator значение StaticCastSharedPtr<FImageOverlappedAccumulator>(SampleAccumulator->Accumulator)
1160 Записывает в AccumulationArgs.bAccumulateAlpha значение bAccumulatorIncludesAlpha
1161 Записывает в AccumulationArgs.LetterboxData значение LetterboxData
1164 Объявляет — auto Callback = [this, FramePayload, AccumulationArgs, SampleAccumulator](TUniquePtr<FImagePixelData>&& InPixelData) { bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample(); bool bFirstSample = FramePayload->IsFirstTile() && FramePayload->IsFirstTemporalSample(); FMoviePipelineBackgroundAccumulateTask Task; // There may be other accumulations for this accumulator which need to be processed first Task.LastCompletionEvent = SampleAccumulator->TaskPrereq; FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { // Final sample has now been executed, break the pre-req chain and free the accumulator for reuse. SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } }); SampleAccumulator->TaskPrereq = Event; this->OutstandingTasks.Add(Event); };
1190 Объявляет — FRenderTarget* RenderTarget = InCanvas.GetRenderTarget();
1192 Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetResolveCommand)( [LocalSurfaceQueue, FramePayload, Callback, RenderTarget](FRHICommandListImmediate& RHICmdList) mutable { // Enqueue a encode for this frame onto our worker thread. LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback)); })
```

<a id="sym-514748"></a>

## UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1165 · function

```
UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0502(TUniquePtr<FImagePixelData>&& InPixelData)
```

Лямбда AST · строки 1165–1188

```
1164 Захват лямбды — [this, FramePayload, AccumulationArgs, SampleAccumulator]
1166 Объявляет — bool bFinalSample = FramePayload->IsLastTile() && FramePayload->IsLastTemporalSample();
1167 Объявляет — bool bFirstSample = FramePayload->IsFirstTile() && FramePayload->IsFirstTemporalSample();
1169 Объявляет — FMoviePipelineBackgroundAccumulateTask Task;
1171 Записывает в Task.LastCompletionEvent значение SampleAccumulator->TaskPrereq
1173 Объявляет — FGraphEventRef Event = Task.Execute([PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]() mutable { // Enqueue a encode for this frame onto our worker thread. MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs); if (bFinalSample) { // Final sample has now been executed, break the pre-req chain and free the accumulator for reuse. SampleAccumulator->bIsActive = false; SampleAccumulator->TaskPrereq = nullptr; } });
1185 Записывает в SampleAccumulator->TaskPrereq значение Event
1187 Вызывает this->OutstandingTasks.Add(Event)
```

<a id="sym-514749"></a>

## UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0502::__anoneab2382d0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1174 · function

```
UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0502::__anoneab2382d0602()
```

Лямбда AST · строки 1174–1184

```
1173 Захват лямбды — [PixelData = MoveTemp(InPixelData), AccumulationArgs, bFinalSample, SampleAccumulator]
1176 Вызывает MoviePipeline::AccumulateSample_TaskThread(MoveTemp(PixelData), AccumulationArgs)
1178 Если (bFinalSample)
1181   Записывает в SampleAccumulator->bIsActive значение false
1182   Записывает в SampleAccumulator->TaskPrereq значение nullptr
```

<a id="sym-514750"></a>

## UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1194 · function

```
UMoviePipelineDeferredPassBase::PostRendererSubmission::__anoneab2382d0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1194–1197

```
1193 Захват лямбды — [LocalSurfaceQueue, FramePayload, Callback, RenderTarget]
1196 Вызывает LocalSurfaceQueue->OnRenderTargetReady_RenderThread(RenderTarget->GetRenderTargetTexture(), FramePayload, MoveTemp(Callback))
```

<a id="sym-514751"></a>

## UMoviePipelineDeferredPassBase::IsAutoExposureAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1201 · function

```
bool UMoviePipelineDeferredPassBase::IsAutoExposureAllowed(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

AST · строки 1201–1205

```
1204 Возвращает (InSampleState.GetTileCount() == 1) || (CameraViewStateData.Num() && CameraViewStateData[0].TileData.Contains(FIntPoint(-1, -1)))
```

<a id="sym-514752"></a>

## UMoviePipelineDeferredPass_PathTracer::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1208 · function

```
FText UMoviePipelineDeferredPass_PathTracer::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

Возвращает результат NSLOCTEXT с аргументами  "MovieRenderPipeline", "DeferredBasePassSetting_FooterText_PathTracer", "Sampling for the Path Tracer is controlled by the Anti-Aliasing settings and the Reference Motion Blur setting.\n" "All other Path Tracer settings are taken from the Post Process settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1214

```
1209 Возвращает NSLOCTEXT( "MovieRenderPipeline", "DeferredBasePassSetting_FooterText_PathTracer", "Sampling for the Path Tracer is controlled by the Anti-Aliasing settings and the Reference Motion Blur setting.\n" "All other Path Tracer settings are taken from the Post Process settings.")
```

<a id="sym-514753"></a>

## UMoviePipelineDeferredPassBase::CheckIfPathTracerIsSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1217 · function

```
bool UMoviePipelineDeferredPassBase::CheckIfPathTracerIsSupported() const
```

AST · строки 1217–1229

```
1219 Объявляет — bool bSupportsPathTracing = false;
1220 Если (IsRayTracingEnabled())
1222   Объявляет — IConsoleVariable* PathTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing"));
1223   Если (PathTracingCVar)
1225     Записывает в bSupportsPathTracing значение PathTracingCVar->GetInt() != 0
1228 Возвращает bSupportsPathTracing
```

<a id="sym-514754"></a>

## UMoviePipelineDeferredPassBase::PathTracerValidationImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1231 · function

```
void UMoviePipelineDeferredPassBase::PathTracerValidationImpl()
```

AST · строки 1231–1241

```
1233 Объявляет — const bool bSupportsPathTracing = CheckIfPathTracerIsSupported();
1235 Если (!bSupportsPathTracing)
1237   Объявляет — const FText ValidationWarning = NSLOCTEXT("MovieRenderPipeline", "PathTracerValidation_Unsupported", "Path Tracing is currently not enabled for this project and this render pass will not work.");
1238   Вызывает ValidationResults.Add(ValidationWarning)
1239   Записывает в ValidationState значение EMoviePipelineValidationState::Warnings
```

<a id="sym-514755"></a>

## UMoviePipelineDeferredPass_PathTracer::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1243 · function

```
void UMoviePipelineDeferredPass_PathTracer::ValidateStateImpl()
```

AST · строки 1243–1247

```
1245 Вызывает Super::ValidateStateImpl()
1246 Вызывает PathTracerValidationImpl()
```

<a id="sym-514756"></a>

## UMoviePipelineDeferredPass_PathTracer::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1249 · function

```
void UMoviePipelineDeferredPass_PathTracer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 1249–1259

```
1251 Если (!CheckIfPathTracerIsSupported())
1253   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Cannot render a Path Tracer pass, Path Tracer is not enabled by this project.")
1254   Вызывает GetPipeline()->Shutdown(true)
1255   Завершает вызов без значения
1258 Вызывает Super::SetupImpl(InPassInitSettings)
```

<a id="sym-514757"></a>

## UMoviePipelineDeferredPass_PathTracer::CalculateViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1261 · function

```
TSharedPtr<FSceneViewFamilyContext> UMoviePipelineDeferredPass_PathTracer::CalculateViewFamily(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 1261–1268

```
1264 Записывает в InOutSampleState.SpatialShiftX значение 0
1265 Записывает в InOutSampleState.SpatialShiftY значение 0
1266 Записывает в InOutSampleState.OverlappedSubpixelShift значение FVector2d(0.5, 0.5)
1267 Возвращает Super::CalculateViewFamily(InOutSampleState, OptPayload)
```

<a id="sym-514758"></a>

## UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1270 · function

```
void UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 1270–1274

```
1272 Записывает в InTelemetry->bUsesPathTracer значение true
1273 Обновляет InTelemetry->bUsesPPMs операцией |= с Algo::AnyOf(AdditionalPostProcessMaterials, [](const FMoviePipelinePostProcessPass& Pass) { return Pass.bEnabled; })
```

<a id="sym-514759"></a>

## UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry::__anoneab2382d0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1273 · function

```
UMoviePipelineDeferredPass_PathTracer::UpdateTelemetry::__anoneab2382d0802(const FMoviePipelinePostProcessPass& Pass)
```

Лямбда AST · строки 1273–1273

```
1273 Захват лямбды — []
1273 Возвращает Pass.bEnabled
```

<a id="sym-514760"></a>

## UMoviePipelineDeferredPassBase::IsUsingDataLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1276 · function

```
bool UMoviePipelineDeferredPassBase::IsUsingDataLayers() const
```

AST · строки 1276–1288

```
1278 Объявляет — int32 NumDataLayers = 0;
1279 Перебор — for (FSoftObjectPath DataLayerAssetPath : DataLayers)
1281   Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
1282   Если (DataLayerAsset)
1284     Операция — NumDataLayers++
1287 Возвращает NumDataLayers > 0
```

<a id="sym-514761"></a>

## UMoviePipelineDeferredPassBase::GetNumStencilLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1290 · function

```
int32 UMoviePipelineDeferredPassBase::GetNumStencilLayers() const
```

AST · строки 1290–1307

```
1292 Если (IsUsingDataLayers())
1295   Объявляет — int32 NumDataLayers = 0;
1296   Перебор — for (FSoftObjectPath DataLayerAssetPath : DataLayers)
1298     Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
1299     Если (DataLayerAsset)
1301       Операция — NumDataLayers++
1304   Возвращает NumDataLayers
1306 Возвращает ActorLayers.Num()
```

<a id="sym-514762"></a>

## UMoviePipelineDeferredPassBase::GetStencilLayerNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1309 · function

```
TArray<FString> UMoviePipelineDeferredPassBase::GetStencilLayerNames() const
```

AST · строки 1309–1312

```
1311 Возвращает UniqueStencilLayerNames
```

<a id="sym-514763"></a>

## UMoviePipelineDeferredPassBase::GetValidDataLayerByIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1314 · function

```
FSoftObjectPath UMoviePipelineDeferredPassBase::GetValidDataLayerByIndex(const int32 InIndex) const
```

AST · строки 1314–1332

```
1316 Объявляет — int32 NumValidDataLayers = 0;
1317 Перебор — for (FSoftObjectPath DataLayerAssetPath : DataLayers)
1319   Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
1320   Если (DataLayerAsset)
1322     Если (InIndex == NumValidDataLayers)
1324       Возвращает DataLayerAssetPath
1327     Операция — NumValidDataLayers++
1331 Возвращает FSoftObjectPath()
```

<a id="sym-514764"></a>

## UMoviePipelineDeferredPassBase::IsActorInLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1334 · function

```
bool UMoviePipelineDeferredPassBase::IsActorInLayer(AActor * InActor,int32 InLayerIndex) const
```

AST · строки 1334–1352

```
1336 Если (IsUsingDataLayers())
1338   Объявляет — FSoftObjectPath DataLayerAssetPath = GetValidDataLayerByIndex(InLayerIndex);
1339   Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
1340   Если (DataLayerAsset)
1342     Возвращает InActor->ContainsDataLayer(DataLayerAsset)
1345 Иначе
1347   Объявляет — const FName& LayerName = ActorLayers[InLayerIndex].Name;
1348   Возвращает InActor->Layers.Contains(LayerName)
1351 Возвращает false
```

<a id="sym-514765"></a>

## UMoviePipelineDeferredPassBase::IsActorInAnyStencilLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1354 · function

```
bool UMoviePipelineDeferredPassBase::IsActorInAnyStencilLayer(AActor * InActor) const
```

AST · строки 1354–1386

```
1356 Объявляет — bool bInLayer = false;
1357 Если (IsUsingDataLayers())
1359   Перебор — for (FSoftObjectPath DataLayerAssetPath : DataLayers)
1361     Объявляет — UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(DataLayerAssetPath.TryLoad());
1362     Если (DataLayerAsset)
1364       Записывает в bInLayer значение !InActor->ContainsDataLayer(DataLayerAsset)
1366       Если (!bInLayer)
1368         Выходит из ближайшего цикла или switch — break;
1373 Иначе
1375   Перебор — for (const FActorLayer& AllLayer : ActorLayers)
1377     Записывает в bInLayer значение !InActor->Layers.Contains(AllLayer.Name)
1378     Если (!bInLayer)
1380       Выходит из ближайшего цикла или switch — break;
1385 Возвращает bInLayer
```

<a id="sym-514766"></a>

## UMoviePipelineDeferredPassBase::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1388 · function

```
void UMoviePipelineDeferredPassBase::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 1388–1392

```
1390 Записывает в InTelemetry->bUsesDeferred значение true
1391 Обновляет InTelemetry->bUsesPPMs операцией |= с Algo::AnyOf(AdditionalPostProcessMaterials, [](const FMoviePipelinePostProcessPass& Pass) { return Pass.bEnabled; })
```

<a id="sym-514767"></a>

## UMoviePipelineDeferredPassBase::UpdateTelemetry::__anoneab2382d0902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1391 · function

```
UMoviePipelineDeferredPassBase::UpdateTelemetry::__anoneab2382d0902(const FMoviePipelinePostProcessPass& Pass)
```

Лямбда AST · строки 1391–1391

```
1391 Захват лямбды — []
1391 Возвращает Pass.bEnabled
```

<a id="sym-514768"></a>

## UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1394 · function

```
FString UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial(const UMaterialInterface * InMaterial)
```

AST · строки 1394–1406

```
1396 Объявляет — FString MaterialName = InMaterial->GetName();
1399 Объявляет — const FMoviePipelinePostProcessPass* MatchingPass = Algo::FindByPredicate(AdditionalPostProcessMaterials, [InMaterial](const FMoviePipelinePostProcessPass& InPass) { return InPass.Material == InMaterial; });
1400 Если (MatchingPass && !MatchingPass->Name.IsEmpty())
1402   Записывает в MaterialName значение MatchingPass->Name
1405 Возвращает MaterialName
```

<a id="sym-514769"></a>

## UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial::__anoneab2382d0a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineDeferredPasses.cpp, строка 1399 · function

```
UMoviePipelineDeferredPassBase::GetNameForPostProcessMaterial::__anoneab2382d0a02(const FMoviePipelinePostProcessPass& InPass)
```

Лямбда AST · строки 1399–1399

```
1399 Захват лямбды — [InMaterial]
1399 Возвращает InPass.Material == InMaterial
```

<a id="sym-514770"></a>

## FExrMemStreamOut::FExrMemStreamOut

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 58 · function

```
FExrMemStreamOut::FExrMemStreamOut()
```

AST · строки 58–62

```
59 Инициализирует — : Imf::OStream("") , Pos(0)
61 Пустое тело функции.
```

<a id="sym-514771"></a>

## FExrMemStreamOut::write

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 65 · function

```
void FExrMemStreamOut::write(const char c[],int32 InN)
```

AST · строки 65–79

```
67 Объявляет — int64 SrcN = (int64)InN;
68 Объявляет — int64 DestPost = Pos + SrcN;
69 Если (DestPost > Data.Num())
71   Вызывает Data.AddUninitialized(DestPost - Data.Num())
74 Цикл — for (int64 i = 0; i < SrcN; ++i)
76   Записывает в Data[Pos + i] значение c[i]
78 Обновляет Pos операцией += с SrcN
```

<a id="sym-514772"></a>

## FExrMemStreamOut::tellp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 89 · function

```
uint64_t FExrMemStreamOut::tellp()
```

AST · строки 89–92

```
91 Возвращает Pos
```

<a id="sym-514773"></a>

## FExrMemStreamOut::seekp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 100 · function

```
void FExrMemStreamOut::seekp(uint64_t pos)
```

Выполняет присваивание Pos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в Pos значение pos
```

<a id="sym-514774"></a>

## FEXRImageWriteTask::RunTask

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 110 · function

```
bool FEXRImageWriteTask::RunTask()
```

AST · строки 110–120

```
112 Объявляет — bool bSuccess = WriteToDisk();
114 Если (OnCompleted)
116   Вызывает AsyncTask(ENamedThreads::GameThread, [bSuccess, LocalOnCompleted = MoveTemp(OnCompleted)] { LocalOnCompleted(bSuccess); })
119 Возвращает bSuccess
```

<a id="sym-514775"></a>

## FEXRImageWriteTask::RunTask::__anone8e792fd0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 116 · function

```
FEXRImageWriteTask::RunTask::__anone8e792fd0102
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [bSuccess, LocalOnCompleted = MoveTemp(OnCompleted)]
116 Вызывает LocalOnCompleted(bSuccess)
```

<a id="sym-514776"></a>

## FEXRImageWriteTask::OnAbandoned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 122 · function

```
void FEXRImageWriteTask::OnAbandoned()
```

AST · строки 122–128

```
124 Если (OnCompleted)
126   Вызывает AsyncTask(ENamedThreads::GameThread, [LocalOnCompleted = MoveTemp(OnCompleted)] { LocalOnCompleted(false); })
```

<a id="sym-514777"></a>

## FEXRImageWriteTask::OnAbandoned::__anone8e792fd0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 126 · function

```
FEXRImageWriteTask::OnAbandoned::__anone8e792fd0202
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [LocalOnCompleted = MoveTemp(OnCompleted)]
126 Вызывает LocalOnCompleted(false)
```

<a id="sym-514778"></a>

## FEXRImageWriteTask::GenerateFilePartsForResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 130 · function

```
bool FEXRImageWriteTask::GenerateFilePartsForResolution(const FIntPoint & Resolution,const TArray<FImagePixelData * > & InLayers,const EEXRCompressionFormat CompressionType,const FString & InPartName,FEXRPart & OutPart,TArray<TUniquePtr<FImagePixelData>> & OutQuantizedLayers)
```

AST · строки 130–297

```
133 Объявляет — auto GenerateHeader = [this, &InPartName] (const IMATH_NAMESPACE::Box2i& InDisplayWindow, const IMATH_NAMESPACE::Box2i& InDataWindow, const Imf::Compression CompressionType) -> Imf::Header { Imf::Header Header(InDisplayWindow, InDataWindow, 1, Imath::V2f(0, 0), 1, Imf::LineOrder::INCREASING_Y, CompressionType); if (bMultipart) { Header.setName(TCHAR_TO_ANSI(*InPartName)); Header.setType("scanlineimage"); } // Add all of the `FileMetadata` metadata into the header. AddFileMetadata(Header); return Header; };
150 Объявляет — bool bSuccess = false;
152 Записывает в OutPart.Scanlines значение bPadToDataWindowSize ? Height : Resolution.Y
154 Объявляет — const bool bIsCropRectValid = !CropRectangle.IsEmpty() && CropRectangle.Min.X >= 0 && CropRectangle.Min.Y >= 0 && CropRectangle.Max.X <= Width && CropRectangle.Max.Y <= Height;
159 Объявляет — const FIntPoint DisplayWindowRes = bIsCropRectValid ? CropRectangle.Size() : FIntPoint(Width, Height);
162 Объявляет — const FIntPoint DataWindowOffset = bIsCropRectValid ? CropRectangle.Min : FIntPoint::ZeroValue;
166 Объявляет — const FIntPoint ResolutionDiffOffset = bPadToDataWindowSize ? FIntPoint::ZeroValue : (FIntPoint(Width, Height) - Resolution) / 2;
167 Объявляет — const FIntPoint DataWindowResolution = bPadToDataWindowSize ? FIntPoint(Width, Height) : Resolution;
169 Объявляет — IMATH_NAMESPACE::V2i DataWindowTopLeft = IMATH_NAMESPACE::V2i(-DataWindowOffset.X + ResolutionDiffOffset.X, -DataWindowOffset.Y + ResolutionDiffOffset.Y);
170 Объявляет — IMATH_NAMESPACE::V2i DataWindowBottomRight = IMATH_NAMESPACE::V2i(DataWindowTopLeft.x + DataWindowResolution.X - 1, DataWindowTopLeft.y + DataWindowResolution.Y - 1);
173 Объявляет — IMATH_NAMESPACE::Box2i DataWindow = IMATH_NAMESPACE::Box2i(DataWindowTopLeft, DataWindowBottomRight);
178 Объявляет — IMATH_NAMESPACE::Box2i DisplayWindow = IMATH_NAMESPACE::Box2i(IMATH_NAMESPACE::V2i(0, 0),IMATH_NAMESPACE::V2i(DisplayWindowRes.X - 1, DisplayWindowRes.Y - 1));
180 Операция — static_assert(static_cast<uint8>(EEXRCompressionFormat::Max) == Imf::Compression::NUM_COMPRESSION_METHODS);
181 Объявляет — Imf::Compression FileCompression = static_cast<Imf::Compression>(CompressionType);
183 Записывает в OutPart.Header значение GenerateHeader(DisplayWindow, DataWindow, FileCompression)
186 Если (FileCompression == Imf::Compression::DWAA_COMPRESSION || FileCompression == Imf::Compression::DWAB_COMPRESSION)
189   Записывает в OutPart.Header.dwaCompressionLevel() значение static_cast<float>(CompressionLevel)
192 Если (ColorSpaceChromaticities.Num() > 0)
194   Если (ensureMsgf(ColorSpaceChromaticities.Num() == 4, TEXT("Four chromaticity coordinates expected.")))
196     Объявляет — Imf::Chromaticities Chromaticities = { IMATH_NAMESPACE::V2f((float)ColorSpaceChromaticities[0].X, (float)ColorSpaceChromaticities[0].Y), IMATH_NAMESPACE::V2f((float)ColorSpaceChromaticities[1].X, (float)ColorSpaceChromaticities[1].Y), IMATH_NAMESPACE::V2f((float)ColorSpaceChromaticities[2].X, (float)ColorSpaceChromaticities[2].Y), IMATH_NAMESPACE::V2f((float)ColorSpaceChromaticities[3].X, (float)ColorSpaceChromaticities[3].Y), };
202     Вызывает Imf::addChromaticities(OutPart.Header, Chromaticities)
207 Перебор — for (FImagePixelData* Layer : InLayers)
209   Объявляет — uint8 RawBitDepth = Layer->GetBitDepth();
210   Вызывает check(RawBitDepth == 8 || RawBitDepth == 16 || RawBitDepth == 32)
212   Если (!bPadToDataWindowSize && !ensureAlwaysMsgf(Layer->GetSize().X == Resolution.X && Layer->GetSize().Y == Resolution.Y, TEXT("Skipping layer due to mismatched width/height from rest of EXR file!")))
214     Переходит к следующей итерации — continue;
217   Объявляет — void const* RawDataPtr = nullptr;
218   Объявляет — int64 RawDataSize;
219   Записывает в bSuccess значение Layer->GetRawData(RawDataPtr, RawDataSize)
220   Если (!bSuccess)
222     Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
223     Выходит из ближайшего цикла или switch — break;
226   Объявляет — const bool bNeedsInflation = Layer->GetSize().X < Width || Layer->GetSize().Y < Height;
227   Если (bPadToDataWindowSize && bNeedsInflation)
229     Объявляет — const FIntPoint InflateOffset = (Layer->GetSize() - FIntPoint(Width, Height)) / 2;
230     Объявляет — const FIntRect InflateRect = FIntRect(InflateOffset.X, InflateOffset.Y, InflateOffset.X + Width, InflateOffset.Y + Height);
232     Выбор ветви — switch (Layer->GetType())
234       Ветка EImagePixelType::Color
236         Объявляет — TAsyncCropImage<FColor> CropImagePreprocessor(InflateRect);
237         Вызывает CropImagePreprocessor(Layer)
238         Вызывает OutQuantizedLayers.Add(MoveTemp(CropImagePreprocessor.OutCroppedImage))
240         Выходит из ближайшего цикла или switch — break;
242       Ветка EImagePixelType::Float16
244         Объявляет — TAsyncCropImage<FFloat16Color> CropImagePreprocessor(InflateRect);
245         Вызывает CropImagePreprocessor(Layer)
246         Вызывает OutQuantizedLayers.Add(MoveTemp(CropImagePreprocessor.OutCroppedImage))
248         Выходит из ближайшего цикла или switch — break;
250       Ветка EImagePixelType::Float32
252         Объявляет — TAsyncCropImage<FLinearColor> CropImagePreprocessor(InflateRect);
253         Вызывает CropImagePreprocessor(Layer)
254         Вызывает OutQuantizedLayers.Add(MoveTemp(CropImagePreprocessor.OutCroppedImage))
256         Выходит из ближайшего цикла или switch — break;
259     Объявляет — FString LayerName = LayerNames.FindOrAdd(Layer);
260     Если (LayerName.Len() > 0)
262       Вызывает LayerNames.Add(OutQuantizedLayers.Last().Get(), LayerName)
265     Записывает в Layer значение OutQuantizedLayers.Last().Get()
268   Выбор ветви — switch (RawBitDepth)
270     Ветка 8
272       Объявляет — TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(Layer, 16);
273       Вызывает OutQuantizedLayers.Add(MoveTemp(QuantizedPixelData))
276       Объявляет — FString LayerName = LayerNames.FindOrAdd(Layer);
277       Если (LayerName.Len() > 0)
279         Вызывает LayerNames.Add(OutQuantizedLayers.Last().Get(), LayerName)
282       Записывает в OutPart.BytesWritten значение CompressRaw<Imf::HALF>(OutPart.Header, OutPart.FrameBuffer, OutQuantizedLayers.Last().Get())
284       Выходит из ближайшего цикла или switch — break;
285     Ветка 16
286       Записывает в OutPart.BytesWritten значение CompressRaw<Imf::HALF>(OutPart.Header, OutPart.FrameBuffer, Layer)
287       Выходит из ближайшего цикла или switch — break;
288     Ветка 32
289       Записывает в OutPart.BytesWritten значение CompressRaw<Imf::FLOAT>(OutPart.Header, OutPart.FrameBuffer, Layer)
290       Выходит из ближайшего цикла или switch — break;
291     Ветка default
292       Вызывает checkNoEntry()
296 Возвращает bSuccess
```

<a id="sym-514779"></a>

## FEXRImageWriteTask::GenerateFilePartsForResolution::__anone8e792fd0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 135 · function

```
Imf::Header FEXRImageWriteTask::GenerateFilePartsForResolution::__anone8e792fd0302(const IMATH_NAMESPACE::Box2i& InDisplayWindow, const IMATH_NAMESPACE::Box2i& InDataWindow, const Imf::Compression CompressionType)
```

Лямбда AST · строки 135–148

```
133 Захват лямбды — [this, &InPartName]
136 Объявляет — Imf::Header Header(InDisplayWindow, InDataWindow, 1, Imath::V2f(0, 0), 1, Imf::LineOrder::INCREASING_Y, CompressionType);
138 Если (bMultipart)
140   Вызывает Header.setName(TCHAR_TO_ANSI(*InPartName))
141   Вызывает Header.setType("scanlineimage")
145 Вызывает AddFileMetadata(Header)
147 Возвращает Header
```

<a id="sym-514780"></a>

## FEXRImageWriteTask::WriteToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 299 · function

```
bool FEXRImageWriteTask::WriteToDisk()
```

AST с фрагментами · строки 299–433

```
302 Объявляет — const TCHAR* FormatExtension = TEXT(".exr");
303 Если (FormatExtension && !Filename.EndsWith(FormatExtension))
305   Записывает в Filename значение FPaths::GetBaseFilename(Filename, false) + FormatExtension
308 Объявляет — bool bSuccess = EnsureWritableFile();
310 Если (bSuccess)
312   Вызывает PreProcess()
314   Объявляет — FExrMemStreamOut OutputFile;
315   Объявляет — TArray<FEXRPart> Parts;
318   Объявляет — TArray<TUniquePtr<FImagePixelData>> QuantizedLayers;
320   Если (bMultipart)
322     Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); ++LayerIndex)
324       Объявляет — FEXRPart Part;
325       Объявляет — TUniquePtr<FImagePixelData>& Layer = Layers[LayerIndex];
326       Объявляет — FString PartName = LayerNames.Contains(Layer.Get()) ? LayerNames[Layer.Get()] : TEXT("FinalImage");
329       Объявляет — const bool bUsingPerLayerCompressionType = CompressionByLayer.Num() == Layers.Num();
330       Объявляет — const EEXRCompressionFormat LayerCompressionType = bUsingPerLayerCompressionType ? CompressionByLayer[LayerIndex] : Compression;
332       Если (!GenerateFilePartsForResolution(Layer->GetSize(), { Layer.Get() }, LayerCompressionType, PartName, Part, QuantizedLayers))
334         Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "There was an error writing layer '%ls' to the EXR file. The pixel format may not be compatible with this image type, or there was a resolution mismatch.", *LayerNames[Layer.Get()])
335         Записывает в bSuccess значение false
336         Выходит из ближайшего цикла или switch — break;
339       Вызывает Parts.Add(Part)
342   Иначе
344     Объявляет — FEXRPart Part;
345     Объявляет — TArray<FImagePixelData*> LayerRawPtrs;
346     Вызывает Algo::Transform(Layers, LayerRawPtrs, [](const TUniquePtr<FImagePixelData>& Layer) { return Layer.Get(); })
348     Если (!GenerateFilePartsForResolution(FIntPoint(Width, Height), LayerRawPtrs, Compression, TEXT("FinalImage"), Part, QuantizedLayers))
350       Записывает в bSuccess значение false
352     Иначе
354       Вызывает Parts.Add(Part)
358   Если (Parts.Num() == 0)
360     Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to write any layers to EXR file. The pixel format may not be compatible with this image type, or there was a resolution mismatch.")
361     Возвращает false
364   Объявляет — const int64 TotalBytesWritten = Algo::Accumulate(Parts, int64(0), [](int64 Sum, const FEXRPart& Part) { return Sum + Part.BytesWritten; });
365   Если (!ensureMsgf(TotalBytesWritten >= 0, TEXT("Invalid estimated EXR byte count: %lld"), TotalBytesWritten))
367     Возвращает false
370   Вызывает OutputFile.Data.Reserve(TotalBytesWritten)
379   Ветка препроцессора — #if WITH_EDITOR
380     Фрагмент с неоднозначным синтаксисом — try
383   Если (bMultipart)
385     Объявляет — TArray<Imf::Header> Headers;
386     Вызывает Algo::Transform(Parts, Headers, [](const FEXRPart& Part) { return Part.Header; })
388     Объявляет — Imf::Header* HeaderData = Headers.GetData();
389     Объявляет — const int32 HeaderCount = Headers.Num();
391     Объявляет — Imf::MultiPartOutputFile ImfMultiPartFile(OutputFile, HeaderData, HeaderCount);
392     Цикл — for (int32 PartIdx = 0; PartIdx < Parts.Num(); ++PartIdx)
394       Объявляет — FEXRPart& Part = Parts[PartIdx];
396       Объявляет — Imf::OutputPart OutputPart(ImfMultiPartFile, PartIdx);
397       Вызывает OutputPart.setFrameBuffer(Part.FrameBuffer)
398       Вызывает OutputPart.writePixels(Part.Scanlines)
401   Иначе
403     Если (Parts.Num() > 1)
405       Вызывает UE_LOGF(LogMovieRenderPipelineIO, Warning, "Multiple headers were created which is only supported for multi-part EXR files, only the first header will be used")
408     Объявляет — Imf::OutputFile ImfFile(OutputFile, Parts[0].Header);
409     Вызывает ImfFile.setFrameBuffer(Parts[0].FrameBuffer)
410     Вызывает ImfFile.writePixels(Parts[0].Scanlines)
413   Ветка препроцессора — #if WITH_EDITOR
414     Вложенное определение — catch (const IEX_NAMESPACE::BaseExc& Exception)
421   Если (bSuccess)
423     Записывает в bSuccess значение FFileHelper::SaveArrayToFile(OutputFile.Data, *Filename)
427 Если (!bSuccess)
429   Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to write image to '%ls'. The pixel format may not be compatible with this image type, or there was an error writing to that filename.", *Filename)
432 Возвращает bSuccess
```

<a id="sym-514781"></a>

## FEXRImageWriteTask::WriteToDisk::__anone8e792fd0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 346 · function

```
FEXRImageWriteTask::WriteToDisk::__anone8e792fd0402(const TUniquePtr<FImagePixelData>& Layer)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — []
346 Возвращает Layer.Get()
```

<a id="sym-514782"></a>

## FEXRImageWriteTask::WriteToDisk::__anone8e792fd0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 364 · function

```
FEXRImageWriteTask::WriteToDisk::__anone8e792fd0502(int64 Sum, const FEXRPart& Part)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — []
364 Возвращает Sum + Part.BytesWritten
```

<a id="sym-514783"></a>

## FEXRImageWriteTask::WriteToDisk::__anone8e792fd0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 386 · function

```
FEXRImageWriteTask::WriteToDisk::__anone8e792fd0602(const FEXRPart& Part)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает Part.Header
```

<a id="sym-514784"></a>

## GetChannelName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 435 · function

```
FString GetChannelName(const FString & InLayerName,const int32 InChannelIndex,const ERGBFormat InFormat)
```

AST · строки 435–477

```
437 Объявляет — const int32 MaxChannels = 4;
438 Объявляет — static const char* RGBAChannelNames[] = { "R", "G", "B", "A" };
439 Объявляет — static const char* BGRAChannelNames[] = { "B", "G", "R", "A" };
440 Объявляет — static const char* GrayChannelNames[] = { "G" };
441 Вызывает check(InChannelIndex < MaxChannels)
443 Объявляет — const char** ChannelNames = BGRAChannelNames;
445 Выбор ветви — switch (InFormat)
447   Ветка ERGBFormat::RGBA
448   Ветка ERGBFormat::RGBAF
450     Записывает в ChannelNames значение RGBAChannelNames
452     Выходит из ближайшего цикла или switch — break;
453   Ветка ERGBFormat::BGRA
455     Записывает в ChannelNames значение BGRAChannelNames
457     Выходит из ближайшего цикла или switch — break;
458   Ветка ERGBFormat::Gray
459   Ветка ERGBFormat::GrayF
461     Вызывает check(InChannelIndex < UE_ARRAY_COUNT(GrayChannelNames))
462     Записывает в ChannelNames значение GrayChannelNames
464     Выходит из ближайшего цикла или switch — break;
465   Ветка default
466     Вызывает checkNoEntry()
469 Если (InLayerName.Len() > 0)
471   Возвращает FString::Printf(TEXT("%s.%hs"), *InLayerName, ChannelNames[InChannelIndex])
473 Иначе
475   Возвращает FString(ChannelNames[InChannelIndex])
```

<a id="sym-514785"></a>

## GetComponentWidth

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 479 · function

```
int32 GetComponentWidth(const EImagePixelType InPixelType)
```

AST · строки 479–490

```
481 Выбор ветви — switch (InPixelType)
483   Ветка EImagePixelType::Color
483     Возвращает 1
484   Ветка EImagePixelType::Float16
484     Возвращает 2
485   Ветка EImagePixelType::Float32
485     Возвращает 4
486   Ветка default
487     Вызывает checkNoEntry()
489 Возвращает 1
```

<a id="sym-514786"></a>

## FEXRImageWriteTask::CompressRaw

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 493 · function

```
int64 FEXRImageWriteTask::CompressRaw(Imf::Header & InHeader,Imf::FrameBuffer & InFrameBuffer,FImagePixelData * InLayer)
```

AST · строки 493–530

```
495 Объявляет — void const* RawDataPtr = nullptr;
496 Объявляет — int64 RawDataSize;
498 Если (InLayer->GetRawData(RawDataPtr, RawDataSize) == false)
500   Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
501   Возвращает 0
506 Объявляет — FString& LayerName = LayerNames.FindOrAdd(InLayer);
507 Объявляет — int32 NumChannels = InLayer->GetNumChannels();
508 Объявляет — int32 ComponentWidth = GetComponentWidth(InLayer->GetType());
509 Объявляет — int32 LayerWidth = InLayer->GetSize().X;
510 Объявляет — int32 LayerHeight = InLayer->GetSize().Y;
512 Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
514   Объявляет — FString ChannelName = GetChannelName(LayerName, Channel, InLayer->GetPixelLayout());
517   Вызывает InHeader.channels().insert(TCHAR_TO_ANSI(*ChannelName), Imf::Channel(OutputFormat))
518   Объявляет — IMATH_NAMESPACE::Box2i& DataWindow = InHeader.dataWindow();
521   Вызывает InFrameBuffer.insert(TCHAR_TO_ANSI(*ChannelName), // Name Imf::Slice::Make(OutputFormat, // Type (char*)RawDataPtr + (ComponentWidth * Channel), // Data Start (offset by component to match interleave) DataWindow, ComponentWidth * NumChannels, // xStride LayerWidth * ComponentWidth * NumChannels))
529 Возвращает int64(LayerWidth) * int64(LayerHeight) * NumChannels * int64(OutputFormat == 2 ? 4 : 2)
```

<a id="sym-514787"></a>

## FEXRImageWriteTask::EnsureWritableFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 532 · function

```
bool FEXRImageWriteTask::EnsureWritableFile()
```

AST · строки 532–557

```
534 Объявляет — FString Directory = FPaths::GetPath(Filename);
536 Если (!IFileManager::Get().DirectoryExists(*Directory))
538   Вызывает IFileManager::Get().MakeDirectory(*Directory)
542 Если (IFileManager::Get().FileSize(*Filename) == -1)
544   Возвращает true
547 Иначе
547   Если (bOverwriteFile && FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename))
549     Возвращает true
552   Иначе
554     Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to write image to '%ls'. Should Overwrite: %d - If we should have overwritten the file, we failed to delete the file. If we shouldn't have overwritten the file the file already exists so we can't replace it.", *Filename, bOverwriteFile)
555     Возвращает false
```

<a id="sym-514788"></a>

## FEXRImageWriteTask::AddFileMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 559 · function

```
void FEXRImageWriteTask::AddFileMetadata(Imf::Header & InHeader)
```

AST · строки 559–567

```
561 Объявляет — static const FName RTTIExtensionModuleName("UEOpenExrRTTI");
562 Объявляет — IOpenExrRTTIModule* OpenExrModule = FModuleManager::LoadModulePtr<IOpenExrRTTIModule>(RTTIExtensionModuleName);
563 Если (OpenExrModule)
565   Вызывает OpenExrModule->AddFileMetadata(FileMetadata, InHeader)
```

<a id="sym-514789"></a>

## FEXRImageWriteTask::PreProcess

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 569 · function

```
void FEXRImageWriteTask::PreProcess()
```

AST · строки 569–589

```
571 Если (PixelPreprocessors.IsEmpty())
573   Завершает вызов без значения
576 Цикл — for (int32 LayerIdx = 0; LayerIdx < Layers.Num(); ++LayerIdx)
578   Если (const TArray<FPixelPreProcessor>* LayerPixelPreprocessorsPtr = PixelPreprocessors.Find(LayerIdx))
580     Перебор — for (const FPixelPreProcessor& PreProcessor : *LayerPixelPreprocessorsPtr)
584       Объявляет — FImagePixelData* Data = Layers[LayerIdx].Get();
585       Вызывает PreProcessor(Data)
```

<a id="sym-514790"></a>

## UE::MoviePipeline::GetDisplayGamutType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 595 · function

```
TPair<UE::Color::EColorSpace,FString> UE::MoviePipeline::GetDisplayGamutType(EDisplayColorGamut InDisplayGamut)
```

AST · строки 595–609

```
597 Выбор ветви — switch (InDisplayGamut)
599   Ветка EDisplayColorGamut::sRGB_D65
599     Возвращает { UE::Color::EColorSpace::sRGB, TEXT("sRGB") }
600   Ветка EDisplayColorGamut::DCIP3_D65
600     Возвращает { UE::Color::EColorSpace::P3DCI, TEXT("P3DCI") }
601   Ветка EDisplayColorGamut::Rec2020_D65
601     Возвращает { UE::Color::EColorSpace::Rec2020, TEXT("Rec2020") }
602   Ветка EDisplayColorGamut::ACES_D60
602     Возвращает { UE::Color::EColorSpace::ACESAP0, TEXT("ACESAP0") }
603   Ветка EDisplayColorGamut::ACEScg_D60
603     Возвращает { UE::Color::EColorSpace::ACESAP1, TEXT("ACESAP1") }
605   Ветка default
606     Вызывает checkNoEntry()
607     Возвращает {}
```

<a id="sym-514791"></a>

## UE::MoviePipeline::UpdateColorSpaceMetadataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 611 · function

```
void UE::MoviePipeline::UpdateColorSpaceMetadataImpl(const FEXRColorSpaceMetadata & InColorSpaceMetadata,FEXRImageWriteTask & InOutImageTask)
```

AST · строки 611–623

```
613 Если (!InColorSpaceMetadata.SourceName.IsEmpty())
615   Вызывает InOutImageTask.FileMetadata.Add("unreal/colorSpace/source", InColorSpaceMetadata.SourceName)
617 Если (!InColorSpaceMetadata.DestinationName.IsEmpty())
619   Вызывает InOutImageTask.FileMetadata.Add("unreal/colorSpace/destination", InColorSpaceMetadata.DestinationName)
622 Записывает в InOutImageTask.ColorSpaceChromaticities значение InColorSpaceMetadata.Chromaticities
```

<a id="sym-514792"></a>

## UE::MoviePipeline::UpdateColorSpaceMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 625 · function

```
void UE::MoviePipeline::UpdateColorSpaceMetadata(const FOpenColorIOColorConversionSettings & InConversionSettings,FEXRImageWriteTask & InOutImageTask)
```

AST · строки 625–657

```
627 Объявляет — FEXRColorSpaceMetadata ColorSpaceMetadata;
629 Если (InConversionSettings.IsValid())
632   Если (InConversionSettings.IsDisplayView())
634     Выбор ветви — switch (InConversionSettings.DisplayViewDirection)
636       Ветка EOpenColorIOViewTransformDirection::Forward
637         Записывает в ColorSpaceMetadata.SourceName значение InConversionSettings.SourceColorSpace.ToString()
638         Записывает в ColorSpaceMetadata.DestinationName значение InConversionSettings.DestinationDisplayView.ToString()
639         Выходит из ближайшего цикла или switch — break;
640       Ветка EOpenColorIOViewTransformDirection::Inverse
641         Записывает в ColorSpaceMetadata.SourceName значение InConversionSettings.DestinationDisplayView.ToString()
642         Записывает в ColorSpaceMetadata.DestinationName значение InConversionSettings.SourceColorSpace.ToString()
643         Выходит из ближайшего цикла или switch — break;
645       Ветка default
646         Вызывает checkNoEntry()
649   Иначе
651     Записывает в ColorSpaceMetadata.SourceName значение InConversionSettings.SourceColorSpace.ToString()
652     Записывает в ColorSpaceMetadata.DestinationName значение InConversionSettings.DestinationColorSpace.ToString()
656 Вызывает UpdateColorSpaceMetadataImpl(ColorSpaceMetadata, InOutImageTask)
```

<a id="sym-514793"></a>

## UE::MoviePipeline::UpdateColorSpaceMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 659 · function

```
void UE::MoviePipeline::UpdateColorSpaceMetadata(ESceneCaptureSource InSceneCaptureSource,FEXRImageWriteTask & InOutImageTask)
```

AST · строки 659–691

```
661 Объявляет — FEXRColorSpaceMetadata ColorSpaceMetadata;
663 Выбор ветви — switch (InSceneCaptureSource)
665   Ветка SCS_FinalColorLDR
666   Ветка SCS_FinalToneCurveHDR
669     Объявляет — TPair<UE::Color::EColorSpace, FString> ColorSpaceType = GetDisplayGamutType(HDRGetDefaultDisplayColorGamut());
670     Объявляет — UE::Color::FColorSpace OutputCS = UE::Color::FColorSpace(ColorSpaceType.Key);
672     Записывает в ColorSpaceMetadata.DestinationName значение ColorSpaceType.Value
673     Записывает в ColorSpaceMetadata.Chromaticities значение { OutputCS.GetRedChromaticity(), OutputCS.GetGreenChromaticity(), OutputCS.GetBlueChromaticity(), OutputCS.GetWhiteChromaticity() }
674     Выходит из ближайшего цикла или switch — break;
676   Ветка SCS_SceneColorHDR
677   Ветка SCS_SceneColorHDRNoAlpha
678   Ветка SCS_FinalColorHDR
679   Ветка SCS_BaseColor
682     Объявляет — const UE::Color::FColorSpace& WCS = UE::Color::FColorSpace::GetWorking();
683     Записывает в ColorSpaceMetadata.Chromaticities значение { WCS.GetRedChromaticity(), WCS.GetGreenChromaticity(), WCS.GetBlueChromaticity(), WCS.GetWhiteChromaticity() }
684     Выходит из ближайшего цикла или switch — break;
686   Ветка default
687     Выходит из ближайшего цикла или switch — break;
690 Вызывает UpdateColorSpaceMetadataImpl(ColorSpaceMetadata, InOutImageTask)
```

<a id="sym-514794"></a>

## UMoviePipelineImageSequenceOutput_EXR::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 695 · function

```
void UMoviePipelineImageSequenceOutput_EXR::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

AST · строки 695–864

```
697 Если (!bMultilayer)
701   Вызывает Super::OnReceiveImageDataImpl(InMergedOutputFrame)
702   Завершает вызов без значения
704 Вызывает check(InMergedOutputFrame)
707 Объявляет — static const FName RTTIExtensionModuleName("UEOpenExrRTTI");
708 Вызывает FModuleManager::Get().LoadModule(RTTIExtensionModuleName)
711 Объявляет — UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
712 Вызывает check(OutputSettings)
716 Объявляет — FIntPoint MaximumResolution = FIntPoint::ZeroValue;
717 Перебор — for (TPair<FMoviePipelinePassIdentifier, TUniquePtr<FImagePixelData>>& RenderPassData : InMergedOutputFrame->ImageOutputData)
719   Записывает в MaximumResolution.X значение FMath::Max(MaximumResolution.X, RenderPassData.Value->GetSize().X)
720   Записывает в MaximumResolution.Y значение FMath::Max(MaximumResolution.Y, RenderPassData.Value->GetSize().Y)
723 Объявляет — FString OutputDirectory = OutputSettings->OutputDirectory.Path;
726 Объявляет — FString FinalFilePath;
727 Объявляет — FString FrameTemplatedFilePath;
728 Объявляет — FMoviePipelineFormatArgs FinalFormatArgs;
729 Объявляет — FString FinalImageSequenceFileName;
730 Объявляет — FString ClipName;
731 Объявляет — const TCHAR* Extension = TEXT("exr");
733 Объявляет — FString FileNameFormatString = OutputSettings->FileNameFormat;
737 Объявляет — const bool bIncludeRenderPass = false;
738 Объявляет — const bool bTestFrameNumber = true;
740 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber)
743 Объявляет — TMap<FString, FString> FormatOverrides;
744 Вызывает FormatOverrides.Add(TEXT("render_pass"), TEXT(""))
745 Вызывает FormatOverrides.Add(TEXT("ext"), Extension)
748 Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameFormatString, FormatOverrides, FinalImageSequenceFileName, FinalFormatArgs, &InMergedOutputFrame->FrameOutputState, -InMergedOutputFrame->FrameOutputState.ShotOutputFrameNumber)
750 Объявляет — FString FilePathFormatString = OutputDirectory / FileNameFormatString;
751 Вызывает GetPipeline()->ResolveFilenameFormatArguments(FilePathFormatString, FormatOverrides, FinalFilePath, FinalFormatArgs, &InMergedOutputFrame->FrameOutputState)
753 Если (FPaths::IsRelative(FinalFilePath))
755   Записывает в FinalFilePath значение FPaths::ConvertRelativePathToFull(FinalFilePath)
759 Объявляет — const FString FrameTemplatedFormatString = MoviePipeline::GetFrameTemplatedFilePath(FilePathFormatString);
760 Вызывает GetPipeline()->ResolveFilenameFormatArguments(FrameTemplatedFormatString, FormatOverrides, FrameTemplatedFilePath, FinalFormatArgs, &InMergedOutputFrame->FrameOutputState)
762 Если (FPaths::IsRelative(FrameTemplatedFilePath))
764   Записывает в FrameTemplatedFilePath значение FPaths::ConvertRelativePathToFull(FrameTemplatedFilePath)
768 Вызывает UE::MoviePipeline::RemoveFrameNumberFormatStrings(FileNameFormatString, true)
769 Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameFormatString, FormatOverrides, ClipName, FinalFormatArgs, &InMergedOutputFrame->FrameOutputState)
770 Вызывает ClipName.RemoveFromEnd(Extension)
771 Вызывает ClipName.RemoveFromEnd(".")
776 Объявляет — const bool bPadToDataWindowSize = !bMultipart || UE::MoviePipeline::CVarMoviePipelinePadLayersForMultiPartEXR.GetValueOnGameThread();
777 Объявляет — TUniquePtr<FEXRImageWriteTask> MultiLayerImageTask = MakeUnique<FEXRImageWriteTask>();
778 Записывает в MultiLayerImageTask->Filename значение FinalFilePath
779 Записывает в MultiLayerImageTask->bMultipart значение bMultipart
780 Записывает в MultiLayerImageTask->bPadToDataWindowSize значение bPadToDataWindowSize
781 Записывает в MultiLayerImageTask->Compression значение Compression
787 Объявляет — TMap<FString, FStringFormatArg> NewFileMetdataMap;
788 Перебор — for (const TPair<FString, FString>& Metadata : FinalFormatArgs.FileMetadata)
790   Вызывает NewFileMetdataMap.Add(Metadata.Key, Metadata.Value)
792 Записывает в MultiLayerImageTask->FileMetadata значение NewFileMetdataMap
796 Объявляет — UMoviePipelineColorSetting* ColorSetting = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineColorSetting>();
797 Если (ColorSetting && ColorSetting->OCIOConfiguration.bIsEnabled)
799   Вызывает UE::MoviePipeline::UpdateColorSpaceMetadata(ColorSetting->OCIOConfiguration.ColorConfiguration, *MultiLayerImageTask)
801 Иначе
803   Объявляет — ESceneCaptureSource SceneCaptureSource = (ColorSetting && ColorSetting->bDisableToneCurve) ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR;
804   Вызывает UE::MoviePipeline::UpdateColorSpaceMetadata(SceneCaptureSource, *MultiLayerImageTask)
807 Объявляет — int32 LayerIndex = 0;
808 Объявляет — bool bRequiresTransparentOutput = false;
809 Объявляет — int32 ShotIndex = 0;
810 Перебор — for (TPair<FMoviePipelinePassIdentifier, TUniquePtr<FImagePixelData>>& RenderPassData : InMergedOutputFrame->ImageOutputData)
813   Объявляет — TUniquePtr<FImagePixelData> PixelData = RenderPassData.Value->CopyImageData();
814   Объявляет — FImagePixelDataPayload* Payload = RenderPassData.Value->GetPayload<FImagePixelDataPayload>();
815   Записывает в ShotIndex значение Payload->SampleState.OutputState.ShotIndex
819   Если (LayerIndex == 0)
822     Записывает в bRequiresTransparentOutput значение Payload->bRequireTransparentOutput
823     Записывает в MultiLayerImageTask->OverscanPercentage значение Payload->SampleState.OverscanPercentage
824     Записывает в MultiLayerImageTask->CropRectangle значение Payload->SampleState.CropRectangle
826   Иначе
831     Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[ShotIndex];
832     Объявляет — UMoviePipelineCameraSetting* CameraSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineCameraSetting>(CurrentShot);
833     Объявляет — int32 NumCameras = CameraSettings->bRenderAllCameras ? CurrentShot->SidecarCameras.Num() : 1;
835     Объявляет — FString CombinedName;
836     Если (NumCameras == 1)
838       Записывает в CombinedName значение RenderPassData.Key.Name
840     Иначе
842       Записывает в CombinedName значение FString::Printf(TEXT("%s_%s"), *RenderPassData.Key.Name, *RenderPassData.Key.CameraName)
844     Вызывает MultiLayerImageTask->LayerNames.FindOrAdd(PixelData.Get(), CombinedName)
847   Записывает в MultiLayerImageTask->Width значение MaximumResolution.X
848   Записывает в MultiLayerImageTask->Height значение MaximumResolution.Y
849   Вызывает MultiLayerImageTask->Layers.Add(MoveTemp(PixelData))
850   Операция — LayerIndex++
853 Объявляет — MoviePipeline::FMoviePipelineOutputFutureData OutputData;
854 Записывает в OutputData.Shot значение GetPipeline()->GetActiveShotList()[ShotIndex]
855 Записывает в OutputData.PassIdentifier значение FMoviePipelinePassIdentifier(TEXT(""))
856 Записывает в OutputData.OriginSettingClass значение GetClass()
857 Записывает в OutputData.FilePath значение FinalFilePath
858 Записывает в OutputData.FrameTemplatedFilePath значение FrameTemplatedFilePath
859 Вызывает GetPipeline()->AddOutputFuture(ImageWriteQueue->Enqueue(MoveTemp(MultiLayerImageTask)), OutputData)
861 Ветка препроцессора — #if WITH_EDITOR
862   Вызывает GetPipeline()->AddFrameToOutputMetadata(ClipName, FinalImageSequenceFileName, InMergedOutputFrame->FrameOutputState, Extension, bRequiresTransparentOutput)
```

<a id="sym-514795"></a>

## UMoviePipelineImageSequenceOutput_EXR::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineEXROutput.cpp, строка 868 · function

```
void UMoviePipelineImageSequenceOutput_EXR::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 868–878

```
870 Если (bMultilayer)
872   Записывает в InTelemetry->bUsesMultiEXR значение true
874 Иначе
876   Записывает в InTelemetry->bUsesEXR значение true
```

<a id="sym-514796"></a>

## UMoviePipelineImagePassBase::GetViewShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 37 · function

```
void UMoviePipelineImagePassBase::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 37–41

```
39 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
40 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Lit
```

<a id="sym-514797"></a>

## UMoviePipelineImagePassBase::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 43 · function

```
void UMoviePipelineImagePassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 43–49

```
45 Вызывает Super::SetupImpl(InPassInitSettings)
48 Вызывает ViewState.Allocate(InPassInitSettings.FeatureLevel)
```

<a id="sym-514798"></a>

## UMoviePipelineImagePassBase::WaitUntilTasksComplete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 51 · function

```
void UMoviePipelineImagePassBase::WaitUntilTasksComplete()
```

AST · строки 51–67

```
53 Вызывает GetPipeline()->SetPreviewTexture(nullptr)
56 Перебор — for (TPair<FIntPoint, TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>> SurfaceQueueIt : SurfaceQueues)
58   Если (SurfaceQueueIt.Value.IsValid())
60     Вызывает SurfaceQueueIt.Value->Shutdown()
65 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(OutstandingTasks, ENamedThreads::GameThread)
66 Вызывает OutstandingTasks.Reset()
```

<a id="sym-514799"></a>

## UMoviePipelineImagePassBase::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 69 · function

```
void UMoviePipelineImagePassBase::TeardownImpl()
```

AST · строки 69–90

```
71 Перебор — for (TPair<FIntPoint, TWeakObjectPtr<UTextureRenderTarget2D>>& TileRenderTargetIt : TileRenderTargets)
73   Если (TileRenderTargetIt.Value.IsValid())
75     Вызывает TileRenderTargetIt.Value->RemoveFromRoot()
79 Вызывает SurfaceQueues.Empty()
80 Вызывает TileRenderTargets.Empty()
82 Объявляет — FSceneViewStateInterface* Ref = ViewState.GetReference();
83 Если (Ref)
85   Вызывает Ref->ClearMIDPool()
87 Вызывает ViewState.Destroy()
89 Вызывает Super::TeardownImpl()
```

<a id="sym-514800"></a>

## UMoviePipelineImagePassBase::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 92 · function

```
void UMoviePipelineImagePassBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 92–102

```
94 Вызывает Super::AddReferencedObjects(InThis, Collector)
96 Объявляет — UMoviePipelineImagePassBase& This = *CastChecked<UMoviePipelineImagePassBase>(InThis);
97 Объявляет — FSceneViewStateInterface* Ref = This.ViewState.GetReference();
98 Если (Ref)
100   Вызывает Ref->AddReferencedObjects(Collector)
```

<a id="sym-514801"></a>

## UMoviePipelineImagePassBase::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 104 · function

```
void UMoviePipelineImagePassBase::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 104–117

```
106 Вызывает Super::RenderSample_GameThreadImpl(InSampleState)
109 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_WaitForAvailableSurface)
110 Перебор — for(TPair<FIntPoint, TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>> SurfaceQueueIt : SurfaceQueues)
112   Если (SurfaceQueueIt.Value.IsValid())
114     Вызывает SurfaceQueueIt.Value->BlockUntilAnyAvailable()
```

<a id="sym-514802"></a>

## UMoviePipelineImagePassBase::GetOrCreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 119 · function

```
TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineImagePassBase::GetOrCreateViewRenderTarget(const FIntPoint & InSize,IViewCalcPayload * OptPayload)
```

AST · строки 119–130

```
121 Если (const TWeakObjectPtr<UTextureRenderTarget2D>* ExistViewRenderTarget = TileRenderTargets.Find(InSize))
123   Возвращает *ExistViewRenderTarget
126 Объявляет — const TWeakObjectPtr<UTextureRenderTarget2D> NewViewRenderTarget = CreateViewRenderTargetImpl(InSize, OptPayload);
127 Вызывает TileRenderTargets.Emplace(InSize, NewViewRenderTarget)
129 Возвращает NewViewRenderTarget
```

<a id="sym-514803"></a>

## UMoviePipelineImagePassBase::GetOrCreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 132 · function

```
TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineImagePassBase::GetOrCreateSurfaceQueue(const FIntPoint & InSize,IViewCalcPayload * OptPayload)
```

AST · строки 132–143

```
134 Если (const TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>* ExistSurfaceQueue = SurfaceQueues.Find(InSize))
136   Возвращает *ExistSurfaceQueue
139 Объявляет — const TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> NewSurfaceQueue = CreateSurfaceQueueImpl(InSize, OptPayload);
140 Вызывает SurfaceQueues.Emplace(InSize, NewSurfaceQueue)
142 Возвращает NewSurfaceQueue
```

<a id="sym-514804"></a>

## UMoviePipelineImagePassBase::CreateViewRenderTargetImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 145 · function

```
TWeakObjectPtr<UTextureRenderTarget2D> UMoviePipelineImagePassBase::CreateViewRenderTargetImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

AST · строки 145–166

```
147 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> NewTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
148 Записывает в NewTarget->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
153 Записывает в NewTarget->TargetGamma значение UTextureRenderTarget::GetDefaultDisplayGamma()
156 Вызывает NewTarget->InitCustomFormat(InSize.X, InSize.Y, EPixelFormat::PF_FloatRGBA, false)
157 Вызывает NewTarget->AddToRoot()
163 Вызывает GetPipeline()->SetPreviewTexture(NewTarget.Get())
165 Возвращает NewTarget
```

<a id="sym-514805"></a>

## UMoviePipelineImagePassBase::CreateSurfaceQueueImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 168 · function

```
TSharedPtr<FMoviePipelineSurfaceQueue,ESPMode::ThreadSafe> UMoviePipelineImagePassBase::CreateSurfaceQueueImpl(const FIntPoint & InSize,IViewCalcPayload * OptPayload) const
```

AST · строки 168–173

```
170 Объявляет — TSharedPtr<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe> SurfaceQueue = MakeShared<FMoviePipelineSurfaceQueue, ESPMode::ThreadSafe>(InSize, EPixelFormat::PF_FloatRGBA, 3, true);
172 Возвращает SurfaceQueue
```

<a id="sym-514806"></a>

## UMoviePipelineImagePassBase::CalculateViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 175 · function

```
TSharedPtr<FSceneViewFamilyContext> UMoviePipelineImagePassBase::CalculateViewFamily(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 175–425

```
177 Объявляет — const FMoviePipelineFrameOutputState::FTimeData& TimeData = InOutSampleState.OutputState.TimeData;
179 Объявляет — FEngineShowFlags ShowFlags = FEngineShowFlags(EShowFlagInitMode::ESFIM_Game);
180 Объявляет — EViewModeIndex ViewModeIndex;
181 Вызывает GetViewShowFlags(ShowFlags, ViewModeIndex)
182 Вызывает MoviePipelineRenderShowFlagOverride(ShowFlags)
183 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> ViewRenderTarget = GetOrCreateViewRenderTarget(InOutSampleState.BackbufferSize, OptPayload);
184 Вызывает check(ViewRenderTarget.IsValid())
186 Объявляет — FRenderTarget* RenderTarget = ViewRenderTarget->GameThread_GetRenderTargetResource();
188 Объявляет — TSharedPtr<FSceneViewFamilyContext> OutViewFamily = MakeShared<FSceneViewFamilyContext>(FSceneViewFamily::ConstructionValues( RenderTarget, GetPipeline()->GetWorld()->Scene, ShowFlags) .SetTime(FGameTime::CreateUndilated(TimeData.WorldSeconds, TimeData.FrameDeltaTime)) .SetRealtimeUpdate(true));
195 Записывает в OutViewFamily->SceneCaptureSource значение InOutSampleState.SceneCaptureSource
196 Записывает в OutViewFamily->bWorldIsPaused значение InOutSampleState.bWorldIsPaused
197 Записывает в OutViewFamily->ViewMode значение ViewModeIndex
198 Записывает в OutViewFamily->bOverrideVirtualTextureThrottle значение true
201 Если (!GetPipeline()->bHasRenderedFirstViewThisFrame)
203   Записывает в GetPipeline()->bHasRenderedFirstViewThisFrame значение true
205   Записывает в OutViewFamily->bIsFirstViewInMultipleViewFamily значение true
206   Записывает в OutViewFamily->bAdditionalViewFamily значение false
208 Иначе
210   Записывает в OutViewFamily->bIsFirstViewInMultipleViewFamily значение false
211   Записывает в OutViewFamily->bAdditionalViewFamily значение true
214 Объявляет — const bool bIsPerspective = true;
215 Вызывает ApplyViewMode(OutViewFamily->ViewMode, bIsPerspective, OutViewFamily->EngineShowFlags)
217 Вызывает EngineShowFlagOverride(ESFIM_Game, OutViewFamily->ViewMode, OutViewFamily->EngineShowFlags, false)
219 Объявляет — const UMoviePipelineExecutorShot* Shot = GetPipeline()->GetActiveShotList()[InOutSampleState.OutputState.ShotIndex];
221 Перебор — for (UMoviePipelineGameOverrideSetting* OverrideSetting : GetPipeline()->FindSettingsForShot<UMoviePipelineGameOverrideSetting>(Shot))
223   Если (OverrideSetting->bOverrideVirtualTextureFeedbackFactor)
225     Записывает в OutViewFamily->VirtualTextureFeedbackFactor значение OverrideSetting->VirtualTextureFeedbackFactor
230 Объявляет — const bool bAutoExposurePass = (InOutSampleState.TileIndexes.X == -1) && (InOutSampleState.TileIndexes.Y == -1);
231 Объявляет — const bool bScreenPercentageSupported = IsScreenPercentageSupported() && !bAutoExposurePass;
235 Если (bAutoExposurePass)
237   Записывает в OutViewFamily->EngineShowFlags.ScreenPercentage значение false
238   Записывает в OutViewFamily->EngineShowFlags.MotionBlur значение false
242 Если (bScreenPercentageSupported)
245   Перебор — for (UMoviePipelineViewFamilySetting* Setting : GetPipeline()->FindSettingsForShot<UMoviePipelineViewFamilySetting>(Shot))
247     Вызывает Setting->SetupViewFamily(*OutViewFamily)
252 Если (OutViewFamily->GetScreenPercentageInterface() == nullptr)
254   Вызывает OutViewFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(*OutViewFamily, bScreenPercentageSupported ? InOutSampleState.GlobalScreenPercentageFraction : 1.f))
257 Объявляет — int32 ViewCount = InOutSampleState.bAutoExposureCubePass ? 6 : 1;
258 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewCount; ViewIndex++)
261   Записывает в InOutSampleState.AutoExposureCubeFace значение ViewIndex
264   Объявляет — FSceneView* View = GetSceneViewForSampleState(OutViewFamily.Get(), /*InOut*/ InOutSampleState, OptPayload);
266   Вызывает SetupViewForViewModeOverride(View)
270   Записывает в View->OverrideFrameIndexValue значение InOutSampleState.FrameIndex
271   Записывает в View->OverrideOutputFrameIndexValue значение InOutSampleState.OutputState.OutputFrameNumber
272   Записывает в View->bCameraCut значение InOutSampleState.bCameraCut
273   Записывает в View->bIsOfflineRender значение true
274   Записывает в View->AntiAliasingMethod значение IsAntiAliasingSupported() ? InOutSampleState.AntiAliasingMethod : EAntiAliasingMethod::AAM_None
278   Объявляет — FFrameRate OutputFrameRate = GetPipeline()->GetPipelinePrimaryConfig()->GetEffectiveFrameRate(GetPipeline()->GetTargetSequence());
282   Записывает в View->FinalPostProcessSettings.MotionBlurTargetFPS значение FMath::RoundToInt(OutputFrameRate.AsDecimal() / FMath::Max(SMALL_NUMBER, InOutSampleState.OutputState.TimeData.TimeDilation))
283   Записывает в View->FinalPostProcessSettings.MotionBlurAmount значение InOutSampleState.OutputState.TimeData.MotionBlurFraction
284   Записывает в View->FinalPostProcessSettings.MotionBlurMax значение 100.f
285   Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurAmount значение true
286   Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurTargetFPS значение true
287   Записывает в View->FinalPostProcessSettings.bOverride_MotionBlurMax значение true
290   Если (FMath::IsNearlyZero(InOutSampleState.OutputState.TimeData.MotionBlurFraction))
292     Вызывает OutViewFamily->EngineShowFlags.SetMotionBlur(false)
297   Объявляет — const bool bAutoExposureAllowed = IsAutoExposureAllowed(InOutSampleState);
300   Если (!bAutoExposureAllowed && (View->FinalPostProcessSettings.AutoExposureMethod != EAutoExposureMethod::AEM_Manual))
303     Объявляет — const URendererSettings* RenderSettings = GetDefault<URendererSettings>();
304     Если (RenderSettings->bDefaultFeatureAutoExposure != false)
306       Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Camera Auto Exposure Method not supported by one or more render passes. Change the Auto Exposure Method to Manual!")
307       Записывает в View->FinalPostProcessSettings.AutoExposureMethod значение EAutoExposureMethod::AEM_Manual
313 Вызывает OutViewFamily->ViewExtensions.Append(GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(GetWorld()->Scene)))
315 Вызывает AddViewExtensions(*OutViewFamily, InOutSampleState)
317 Перебор — for (auto ViewExt : OutViewFamily->ViewExtensions)
319   Вызывает ViewExt->SetupViewFamily(*OutViewFamily.Get())
323 Записывает в OutViewFamily->bIsMainViewFamily значение true
326 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewCount; ViewIndex++)
328   Объявляет — FSceneView* View = const_cast<FSceneView*>(OutViewFamily->Views[ViewIndex]);
330   Цикл — for (int ViewExt = 0; ViewExt < OutViewFamily->ViewExtensions.Num(); ViewExt++)
332     Вызывает OutViewFamily->ViewExtensions[ViewExt]->SetupView(*OutViewFamily.Get(), *View)
339   Объявляет — bool bMethodWasUnsupported = false;
340   Если (View->AntiAliasingMethod == AAM_TemporalAA && !SupportsGen4TAA(View->GetShaderPlatform()))
342     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "TAA was requested but this hardware does not support it.")
343     Записывает в bMethodWasUnsupported значение true
345   Иначе
345     Если (View->AntiAliasingMethod == AAM_TSR && !SupportsTSR(View->GetShaderPlatform()))
347       Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "TSR was requested but this hardware does not support it.")
348       Записывает в bMethodWasUnsupported значение true
351   Если (bMethodWasUnsupported)
353     Записывает в View->AntiAliasingMethod значение AAM_None
361   Объявляет — bool bApplyProjectionJitter = !OutViewFamily->EngineShowFlags.PathTracing && !IsTemporalAccumulationBasedMethod(View->AntiAliasingMethod);
364   Если (bApplyProjectionJitter)
366     Вызывает View->ViewMatrices.HackAddTemporalAAProjectionJitter(InOutSampleState.ProjectionMatrixJitterAmount)
371   Если (OutViewFamily->EngineShowFlags.PathTracing)
384     Объявляет — const bool bAccumulateSpatialSamplesOnly = OutViewFamily->EngineShowFlags.MotionBlur || InOutSampleState.GetTileCount() > 1;
386     Объявляет — const int32 SampleCount = bAccumulateSpatialSamplesOnly ? InOutSampleState.SpatialSampleCount : InOutSampleState.TemporalSampleCount * InOutSampleState.SpatialSampleCount;
387     Объявляет — const int32 SampleIndex = bAccumulateSpatialSamplesOnly ? InOutSampleState.SpatialSampleIndex : InOutSampleState.TemporalSampleIndex * InOutSampleState.SpatialSampleCount + InOutSampleState.SpatialSampleIndex;
392     Записывает в View->FinalPostProcessSettings.bOverride_PathTracingSamplesPerPixel значение true
393     Записывает в View->FinalPostProcessSettings.PathTracingSamplesPerPixel значение SampleCount
396     Записывает в View->bForcePathTracerReset значение SampleIndex == 0
399     Обновляет InOutSampleState.bDiscardResult операцией |= с !(SampleIndex == SampleCount - 1)
406   Если (InOutSampleState.GetTileCount() > 1)
408     Записывает в View->bForceCameraVisibilityReset значение true
415   Объявляет — float EffectivePrimaryResolutionFraction = 1.f / InOutSampleState.TileCounts.X;
416   Записывает в View->MaterialTextureMipBias значение FMath::Log2(EffectivePrimaryResolutionFraction)
420   Обновляет View->MaterialTextureMipBias операцией += с InOutSampleState.TextureSharpnessBias
424 Возвращает OutViewFamily
```

<a id="sym-514807"></a>

## UMoviePipelineImagePassBase::SetupViewForViewModeOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 427 · function

```
void UMoviePipelineImagePassBase::SetupViewForViewModeOverride(FSceneView * View)
```

Передаёт управление UE::MovieRenderPipeline::UpdateSceneViewForShowFlags с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает UE::MovieRenderPipeline::UpdateSceneViewForShowFlags(View)
```

<a id="sym-514808"></a>

## UMoviePipelineImagePassBase::OnFrameStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 432 · function

```
void UMoviePipelineImagePassBase::OnFrameStartImpl()
```

AST · строки 432–451

```
434 Вызывает Super::OnFrameStartImpl()
443 Цикл — for (auto Iter = SurfaceQueues.CreateIterator(); Iter; ++Iter)
445   Если (Iter->Value->IsStale())
447     Вызывает Iter->Value->Shutdown()
448     Вызывает Iter.RemoveCurrent()
```

<a id="sym-514809"></a>

## UMoviePipelineImagePassBase::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 453 · function

```
void UMoviePipelineImagePassBase::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

AST · строки 453–457

```
455 Вызывает Super::GatherOutputPassesImpl(ExpectedRenderPasses)
456 Вызывает ExpectedRenderPasses.Add(PassIdentifier)
```

<a id="sym-514810"></a>

## ComputeAutoExposureCubeCaptureSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 460 · function

```
int32 ComputeAutoExposureCubeCaptureSize(FIntPoint Resolution)
```

AST · строки 460–463

```
462 Возвращает AlignDown(FMath::Min(Resolution.X / 3, Resolution.Y / 2), 8)
```

<a id="sym-514811"></a>

## UMoviePipelineImagePassBase::GetSceneViewForSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 465 · function

```
FSceneView * UMoviePipelineImagePassBase::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 465–706

```
467 Объявляет — APlayerController* LocalPlayerController = GetPipeline()->GetWorld()->GetFirstPlayerController();
469 Объявляет — int32 TileSizeX;
470 Объявляет — int32 TileSizeY;
473 Объявляет — const bool bAutoExposurePass = (InOutSampleState.TileIndexes.X == -1) && (InOutSampleState.TileIndexes.Y == -1);
475 Если (bAutoExposurePass)
477   Если (InOutSampleState.bAutoExposureCubePass)
479     Объявляет — int32 CubeCaptureSize = ComputeAutoExposureCubeCaptureSize(InOutSampleState.BackbufferSize);
480     Вызывает check(CubeCaptureSize > 0)
482     Записывает в TileSizeX значение CubeCaptureSize
483     Записывает в TileSizeY значение CubeCaptureSize
485   Иначе
489     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TileSizeX = InOutSampleState.EffectiveOutputResolution.X / InOutSampleState.TileCounts.X;
491     Записывает в TileSizeY значение InOutSampleState.EffectiveOutputResolution.Y / InOutSampleState.TileCounts.Y
492     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(TileSizeX <= InOutSampleState.BackbufferSize.X);
495     Вызывает check(TileSizeY <= InOutSampleState.BackbufferSize.Y)
498   Записывает в InOutSampleState.OverscanPercentage значение 0.0f
500 Иначе
502   Записывает в TileSizeX значение InOutSampleState.BackbufferSize.X
503   Записывает в TileSizeY значение InOutSampleState.BackbufferSize.Y
506 Объявляет — UE::MoviePipeline::FImagePassCameraViewData CameraInfo = GetCameraInfo(InOutSampleState, OptPayload);
508 Объявляет — const float DestAspectRatio = TileSizeX / (float)TileSizeY;
509 Объявляет — const float CameraAspectRatio = bAllowCameraAspectRatio ? CameraInfo.ViewInfo.AspectRatio : DestAspectRatio;
512 Объявляет — static const FIntPoint GCubeFaceViewRectOffsets[6] = { { 0,0 }, { 1,0 }, { 2,0 }, { 0,1 }, { 1,1 }, { 2,1 }, };
521 Объявляет — FIntPoint ViewRectOffset = InOutSampleState.bAutoExposureCubePass ? GCubeFaceViewRectOffsets[InOutSampleState.AutoExposureCubeFace] * FIntPoint(TileSizeX, TileSizeY) : FIntPoint(0, 0);
523 Объявляет — FSceneViewInitOptions ViewInitOptions;
524 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
525 Записывает в ViewInitOptions.ViewOrigin значение CameraInfo.ViewInfo.Location
526 Объявляет — FIntRect ViewRect = FIntRect(ViewRectOffset, ViewRectOffset + FIntPoint(TileSizeX, TileSizeY));
527 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
529 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(CameraInfo.ViewInfo.Rotation)
530 Записывает в ViewInitOptions.ViewActor значение CameraInfo.ViewActor
533 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
539 Если (InOutSampleState.bAutoExposureCubePass)
541   Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * CalcCubeFaceTransform((ECubeFace)InOutSampleState.AutoExposureCubeFace)
544 Если (bAutoExposurePass)
547   Вызывает CameraInfo.ViewInfo.ClearOverscan()
549 Иначе
549   Если (InOutSampleState.bOverrideCameraOverscan)
552     Вызывает CameraInfo.ViewInfo.ClearOverscan()
553     Вызывает CameraInfo.ViewInfo.ApplyOverscan(InOutSampleState.OverscanPercentage)
555   Иначе
557     Объявляет — const float CachedOverscan = GetPipeline()->GetCachedCameraOverscan(InOutSampleState.OutputState.CameraIndex);
560     Если (CameraInfo.ViewInfo.GetOverscan() != CachedOverscan && InOutSampleState.OutputState.IsFirstTemporalSample())
562       Вызывает UE_LOGF( LogMovieRenderPipeline, Warning, "Overscan on camera %ls changed since start of frame %d in shot %ls, scaling resolution by cached overscan value of %f instead to keep frame resolution consistent", *InOutSampleState.OutputState.CameraName, InOutSampleState.OutputState.ShotOutputFrameNumber, *InOutSampleState.OutputState.ShotName, CachedOverscan)
573     Записывает в InOutSampleState.OverscanPercentage значение CachedOverscan
576 Записывает в ViewInitOptions.FOV значение CameraInfo.ViewInfo.FOV
577 Записывает в ViewInitOptions.DesiredFOV значение CameraInfo.ViewInfo.FOV
579 Объявляет — float DofSensorScale = 1.0f;
581 Если (InOutSampleState.bAutoExposureCubePass)
584   Записывает в ViewInitOptions.FOV значение 90.0f
585   Записывает в ViewInitOptions.DesiredFOV значение 90.0f
587   Объявляет — const float MatrixFOV = 90.0f * (float)UE_PI / 360.0f;
588   Объявляет — const float ClippingPlane = GNearClippingPlane;
590   Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix(MatrixFOV, MatrixFOV, 1.0f, 1.0f, ClippingPlane, ClippingPlane)
592 Иначе
592   Если (CameraInfo.bUseCustomProjectionMatrix)
594     Записывает в ViewInitOptions.ProjectionMatrix значение CameraInfo.CustomProjectionMatrix
597     Если (!bAutoExposurePass)
600       Объявляет — const bool bOrthographic = false;
601       Вызывает ModifyProjectionMatrixForTiling(InOutSampleState, bOrthographic, /*InOut*/ ViewInitOptions.ProjectionMatrix, /*Out*/ DofSensorScale)
604   Иначе
609     Объявляет — TEnumAsByte<EAspectRatioAxisConstraint> AspectRatioAxisConstraint = CameraInfo.ViewInfo.AspectRatioAxisConstraint.Get(EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV);
610     Если (InOutSampleState.GetTileCount() > 1 && CameraInfo.ViewInfo.bConstrainAspectRatio)
612       Если (CameraAspectRatio < DestAspectRatio)
614         Записывает в AspectRatioAxisConstraint значение EAspectRatioAxisConstraint::AspectRatio_MaintainYFOV
615         Обновляет CameraInfo.ViewInfo.OrthoWidth операцией *= с (DestAspectRatio / CameraAspectRatio)
627         Объявляет — const double Ratio = CameraAspectRatio / DestAspectRatio;
628         Обновляет CameraInfo.ViewInfo.OffCenterProjectionOffset.X операцией *= с Ratio
630       Иначе
630         Если (CameraAspectRatio > DestAspectRatio)
633           Записывает в AspectRatioAxisConstraint значение EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV
636           Объявляет — const double Ratio = DestAspectRatio / CameraAspectRatio;
637           Обновляет CameraInfo.ViewInfo.OffCenterProjectionOffset.Y операцией *= с Ratio
639       Записывает в CameraInfo.ViewInfo.bConstrainAspectRatio значение false
643     Объявляет — FIntRect ViewExtents = FViewport::CalculateViewExtents(CameraInfo.ViewInfo.AspectRatio, DestAspectRatio, ViewRect, InOutSampleState.BackbufferSize);
644     Вызывает FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle(CameraInfo.ViewInfo, AspectRatioAxisConstraint, ViewExtents, ViewInitOptions)
647     Если (!bAutoExposurePass)
649       Вызывает ModifyProjectionMatrixForTiling(InOutSampleState, CameraInfo.ViewInfo.ProjectionMode == ECameraProjectionMode::Orthographic, /*InOut*/ ViewInitOptions.ProjectionMatrix, /*Out*/ DofSensorScale)
655 Обновляет DofSensorScale операцией *= с 1.0 + InOutSampleState.OverscanPercentage
657 Записывает в ViewInitOptions.SceneViewStateInterface значение GetSceneViewStateInterface(OptPayload)
660 Если (!bAutoExposurePass)
662   Записывает в ViewInitOptions.ExposureSceneViewStateInterface значение GetExposureSceneViewStateInterface(OptPayload)
665 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
666 Вызывает ViewFamily->Views.Add(View)
669 Записывает в View->ViewLocation значение CameraInfo.ViewInfo.Location
670 Записывает в View->ViewRotation значение CameraInfo.ViewInfo.Rotation
672 Записывает в View->PreviousViewTransform значение CameraInfo.ViewInfo.PreviousViewTransform
674 Вызывает View->StartFinalPostprocessSettings(View->ViewLocation)
675 Вызывает BlendPostProcessSettings(View, InOutSampleState, OptPayload)
679 Обновляет View->FinalPostProcessSettings.DepthOfFieldSensorWidth операцией *= с DofSensorScale
682 Если (bAutoExposurePass)
684   Записывает в View->AntiAliasingMethod значение AAM_None
685   Записывает в View->PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
689 Если (!bAutoExposurePass)
692   Записывает в View->LensPrincipalPointOffsetScale значение (FVector4f)CalculatePrinciplePointOffsetForTiling(InOutSampleState)
694 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
698 Вызывает InOutSampleState.OutputState.FileMetadata.Add(FString::Printf(TEXT("unreal/%s/%s/fstop"), *PassIdentifier.CameraName, *PassIdentifier.Name), FString::SanitizeFloat(View->FinalPostProcessSettings.DepthOfFieldFstop))
699 Вызывает InOutSampleState.OutputState.FileMetadata.Add(FString::Printf(TEXT("unreal/%s/%s/fov"), *PassIdentifier.CameraName, *PassIdentifier.Name), FString::SanitizeFloat(ViewInitOptions.FOV))
700 Вызывает InOutSampleState.OutputState.FileMetadata.Add(FString::Printf(TEXT("unreal/%s/%s/focalDistance"), *PassIdentifier.CameraName, *PassIdentifier.Name), FString::SanitizeFloat(View->FinalPostProcessSettings.DepthOfFieldFocalDistance))
701 Вызывает InOutSampleState.OutputState.FileMetadata.Add(FString::Printf(TEXT("unreal/%s/%s/sensorWidth"), *PassIdentifier.CameraName, *PassIdentifier.Name), FString::SanitizeFloat(View->FinalPostProcessSettings.DepthOfFieldSensorWidth))
702 Вызывает InOutSampleState.OutputState.FileMetadata.Add(FString::Printf(TEXT("unreal/%s/%s/overscanPercent"), *PassIdentifier.CameraName, *PassIdentifier.Name), FString::SanitizeFloat(InOutSampleState.OverscanPercentage))
704 Вызывает InOutSampleState.OutputState.FileMetadata.Append(CameraInfo.FileMetadata)
705 Возвращает View
```

<a id="sym-514812"></a>

## UMoviePipelineImagePassBase::BlendPostProcessSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 708 · function

```
void UMoviePipelineImagePassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 708–740

```
710 Вызывает check(InView)
712 Объявляет — APlayerController* LocalPlayerController = GetPipeline()->GetWorld()->GetFirstPlayerController();
714 Если (LocalPlayerController->PlayerCameraManager)
716   Объявляет — TArray<FPostProcessSettings> const* CameraAnimPPSettings;
717   Объявляет — TArray<float> const* CameraAnimPPBlendWeights;
718   Вызывает LocalPlayerController->PlayerCameraManager->GetCachedPostProcessBlends(CameraAnimPPSettings, CameraAnimPPBlendWeights)
720   Если (LocalPlayerController->PlayerCameraManager->bEnableFading)
722     Записывает в InView->OverlayColor значение LocalPlayerController->PlayerCameraManager->FadeColor
723     Записывает в InView->OverlayColor.A значение FMath::Clamp(LocalPlayerController->PlayerCameraManager->FadeAmount, 0.f, 1.f)
726   Если (LocalPlayerController->PlayerCameraManager->bEnableColorScaling)
728     Объявляет — FVector ColorScale = LocalPlayerController->PlayerCameraManager->ColorScale;
729     Записывает в InView->ColorScale значение FLinearColor(ColorScale.X, ColorScale.Y, ColorScale.Z)
732   Объявляет — FMinimalViewInfo ViewInfo = LocalPlayerController->PlayerCameraManager->GetCameraCacheView();
733   Цикл — for (int32 PPIdx = 0; PPIdx < CameraAnimPPBlendWeights->Num(); ++PPIdx)
735     Вызывает InView->OverridePostProcessSettings((*CameraAnimPPSettings)[PPIdx], (*CameraAnimPPBlendWeights)[PPIdx])
738   Вызывает InView->OverridePostProcessSettings(ViewInfo.PostProcessSettings, ViewInfo.PostProcessBlendWeight)
```

<a id="sym-514813"></a>

## UMoviePipelineImagePassBase::CalculatePrinciplePointOffsetForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 742 · function

```
FVector4 UMoviePipelineImagePassBase::CalculatePrinciplePointOffsetForTiling(const FMoviePipelineRenderPassMetrics & InSampleState) const
```

AST · строки 742–767

```
746 Объявляет — FVector2D TilePrincipalPointOffset;
748 Записывает в TilePrincipalPointOffset.X значение (float(InSampleState.TileIndexes.X) + 0.5f - (0.5f * float(InSampleState.TileCounts.X))) * 2.0f
749 Записывает в TilePrincipalPointOffset.Y значение (float(InSampleState.TileIndexes.Y) + 0.5f - (0.5f * float(InSampleState.TileCounts.Y))) * 2.0f
752 Объявляет — FVector2D OverlapScale;
753 Записывает в OverlapScale.X значение (1.0f + float(2 * InSampleState.OverlappedPad.X) / float(InSampleState.TileSize.X))
754 Записывает в OverlapScale.Y значение (1.0f + float(2 * InSampleState.OverlappedPad.Y) / float(InSampleState.TileSize.Y))
756 Обновляет TilePrincipalPointOffset.X операцией /= с OverlapScale.X
757 Обновляет TilePrincipalPointOffset.Y операцией /= с OverlapScale.Y
759 Объявляет — FVector2D TilePrincipalPointScale;
760 Записывает в TilePrincipalPointScale.X значение OverlapScale.X / float(InSampleState.TileCounts.X)
761 Записывает в TilePrincipalPointScale.Y значение OverlapScale.Y / float(InSampleState.TileCounts.Y)
763 Обновляет TilePrincipalPointOffset.X операцией *= с TilePrincipalPointScale.X
764 Обновляет TilePrincipalPointOffset.Y операцией *= с TilePrincipalPointScale.Y
766 Возвращает FVector4(TilePrincipalPointOffset.X, -TilePrincipalPointOffset.Y, TilePrincipalPointScale.X, TilePrincipalPointScale.Y)
```

<a id="sym-514814"></a>

## UMoviePipelineImagePassBase::ModifyProjectionMatrixForTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 769 · function

```
void UMoviePipelineImagePassBase::ModifyProjectionMatrixForTiling(const FMoviePipelineRenderPassMetrics & InSampleState,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

AST · строки 769–808

```
771 Объявляет — float PadRatioX = 1.0f;
772 Объявляет — float PadRatioY = 1.0f;
774 Если (InSampleState.OverlappedPad.X > 0 && InSampleState.OverlappedPad.Y > 0)
776   Записывает в PadRatioX значение float(InSampleState.OverlappedPad.X * 2 + InSampleState.TileSize.X) / float(InSampleState.TileSize.X)
777   Записывает в PadRatioY значение float(InSampleState.OverlappedPad.Y * 2 + InSampleState.TileSize.Y) / float(InSampleState.TileSize.Y)
780 Объявляет — float ScaleX = PadRatioX / float(InSampleState.TileCounts.X);
781 Объявляет — float ScaleY = PadRatioY / float(InSampleState.TileCounts.Y);
783 Обновляет InOutProjectionMatrix.M[0][0] операцией /= с ScaleX
784 Обновляет InOutProjectionMatrix.M[1][1] операцией /= с ScaleY
785 Записывает в OutDoFSensorScale значение ScaleX
788 Объявляет — float OffsetX = -((float(InSampleState.TileIndexes.X) + 0.5f - float(InSampleState.TileCounts.X) / 2.0f) * 2.0f);
789 Объявляет — float OffsetY = ((float(InSampleState.TileIndexes.Y) + 0.5f - float(InSampleState.TileCounts.Y) / 2.0f) * 2.0f);
791 Если (bInOrthographic)
794   Обновляет InOutProjectionMatrix.M[3][0] операцией /= с ScaleX
795   Обновляет InOutProjectionMatrix.M[3][1] операцией /= с ScaleY
796   Обновляет InOutProjectionMatrix.M[3][0] операцией += с OffsetX / PadRatioX
797   Обновляет InOutProjectionMatrix.M[3][1] операцией += с OffsetY / PadRatioY
799 Иначе
802   Обновляет InOutProjectionMatrix.M[2][0] операцией /= с ScaleX
803   Обновляет InOutProjectionMatrix.M[2][1] операцией /= с ScaleY
805   Обновляет InOutProjectionMatrix.M[2][0] операцией += с OffsetX / PadRatioX
806   Обновляет InOutProjectionMatrix.M[2][1] операцией += с OffsetY / PadRatioY
```

<a id="sym-514815"></a>

## UMoviePipelineImagePassBase::CalcCubeFaceTransform

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 811 · function

```
FMatrix UMoviePipelineImagePassBase::CalcCubeFaceTransform(ECubeFace Face) const
```

AST · строки 811–847

```
813 Объявляет — static const FVector XAxis(1.f, 0.f, 0.f);
814 Объявляет — static const FVector YAxis(0.f, 1.f, 0.f);
815 Объявляет — static const FVector ZAxis(0.f, 0.f, 1.f);
818 Объявляет — FVector vUp(YAxis);
819 Объявляет — FVector vDir;
820 Выбор ветви — switch (Face)
822   Ветка CubeFace_PosX
823     Записывает в vDir значение XAxis
824     Выходит из ближайшего цикла или switch — break;
825   Ветка CubeFace_NegX
826     Записывает в vDir значение -XAxis
827     Выходит из ближайшего цикла или switch — break;
828   Ветка CubeFace_PosY
829     Записывает в vUp значение -ZAxis
830     Записывает в vDir значение YAxis
831     Выходит из ближайшего цикла или switch — break;
832   Ветка CubeFace_NegY
833     Записывает в vUp значение ZAxis
834     Записывает в vDir значение -YAxis
835     Выходит из ближайшего цикла или switch — break;
836   Ветка CubeFace_PosZ
837     Записывает в vDir значение ZAxis
838     Выходит из ближайшего цикла или switch — break;
839   Ветка CubeFace_NegZ
840     Записывает в vDir значение -ZAxis
841     Выходит из ближайшего цикла или switch — break;
844 Объявляет — FVector vRight(vUp^ vDir);
846 Возвращает FBasisVectorMatrix(vRight, vUp, vDir, FVector::ZeroVector)
```

<a id="sym-514816"></a>

## UMoviePipelineImagePassBase::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 849 · function

```
UE::MoviePipeline::FImagePassCameraViewData UMoviePipelineImagePassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload) const
```

AST · строки 849–880

```
851 Объявляет — UE::MoviePipeline::FImagePassCameraViewData OutCameraData;
854 Если (GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager)
856   Записывает в OutCameraData.ViewInfo значение GetPipeline()->GetWorld()->GetFirstPlayerController()->PlayerCameraManager->GetCameraCacheView()
859   Записывает в OutCameraData.ViewInfo.Location значение InOutSampleState.FrameInfo.CurrViewLocation
860   Записывает в OutCameraData.ViewInfo.Rotation значение InOutSampleState.FrameInfo.CurrViewRotation
861   Записывает в OutCameraData.ViewInfo.PreviousViewTransform значение FTransform(InOutSampleState.FrameInfo.PrevViewRotation, InOutSampleState.FrameInfo.PrevViewLocation)
864   Записывает в OutCameraData.ViewActor значение GetPipeline()->GetWorld()->GetFirstPlayerController()->GetViewTarget()
867   Объявляет — ACineCameraActor* CineCameraActor = Cast<ACineCameraActor>(GetWorld()->GetFirstPlayerController()->PlayerCameraManager->GetViewTarget());
868   Если (CineCameraActor)
870     Объявляет — UCineCameraComponent* CineCameraComponent = CineCameraActor->GetCineCameraComponent();
871     Если (CineCameraComponent)
874       Вызывает UE::MoviePipeline::GetMetadataFromCineCamera(CineCameraComponent, PassIdentifier.CameraName, PassIdentifier.Name, OutCameraData.FileMetadata)
879 Возвращает OutCameraData
```

<a id="sym-514817"></a>

## FAccumulatorPool::BlockAndGetAccumulator_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 883 · function

```
TSharedPtr<FAccumulatorPool::FAccumulatorInstance,ESPMode::ThreadSafe> FAccumulatorPool::BlockAndGetAccumulator_GameThread(int32 InFrameNumber,const FMoviePipelinePassIdentifier & InPassIdentifier)
```

AST · строки 883–935

```
885 Объявляет — FScopeLock ScopeLock(&CriticalSection);
887 Объявляет — int32 AvailableIndex = INDEX_NONE;
888 Цикл с условием — while (AvailableIndex == INDEX_NONE)
890   Цикл — for (int32 Index = 0; Index < Accumulators.Num(); Index++)
892     Если (InFrameNumber == Accumulators[Index]->ActiveFrameNumber && InPassIdentifier == Accumulators[Index]->ActivePassIdentifier)
894       Записывает в AvailableIndex значение Index
895       Выходит из ближайшего цикла или switch — break;
899   Если (AvailableIndex == INDEX_NONE)
902     Цикл — for (int32 Index = 0; Index < Accumulators.Num(); Index++)
904       Если (!Accumulators[Index]->IsActive())
907         Записывает в Accumulators[Index]->ActiveFrameNumber значение InFrameNumber
908         Записывает в Accumulators[Index]->ActivePassIdentifier значение InPassIdentifier
909         Записывает в Accumulators[Index]->bIsActive значение true
910         Записывает в Accumulators[Index]->TaskPrereq значение nullptr
911         Записывает в AvailableIndex значение Index
912         Выходит из ближайшего цикла или switch — break;
918   Если (AvailableIndex == INDEX_NONE)
920     Если (TSharedPtr<FAccumulatorInstance, ESPMode::ThreadSafe> NewAccumulatorInstance = CreateNewAccumulatorInstance())
922       Записывает в NewAccumulatorInstance->ActiveFrameNumber значение InFrameNumber
923       Записывает в NewAccumulatorInstance->ActivePassIdentifier значение InPassIdentifier
924       Записывает в NewAccumulatorInstance->bIsActive значение true
925       Записывает в NewAccumulatorInstance->TaskPrereq значение nullptr
927       Записывает в AvailableIndex значение Accumulators.Num()
928       Вызывает Accumulators.Add(NewAccumulatorInstance)
929       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Allocated a Accumulator for Pool %ls, New Pool Count: %d", *GetPoolName().ToString(), Accumulators.Num())
934 Возвращает Accumulators[AvailableIndex]
```

<a id="sym-514818"></a>

## FAccumulatorPool::FAccumulatorInstance::IsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 937 · function

```
bool FAccumulatorPool::FAccumulatorInstance::IsActive() const
```

Границы Ctags · строки 937–940

```
939 Возвращает bIsActive
```

<a id="sym-514819"></a>

## FAccumulatorPool::FAccumulatorInstance::SetIsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 942 · function

```
void FAccumulatorPool::FAccumulatorInstance::SetIsActive(const bool bInIsActive)
```

Выполняет присваивание bIsActive из bInIsActive. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 942–945

```
944 Записывает в bIsActive значение bInIsActive
```

<a id="sym-514820"></a>

## MoviePipeline::DrawLetterboxBorder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 956 · function

```
void MoviePipeline::DrawLetterboxBorder(const FLetterboxData & LetterboxData,FImagePixelData * ImageData)
```

AST · строки 956–1056

```
958 Если (!ImageData || !LetterboxData.bDrawLetterboxBorder)
960   Завершает вызов без значения
963 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline::DrawLetterboxBorder)
965 Объявляет — constexpr int32 BorderThickness = 2;
966 Объявляет — const FIntRect& FrameActiveArea = LetterboxData.FrameActiveArea;
969 Объявляет — const FIntPoint ImageSize = ImageData->GetSize();
970 Объявляет — const int32 FullWidth = ImageSize.X;
971 Объявляет — const int32 FullHeight = ImageSize.Y;
974 Объявляет — auto ClearRegion = [FullWidth](auto& Pixels, int32 X0, int32 X1, int32 Y0, int32 Y1) { if (X0 >= X1 || Y0 >= Y1) { return; } for (int32 Y = Y0; Y < Y1; ++Y) { for (int32 X = X0; X < X1; ++X) { Pixels[Y * FullWidth + X] = {}; // Transparent black } } };
991 Объявляет — auto DrawBorders = [&](auto& Pixels) { // Top border (includes top-left and top-right corners) { const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0); const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth); const int32 Y0 = FMath::Max(FrameActiveArea.Min.Y - BorderThickness, 0); const int32 Y1 = FrameActiveArea.Min.Y; ClearRegion(Pixels, X0, X1, Y0, Y1); } // Bottom border (includes bottom-left and bottom-right corners) { const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0); const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth); const int32 Y0 = FrameActiveArea.Max.Y; const int32 Y1 = FMath::Min(FrameActiveArea.Max.Y + BorderThickness, FullHeight); ClearRegion(Pixels, X0, X1, Y0, Y1); } // Left border { const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0); const int32 X1 = FrameActiveArea.Min.X; const int32 Y0 = FrameActiveArea.Min.Y; const int32 Y1 = FrameActiveArea.Max.Y; ClearRegion(Pixels, X0, X1, Y0, Y1); } // Right border { const int32 X0 = FrameActiveArea.Max.X; const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth); const int32 Y0 = FrameActiveArea.Min.Y; const int32 Y1 = FrameActiveArea.Max.Y; ClearRegion(Pixels, X0, X1, Y0, Y1); } };
1035 Выбор ветви — switch (ImageData->GetType())
1037   Ветка EImagePixelType::Color
1039     Вызывает DrawBorders(static_cast<TImagePixelData<FColor>*>(ImageData)->Pixels)
1040     Выходит из ближайшего цикла или switch — break;
1042   Ветка EImagePixelType::Float16
1044     Вызывает DrawBorders(static_cast<TImagePixelData<FFloat16Color>*>(ImageData)->Pixels)
1045     Выходит из ближайшего цикла или switch — break;
1047   Ветка EImagePixelType::Float32
1049     Вызывает DrawBorders(static_cast<TImagePixelData<FLinearColor>*>(ImageData)->Pixels)
1050     Выходит из ближайшего цикла или switch — break;
1052   Ветка default
1053     Вызывает checkNoEntry()
1054     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-514821"></a>

## MoviePipeline::DrawLetterboxBorder::__anon8f94d8720102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 975 · function

```
MoviePipeline::DrawLetterboxBorder::__anon8f94d8720102(auto& Pixels, int32 X0, int32 X1, int32 Y0, int32 Y1)
```

Лямбда AST · строки 975–988

```
974 Захват лямбды — [FullWidth]
976 Если (X0 >= X1 || Y0 >= Y1)
978   Завершает вызов без значения
981 Цикл — for (int32 Y = Y0; Y < Y1; ++Y)
983   Цикл — for (int32 X = X0; X < X1; ++X)
985     Записывает в Pixels[Y * FullWidth + X] значение {}
```

<a id="sym-514822"></a>

## MoviePipeline::DrawLetterboxBorder::__anon8f94d8720202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 992 · function

```
MoviePipeline::DrawLetterboxBorder::__anon8f94d8720202(auto& Pixels)
```

Лямбда AST · строки 992–1032

```
991 Захват лямбды — [&]
995 Объявляет — const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0);
996 Объявляет — const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth);
997 Объявляет — const int32 Y0 = FMath::Max(FrameActiveArea.Min.Y - BorderThickness, 0);
998 Объявляет — const int32 Y1 = FrameActiveArea.Min.Y;
1000 Вызывает ClearRegion(Pixels, X0, X1, Y0, Y1)
1005 Объявляет — const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0);
1006 Объявляет — const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth);
1007 Объявляет — const int32 Y0 = FrameActiveArea.Max.Y;
1008 Объявляет — const int32 Y1 = FMath::Min(FrameActiveArea.Max.Y + BorderThickness, FullHeight);
1010 Вызывает ClearRegion(Pixels, X0, X1, Y0, Y1)
1015 Объявляет — const int32 X0 = FMath::Max(FrameActiveArea.Min.X - BorderThickness, 0);
1016 Объявляет — const int32 X1 = FrameActiveArea.Min.X;
1017 Объявляет — const int32 Y0 = FrameActiveArea.Min.Y;
1018 Объявляет — const int32 Y1 = FrameActiveArea.Max.Y;
1020 Вызывает ClearRegion(Pixels, X0, X1, Y0, Y1)
1025 Объявляет — const int32 X0 = FrameActiveArea.Max.X;
1026 Объявляет — const int32 X1 = FMath::Min(FrameActiveArea.Max.X + BorderThickness, FullWidth);
1027 Объявляет — const int32 Y0 = FrameActiveArea.Min.Y;
1028 Объявляет — const int32 Y1 = FrameActiveArea.Max.Y;
1030 Вызывает ClearRegion(Pixels, X0, X1, Y0, Y1)
```

<a id="sym-514823"></a>

## MoviePipeline::AccumulateSample_TaskThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImagePassBase.cpp, строка 1058 · function

```
void MoviePipeline::AccumulateSample_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const MoviePipeline::FImageSampleAccumulationArgs & InParams)
```

AST · строки 1058–1316

```
1060 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulateSample_TaskThread)
1062 Объявляет — TUniquePtr<FImagePixelData> SamplePixelData = MoveTemp(InPixelData);
1063 Объявляет — const bool bIsWellFormed = SamplePixelData->IsDataWellFormed();
1065 Если (!bIsWellFormed)
1068   Объявляет — int64 RawSize = SamplePixelData->GetRawDataSizeInBytes();
1070   Объявляет — int64 SizeX = SamplePixelData->GetSize().X;
1071   Объявляет — int64 SizeY = SamplePixelData->GetSize().Y;
1072   Объявляет — int64 ByteDepth = int64(SamplePixelData->GetBitDepth() / 8);
1073   Объявляет — int64 NumChannels = int64(SamplePixelData->GetNumChannels());
1074   Объявляет — int64 ExpectedTotalSize = SizeX * SizeY * ByteDepth * NumChannels;
1075   Объявляет — int64 ActualTotalSize = SamplePixelData->GetRawDataSizeInBytes();
1077   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "AccumulateSample_RenderThread: Data is not well formed.")
1078   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Image dimension: %lldx%lld, %lld, %lld", SizeX, SizeY, ByteDepth, NumChannels)
1079   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Expected size: %lld", ExpectedTotalSize)
1080   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Actual size:   %lld", ActualTotalSize)
1083 Вызывает check(bIsWellFormed)
1085 Объявляет — FImagePixelDataPayload* OriginalFramePayload = SamplePixelData->GetPayload<FImagePixelDataPayload>();
1086 Вызывает check(OriginalFramePayload)
1090 Объявляет — TSharedRef<FImagePixelDataPayload, ESPMode::ThreadSafe> NewPayload = OriginalFramePayload->Copy();
1093 Если (NewPayload->SampleState.bWriteSampleToDisk)
1098   Объявляет — TUniquePtr<FImagePixelData> SampleData = SamplePixelData->CopyImageData();
1099   Вызывает ensure(InParams.OutputMerger.IsValid())
1100   Вызывает InParams.OutputMerger.Pin()->OnSingleSampleDataAvailable_AnyThread(MoveTemp(SampleData))
1103 Объявляет — const bool bHasOverlap = NewPayload->SampleState.OverlappedPad != FIntPoint::ZeroValue;
1108 Объявляет — const bool bOneTile = NewPayload->IsFirstTile() && NewPayload->IsLastTile();
1109 Объявляет — const bool bOneTS = NewPayload->IsFirstTemporalSample() && NewPayload->IsLastTemporalSample();
1110 Объявляет — const bool bOneSS = NewPayload->SampleState.SpatialSampleCount == 1;
1112 Если (bOneTile && bOneTS && bOneSS && !bHasOverlap)
1115   Вызывает check(!InParams.LetterboxData.bDrawLetterboxBorder)
1118   Вызывает ensure(InParams.OutputMerger.IsValid())
1119   Вызывает InParams.OutputMerger.Pin()->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(SamplePixelData))
1120   Завершает вызов без значения
1126 Объявляет — MoviePipeline::FTileWeight1D WeightFunctionX;
1127 Объявляет — MoviePipeline::FTileWeight1D WeightFunctionY;
1128 Вызывает NewPayload->GetWeightFunctionParams(/*Out*/ WeightFunctionX, /*Out*/ WeightFunctionY)
1137 Если (!bHasOverlap)
1139   Записывает в WeightFunctionX.X0 значение FMath::Max(WeightFunctionX.X0, InParams.LetterboxData.LeftSamplePixelsClearedBeforeAccumulation)
1140   Записывает в WeightFunctionX.X1 значение FMath::Max(WeightFunctionX.X1, InParams.LetterboxData.LeftSamplePixelsClearedBeforeAccumulation)
1141   Записывает в WeightFunctionX.X2 значение FMath::Min(WeightFunctionX.X2, SamplePixelData->GetSize().X - InParams.LetterboxData.RightSamplePixelsClearedBeforeAccumulation)
1142   Записывает в WeightFunctionX.X3 значение FMath::Min(WeightFunctionX.X3, SamplePixelData->GetSize().X - InParams.LetterboxData.RightSamplePixelsClearedBeforeAccumulation)
1144   Записывает в WeightFunctionY.X0 значение FMath::Max(WeightFunctionY.X0, InParams.LetterboxData.TopSamplePixelsClearedBeforeAccumulation)
1145   Записывает в WeightFunctionY.X1 значение FMath::Max(WeightFunctionY.X1, InParams.LetterboxData.TopSamplePixelsClearedBeforeAccumulation)
1146   Записывает в WeightFunctionY.X2 значение FMath::Min(WeightFunctionY.X2, SamplePixelData->GetSize().Y - InParams.LetterboxData.BottomSamplePixelsClearedBeforeAccumulation)
1147   Записывает в WeightFunctionY.X3 значение FMath::Min(WeightFunctionY.X3, SamplePixelData->GetSize().Y - InParams.LetterboxData.BottomSamplePixelsClearedBeforeAccumulation)
1150 Объявляет — TSharedPtr<FImageOverlappedAccumulator> PinnedImageAccumulator = InParams.ImageAccumulator.Pin();
1151 Объявляет — TSharedPtr<IMoviePipelineOutputMerger> PinnedOutputMerger = InParams.OutputMerger.Pin();
1153 Вызывает ensure(PinnedImageAccumulator.IsValid())
1154 Вызывает ensure(PinnedOutputMerger.IsValid())
1155 Если (PinnedImageAccumulator->NumChannels == 0)
1157   Вызывает LLM_SCOPE_BYNAME(TEXT("MoviePipeline/ImageAccumulatorInitMemory"))
1158   Объявляет — int32 ChannelCount = InParams.bAccumulateAlpha ? 4 : 3;
1159   Вызывает PinnedImageAccumulator->InitMemory(NewPayload->GetAccumulatorSize(), ChannelCount)
1160   Вызывает PinnedImageAccumulator->ZeroPlanes()
1161   Записывает в PinnedImageAccumulator->AccumulationGamma значение NewPayload->SampleState.AccumulationGamma
1169 Объявляет — FIntPoint RawSize = SamplePixelData->GetSize();
1170 Объявляет — const bool bCorrectSize = NewPayload->GetOverlapPaddedSizeIsValid(RawSize);
1172 Если (!bCorrectSize)
1174   Объявляет — const double ResizeConvertBeginTime = FPlatformTime::Seconds();
1177   Объявляет — TArray64<FLinearColor> FullSizeData;
1178   Вызывает FullSizeData.AddUninitialized(RawSize.X * RawSize.Y)
1180   Если (SamplePixelData->GetType() == EImagePixelType::Float32)
1182     Объявляет — const void* RawDataPtr = nullptr;
1183     Объявляет — int64 RawDataSize;
1185     Если (SamplePixelData->GetRawData(RawDataPtr, RawDataSize) == true)
1187       Вызывает FMemory::Memcpy(FullSizeData.GetData(), RawDataPtr, RawDataSize)
1189     Иначе
1191       Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
1192       Завершает вызов без значения
1195   Иначе
1195     Если (SamplePixelData->GetType() == EImagePixelType::Float16)
1197       Объявляет — const void* RawDataPtr = nullptr;
1198       Объявляет — int64 RawDataSize;
1200       Если (SamplePixelData->GetRawData(RawDataPtr, RawDataSize) == true)
1202         Объявляет — const FFloat16Color* DataAsColor = reinterpret_cast<const FFloat16Color*>(RawDataPtr);
1203         Цикл — for (int64 Index = 0; Index < RawSize.X * RawSize.Y; Index++)
1205           Записывает в FullSizeData[Index] значение FLinearColor(DataAsColor[Index])
1208       Иначе
1210         Вызывает UE_LOGF(LogMovieRenderPipelineIO, Error, "Failed to retrieve raw data from image data for writing. Bailing.")
1211         Завершает вызов без значения
1215     Иначе
1217       Вызывает check(0)
1219   Объявляет — const double ResizeConvertEndTime = FPlatformTime::Seconds();
1222   Объявляет — FIntPoint TargetSize = NewPayload->GetOverlapPaddedSize();
1224   Объявляет — TArray64<FLinearColor> NewPixelData;
1225   Вызывает NewPixelData.SetNumUninitialized(TargetSize.X* TargetSize.Y)
1227   Вызывает FImageUtils::ImageResize(RawSize.X, RawSize.Y, MakeArrayView<FLinearColor>(FullSizeData.GetData(), FullSizeData.Num()), TargetSize.X, TargetSize.Y, MakeArrayView<FLinearColor>(NewPixelData.GetData(), NewPixelData.Num()))
1229   Объявляет — const float ElapsedConvertMs = float((ResizeConvertEndTime - ResizeConvertBeginTime) * 1000.0f);
1230   Объявляет — const float ElapsedResizeMs = float((FPlatformTime::Seconds() - ResizeConvertEndTime) * 1000.0f);
1232   Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Resize Convert Time: %8.2fms Resize Time: %8.2fms", ElapsedConvertMs, ElapsedResizeMs)
1234   Записывает в SamplePixelData значение MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(TargetSize.X, TargetSize.Y), MoveTemp(NewPixelData), NewPayload)
1237   Записывает в RawSize значение SamplePixelData->GetSize()
1240 Объявляет — const double AccumulateBeginTime = FPlatformTime::Seconds();
1243 Вызывает check(NewPayload->GetOverlapPaddedSizeIsValid(RawSize))
1248 Вызывает PinnedImageAccumulator->AccumulatePixelData(*SamplePixelData, NewPayload->GetOverlappedOffset(), NewPayload->GetOverlappedSubpixelShift(), WeightFunctionX, WeightFunctionY)
1251 Объявляет — const double AccumulateEndTime = FPlatformTime::Seconds();
1252 Объявляет — const float ElapsedMs = float((AccumulateEndTime - AccumulateBeginTime) * 1000.0f);
1254 Вызывает UE_LOGF(LogMovieRenderPipeline, VeryVerbose, "Accumulation time: %8.2fms", ElapsedMs)
1258 Если (NewPayload->IsLastTile() && NewPayload->IsLastTemporalSample())
1260   Объявляет — int32 FullSizeX = PinnedImageAccumulator->PlaneSize.X;
1261   Объявляет — int32 FullSizeY = PinnedImageAccumulator->PlaneSize.Y;
1265   Если (SamplePixelData->GetType() == EImagePixelType::Float32)
1268     Объявляет — TUniquePtr<TImagePixelData<FLinearColor> > FinalPixelData = MakeUnique<TImagePixelData<FLinearColor>>(FIntPoint(FullSizeX, FullSizeY), NewPayload);
1269     Вызывает PinnedImageAccumulator->FetchFinalPixelDataLinearColor(FinalPixelData->Pixels)
1272     Вызывает DrawLetterboxBorder(InParams.LetterboxData, FinalPixelData.Get())
1275     Вызывает PinnedOutputMerger->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
1277   Иначе
1277     Если (SamplePixelData->GetType() == EImagePixelType::Float16)
1280       Объявляет — TUniquePtr<TImagePixelData<FFloat16Color> > FinalPixelData = MakeUnique<TImagePixelData<FFloat16Color>>(FIntPoint(FullSizeX, FullSizeY), NewPayload);
1281       Вызывает PinnedImageAccumulator->FetchFinalPixelDataHalfFloat(FinalPixelData->Pixels)
1284       Вызывает DrawLetterboxBorder(InParams.LetterboxData, FinalPixelData.Get())
1287       Вызывает PinnedOutputMerger->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
1289     Иначе
1289       Если (SamplePixelData->GetType() == EImagePixelType::Color)
1292         Объявляет — TUniquePtr<TImagePixelData<FColor>> FinalPixelData = MakeUnique<TImagePixelData<FColor>>(FIntPoint(FullSizeX, FullSizeY), NewPayload);
1293         Вызывает PinnedImageAccumulator->FetchFinalPixelDataByte(FinalPixelData->Pixels)
1296         Вызывает DrawLetterboxBorder(InParams.LetterboxData, FinalPixelData.Get())
1299         Вызывает PinnedOutputMerger->OnCompleteRenderPassDataAvailable_AnyThread(MoveTemp(FinalPixelData))
1301       Иначе
1303         Вызывает check(0)
1307   Вызывает PinnedImageAccumulator->Reset()
1313 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReleasePixelDataSample)
1314 Вызывает SamplePixelData.Reset()
```

<a id="sym-514824"></a>

## UE::MoviePipeline::FAsyncImageQuantization::FAsyncImageQuantization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 35 · function

```
UE::MoviePipeline::FAsyncImageQuantization::FAsyncImageQuantization(FImageWriteTask * InWriteTask,const bool bInConvertToSRGB)
```

AST · строки 35–39

```
36 Инициализирует — : ParentWriteTask(InWriteTask) , bConvertToSRGB(bInConvertToSRGB)
38 Пустое тело функции.
```

<a id="sym-514825"></a>

## UE::MoviePipeline::FAsyncImageQuantization::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 41 · function

```
void UE::MoviePipeline::FAsyncImageQuantization::operator ()(FImagePixelData * PixelData)
```

AST · строки 41–48

```
46 Объявляет — TUniquePtr<FImagePixelData> QuantizedPixelData = QuantizeImagePixelDataToBitDepth(PixelData, 8, nullptr, bConvertToSRGB);
47 Записывает в ParentWriteTask->PixelData значение MoveTemp(QuantizedPixelData)
```

<a id="sym-514826"></a>

## UMoviePipelineImageSequenceOutputBase::UMoviePipelineImageSequenceOutputBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 52 · function

```
UMoviePipelineImageSequenceOutputBase::UMoviePipelineImageSequenceOutputBase()
```

AST · строки 52–58

```
54 Если (!HasAnyFlags(RF_ArchetypeObject))
56   Записывает в ImageWriteQueue значение &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
```

<a id="sym-514827"></a>

## UMoviePipelineImageSequenceOutputBase::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 60 · function

```
void UMoviePipelineImageSequenceOutputBase::BeginFinalizeImpl()
```

AST · строки 60–63

```
62 Записывает в FinalizeFence значение ImageWriteQueue->CreateFence()
```

<a id="sym-514828"></a>

## UMoviePipelineImageSequenceOutputBase::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 65 · function

```
bool UMoviePipelineImageSequenceOutputBase::HasFinishedProcessingImpl()
```

AST · строки 65–69

```
68 Возвращает Super::HasFinishedProcessingImpl() && (!FinalizeFence.IsValid() || FinalizeFence.WaitFor(0))
```

<a id="sym-514829"></a>

## UMoviePipelineImageSequenceOutputBase::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 71 · function

```
void UMoviePipelineImageSequenceOutputBase::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

AST · строки 71–83

```
73 Если (bFlushToDisk)
75   Вызывает UE_LOGF(LogMovieRenderPipelineIO, Log, "ImageSequenceOutputBase flushing %d tasks to disk, inserting a fence in the queue and then waiting...", ImageWriteQueue->GetNumPendingTasks())
76   Объявляет — const double FlushBeginTime = FPlatformTime::Seconds();
78   Объявляет — TFuture<void> Fence = ImageWriteQueue->CreateFence();
79   Вызывает Fence.Wait()
80   Объявляет — const float ElapsedS = float((FPlatformTime::Seconds() - FlushBeginTime));
81   Вызывает UE_LOGF(LogMovieRenderPipelineIO, Log, "Finished flushing tasks to disk after %2.2fs!", ElapsedS)
```

<a id="sym-514830"></a>

## UMoviePipelineImageSequenceOutputBase::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 85 · function

```
void UMoviePipelineImageSequenceOutputBase::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

AST · строки 85–338

```
87 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgSeqRecieveImageData)
89 Вызывает check(InMergedOutputFrame)
92 Объявляет — TArray<MoviePipeline::FCompositePassInfo> CompositedPasses;
93 Вызывает MoviePipeline::GetPassCompositeData(InMergedOutputFrame, CompositedPasses)
96 Объявляет — UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
97 Вызывает check(OutputSettings)
99 Объявляет — UMoviePipelineColorSetting* ColorSetting = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineColorSetting>();
101 Объявляет — FString OutputDirectory = OutputSettings->OutputDirectory.Path;
106 Объявляет — int32 RenderPassIteration = 0;
107 Объявляет — const int32 RenderPassCount = InMergedOutputFrame->ImageOutputData.Num() - CompositedPasses.Num();
108 Перебор — for (TPair<FMoviePipelinePassIdentifier, TUniquePtr<FImagePixelData>>& RenderPassData : InMergedOutputFrame->ImageOutputData)
111   Объявляет — bool bSkip = false;
112   Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : CompositedPasses)
114     Если (CompositePass.PassIdentifier == RenderPassData.Key)
116       Записывает в bSkip значение true
117       Выходит из ближайшего цикла или switch — break;
121   Если (bSkip)
123     Переходит к следующей итерации — continue;
126   Объявляет — EImageFormat PreferredOutputFormat = OutputFormat;
128   Объявляет — FImagePixelDataPayload* Payload = RenderPassData.Value->GetPayload<FImagePixelDataPayload>();
132   Если (Payload->bRequireTransparentOutput)
134     Если (PreferredOutputFormat == EImageFormat::BMP || PreferredOutputFormat == EImageFormat::JPEG)
137       Записывает в PreferredOutputFormat значение EImageFormat::PNG
141   Объявляет — const TCHAR* Extension = TEXT("");
142   Выбор ветви — switch (PreferredOutputFormat)
144     Ветка EImageFormat::PNG
144       Записывает в Extension значение TEXT("png")
144       Выходит из ближайшего цикла или switch — break;
145     Ветка EImageFormat::JPEG
145       Записывает в Extension значение TEXT("jpeg")
145       Выходит из ближайшего цикла или switch — break;
146     Ветка EImageFormat::BMP
146       Записывает в Extension значение TEXT("bmp")
146       Выходит из ближайшего цикла или switch — break;
147     Ветка EImageFormat::EXR
147       Записывает в Extension значение TEXT("exr")
147       Выходит из ближайшего цикла или switch — break;
150   Объявляет — MoviePipeline::FMoviePipelineOutputFutureData OutputData;
151   Записывает в OutputData.Shot значение GetPipeline()->GetActiveShotList()[Payload->SampleState.OutputState.ShotIndex]
152   Записывает в OutputData.PassIdentifier значение RenderPassData.Key
153   Записывает в OutputData.OriginSettingClass значение GetClass()
155   Операция — struct FXMLData { FString ClipName; FString ImageSequenceFileName; }
161   Объявляет — FXMLData XMLData;
164   Объявляет — FString FileNameFormatString = OutputDirectory / OutputSettings->FileNameFormat;
168   Объявляет — const bool bIncludeRenderPass = InMergedOutputFrame->HasDataFromMultipleRenderPasses(CompositedPasses);
169   Объявляет — const bool bIncludeCameraName = InMergedOutputFrame->HasDataFromMultipleCameras();
170   Объявляет — const bool bTestFrameNumber = true;
172   Вызывает UE::MoviePipeline::ValidateOutputFormatString(/*InOut*/ FileNameFormatString, bIncludeRenderPass, bTestFrameNumber, bIncludeCameraName)
175   Объявляет — TMap<FString, FString> FormatOverrides;
176   Вызывает FormatOverrides.Add(TEXT("render_pass"), RenderPassData.Key.Name)
177   Вызывает FormatOverrides.Add(TEXT("ext"), Extension)
178   Объявляет — FMoviePipelineFormatArgs FinalFormatArgs;
182   Вызывает GetPipeline()->ResolveFilenameFormatArguments(/*In*/ FileNameFormatString, FormatOverrides, /*Out*/ XMLData.ImageSequenceFileName, FinalFormatArgs, &Payload->SampleState.OutputState, -Payload->SampleState.OutputState.ShotOutputFrameNumber)
187   Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameFormatString, FormatOverrides, OutputData.FilePath, FinalFormatArgs, &Payload->SampleState.OutputState)
189   Если (FPaths::IsRelative(OutputData.FilePath))
191     Записывает в OutputData.FilePath значение FPaths::ConvertRelativePathToFull(OutputData.FilePath)
195   Объявляет — const FString FrameTemplatedFormatString = MoviePipeline::GetFrameTemplatedFilePath(FileNameFormatString);
196   Вызывает GetPipeline()->ResolveFilenameFormatArguments(FrameTemplatedFormatString, FormatOverrides, OutputData.FrameTemplatedFilePath, FinalFormatArgs, &Payload->SampleState.OutputState)
198   Если (FPaths::IsRelative(OutputData.FrameTemplatedFilePath))
200     Записывает в OutputData.FrameTemplatedFilePath значение FPaths::ConvertRelativePathToFull(OutputData.FrameTemplatedFilePath)
206   Вызывает UE::MoviePipeline::RemoveFrameNumberFormatStrings(FileNameFormatString, true)
207   Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameFormatString, FormatOverrides, XMLData.ClipName, FinalFormatArgs, &Payload->SampleState.OutputState)
208   Вызывает XMLData.ClipName.RemoveFromEnd(Extension)
209   Вызывает XMLData.ClipName.RemoveFromEnd(".")
213   Объявляет — TUniquePtr<FImageWriteTask> TileImageTask = MakeUnique<FImageWriteTask>();
214   Записывает в TileImageTask->Format значение PreferredOutputFormat
215   Записывает в TileImageTask->CompressionQuality значение 100
216   Записывает в TileImageTask->Filename значение OutputData.FilePath
219   Объявляет — FIntPoint CompositeOffset = FIntPoint::ZeroValue;
222   Объявляет — const bool bIsCropRectValid = !Payload->SampleState.CropRectangle.IsEmpty();
223   Объявляет — const bool bCanCropResolution = RenderPassData.Value->GetSize() == Payload->SampleState.OverscannedResolution;
224   Если (ShouldCropOverscanImpl() && bIsCropRectValid && bCanCropResolution)
226     Выбор ветви — switch (RenderPassData.Value->GetType())
228       Ветка EImagePixelType::Color
229         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FColor>(TileImageTask.Get(), Payload->SampleState.CropRectangle))
230         Выходит из ближайшего цикла или switch — break;
232       Ветка EImagePixelType::Float16
233         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FFloat16Color>(TileImageTask.Get(), Payload->SampleState.CropRectangle))
234         Выходит из ближайшего цикла или switch — break;
236       Ветка EImagePixelType::Float32
237         Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCropImage<FLinearColor>(TileImageTask.Get(), Payload->SampleState.CropRectangle))
238         Выходит из ближайшего цикла или switch — break;
241   Иначе
243     Записывает в CompositeOffset значение Payload->SampleState.CropRectangle.Min
246   Объявляет — TUniquePtr<FImagePixelData> QuantizedPixelData = RenderPassData.Value->CopyImageData();
247   Объявляет — EImagePixelType QuantizedPixelType = QuantizedPixelData->GetType();
249   Выбор ветви — switch (PreferredOutputFormat)
251     Ветка EImageFormat::PNG
252     Ветка EImageFormat::JPEG
253     Ветка EImageFormat::BMP
257       Объявляет — const bool bApplysRGB = !(ColorSetting && ColorSetting->OCIOConfiguration.bIsEnabled);
258       Вызывает TileImageTask->PixelPreProcessors.Add(UE::MoviePipeline::FAsyncImageQuantization(TileImageTask.Get(), bApplysRGB))
261       Записывает в QuantizedPixelType значение EImagePixelType::Color
262       Выходит из ближайшего цикла или switch — break;
264     Ветка EImageFormat::EXR
266       Выходит из ближайшего цикла или switch — break;
267     Ветка default
268       Вызывает check(false)
273   Если (RenderPassData.Key.Name == TEXT("FinalImage") || RenderPassData.Key.Name == TEXT("PathTracer"))
275     Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : CompositedPasses)
278       Если (RenderPassData.Key.CameraName != CompositePass.PassIdentifier.CameraName)
280         Переходит к следующей итерации — continue;
286       Объявляет — const FIntPoint CompositeResolution = CompositePass.PixelData->GetSize();
287       Объявляет — const FIntPoint CameraOutputResolution = Payload->SampleState.CropRectangle.Size();
288       Если (CompositeResolution != CameraOutputResolution)
290         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Composite resolution %dx%d does not match output resolution %dx%d, skipping composite for %ls on camera %ls", CompositeResolution.X, CompositeResolution.Y, CameraOutputResolution.X, CameraOutputResolution.Y, *CompositePass.PassIdentifier.Name, *RenderPassData.Key.CameraName)
296         Переходит к следующей итерации — continue;
300       Объявляет — const bool bShouldCopyImageData = RenderPassCount > 1 && RenderPassIteration == 0;
301       Объявляет — TUniquePtr<FImagePixelData> PixelData = bShouldCopyImageData ? CompositePass.PixelData->CopyImageData() : CompositePass.PixelData->MoveImageDataToNew();
305       Выбор ветви — switch (QuantizedPixelType)
307         Ветка EImagePixelType::Color
308           Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(MoveTemp(PixelData), CompositeOffset))
309           Выходит из ближайшего цикла или switch — break;
310         Ветка EImagePixelType::Float16
311           Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(MoveTemp(PixelData), CompositeOffset))
312           Выходит из ближайшего цикла или switch — break;
313         Ветка EImagePixelType::Float32
314           Вызывает TileImageTask->PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(MoveTemp(PixelData), CompositeOffset))
315           Выходит из ближайшего цикла или switch — break;
322   Если (!IsAlphaAllowed() && !Payload->bRequireTransparentOutput)
324     Вызывает TileImageTask->AddPreProcessorToSetAlphaOpaque()
328   Записывает в TileImageTask->PixelData значение MoveTemp(QuantizedPixelData)
330   Ветка препроцессора — #if WITH_EDITOR
331     Вызывает GetPipeline()->AddFrameToOutputMetadata(XMLData.ClipName, XMLData.ImageSequenceFileName, Payload->SampleState.OutputState, Extension, Payload->bRequireTransparentOutput)
334   Вызывает GetPipeline()->AddOutputFuture(ImageWriteQueue->Enqueue(MoveTemp(TileImageTask)), OutputData)
336   Операция — RenderPassIteration++
```

<a id="sym-514831"></a>

## UMoviePipelineImageSequenceOutputBase::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 340 · function

```
void UMoviePipelineImageSequenceOutputBase::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

AST · строки 340–345

```
344 Вызывает InOutFormatArgs.FilenameArguments.Add(TEXT("render_pass"), TEXT("RenderPassName"))
```

<a id="sym-514832"></a>

## UMoviePipelineImageSequenceOutput_BMP::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 347 · function

```
void UMoviePipelineImageSequenceOutput_BMP::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesBMP из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в InTelemetry->bUsesBMP значение true
```

<a id="sym-514833"></a>

## UMoviePipelineImageSequenceOutput_PNG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 352 · function

```
void UMoviePipelineImageSequenceOutput_PNG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesPNG из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в InTelemetry->bUsesPNG значение true
```

<a id="sym-514834"></a>

## UMoviePipelineImageSequenceOutput_JPG::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineImageSequenceOutput.cpp, строка 357 · function

```
void UMoviePipelineImageSequenceOutput_JPG::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesJPG из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в InTelemetry->bUsesJPG значение true
```

<a id="sym-514835"></a>

## GetAudioDeviceFromWorldContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 21 · function

```
FAudioDevice * GetAudioDeviceFromWorldContext(const UObject * WorldContextObject)
```

AST · строки 21–30

```
23 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
24 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->GetNetMode() == NM_DedicatedServer)
26   Возвращает nullptr
29 Возвращает ThisWorld->GetAudioDeviceRaw()
```

<a id="sym-514836"></a>

## GetAudioMixerDeviceFromWorldContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 32 · function

```
Audio::FMixerDevice * GetAudioMixerDeviceFromWorldContext(const UObject * WorldContextObject)
```

AST · строки 32–39

```
34 Если (FAudioDevice* AudioDevice = GetAudioDeviceFromWorldContext(WorldContextObject))
36   Возвращает static_cast<Audio::FMixerDevice*>(AudioDevice)
38 Возвращает nullptr
```

<a id="sym-514837"></a>

## IsMoviePipelineAudioOutputSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 41 · function

```
bool IsMoviePipelineAudioOutputSupported(const UObject * WorldContextObject)
```

AST · строки 41–60

```
43 Объявляет — Audio::FMixerDevice* MixerDevice = GetAudioMixerDeviceFromWorldContext(WorldContextObject);
44 Объявляет — Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = MixerDevice ? MixerDevice->GetAudioMixerPlatform() : nullptr;
47 Если (AudioMixerPlatform && AudioMixerPlatform->IsNonRealtime())
49   Возвращает true
53 Если (!FAudioThread::IsUsingThreadedAudio())
55   Возвращает true
59 Возвращает false
```

<a id="sym-514838"></a>

## UMoviePipelineWaveOutput::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 62 · function

```
void UMoviePipelineWaveOutput::BeginFinalizeImpl()
```

AST · строки 62–187

```
64 Если (!IsMoviePipelineAudioOutputSupported(this))
66   Завершает вызов без значения
69 Вызывает ActiveWriters.Reset()
72 Вызывает check(GetPipeline()->GetAudioState().ActiveSubmixes.Num() == 0)
75 Если (GetPipeline()->GetAudioState().FinishedSegments.Num() == 0)
77   Завершает вызов без значения
80 Объявляет — UMoviePipelineOutputSetting* OutputSetting = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
81 Объявляет — FString OutputFilename = FileNameFormatOverride.Len() > 0 ? FileNameFormatOverride : OutputSetting->FileNameFormat;
82 Объявляет — FString FileNameFormatString = OutputSetting->OutputDirectory.Path / OutputFilename;
84 Объявляет — const bool bIncludeRenderPass = false;
85 Объявляет — const bool bTestFrameNumber = false;
86 Вызывает UE::MoviePipeline::ValidateOutputFormatString(FileNameFormatString, bIncludeRenderPass, bTestFrameNumber)
88 Вызывает UE::MoviePipeline::RemoveFrameNumberFormatStrings(FileNameFormatString, true)
90 Операция — struct FOutputSegment { FString FilePath; Audio::TSampleBuffer<int16> SampleBuffer; int32 ShotIndex; }
97 Объявляет — TArray<FOutputSegment> FinalSegments;
100 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < GetPipeline()->GetAudioState().FinishedSegments.Num(); SegmentIndex++)
102   Объявляет — const MoviePipeline::FAudioState::FAudioSegment& Segment = GetPipeline()->GetAudioState().FinishedSegments[SegmentIndex];
103   Если (AlreadyWrittenSegments.Contains(Segment.Id))
105     Переходит к следующей итерации — continue;
111   Вызывает AlreadyWrittenSegments.Add(Segment.Id)
114   Объявляет — TMap<FString, FString> FormatOverrides;
115   Вызывает FormatOverrides.Add(TEXT("render_pass"), TEXT("Audio"))
116   Вызывает FormatOverrides.Add(TEXT("ext"), TEXT("wav"))
119   Объявляет — FString FileNameWithSubmix = FileNameFormatString + Segment.SubmixName;
120   Объявляет — FMoviePipelineFormatArgs FinalFormatArgs;
121   Объявляет — FString FinalFilePath;
122   Вызывает GetPipeline()->ResolveFilenameFormatArguments(FileNameWithSubmix, FormatOverrides, FinalFilePath, FinalFormatArgs, &Segment.OutputState)
124   Если (FPaths::IsRelative(FinalFilePath))
126     Записывает в FinalFilePath значение FPaths::ConvertRelativePathToFull(FinalFilePath)
130   Объявляет — FOutputSegment* OutputSegment = nullptr;
131   Цикл — for(int32 Index = 0; Index < FinalSegments.Num(); Index++)
133     Если (FinalSegments[Index].FilePath == FinalFilePath)
135       Записывает в OutputSegment значение &FinalSegments[Index]
136       Выходит из ближайшего цикла или switch — break;
140   Если (!OutputSegment)
142     Вызывает FinalSegments.AddDefaulted()
143     Записывает в OutputSegment значение &FinalSegments[FinalSegments.Num() -1]
144     Записывает в OutputSegment->FilePath значение FinalFilePath
145     Записывает в OutputSegment->ShotIndex значение Segment.OutputState.ShotIndex
149   Объявляет — double StartTime = FPlatformTime::Seconds();
150   Объявляет — Audio::TSampleBuffer<int16> SampleBuffer = Audio::TSampleBuffer<int16>(Segment.SegmentData.GetData(), Segment.SegmentData.Num(), Segment.NumChannels, Segment.SampleRate);
151   Вызывает OutputSegment->SampleBuffer.Append(SampleBuffer.GetData(), Segment.SegmentData.Num(), Segment.NumChannels, Segment.SampleRate)
152   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Audio Segment took %f seconds to convert to a sample buffer.", (FPlatformTime::Seconds() - StartTime))
155 Перебор — for(FOutputSegment& Segment : FinalSegments)
157   Объявляет — MoviePipeline::FMoviePipelineOutputFutureData OutputData;
158   Записывает в OutputData.Shot значение GetPipeline()->GetActiveShotList()[Segment.ShotIndex]
159   Записывает в OutputData.PassIdentifier значение FMoviePipelinePassIdentifier(TEXT("Audio"))
160   Записывает в OutputData.OriginSettingClass значение GetClass()
163   Записывает в OutputData.FilePath значение Segment.FilePath
165   Объявляет — FString FileName = FPaths::GetBaseFilename(Segment.FilePath);
166   Объявляет — FString FileFolder = FPaths::GetPath(Segment.FilePath);
168   Объявляет — TPromise<bool> Completed;
169   Вызывает GetPipeline()->AddOutputFuture(Completed.GetFuture(), OutputData)
171   Объявляет — TUniquePtr<Audio::FSoundWavePCMWriter> Writer = MakeUnique<Audio::FSoundWavePCMWriter>();
172   Объявляет — bool bSuccess = Writer->BeginWriteToWavFile(Segment.SampleBuffer, FileName, FileFolder, [this](){});
174   Вызывает Completed.SetValue(bSuccess)
175   Вызывает ActiveWriters.Add(MoveTemp(Writer))
182 Если (const TConsoleVariableData<float>* CVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("MovieRenderPipeline.WaveOutput.WriteDelay")))
184   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Delaying main thread for %f seconds while audio writes to disk.", CVar->GetValueOnGameThread())
185   Вызывает FPlatformProcess::Sleep(CVar->GetValueOnGameThread())
```

<a id="sym-514839"></a>

## UMoviePipelineWaveOutput::BeginFinalizeImpl::__anon651fa9810102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 172 · function

```
UMoviePipelineWaveOutput::BeginFinalizeImpl::__anon651fa9810102()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this]
172 Пустое тело функции.
```

<a id="sym-514840"></a>

## UMoviePipelineWaveOutput::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 189 · function

```
void UMoviePipelineWaveOutput::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

AST · строки 189–202

```
191 Если (bFlushToDisk)
193   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "UMoviePipelineWaveOutput flushing disk...")
194   Объявляет — const double FlushBeginTime = FPlatformTime::Seconds();
196   Вызывает BeginFinalizeImpl()
197   Вызывает FinalizeImpl()
199   Объявляет — const float ElapsedS = float((FPlatformTime::Seconds() - FlushBeginTime));
200   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Finished flushing tasks to disk after %2.2fs!", ElapsedS)
```

<a id="sym-514841"></a>

## UMoviePipelineWaveOutput::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 204 · function

```
bool UMoviePipelineWaveOutput::HasFinishedProcessingImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–207

```
206 Возвращает true
```

<a id="sym-514842"></a>

## UMoviePipelineWaveOutput::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 209 · function

```
void UMoviePipelineWaveOutput::ValidateStateImpl()
```

AST · строки 209–218

```
211 Вызывает Super::ValidateStateImpl()
213 Если (!IsMoviePipelineAudioOutputSupported(this))
215   Записывает в ValidationState значение EMoviePipelineValidationState::Warnings
216   Вызывает ValidationResults.Add(NSLOCTEXT("MovieRenderPipeline", "WaveOutput_NotUsingDeterministicAudio", "Process must be launched with \"-deterministicaudio\" for this to work. Using a remote render will automatically add this argument."))
```

<a id="sym-514843"></a>

## UMoviePipelineWaveOutput::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 220 · function

```
void UMoviePipelineWaveOutput::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

Передаёт управление InOutCommandLineArgs.Add с аргументами "-deterministicaudio". Сам вызов записан как отдельная инструкция.

AST · строки 220–224

```
223 Вызывает InOutCommandLineArgs.Add("-deterministicaudio")
```

<a id="sym-514844"></a>

## UMoviePipelineWaveOutput::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MoviePipelineWaveOutput.cpp, строка 226 · function

```
void UMoviePipelineWaveOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesAudio из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в InTelemetry->bUsesAudio значение true
```

<a id="sym-514845"></a>

## FMovieRenderPipelineRenderPassesModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieRenderPipelineRenderPassesModule.cpp, строка 12 · function

```
void FMovieRenderPipelineRenderPassesModule::StartupModule()
```

AST · строки 12–42

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Если (IsRunningCookCommandlet())
17     Вызывает UE::Cook::FDelegates::ModifyCook.AddLambda( [](UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules) { // Ensure these assets (which are referenced only by code) get packaged const FString* Assets[] = { &UMoviePipelineDeferredPassBase::StencilLayerMaterialAsset, &UMoviePipelineDeferredPassBase::DefaultDepthAsset, &UMoviePipelineDeferredPassBase::DefaultMotionVectorsAsset }; for (const FString* Asset : Assets) { InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineRenderPassesModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } ); } } )
```

<a id="sym-514846"></a>

## FMovieRenderPipelineRenderPassesModule::StartupModule::__anona9f693720102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieRenderPipelineRenderPassesModule.cpp, строка 19 · function

```
FMovieRenderPipelineRenderPassesModule::StartupModule::__anona9f693720102(UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules)
```

Лямбда AST · строки 19–38

```
18 Захват лямбды — []
21 Объявляет — const FString* Assets[] = { &UMoviePipelineDeferredPassBase::StencilLayerMaterialAsset, &UMoviePipelineDeferredPassBase::DefaultDepthAsset, &UMoviePipelineDeferredPassBase::DefaultMotionVectorsAsset };
28 Перебор — for (const FString* Asset : Assets)
30   Вызывает InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineRenderPassesModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } )
```

<a id="sym-514847"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Private/MovieRenderPipelineRenderPassesModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FMovieRenderPipelineRenderPassesModule,MovieRenderPipelineRenderPasses)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-514848"></a>

## UMovieGraphDeferredPanoramicNode::UMovieGraphDeferredPanoramicNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 23 · prototype

```
UE_API UMovieGraphDeferredPanoramicNode::UMovieGraphDeferredPanoramicNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514520)

<a id="sym-514849"></a>

## UMovieGraphDeferredPanoramicNode::~UMovieGraphDeferredPanoramicNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 24 · prototype

```
UE_API UMovieGraphDeferredPanoramicNode::~UMovieGraphDeferredPanoramicNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514521)

<a id="sym-514850"></a>

## UMovieGraphDeferredPanoramicNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 27 · prototype

```
UE_API void UMovieGraphDeferredPanoramicNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514522)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-514851"></a>

## UMovieGraphDeferredPanoramicNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 31 · prototype

```
UE_API FEngineShowFlags UMovieGraphDeferredPanoramicNode::GetShowFlags() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514526)

Комментарий исходника

```
UMovieGraphImagePassBaseNode Interface
```

<a id="sym-514852"></a>

## UMovieGraphDeferredPanoramicNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 32 · prototype

```
UE_API EViewModeIndex UMovieGraphDeferredPanoramicNode::GetViewModeIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514531)

<a id="sym-514853"></a>

## UMovieGraphDeferredPanoramicNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 33 · prototype

```
UE_API TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphDeferredPanoramicNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514530)

<a id="sym-514854"></a>

## UMovieGraphDeferredPanoramicNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 34 · prototype

```
UE_API bool UMovieGraphDeferredPanoramicNode::GetWriteAllSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514532)

<a id="sym-514855"></a>

## UMovieGraphDeferredPanoramicNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 35 · prototype

```
UE_API int32 UMovieGraphDeferredPanoramicNode::GetNumSpatialSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514533)

<a id="sym-514856"></a>

## UMovieGraphDeferredPanoramicNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 36 · prototype

```
UE_API bool UMovieGraphDeferredPanoramicNode::GetDisableToneCurve() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514534)

<a id="sym-514857"></a>

## UMovieGraphDeferredPanoramicNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 37 · prototype

```
UE_API bool UMovieGraphDeferredPanoramicNode::GetAllowOCIO() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514535)

<a id="sym-514858"></a>

## UMovieGraphDeferredPanoramicNode::GetOverrideAntiAliasing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 38 · function

```
bool UMovieGraphDeferredPanoramicNode::GetOverrideAntiAliasing() const
```

AST · строки 38–38

```
38 Возвращает bOverride_AntiAliasingMethod
```

<a id="sym-514859"></a>

## UMovieGraphDeferredPanoramicNode::GetAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 39 · prototype

```
UE_API EAntiAliasingMethod UMovieGraphDeferredPanoramicNode::GetAntiAliasingMethod() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514536)

<a id="sym-514860"></a>

## UMovieGraphDeferredPanoramicNode::GetEnableHistoryPerTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 40 · function

```
bool UMovieGraphDeferredPanoramicNode::GetEnableHistoryPerTile() const
```

AST · строки 40–40

```
40 Возвращает bAllocateHistoryPerPane
```

<a id="sym-514861"></a>

## UMovieGraphDeferredPanoramicNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 41 · prototype

```
UE_API void UMovieGraphDeferredPanoramicNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514525)

<a id="sym-514862"></a>

## UMovieGraphDeferredPanoramicNode::PreLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 42 · prototype

```
UE_API void UMovieGraphDeferredPanoramicNode::PreLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514523)

<a id="sym-514863"></a>

## UMovieGraphDeferredPanoramicNode::PostLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 46 · prototype

```
UE_API void UMovieGraphDeferredPanoramicNode::PostLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514524)

<a id="sym-514864"></a>

## UMovieGraphDeferredPanoramicNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 54 · prototype

```
UE_API FText UMovieGraphDeferredPanoramicNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514527)

<a id="sym-514865"></a>

## UMovieGraphDeferredPanoramicNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 55 · prototype

```
UE_API FSlateIcon UMovieGraphDeferredPanoramicNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514528)

<a id="sym-514866"></a>

## UMovieGraphDeferredPanoramicNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPanoramicPassNode.h, строка 59 · prototype

```
UE_API void UMovieGraphDeferredPanoramicNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514529)

<a id="sym-514867"></a>

## UMovieGraphDeferredRenderPassNode::UMovieGraphDeferredRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 28 · prototype

```
UE_API UMovieGraphDeferredRenderPassNode::UMovieGraphDeferredRenderPassNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514545)

<a id="sym-514868"></a>

## UMovieGraphDeferredRenderPassNode::~UMovieGraphDeferredRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 29 · prototype

```
UE_API UMovieGraphDeferredRenderPassNode::~UMovieGraphDeferredRenderPassNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514546)

<a id="sym-514869"></a>

## UMovieGraphDeferredRenderPassNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 31 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514547)

<a id="sym-514870"></a>

## UMovieGraphDeferredRenderPassNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 32 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514548)

<a id="sym-514871"></a>

## UMovieGraphDeferredRenderPassNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 33 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

[Разбор связанной реализации](symbols-0515.md#sym-514550)

<a id="sym-514872"></a>

## UMovieGraphDeferredRenderPassNode::RegisterPassInstanceFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 62 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::RegisterPassInstanceFactory(FName InName,FPassInstanceFactory InFactory)
```

[Разбор связанной реализации](symbols-0515.md#sym-514537)

Комментарий исходника

```
Register a named factory that can override pass instance creation. This is used to tweak the
behavior of the Deferred Renderer node. Use sparingly; generally, creating a new node is the
best approach.
@param InName     Unique name identifying the pass instance factory.
                  If a factory with this name is already registered, it is replaced.
@param InFactory  The factory function.
```

<a id="sym-514873"></a>

## UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 65 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::UnregisterPassInstanceFactory(FName InName)
```

[Разбор связанной реализации](symbols-0515.md#sym-514538)

Комментарий исходника

```
Unregister a previously registered factory by name.
```

<a id="sym-514874"></a>

## UMovieGraphDeferredRenderPassNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 68 · prototype

```
UE_API FText UMovieGraphDeferredRenderPassNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514551)

<a id="sym-514875"></a>

## UMovieGraphDeferredRenderPassNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 69 · prototype

```
UE_API FSlateIcon UMovieGraphDeferredRenderPassNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514552)

<a id="sym-514876"></a>

## UMovieGraphDeferredRenderPassNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 74 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514540)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-514877"></a>

## UMovieGraphDeferredRenderPassNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 75 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514541)

<a id="sym-514878"></a>

## UMovieGraphDeferredRenderPassNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 76 · prototype

```
UE_API TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphDeferredRenderPassNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514544)

<a id="sym-514879"></a>

## UMovieGraphDeferredRenderPassNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 77 · prototype

```
UE_API bool UMovieGraphDeferredRenderPassNode::GetWriteAllSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514555)

<a id="sym-514880"></a>

## UMovieGraphDeferredRenderPassNode::GetAdditionalPostProcessMaterials

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 78 · prototype

```
UE_API TArray<FMoviePipelinePostProcessPass> UMovieGraphDeferredRenderPassNode::GetAdditionalPostProcessMaterials() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514556)

<a id="sym-514881"></a>

## UMovieGraphDeferredRenderPassNode::GetPPMFileNameFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 79 · prototype

```
UE_API FString UMovieGraphDeferredRenderPassNode::GetPPMFileNameFormatString() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514557)

<a id="sym-514882"></a>

## UMovieGraphDeferredRenderPassNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 80 · prototype

```
UE_API int32 UMovieGraphDeferredRenderPassNode::GetNumSpatialSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514558)

<a id="sym-514883"></a>

## UMovieGraphDeferredRenderPassNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 81 · prototype

```
UE_API bool UMovieGraphDeferredRenderPassNode::GetDisableToneCurve() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514559)

<a id="sym-514884"></a>

## UMovieGraphDeferredRenderPassNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 82 · prototype

```
UE_API bool UMovieGraphDeferredRenderPassNode::GetAllowOCIO() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514560)

<a id="sym-514885"></a>

## UMovieGraphDeferredRenderPassNode::GetOverrideAntiAliasing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 83 · function

```
bool UMovieGraphDeferredRenderPassNode::GetOverrideAntiAliasing() const
```

AST · строки 83–83

```
83 Возвращает bOverride_AntiAliasingMethod
```

<a id="sym-514886"></a>

## UMovieGraphDeferredRenderPassNode::GetAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 84 · prototype

```
UE_API EAntiAliasingMethod UMovieGraphDeferredRenderPassNode::GetAntiAliasingMethod() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514561)

<a id="sym-514887"></a>

## UMovieGraphDeferredRenderPassNode::GetEnableHighResolutionTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 85 · function

```
bool UMovieGraphDeferredRenderPassNode::GetEnableHighResolutionTiling() const
```

AST · строки 85–85

```
85 Возвращает bEnableHighResolutionTiling
```

<a id="sym-514888"></a>

## UMovieGraphDeferredRenderPassNode::GetTileCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 86 · function

```
FIntPoint UMovieGraphDeferredRenderPassNode::GetTileCount() const
```

Возвращает результат FIntPoint с аргументами TileCount, TileCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FIntPoint(TileCount, TileCount)
```

<a id="sym-514889"></a>

## UMovieGraphDeferredRenderPassNode::GetTileOverlapPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 87 · function

```
float UMovieGraphDeferredRenderPassNode::GetTileOverlapPercentage() const
```

AST · строки 87–87

```
87 Возвращает OverlapPercentage
```

<a id="sym-514890"></a>

## UMovieGraphDeferredRenderPassNode::GetEnablePageToSystemMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 88 · function

```
bool UMovieGraphDeferredRenderPassNode::GetEnablePageToSystemMemory() const
```

AST · строки 88–88

```
88 Возвращает bPageToSystemMemory
```

<a id="sym-514891"></a>

## UMovieGraphDeferredRenderPassNode::GetEnableHistoryPerTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 89 · function

```
bool UMovieGraphDeferredRenderPassNode::GetEnableHistoryPerTile() const
```

AST · строки 89–89

```
89 Возвращает bAllocateHistoryPerTile
```

<a id="sym-514892"></a>

## UMovieGraphDeferredRenderPassNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 93 · prototype

```
UE_API EViewModeIndex UMovieGraphDeferredRenderPassNode::GetViewModeIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514553)

Комментарий исходника

```
UMovieGraphImagePassBaseNode Interface
```

<a id="sym-514893"></a>

## UMovieGraphDeferredRenderPassNode::GetWriteBeautyPassToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 94 · prototype

```
UE_API bool UMovieGraphDeferredRenderPassNode::GetWriteBeautyPassToDisk() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514554)

<a id="sym-514894"></a>

## UMovieGraphDeferredRenderPassNode::PreLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 95 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::PreLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514542)

<a id="sym-514895"></a>

## UMovieGraphDeferredRenderPassNode::PostLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphDeferredPassNode.h, строка 99 · prototype

```
UE_API void UMovieGraphDeferredRenderPassNode::PostLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514543)

<a id="sym-514896"></a>

## UMovieGraphImagePassBaseNode::UMovieGraphImagePassBaseNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 31 · prototype

```
UE_API UMovieGraphImagePassBaseNode::UMovieGraphImagePassBaseNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514562)

<a id="sym-514897"></a>

## UMovieGraphImagePassBaseNode::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 33 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514574)

<a id="sym-514898"></a>

## UMovieGraphImagePassBaseNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 36 · prototype

```
UE_API EViewModeIndex UMovieGraphImagePassBaseNode::GetViewModeIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514570)

Комментарий исходника

```
Gets the view mode index that should be active for this renderer.
```

<a id="sym-514899"></a>

## UMovieGraphImagePassBaseNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 39 · prototype

```
UE_API FEngineShowFlags UMovieGraphImagePassBaseNode::GetShowFlags() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514571)

Комментарий исходника

```
Gets the show flags that should be active for this renderer.
```

<a id="sym-514900"></a>

## UMovieGraphImagePassBaseNode::GetDefaultShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 42 · prototype

```
UE_API TArray<uint32> UMovieGraphImagePassBaseNode::GetDefaultShowFlags() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514572)

Комментарий исходника

```
Gets any show flags that should be applied as defaults, before user changes are applied.
```

<a id="sym-514901"></a>

## UMovieGraphImagePassBaseNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 45 · function

```
bool UMovieGraphImagePassBaseNode::GetWriteAllSamples() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-514902"></a>

## UMovieGraphImagePassBaseNode::GetAdditionalPostProcessMaterials

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 48 · function

```
TArray<FMoviePipelinePostProcessPass> UMovieGraphImagePassBaseNode::GetAdditionalPostProcessMaterials() const
```

AST · строки 48–48

```
48 Возвращает {}
```

<a id="sym-514903"></a>

## UMovieGraphImagePassBaseNode::GetPPMFileNameFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 54 · function

```
FString UMovieGraphImagePassBaseNode::GetPPMFileNameFormatString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FString()
```

<a id="sym-514904"></a>

## UMovieGraphImagePassBaseNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 57 · function

```
int32 UMovieGraphImagePassBaseNode::GetNumSpatialSamples() const
```

AST · строки 57–57

```
57 Возвращает 1
```

<a id="sym-514905"></a>

## UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 61 · function

```
int32 UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp() const
```

Возвращает результат GetNumSpatialSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает GetNumSpatialSamples()
```

<a id="sym-514906"></a>

## UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 67 · prototype

```
UE_API int32 UMovieGraphImagePassBaseNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514573)

Комментарий исходника

```
The number of spatial samples that are performed during warm-up frames. This is called per-frame, so the value returned here can vary
during the warm-up process.
```

<a id="sym-514907"></a>

## UMovieGraphImagePassBaseNode::GetSeedOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 70 · function

```
int32 UMovieGraphImagePassBaseNode::GetSeedOffset() const
```

AST · строки 70–70

```
70 Возвращает 0
```

<a id="sym-514908"></a>

## UMovieGraphImagePassBaseNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 73 · function

```
bool UMovieGraphImagePassBaseNode::GetDisableToneCurve() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-514909"></a>

## UMovieGraphImagePassBaseNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 76 · function

```
bool UMovieGraphImagePassBaseNode::GetAllowOCIO() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-514910"></a>

## UMovieGraphImagePassBaseNode::GetAllowDenoiser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 79 · function

```
bool UMovieGraphImagePassBaseNode::GetAllowDenoiser() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-514911"></a>

## UMovieGraphImagePassBaseNode::GetOverrideAntiAliasing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 82 · function

```
bool UMovieGraphImagePassBaseNode::GetOverrideAntiAliasing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-514912"></a>

## UMovieGraphImagePassBaseNode::GetAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 85 · function

```
EAntiAliasingMethod UMovieGraphImagePassBaseNode::GetAntiAliasingMethod() const
```

AST · строки 85–85

```
85 Возвращает EAntiAliasingMethod::AAM_None
```

<a id="sym-514913"></a>

## UMovieGraphImagePassBaseNode::GetAllowsShowFlagsCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 88 · function

```
bool UMovieGraphImagePassBaseNode::GetAllowsShowFlagsCustomization() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-514914"></a>

## UMovieGraphImagePassBaseNode::GetAllowsCompositing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 91 · function

```
bool UMovieGraphImagePassBaseNode::GetAllowsCompositing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-514915"></a>

## UMovieGraphImagePassBaseNode::GetWriteBeautyPassToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 94 · function

```
bool UMovieGraphImagePassBaseNode::GetWriteBeautyPassToDisk() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-514916"></a>

## UMovieGraphImagePassBaseNode::GetForceLosslessCompression

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 97 · function

```
bool UMovieGraphImagePassBaseNode::GetForceLosslessCompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-514917"></a>

## UMovieGraphImagePassBaseNode::GetEnableHighResolutionTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 100 · function

```
bool UMovieGraphImagePassBaseNode::GetEnableHighResolutionTiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-514918"></a>

## UMovieGraphImagePassBaseNode::GetTileCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 103 · function

```
FIntPoint UMovieGraphImagePassBaseNode::GetTileCount() const
```

Возвращает результат FIntPoint с аргументами 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает FIntPoint(1, 1)
```

<a id="sym-514919"></a>

## UMovieGraphImagePassBaseNode::GetTileOverlapPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 106 · function

```
float UMovieGraphImagePassBaseNode::GetTileOverlapPercentage() const
```

AST · строки 106–106

```
106 Возвращает 0.f
```

<a id="sym-514920"></a>

## UMovieGraphImagePassBaseNode::GetEnablePageToSystemMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 109 · function

```
bool UMovieGraphImagePassBaseNode::GetEnablePageToSystemMemory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-514921"></a>

## UMovieGraphImagePassBaseNode::GetEnableHistoryPerTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 112 · function

```
bool UMovieGraphImagePassBaseNode::GetEnableHistoryPerTile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-514922"></a>

## UMovieGraphImagePassBaseNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 131 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514563)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-514923"></a>

## UMovieGraphImagePassBaseNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 132 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514564)

<a id="sym-514924"></a>

## UMovieGraphImagePassBaseNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 133 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514565)

<a id="sym-514925"></a>

## UMovieGraphImagePassBaseNode::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 134 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::GatherOutputPassesImpl(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514566)

<a id="sym-514926"></a>

## UMovieGraphImagePassBaseNode::UpdateRenderPassTelemetryImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 135 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::UpdateRenderPassTelemetryImpl(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514568)

<a id="sym-514927"></a>

## UMovieGraphImagePassBaseNode::GatherRenderCameraSourcesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 136 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::GatherRenderCameraSourcesImpl(TArray<TSharedRef<FMovieGraphRenderCameraSource>> & OutSources) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514567)

<a id="sym-514928"></a>

## UMovieGraphImagePassBaseNode::GetNumSceneViewsRenderedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 137 · function

```
int32 UMovieGraphImagePassBaseNode::GetNumSceneViewsRenderedImpl() const
```

Возвращает результат CurrentInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает CurrentInstances.Num()
```

<a id="sym-514929"></a>

## UMovieGraphImagePassBaseNode::GetPreviewBannerMessagesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 138 · prototype

```
UE_API void UMovieGraphImagePassBaseNode::GetPreviewBannerMessagesImpl(const FMovieGraphRenderDataIdentifier & InIdentifier,TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514569)

<a id="sym-514930"></a>

## UMovieGraphImagePassBaseNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 141 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphImagePassBaseNode::CreateInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–141

```
141 Возвращает nullptr
```

<a id="sym-514931"></a>

## UMovieGraphImagePassBaseNode::PreLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 148 · function

```
void UMovieGraphImagePassBaseNode::PreLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 148–151

```
151 Пустое тело функции.
```

<a id="sym-514932"></a>

## UMovieGraphImagePassBaseNode::PostLayerRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphImagePassBaseNode.h, строка 158 · function

```
void UMovieGraphImagePassBaseNode::PostLayerRender(const TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> & InInstance,const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 158–161

```
161 Пустое тело функции.
```

<a id="sym-514933"></a>

## UMovieGraphPathTracerRenderPassNode::UMovieGraphPathTracerRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 38 · prototype

```
UE_API UMovieGraphPathTracerRenderPassNode::UMovieGraphPathTracerRenderPassNode()
```

[Разбор связанной реализации](symbols-0515.md#sym-514576)

<a id="sym-514934"></a>

## UMovieGraphPathTracerRenderPassNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 41 · prototype

```
UE_API FText UMovieGraphPathTracerRenderPassNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514578)

<a id="sym-514935"></a>

## UMovieGraphPathTracerRenderPassNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 42 · prototype

```
UE_API FSlateIcon UMovieGraphPathTracerRenderPassNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514579)

<a id="sym-514936"></a>

## UMovieGraphPathTracerRenderPassNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 46 · prototype

```
UE_API void UMovieGraphPathTracerRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514580)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-514937"></a>

## UMovieGraphPathTracerRenderPassNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 47 · prototype

```
UE_API void UMovieGraphPathTracerRenderPassNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0515.md#sym-514581)

<a id="sym-514938"></a>

## UMovieGraphPathTracerRenderPassNode::GetWriteAllSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 51 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetWriteAllSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514584)

Комментарий исходника

```
UMovieGraphImagePassBaseNode Interface
```

<a id="sym-514939"></a>

## UMovieGraphPathTracerRenderPassNode::GetAdditionalPostProcessMaterials

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 52 · prototype

```
UE_API TArray<FMoviePipelinePostProcessPass> UMovieGraphPathTracerRenderPassNode::GetAdditionalPostProcessMaterials() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514585)

<a id="sym-514940"></a>

## UMovieGraphPathTracerRenderPassNode::GetPPMFileNameFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 53 · prototype

```
UE_API FString UMovieGraphPathTracerRenderPassNode::GetPPMFileNameFormatString() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514586)

<a id="sym-514941"></a>

## UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 54 · prototype

```
UE_API int32 UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamples() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514587)

<a id="sym-514942"></a>

## UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamplesDuringWarmUp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 55 · prototype

```
UE_API int32 UMovieGraphPathTracerRenderPassNode::GetNumSpatialSamplesDuringWarmUp(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514589)

<a id="sym-514943"></a>

## UMovieGraphPathTracerRenderPassNode::GetSeedOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 56 · prototype

```
UE_API int32 UMovieGraphPathTracerRenderPassNode::GetSeedOffset() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514588)

<a id="sym-514944"></a>

## UMovieGraphPathTracerRenderPassNode::GetDisableToneCurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 57 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetDisableToneCurve() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514590)

<a id="sym-514945"></a>

## UMovieGraphPathTracerRenderPassNode::GetAllowOCIO

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 58 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetAllowOCIO() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514591)

<a id="sym-514946"></a>

## UMovieGraphPathTracerRenderPassNode::GetAllowDenoiser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 59 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetAllowDenoiser() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514592)

<a id="sym-514947"></a>

## UMovieGraphPathTracerRenderPassNode::GetWriteBeautyPassToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 60 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetWriteBeautyPassToDisk() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514593)

<a id="sym-514948"></a>

## UMovieGraphPathTracerRenderPassNode::CreateInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 61 · prototype

```
UE_API TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UMovieGraphPathTracerRenderPassNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514575)

<a id="sym-514949"></a>

## UMovieGraphPathTracerRenderPassNode::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 62 · prototype

```
UE_API FEngineShowFlags UMovieGraphPathTracerRenderPassNode::GetShowFlags() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514594)

<a id="sym-514950"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnableHighResolutionTiling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 63 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetEnableHighResolutionTiling() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514595)

<a id="sym-514951"></a>

## UMovieGraphPathTracerRenderPassNode::GetTileCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 64 · prototype

```
UE_API FIntPoint UMovieGraphPathTracerRenderPassNode::GetTileCount() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514596)

<a id="sym-514952"></a>

## UMovieGraphPathTracerRenderPassNode::GetTileOverlapPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 65 · prototype

```
UE_API float UMovieGraphPathTracerRenderPassNode::GetTileOverlapPercentage() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514597)

<a id="sym-514953"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnablePageToSystemMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 66 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetEnablePageToSystemMemory() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514598)

<a id="sym-514954"></a>

## UMovieGraphPathTracerRenderPassNode::GetEnableHistoryPerTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 67 · prototype

```
UE_API bool UMovieGraphPathTracerRenderPassNode::GetEnableHistoryPerTile() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514599)

<a id="sym-514955"></a>

## UMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 71 · prototype

```
UE_API void UMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514577)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-514956"></a>

## UMovieGraphPathTracerRenderPassNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 74 · prototype

```
UE_API void UMovieGraphPathTracerRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514600)

<a id="sym-514957"></a>

## UMovieGraphPathTracerRenderPassNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 75 · prototype

```
UE_API void UMovieGraphPathTracerRenderPassNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

[Разбор связанной реализации](symbols-0515.md#sym-514602)

<a id="sym-514958"></a>

## UMovieGraphPathTracerRenderPassNode::GetCoolingDownFrameCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 79 · prototype

```
UE_API int32 UMovieGraphPathTracerRenderPassNode::GetCoolingDownFrameCount() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514582)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-514959"></a>

## UMovieGraphPathTracerRenderPassNode::GetViewModeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Nodes/MovieGraphPathTracerPassNode.h, строка 83 · prototype

```
UE_API EViewModeIndex UMovieGraphPathTracerRenderPassNode::GetViewModeIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514583)

Комментарий исходника

```
UMovieGraphCoreRenderPassNode Interface
```

<a id="sym-514960"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::FMovieGraphDeferredPanoramicPass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 16 · prototype

```
UE_API UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::FMovieGraphDeferredPanoramicPass()
```

[Разбор связанной реализации](symbols-0515.md#sym-514613)

<a id="sym-514961"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 19 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0515.md#sym-514616)

Комментарий исходника

```
FMovieGraphImagePassBase Interface
```

<a id="sym-514962"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 20 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Teardown()
```

[Разбор связанной реализации](symbols-0515.md#sym-514617)

<a id="sym-514963"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 21 · prototype

```
UE_API UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514620)

<a id="sym-514964"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 22 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514618)

<a id="sym-514965"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetOrCreateAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 23 · prototype

```
UE_API TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetOrCreateAccumulator(TObjectPtr<UMovieGraphDefaultRenderer> InGraphRenderer,const UE::MovieGraph::FMovieGraphSampleState & InSampleState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-514966"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetAccumulateSampleFunction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 24 · prototype

```
UE_API FAccumulatorSampleFunc UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetAccumulateSampleFunction() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514630)

<a id="sym-514967"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 25 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514619)

<a id="sym-514968"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetBranchName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 26 · prototype

```
UE_API FName UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetBranchName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514623)

<a id="sym-514969"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 27 · prototype

```
UE_API FString UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetCameraName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514624)

<a id="sym-514970"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetRenderCameraIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 28 · prototype

```
UE_API int32 UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetRenderCameraIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514625)

<a id="sym-514971"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 32 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514626)

Комментарий исходника

```
FMovieGraphDeferredPass Interface
```

<a id="sym-514972"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 36 · prototype

```
UE_API bool UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514621)

<a id="sym-514973"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetSceneViewState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPanoramicPass.h, строка 37 · prototype

```
UE_API FSceneViewStateInterface * UE::MovieGraph::Rendering::FMovieGraphDeferredPanoramicPass::GetSceneViewState(UMovieGraphDeferredPanoramicNode * ParentNodeThisFrame,int32_t PaneX,int32_t PaneY)
```

[Разбор связанной реализации](symbols-0515.md#sym-514622)

<a id="sym-514974"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 22 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,TWeakObjectPtr<UMovieGraphImagePassBaseNode> InRenderPassNode,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0515.md#sym-514638)

Комментарий исходника

```
FMovieGraphImagePassBase Interface
```

<a id="sym-514975"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 23 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Teardown()
```

[Разбор связанной реализации](symbols-0515.md#sym-514639)

<a id="sym-514976"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 24 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0515.md#sym-514649)

<a id="sym-514977"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 25 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514640)

<a id="sym-514978"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 26 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0515.md#sym-514641)

<a id="sym-514979"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetBranchName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 27 · prototype

```
UE_API FName UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetBranchName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514642)

<a id="sym-514980"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 28 · prototype

```
UE_API FString UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetCameraName() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514643)

<a id="sym-514981"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 29 · prototype

```
UE_API UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514645)

<a id="sym-514982"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ShouldDiscardOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 30 · prototype

```
UE_API bool UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ShouldDiscardOutput(const TSharedRef<FSceneViewFamilyContext> & InFamily,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514644)

<a id="sym-514983"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetRenderCameraIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 31 · prototype

```
UE_API int32 UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetRenderCameraIndex() const
```

[Разбор связанной реализации](symbols-0515.md#sym-514635)

<a id="sym-514984"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::FCreateViewResult::FCreateViewResult

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 51 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphDeferredPass::FCreateViewResult::FCreateViewResult(const TSharedRef<FSceneViewFamilyContext> InViewFamily)
```

[Разбор связанной реализации](symbols-0515.md#sym-514646)

<a id="sym-514985"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::HasRenderResourceParametersChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 59 · prototype

```
UE_API bool UE::MovieGraph::Rendering::FMovieGraphDeferredPass::HasRenderResourceParametersChanged(const FIntPoint & AccumulatorResolution,const FIntPoint & BackbufferResolution) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514647)

<a id="sym-514986"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::PostRendererSubmission

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 60 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514652)

<a id="sym-514987"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetSceneViewState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 61 · prototype

```
UE_API FSceneViewStateInterface * UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetSceneViewState(UMovieGraphImagePassBaseNode * ParentNodeThisFrame,int32_t TileX,int32_t TileY)
```

[Разбор связанной реализации](symbols-0515.md#sym-514636)

<a id="sym-514988"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetResolutionAndCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 64 · prototype

```
UE_API FResolutionAndCameraInfo UE::MovieGraph::Rendering::FMovieGraphDeferredPass::GetResolutionAndCameraInfo(UMovieGraphEvaluatedConfig * InEvaluatedConfig) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514637)

Комментарий исходника

```
Provides the resolution and camera information that should be used for the next render.
```

<a id="sym-514989"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::CreateConfiguredView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 73 · prototype

```
UE_API FCreateViewResult UE::MovieGraph::Rendering::FMovieGraphDeferredPass::CreateConfiguredView(UE::MovieGraph::DefaultRenderer::FCameraInfo & InOutCameraInfo,const FViewFamilyInitData & InViewFamilyInitData,const FIntPoint & InBackbufferResolution,const FIntPoint & InAccumulatorResolution,UMovieGraphImagePassBaseNode * InParentNode,const int32 TileX,const int32 TileY)
```

[Разбор связанной реализации](symbols-0515.md#sym-514648)

Комментарий исходника

```
Encapsulates the shared view creation pipeline: GetSceneViewState -> CreateSceneViewFamily ->
CreateViewInitOptions -> CalculateProjectionMatrix -> ModifyProjectionMatrixForTiling ->
CreateSceneView -> ApplyMovieGraphOverrides. Used by both the base Render() and derived passes.
Respects the bAutoRestoreViewStateMirror flag: when false, the per-call SystemMemoryMirrorRestore()
is skipped so derived passes can manage restore/backup at their own granularity.
```

<a id="sym-514990"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ComputeProjectionMatrixJitter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 83 · prototype

```
UE_API FVector2D UE::MovieGraph::Rendering::FMovieGraphDeferredPass::ComputeProjectionMatrixJitter(const FVector2D & InDefaultJitter,const FIntPoint & InBackbufferResolution) const
```

[Разбор связанной реализации](symbols-0515.md#sym-514653)

Комментарий исходника

```
Computes the projection matrix jitter amount for the current sample. Override to provide a custom jitter.
```

<a id="sym-514991"></a>

## UE::MovieGraph::Rendering::FMovieGraphDeferredPass::WritePerViewMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphDeferredPass.h, строка 91 · prototype

```
UE_API void UE::MovieGraph::Rendering::FMovieGraphDeferredPass::WritePerViewMetadata(TMap<FString,FString> & InOutMetadata,const FSceneView & InView,const FSceneViewInitOptions & InViewInitOptions,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo,const FMovieGraphRenderDataIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0515.md#sym-514634)

Комментарий исходника

```
Populates the standard per-layer/per-view metadata (camera matrices, location/rotation,
cine-camera attributes, blended PP settings) shared by all deferred-style passes. Derived passes
that build their own SampleState should call this so their layers carry the same camera/view
metadata as stock deferred passes.
```

<a id="sym-514992"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 31 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514993"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::~FMovieGraphRenderDataAccumulationArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 32 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::~FMovieGraphRenderDataAccumulationArgs()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514994"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 33 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs(const FMovieGraphRenderDataAccumulationArgs &)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514995"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 34 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::FMovieGraphRenderDataAccumulationArgs(FMovieGraphRenderDataAccumulationArgs &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-514996"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 35 · prototype

```
FMovieGraphRenderDataAccumulationArgs & UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::operator =(const FMovieGraphRenderDataAccumulationArgs &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-514997"></a>

## UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 36 · prototype

```
FMovieGraphRenderDataAccumulationArgs & UE::MovieGraph::Rendering::FMovieGraphRenderDataAccumulationArgs::operator =(FMovieGraphRenderDataAccumulationArgs &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-514998"></a>

## UE::MovieGraph::Rendering::AccumulateSample_TaskThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 41 · prototype

```
void UE::MovieGraph::Rendering::AccumulateSample_TaskThread(TUniquePtr<FImagePixelData> && InPixelData,const TSharedRef<::UE::MovieGraph::FMovieGraphSampleState> InSampleState,const TSharedRef<::MoviePipeline::IMoviePipelineAccumulationArgs> InAccumulatorArgs)
```

[Разбор связанной реализации](symbols-0515.md#sym-514681)

Комментарий исходника

```
Forward Declare
```

<a id="sym-514999"></a>

## UE::MovieGraph::Rendering::FViewFamilyInitData::FViewFamilyInitData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 45 · function

```
UE::MovieGraph::Rendering::FViewFamilyInitData::FViewFamilyInitData()
```

AST · строки 45–56

```
46 Инициализирует — : RenderTarget(nullptr) , World(nullptr) , SceneCaptureSource(ESceneCaptureSource::SCS_MAX) , bWorldIsPaused(false) , FrameIndex(-1) , AntiAliasingMethod(EAntiAliasingMethod::AAM_None) , ShowFlags(ESFIM_Game) , ViewModeIndex(VMI_Lit) , bIsCameraCut(false)
55 Пустое тело функции.
```

<a id="sym-515000"></a>

## UE::MovieGraph::Rendering::FMovieGraphImagePassBase::FMovieGraphImagePassBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineRenderPasses/Public/Graph/Renderers/MovieGraphImagePassBase.h, строка 75 · prototype

```
UE::MovieGraph::Rendering::FMovieGraphImagePassBase::FMovieGraphImagePassBase()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

