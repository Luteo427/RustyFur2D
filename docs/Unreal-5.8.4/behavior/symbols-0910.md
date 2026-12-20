# Записи 909001–910000

[По модулям](README.md) · [Предыдущий том](symbols-0909.md) · [Следующий том](symbols-0911.md)

<a id="sym-909001"></a>

## STakeRecorderSources::OnKeyDown

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 441 · function

```
FReply STakeRecorderSources::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 441–449

```
443 Если (CommandList->ProcessCommandBindings(InKeyEvent))
445   Возвращает FReply::Handled()
448 Возвращает FReply::Unhandled()
```

<a id="sym-909002"></a>

## STakeRecorderSources::GetSelectedSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 451 · function

```
void STakeRecorderSources::GetSelectedSources(TArray<UTakeRecorderSource * > & OutSources) const
```

AST · строки 451–465

```
453 Объявляет — TArray<TSharedPtr<ITakeRecorderSourceTreeItem>> SelectedItems;
455 Вызывает TreeView->GetSelectedItems(SelectedItems)
456 Перебор — for (TSharedPtr<ITakeRecorderSourceTreeItem> Item : SelectedItems)
458   Объявляет — TSharedPtr<FTakeRecorderSourceTreeItem> SourceItem = Item->AsSource();
459   Объявляет — UTakeRecorderSource* SourcePtr = SourceItem.IsValid() ? SourceItem->WeakSource.Get() : nullptr;
460   Если (SourcePtr)
462     Вызывает OutSources.Add(SourcePtr)
```

<a id="sym-909003"></a>

## STakeRecorderSources::SetSourceObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 467 · function

```
void STakeRecorderSources::SetSourceObject(UTakeRecorderSources * InSources)
```

AST · строки 467–471

```
469 Записывает в WeakSources значение InSources
470 Вызывает ReconstructTree()
```

<a id="sym-909004"></a>

## STakeRecorderSources::ReconstructTree

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 473 · function

```
void STakeRecorderSources::ReconstructTree()
```

AST · строки 473–590

```
475 Объявляет — UTakeRecorderSources* Sources = WeakSources.Get();
476 Если (!Sources)
478   Записывает в CachedSourcesSerialNumber значение uint32(-1)
479   Вызывает RootNodes.Reset()
480   Завершает вызов без значения
483 Записывает в CachedSourcesSerialNumber значение Sources->GetSourcesSerialNumber()
485 Объявляет — TSortedMap<FString, TSharedPtr<FTakeRecorderSourceCategory>> RootCategories;
486 Перебор — for (TSharedPtr<ITakeRecorderSourceTreeItem> RootItem : RootNodes)
488   Объявляет — TSharedPtr<FTakeRecorderSourceCategory> RootCategory = RootItem->AsCategory();
489   Если (RootCategory.IsValid())
491     Вызывает RootCategory->Children.Reset()
492     Вызывает RootCategories.Add(RootCategory->Category.ToString(), RootCategory)
496 Вызывает RootNodes.Reset()
499 Объявляет — TMap<FObjectKey, TSharedPtr<FTakeRecorderSourceTreeItem>> OldSourceToTreeItem;
500 Вызывает Swap(SourceToTreeItem, OldSourceToTreeItem)
503 Объявляет — static const FName CategoryName = "Category";
505 Перебор — for (UTakeRecorderSource* Source : Sources->GetSources())
507   Если (!Source)
509     Переходит к следующей итерации — continue;
513   Объявляет — FString Category = Source->GetCategoryText().ToString();
514   Если (Category.IsEmpty())
516     Записывает в Category значение Source->GetClass()->GetMetaData(CategoryName)
520   Объявляет — TSharedPtr<FTakeRecorderSourceCategory> CategoryNode = RootCategories.FindRef(Category);
521   Если (!CategoryNode.IsValid())
523     Записывает в CategoryNode значение RootCategories.Add(Category, MakeShared<FTakeRecorderSourceCategory>(Category))
525     Вызывает TreeView->SetItemExpansion(CategoryNode, true)
529   Объявляет — FObjectKey SourceKey(Source);
530   Объявляет — TSharedPtr<FTakeRecorderSourceTreeItem> SourceItem = SourceToTreeItem.FindRef(SourceKey);
531   Если (!SourceItem.IsValid())
533     Записывает в SourceItem значение OldSourceToTreeItem.FindRef(Source)
534     Если (SourceItem.IsValid())
536       Вызывает SourceToTreeItem.Add(SourceKey, SourceItem)
538     Иначе
540       Записывает в SourceItem значение MakeShared<FTakeRecorderSourceTreeItem>(Source)
541       Вызывает SourceToTreeItem.Add(SourceKey, SourceItem)
543       Вызывает TreeView->SetItemExpansion(SourceItem, true)
547   Вызывает check(SourceItem.IsValid())
548   Вызывает CategoryNode->Children.Add(SourceItem)
552 Вызывает RootNodes.Reset(RootCategories.Num())
553 Перебор — for(TTuple<FString, TSharedPtr<FTakeRecorderSourceCategory>>& Pair : RootCategories)
555   Если (Pair.Value->Children.Num() == 0)
557     Переходит к следующей итерации — continue;
561   Объявляет — TArray<TTuple<int32, FString>> SortData;
562   Вызывает SortData.Reserve(Pair.Value->Children.Num())
563   Перебор — for (TSharedPtr<FTakeRecorderSourceTreeItem> Item : Pair.Value->Children)
565     Вызывает SortData.Add(MakeTuple(SortData.Num(), Item->GetLabel().ToString()))
568   Объявляет — auto SortPredicate = [](TTuple<int32, FString>& A, TTuple<int32, FString>& B) { return A.Get<1>() <= B.Get<1>(); };
573   Вызывает Algo::Sort(SortData, SortPredicate)
576   Объявляет — TArray<TSharedPtr<FTakeRecorderSourceTreeItem>> NewChildren;
577   Вызывает NewChildren.Reserve(SortData.Num())
578   Перебор — for (const TTuple<int32, FString>& Item : SortData)
580     Вызывает NewChildren.Add(Pair.Value->Children[Item.Get<0>()])
583   Вызывает Swap(Pair.Value->Children, NewChildren)
586   Вызывает RootNodes.Add(Pair.Value)
589 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-909005"></a>

## STakeRecorderSources::ReconstructTree::__anon933288be0102

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 569 · function

```
STakeRecorderSources::ReconstructTree::__anon933288be0102(TTuple<int32, FString>& A, TTuple<int32, FString>& B)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — []
570 Возвращает A.Get<1>() <= B.Get<1>()
```

<a id="sym-909006"></a>

## STakeRecorderSources::OnGenerateRow

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 592 · function

```
TSharedRef<ITableRow> STakeRecorderSources::OnGenerateRow(TSharedPtr<ITakeRecorderSourceTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

AST · строки 592–599

```
594 Возвращает SNew(STableRow<TSharedPtr<ITakeRecorderSourceTreeItem>>, Tree) [ Item->ConstructWidget(SharedThis(this)) ]
```

<a id="sym-909007"></a>

## STakeRecorderSources::OnGetChildren

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 601 · function

```
void STakeRecorderSources::OnGetChildren(TSharedPtr<ITakeRecorderSourceTreeItem> Item,TArray<TSharedPtr<ITakeRecorderSourceTreeItem>> & OutChildItems)
```

AST · строки 601–608

```
603 Объявляет — TSharedPtr<FTakeRecorderSourceCategory> Category = Item->AsCategory();
604 Если (Category.IsValid())
606   Вызывает OutChildItems.Append(Category->Children)
```

<a id="sym-909008"></a>

## STakeRecorderSources::OnDragDropTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 610 · function

```
FReply STakeRecorderSources::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 610–632

```
612 Объявляет — TSharedPtr<FDragDropOperation> DragDropOperation = InDragDropEvent.GetOperation();
613 Если (!DragDropOperation)
615   Возвращает FReply::Unhandled()
618 Объявляет — UTakeRecorderSources* Sources = WeakSources.Get();
619 Если (Sources)
621   Перебор — for (ITakeRecorderDropHandler* Handler : ITakeRecorderDropHandler::GetDropHandlers())
623     Если (Handler->CanHandleOperation(DragDropOperation, Sources))
625       Вызывает Handler->HandleOperation(DragDropOperation, Sources)
626       Возвращает FReply::Handled()
631 Возвращает FReply::Unhandled()
```

<a id="sym-909009"></a>

## STakeRecorderSources::CanDragDropTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 634 · function

```
bool STakeRecorderSources::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation)
```

AST · строки 634–654

```
636 Если (IsLocked())
638   Возвращает false
641 Объявляет — UTakeRecorderSources* Sources = WeakSources.Get();
642 Если (Sources)
644   Перебор — for (ITakeRecorderDropHandler* Handler : ITakeRecorderDropHandler::GetDropHandlers())
646     Если (Handler->CanHandleOperation(InOperation, Sources))
648       Возвращает true
653 Возвращает false
```

<a id="sym-909010"></a>

## STakeRecorderSources::OnDeleteSelected

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 656 · function

```
void STakeRecorderSources::OnDeleteSelected()
```

AST · строки 656–677

```
659 Если (IsLocked())
661   Завершает вызов без значения
664 Объявляет — UTakeRecorderSources* Sources = WeakSources.Get();
665 Если (Sources)
667   Объявляет — TArray<TSharedPtr<ITakeRecorderSourceTreeItem>> Items = TreeView->GetSelectedItems();
669   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteSelection", "Delete Selected {0}|plural(one=Source, other=Sources)"), Items.Num()));
670   Вызывает Sources->Modify()
672   Перебор — for (TSharedPtr<ITakeRecorderSourceTreeItem> Item : Items)
674     Вызывает Item->Delete(Sources)
```

<a id="sym-909011"></a>

## STakeRecorderSources::IsLocked

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.cpp, строка 679 · function

```
bool STakeRecorderSources::IsLocked() const
```

AST · строки 679–694

```
681 Объявляет — UTakeRecorderSources* Sources = WeakSources.Get();
682 Если (Sources)
684   Если (ULevelSequence* OwningSequence = Sources->GetTypedOuter<ULevelSequence>())
686     Если (UTakeMetaData* TakeMetaData = OwningSequence->FindMetaData<UTakeMetaData>())
688       Возвращает TakeMetaData->IsLocked()
693 Возвращает false
```

<a id="sym-909012"></a>

## STakeRecorderSources::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 32 · function

```
STakeRecorderSources::SLATE_BEGIN_ARGS(STakeRecorderSources)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-909013"></a>

## STakeRecorderSources::SLATE_EVENT

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 33 · prototype

```
STakeRecorderSources::SLATE_EVENT(FOnSourcesSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-909014"></a>

## STakeRecorderSources::SetSourceObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 38 · prototype

```
void STakeRecorderSources::SetSourceObject(UTakeRecorderSources * InSources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909003)

<a id="sym-909015"></a>

## STakeRecorderSources::GetSelectedSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 40 · prototype

```
void STakeRecorderSources::GetSelectedSources(TArray<UTakeRecorderSource * > & OutSources) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909002)

<a id="sym-909016"></a>

## STakeRecorderSources::OnKeyDown

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 44 · prototype

```
FReply STakeRecorderSources::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909001)

<a id="sym-909017"></a>

## STakeRecorderSources::Tick

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 45 · prototype

```
void STakeRecorderSources::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0909.md#sym-909000)

<a id="sym-909018"></a>

## STakeRecorderSources::ReconstructTree

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 49 · prototype

```
void STakeRecorderSources::ReconstructTree()
```

[Разбор связанной реализации](symbols-0910.md#sym-909004)

<a id="sym-909019"></a>

## STakeRecorderSources::OnGenerateRow

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 51 · prototype

```
TSharedRef<ITableRow> STakeRecorderSources::OnGenerateRow(TSharedPtr<ITakeRecorderSourceTreeItem> Item,const TSharedRef<STableViewBase> & Tree)
```

[Разбор связанной реализации](symbols-0910.md#sym-909006)

<a id="sym-909020"></a>

## STakeRecorderSources::OnGetChildren

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 53 · prototype

```
void STakeRecorderSources::OnGetChildren(TSharedPtr<ITakeRecorderSourceTreeItem> Item,TArray<TSharedPtr<ITakeRecorderSourceTreeItem>> & OutChildItems)
```

[Разбор связанной реализации](symbols-0910.md#sym-909007)

<a id="sym-909021"></a>

## STakeRecorderSources::OnDragDropTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 55 · prototype

```
FReply STakeRecorderSources::OnDragDropTarget(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909008)

<a id="sym-909022"></a>

## STakeRecorderSources::CanDragDropTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 57 · prototype

```
bool STakeRecorderSources::CanDragDropTarget(TSharedPtr<FDragDropOperation> InOperation)
```

[Разбор связанной реализации](symbols-0910.md#sym-909009)

<a id="sym-909023"></a>

## STakeRecorderSources::OnDeleteSelected

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 59 · prototype

```
void STakeRecorderSources::OnDeleteSelected()
```

[Разбор связанной реализации](symbols-0910.md#sym-909010)

<a id="sym-909024"></a>

## STakeRecorderSources::IsLocked

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderSources.h, строка 61 · prototype

```
bool STakeRecorderSources::IsLocked() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909011)

<a id="sym-909025"></a>

## STakeRecorderTabContent::Construct

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 28 · function

```
void STakeRecorderTabContent::Construct(const FArguments & InArgs)
```

AST · строки 28–45

```
30 Записывает в TitleAttribute значение ITakeRecorderModule::TakeRecorderTabLabel
31 Записывает в IconAttribute значение FTakeRecorderStyle::Get().GetBrush("TakeRecorder.TabIcon")
35 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STakeRecorderTabContent::OnActiveTimer))
37 Объявляет — UTakeRecorderPanel* NewTakeRecorderPanel = NewObject<UTakeRecorderPanel>();
39 Вызывает NewTakeRecorderPanel->InitializePanel(SharedThis(this))
40 Вызывает UTakeRecorderBlueprintLibrary::SetTakeRecorderPanel(NewTakeRecorderPanel)
41 Если (FEngineAnalytics::IsAvailable())
43   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.PanelOpened"))
```

<a id="sym-909026"></a>

## STakeRecorderTabContent::~STakeRecorderTabContent

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 47 · function

```
STakeRecorderTabContent::~STakeRecorderTabContent()
```

Передаёт управление UTakeRecorderBlueprintLibrary::SetTakeRecorderPanel с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает UTakeRecorderBlueprintLibrary::SetTakeRecorderPanel(nullptr)
```

<a id="sym-909027"></a>

## STakeRecorderTabContent::OnActiveTimer

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 52 · function

```
EActiveTimerReturnType STakeRecorderTabContent::OnActiveTimer(double InCurrentTime,float InDeltaTime)
```

AST · строки 52–59

```
54 Если (!GetMode().IsSet())
56   Вызывает SetupForRecording((UTakePreset*)nullptr)
58 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-909028"></a>

## STakeRecorderTabContent::GetTitle

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 61 · function

```
FText STakeRecorderTabContent::GetTitle() const
```

Возвращает результат TitleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TitleAttribute.Get()
```

<a id="sym-909029"></a>

## STakeRecorderTabContent::GetIcon

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 66 · function

```
const FSlateBrush * STakeRecorderTabContent::GetIcon() const
```

Возвращает результат IconAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает IconAttribute.Get()
```

<a id="sym-909030"></a>

## STakeRecorderTabContent::GetMode

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 71 · function

```
TOptional<ETakeRecorderPanelMode> STakeRecorderTabContent::GetMode() const
```

AST · строки 71–85

```
73 Если (WeakPanel.IsValid())
75   Возвращает WeakPanel.Pin()->GetMode()
77 Иначе
77   Если (WeakAssetEditor.IsValid())
79     Возвращает ETakeRecorderPanelMode::EditingPreset
81   Иначе
83     Возвращает TOptional<ETakeRecorderPanelMode>()
```

<a id="sym-909031"></a>

## STakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 87 · function

```
void STakeRecorderTabContent::SetupForRecording(UTakePreset * BasePreset)
```

AST · строки 87–109

```
89 Записывает в WeakAssetEditor значение nullptr
91 Записывает в TitleAttribute значение ITakeRecorderModule::TakeRecorderTabLabel
92 Записывает в IconAttribute значение FAppStyle::Get().GetBrush("SequenceRecorder.TabIcon")
95 Операция — ChildSlot [ SNullWidget::NullWidget ]
97 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, STakeRecorderPanel) .BasePreset(BasePreset) ]
105 Если (FEngineAnalytics::IsAvailable())
107   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.SetupForRecordingFromPreset"))
```

<a id="sym-909032"></a>

## STakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 111 · function

```
void STakeRecorderTabContent::SetupForRecording(ULevelSequence * LevelSequenceAsset)
```

AST · строки 111–133

```
113 Записывает в WeakAssetEditor значение nullptr
115 Записывает в TitleAttribute значение ITakeRecorderModule::TakeRecorderTabLabel
116 Записывает в IconAttribute значение FTakeRecorderStyle::Get().GetBrush("TakeRecorder.TabIcon")
119 Операция — ChildSlot [ SNullWidget::NullWidget ]
121 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, STakeRecorderPanel) .BaseSequence(LevelSequenceAsset) ]
129 Если (FEngineAnalytics::IsAvailable())
131   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.SetupForRecordingFromLevelSequence"))
```

<a id="sym-909033"></a>

## STakeRecorderTabContent::SetupForRecordingInto

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 135 · function

```
void STakeRecorderTabContent::SetupForRecordingInto(ULevelSequence * LevelSequenceAsset)
```

AST · строки 135–157

```
137 Записывает в WeakAssetEditor значение nullptr
139 Записывает в TitleAttribute значение ITakeRecorderModule::TakeRecorderTabLabel
140 Записывает в IconAttribute значение FTakeRecorderStyle::Get().GetBrush("TakeRecorder.TabIcon")
143 Операция — ChildSlot [ SNullWidget::NullWidget ]
145 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, STakeRecorderPanel) .RecordIntoSequence(LevelSequenceAsset) ]
153 Если (FEngineAnalytics::IsAvailable())
155   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.SetupForRecordingIntoLevelSequence"))
```

<a id="sym-909034"></a>

## STakeRecorderTabContent::OnPresetClosed

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 159 · function

```
void STakeRecorderTabContent::OnPresetClosed()
```

AST · строки 159–166

```
161 Записывает в WeakPanel значение nullptr
162 Записывает в WeakAssetEditor значение nullptr
164 Записывает в TitleAttribute значение ITakeRecorderModule::TakeRecorderTabLabel
165 Записывает в IconAttribute значение FTakeRecorderStyle::Get().GetBrush("TakeRecorder.TabIcon")
```

<a id="sym-909035"></a>

## STakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 168 · function

```
void STakeRecorderTabContent::SetupForEditing(UTakePreset * TakePreset)
```

AST · строки 168–175

```
170 Объявляет — TSharedPtr<ILevelEditor> OpenedFromLevelEditor = FModuleManager::LoadModuleChecked< FLevelEditorModule >("LevelEditor").GetFirstLevelEditor();
171 Объявляет — TSharedPtr<FTakePresetToolkit> Toolkit = MakeShared<FTakePresetToolkit>();
172 Вызывает Toolkit->Initialize(EToolkitMode::WorldCentric, OpenedFromLevelEditor, TakePreset)
174 Вызывает SetupForEditing(Toolkit)
```

<a id="sym-909036"></a>

## STakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 177 · function

```
void STakeRecorderTabContent::SetupForEditing(TSharedPtr<FTakePresetToolkit> InToolkit)
```

AST · строки 177–200

```
179 Записывает в WeakPanel значение nullptr
181 Записывает в TitleAttribute значение MakeAttributeSP(InToolkit.Get(), &FTakePresetToolkit::GetToolkitName)
182 Записывает в IconAttribute значение MakeAttributeSP(InToolkit.Get(), &FTakePresetToolkit::GetTabIcon)
184 Вызывает InToolkit->OnClosed().AddRaw(this, &STakeRecorderTabContent::OnPresetClosed)
187 Операция — ChildSlot[SNullWidget::NullWidget]
189 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakAssetEditor, STakePresetAssetEditor, InToolkit, SharedThis(this)) ]
196 Если (FEngineAnalytics::IsAvailable())
198   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.SetupForEditingPreset"))
```

<a id="sym-909037"></a>

## STakeRecorderTabContent::SetupForViewing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 202 · function

```
void STakeRecorderTabContent::SetupForViewing(ULevelSequence * LevelSequence)
```

AST · строки 202–224

```
204 Записывает в WeakAssetEditor значение nullptr
206 Записывает в TitleAttribute значение FText::FromString(LevelSequence->GetName())
207 Записывает в IconAttribute значение FSlateIconFinder::FindIconBrushForClass(ULevelSequence::StaticClass())
210 Операция — ChildSlot [ SNullWidget::NullWidget ]
212 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(WeakPanel, STakeRecorderPanel) .SequenceToView(LevelSequence) ]
220 Если (FEngineAnalytics::IsAvailable())
222   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.SetupForReviewing"))
```

<a id="sym-909038"></a>

## STakeRecorderTabContent::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 226 · function

```
ULevelSequence * STakeRecorderTabContent::GetLevelSequence() const
```

AST · строки 226–240

```
228 Если (TSharedPtr<STakePresetAssetEditor> AssetEditor = WeakAssetEditor.Pin())
230   Возвращает AssetEditor->GetLevelSequence()
232 Иначе
232   Если (TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin())
234     Возвращает Panel->GetLevelSequence()
236   Иначе
238     Возвращает nullptr
```

<a id="sym-909039"></a>

## STakeRecorderTabContent::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 242 · function

```
ULevelSequence * STakeRecorderTabContent::GetLastRecordedLevelSequence() const
```

AST · строки 242–252

```
244 Если (TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin())
246   Возвращает Panel->GetLastRecordedLevelSequence()
248 Иначе
250   Возвращает nullptr
```

<a id="sym-909040"></a>

## STakeRecorderTabContent::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 254 · function

```
UTakeMetaData * STakeRecorderTabContent::GetTakeMetaData() const
```

AST · строки 254–269

```
256 Если (TSharedPtr<STakePresetAssetEditor> AssetEditor = WeakAssetEditor.Pin())
258   Объявляет — ULevelSequence* LevelSequence = AssetEditor->GetLevelSequence();
259   Возвращает LevelSequence ? LevelSequence->FindMetaData<UTakeMetaData>() : nullptr
261 Иначе
261   Если (TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin())
263     Возвращает Panel->GetTakeMetaData()
265   Иначе
267     Возвращает nullptr
```

<a id="sym-909041"></a>

## STakeRecorderTabContent::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 271 · function

```
FFrameRate STakeRecorderTabContent::GetFrameRate() const
```

AST · строки 271–277

```
273 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
274 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
276 Возвращает Cockpit.IsValid() ? Cockpit->GetFrameRate() : FFrameRate()
```

<a id="sym-909042"></a>

## STakeRecorderTabContent::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 279 · function

```
void STakeRecorderTabContent::SetFrameRate(FFrameRate InFrameRate)
```

AST · строки 279–288

```
281 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
282 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
284 Если (Cockpit.IsValid())
286   Вызывает Cockpit->SetFrameRate(InFrameRate,false)
```

<a id="sym-909043"></a>

## STakeRecorderTabContent::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 290 · function

```
void STakeRecorderTabContent::SetFrameRateFromTimecode(bool bInFromTimecode)
```

AST · строки 290–299

```
292 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
293 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
295 Если (Cockpit.IsValid())
297   Вызывает Cockpit->SetFrameRate(FApp::GetTimecodeFrameRate(), true)
```

<a id="sym-909044"></a>

## STakeRecorderTabContent::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 302 · function

```
UTakeRecorderSources * STakeRecorderTabContent::GetSources() const
```

AST · строки 302–316

```
304 Объявляет — ULevelSequence* LevelSequence = nullptr;
306 Если (TSharedPtr<STakePresetAssetEditor> AssetEditor = WeakAssetEditor.Pin())
308   Записывает в LevelSequence значение AssetEditor->GetLevelSequence()
310 Иначе
310   Если (TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin())
312     Записывает в LevelSequence значение Panel->GetLevelSequence()
315 Возвращает ITakeRecorderSourcesManager::GetChecked().FindSources(LevelSequence)
```

<a id="sym-909045"></a>

## STakeRecorderTabContent::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 318 · function

```
void STakeRecorderTabContent::StartRecording() const
```

AST · строки 318–350

```
320 Объявляет — FText ErrorText;
322 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
323 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
325 Если (!Cockpit.IsValid())
327   Вызывает FFrame::KismetExecutionMessage(TEXT("It is not currently possible to start recording on this panel."), ELogVerbosity::Error)
329 Иначе
329   Если (Cockpit->Recording())
331     Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot start a new recording while one is already in progress."), ELogVerbosity::Error)
333   Иначе
333     Если (Cockpit->Reviewing())
335       Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot start a new recording while reviewing a take."), ELogVerbosity::Error)
337     Иначе
337       Если (!Cockpit->CanStartRecording(ErrorText))
339         Вызывает FFrame::KismetExecutionMessage(*ErrorText.ToString(), ELogVerbosity::Error)
341       Иначе
343         Вызывает Cockpit->StartRecording()
345         Если (FEngineAnalytics::IsAvailable())
347           Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.StartRecording"))
```

<a id="sym-909046"></a>

## STakeRecorderTabContent::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 352 · function

```
void STakeRecorderTabContent::StopRecording() const
```

AST · строки 352–374

```
354 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
355 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
357 Если (!Cockpit.IsValid())
359   Вызывает FFrame::KismetExecutionMessage(TEXT("It is not currently possible to stop recording on this panel."), ELogVerbosity::Error)
361 Иначе
361   Если (!Cockpit->Recording())
363     Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot stop a recording when one is not in progress."), ELogVerbosity::Error)
365   Иначе
367     Вызывает Cockpit->StopRecording()
369     Если (FEngineAnalytics::IsAvailable())
371       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("TakeRecorder.StopRecording"))
```

<a id="sym-909047"></a>

## STakeRecorderTabContent::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 377 · function

```
void STakeRecorderTabContent::ClearPendingTake()
```

AST · строки 377–383

```
379 Если (TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin())
381   Вызывает Panel->ClearPendingTake()
```

<a id="sym-909048"></a>

## STakeRecorderTabContent::CanStartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.cpp, строка 385 · function

```
bool STakeRecorderTabContent::CanStartRecording(FText & ErrorText) const
```

AST · строки 385–400

```
387 Объявляет — TSharedPtr<STakeRecorderPanel> Panel = WeakPanel.Pin();
388 Объявляет — TSharedPtr<STakeRecorderCockpit> Cockpit = Panel.IsValid() ? Panel->GetCockpitWidget() : nullptr;
390 Если (Cockpit)
392   Возвращает Cockpit->CanStartRecording(ErrorText)
394 Иначе
396   Записывает в ErrorText значение LOCTEXT("ErrorWidget_NoTakeRecorderPanel", "Take Recorder panel is not set up yet. Please open Take Recorder.")
399 Возвращает false
```

<a id="sym-909049"></a>

## STakeRecorderTabContent::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 20 · function

```
STakeRecorderTabContent::SLATE_BEGIN_ARGS(STakeRecorderTabContent)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-909050"></a>

## STakeRecorderTabContent::~STakeRecorderTabContent

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 23 · prototype

```
SLATE_END_ARGS () STakeRecorderTabContent::~STakeRecorderTabContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-909051"></a>

## STakeRecorderTabContent::Construct

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 25 · prototype

```
void STakeRecorderTabContent::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0910.md#sym-909025)

<a id="sym-909052"></a>

## STakeRecorderTabContent::GetTitle

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 28 · prototype

```
FText STakeRecorderTabContent::GetTitle() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909028)

Комментарий исходника

```
~ Begin ITakeRecorderTabContent
```

<a id="sym-909053"></a>

## STakeRecorderTabContent::GetIcon

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 29 · prototype

```
const FSlateBrush * STakeRecorderTabContent::GetIcon() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909029)

<a id="sym-909054"></a>

## STakeRecorderTabContent::GetMode

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 30 · prototype

```
TOptional<ETakeRecorderPanelMode> STakeRecorderTabContent::GetMode() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909030)

<a id="sym-909055"></a>

## STakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 31 · prototype

```
void STakeRecorderTabContent::SetupForRecording(ULevelSequence * LevelSequenceAsset)
```

[Разбор связанной реализации](symbols-0910.md#sym-909032)

<a id="sym-909056"></a>

## STakeRecorderTabContent::SetupForRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 32 · prototype

```
void STakeRecorderTabContent::SetupForRecording(UTakePreset * BasePreset)
```

[Разбор связанной реализации](symbols-0910.md#sym-909031)

<a id="sym-909057"></a>

## STakeRecorderTabContent::SetupForRecordingInto

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 33 · prototype

```
void STakeRecorderTabContent::SetupForRecordingInto(ULevelSequence * LevelSequenceAsset)
```

[Разбор связанной реализации](symbols-0910.md#sym-909033)

<a id="sym-909058"></a>

## STakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 34 · prototype

```
void STakeRecorderTabContent::SetupForEditing(UTakePreset * Preset)
```

[Разбор связанной реализации](symbols-0910.md#sym-909035)

<a id="sym-909059"></a>

## STakeRecorderTabContent::SetupForEditing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 36 · prototype

```
void STakeRecorderTabContent::SetupForEditing(TSharedPtr<FTakePresetToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909036)

Комментарий исходника

```
WITH_EDITOR
```

<a id="sym-909060"></a>

## STakeRecorderTabContent::SetupForViewing

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 38 · prototype

```
void STakeRecorderTabContent::SetupForViewing(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909037)

Комментарий исходника

```
WITH_EDITOR
```

<a id="sym-909061"></a>

## STakeRecorderTabContent::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 39 · prototype

```
ULevelSequence * STakeRecorderTabContent::GetLevelSequence() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909038)

<a id="sym-909062"></a>

## STakeRecorderTabContent::GetLastRecordedLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 40 · prototype

```
ULevelSequence * STakeRecorderTabContent::GetLastRecordedLevelSequence() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909039)

<a id="sym-909063"></a>

## STakeRecorderTabContent::GetTakeMetaData

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 41 · prototype

```
UTakeMetaData * STakeRecorderTabContent::GetTakeMetaData() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909040)

<a id="sym-909064"></a>

## STakeRecorderTabContent::GetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 42 · prototype

```
FFrameRate STakeRecorderTabContent::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909041)

<a id="sym-909065"></a>

## STakeRecorderTabContent::SetFrameRate

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 43 · prototype

```
void STakeRecorderTabContent::SetFrameRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0910.md#sym-909042)

<a id="sym-909066"></a>

## STakeRecorderTabContent::SetFrameRateFromTimecode

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 44 · prototype

```
void STakeRecorderTabContent::SetFrameRateFromTimecode(bool bInFromTimecode)
```

[Разбор связанной реализации](symbols-0910.md#sym-909043)

<a id="sym-909067"></a>

## STakeRecorderTabContent::GetSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 45 · prototype

```
UTakeRecorderSources * STakeRecorderTabContent::GetSources() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909044)

<a id="sym-909068"></a>

## STakeRecorderTabContent::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 46 · prototype

```
void STakeRecorderTabContent::StartRecording() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909045)

<a id="sym-909069"></a>

## STakeRecorderTabContent::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 47 · prototype

```
void STakeRecorderTabContent::StopRecording() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909046)

<a id="sym-909070"></a>

## STakeRecorderTabContent::ClearPendingTake

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 48 · prototype

```
void STakeRecorderTabContent::ClearPendingTake()
```

[Разбор связанной реализации](symbols-0910.md#sym-909047)

<a id="sym-909071"></a>

## STakeRecorderTabContent::CanStartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 49 · prototype

```
bool STakeRecorderTabContent::CanStartRecording(FText & ErrorText) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909048)

<a id="sym-909072"></a>

## STakeRecorderTabContent::GetTakeRecorderPanel

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 50 · function

```
const TWeakPtr<STakeRecorderPanel> & STakeRecorderTabContent::GetTakeRecorderPanel() const
```

Границы Ctags · строки 50–50

```
50 Возвращает WeakPanel
```

<a id="sym-909073"></a>

## STakeRecorderTabContent::OnActiveTimer

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 55 · prototype

```
EActiveTimerReturnType STakeRecorderTabContent::OnActiveTimer(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909027)

<a id="sym-909074"></a>

## STakeRecorderTabContent::OnPresetClosed

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/Private/Widgets/STakeRecorderTabContent.h, строка 57 · prototype

```
void STakeRecorderTabContent::OnPresetClosed()
```

[Разбор связанной реализации](symbols-0910.md#sym-909034)

<a id="sym-909075"></a>

## UTakeRecorderNamingTokens::UTakeRecorderNamingTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 29 · function

```
UTakeRecorderNamingTokens::UTakeRecorderNamingTokens()
```

AST · строки 29–33

```
31 Записывает в Namespace значение ITakeRecorderNamingTokensModule::GetTakeRecorderNamespace()
32 Записывает в NamespaceDisplayName значение LOCTEXT("NamespaceDisplayName", "Take Recorder")
```

<a id="sym-909076"></a>

## UTakeRecorderNamingTokens::~UTakeRecorderNamingTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 35 · function

```
UTakeRecorderNamingTokens::~UTakeRecorderNamingTokens()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-909077"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 39 · function

```
void UTakeRecorderNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 39–200

```
41 Вызывает Super::OnCreateDefaultTokens(Tokens)
43 Вызывает Tokens.Add({ TEXT("day"), LOCTEXT("TokenDay", "Day"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetDay())); }) })
51 Вызывает Tokens.Add({ TEXT("month"), LOCTEXT("TokenMonth", "Month"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetMonth())); }) })
59 Вызывает Tokens.Add({ TEXT("year"), LOCTEXT("TokenYear", "Year"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%04i"), GetCurrentDateTime().GetYear())); }) })
67 Вызывает Tokens.Add({ TEXT("hour"), LOCTEXT("TokenHour", "Hour"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetHour())); }) })
75 Вызывает Tokens.Add({ TEXT("minute"), LOCTEXT("TokenMinute", "Minute"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetMinute())); }) })
83 Вызывает Tokens.Add({ TEXT("second"), LOCTEXT("TokenSecond", "Second"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetSecond())); }) })
91 Вызывает Tokens.Add({ TEXT("take"), LOCTEXT("TokenTake", "Take Number"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ #if WITH_EDITOR const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>(); const int32 TakeNumDigits = ProjectSettings->TakeNumDigits; #else // WITH_EDITOR // This loses the settings aspect - to consider if we want to try to bring this to runtime as well. const int32 TakeNumDigits = 2; #endif // WITH_EDITOR return FText::FromString(FString::Printf(TEXT("%0*d"), TakeNumDigits, TakeMetaData.IsValid() ? TakeMetaData->GetTakeNumber() : 0)); }) })
106 Вызывает Tokens.Add({ TEXT("slate"), LOCTEXT("TokenSlate", "Slate"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ return FText::FromString(TakeMetaData.IsValid() ? TakeMetaData->GetSlate() : TEXT("Invalid")); }) })
114 Вызывает Tokens.Add({ TEXT("takeName"), LOCTEXT("TokenTakeName", "Take Name"), LOCTEXT("TokenTakeNameDescription", "The sequencer asset's name. This is only completely accurate when read at the time of recording or the subsystem has a valid, non-transient, level sequence."), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ if (const UTakeRecorderSubsystem* Subsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>()) { if (const ULevelSequence* Sequence = Subsystem->GetLevelSequence()) { FString AssetName = Sequence->GetName(); const UTakePreset* TransientPreset = Subsystem->GetTransientPreset(); if (TransientPreset && Sequence == TransientPreset->GetLevelSequence() && TakeMetaData.IsValid()) { // Working with the transient preset... try to generate the most correct takeName. // Depending on when this is read, it may not match the actual takeName (Sequencer asset's name) // when saving the asset. const FString TakeAssetPath = GetDefault<UTakeRecorderProjectSettings>()->Settings.GetTakeAssetPath(); FString GeneratedPath; if (TakeMetaData->TryGenerateRootAssetPath(TakeAssetPath, GeneratedPath)) { AssetName = FPaths::GetBaseFilename(GeneratedPath); } } return FText::FromString(AssetName); } } return FText::GetEmpty(); }) })
149 Вызывает Tokens.Add({ TEXT("map"), LOCTEXT("TokenMap", "Map"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([]{ FString MapName; #if WITH_EDITOR if (GIsEditor) { MapName = FPackageName::GetShortFName( GEditor->GetEditorWorldContext().World()->PersistentLevel->GetOutermost()->GetFName() ).GetPlainNameString(); } #endif // WITH_EDITOR return FText::FromString(MapName); }) })
166 Вызывает Tokens.Add({ TEXT("actor"), LOCTEXT("TokenActor", "Actor"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ if (Context && Context->Actor.IsValid()) { #if WITH_EDITOR // GetActorLabel is an Editor only function. return FText::FromString(Context->Actor->GetActorLabel()); #else // WITH_EDITOR return FText::FromString(Context->Actor->GetName()); #endif // WITH_EDITOR } UE_LOGF(LogTakeRecorderNamingTokens, Verbose, "Attempted to use 'actor' naming token but no context is available."); return FText::GetEmpty(); }) })
186 Вызывает Tokens.Add({ TEXT("channel"), LOCTEXT("TokenChannel", "Channel"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]{ if (Context) { return FText::FromString(FString::FromInt(Context->AudioInputDeviceChannel)); } UE_LOGF(LogTakeRecorderNamingTokens, Verbose, "Attempted to use 'channel' naming token but no context is available."); return FText::GetEmpty(); }) })
```

<a id="sym-909078"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560102

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 46 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560102
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — [this]
47 Возвращает FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetDay()))
```

<a id="sym-909079"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560202

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 54 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560202
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — [this]
55 Возвращает FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetMonth()))
```

<a id="sym-909080"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560302

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 62 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560302
```

Лямбда AST · строки 62–64

```
62 Захват лямбды — [this]
63 Возвращает FText::FromString(FString::Printf(TEXT("%04i"), GetCurrentDateTime().GetYear()))
```

<a id="sym-909081"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560402

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 70 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560402
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [this]
71 Возвращает FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetHour()))
```

<a id="sym-909082"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560502

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 78 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560502
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — [this]
79 Возвращает FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetMinute()))
```

<a id="sym-909083"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560602

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 86 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560602
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — [this]
87 Возвращает FText::FromString(FString::Printf(TEXT("%02i"), GetCurrentDateTime().GetSecond()))
```

<a id="sym-909084"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560702

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 94 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560702
```

Лямбда AST · строки 94–103

```
94 Захват лямбды — [this]
95 Ветка препроцессора — #if WITH_EDITOR
96   Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
97   Объявляет — const int32 TakeNumDigits = ProjectSettings->TakeNumDigits;
98   Ветка препроцессора — #else // WITH_EDITOR
100     Объявляет — const int32 TakeNumDigits = 2;
102 Возвращает FText::FromString(FString::Printf(TEXT("%0*d"), TakeNumDigits, TakeMetaData.IsValid() ? TakeMetaData->GetTakeNumber() : 0))
```

<a id="sym-909085"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560802

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 109 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560802
```

Лямбда AST · строки 109–111

```
109 Захват лямбды — [this]
110 Возвращает FText::FromString(TakeMetaData.IsValid() ? TakeMetaData->GetSlate() : TEXT("Invalid"))
```

<a id="sym-909086"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560902

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 119 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560902
```

Лямбда AST · строки 119–146

```
119 Захват лямбды — [this]
120 Если (const UTakeRecorderSubsystem* Subsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>())
122   Если (const ULevelSequence* Sequence = Subsystem->GetLevelSequence())
124     Объявляет — FString AssetName = Sequence->GetName();
126     Объявляет — const UTakePreset* TransientPreset = Subsystem->GetTransientPreset();
127     Если (TransientPreset && Sequence == TransientPreset->GetLevelSequence() && TakeMetaData.IsValid())
133       Объявляет — const FString TakeAssetPath = GetDefault<UTakeRecorderProjectSettings>()->Settings.GetTakeAssetPath();
135       Объявляет — FString GeneratedPath;
136       Если (TakeMetaData->TryGenerateRootAssetPath(TakeAssetPath, GeneratedPath))
138         Записывает в AssetName значение FPaths::GetBaseFilename(GeneratedPath)
142     Возвращает FText::FromString(AssetName)
145 Возвращает FText::GetEmpty()
```

<a id="sym-909087"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560a02

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 152 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560a02
```

Лямбда AST · строки 152–163

```
152 Захват лямбды — []
153 Объявляет — FString MapName;
154 Ветка препроцессора — #if WITH_EDITOR
155   Если (GIsEditor)
157     Записывает в MapName значение FPackageName::GetShortFName( GEditor->GetEditorWorldContext().World()->PersistentLevel->GetOutermost()->GetFName() ).GetPlainNameString()
162 Возвращает FText::FromString(MapName)
```

<a id="sym-909088"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560b02

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 169 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560b02
```

Лямбда AST · строки 169–183

```
169 Захват лямбды — [this]
170 Если (Context && Context->Actor.IsValid())
172   Ветка препроцессора — #if WITH_EDITOR
174     Возвращает FText::FromString(Context->Actor->GetActorLabel())
175     Ветка препроцессора — #else // WITH_EDITOR
176       Возвращает FText::FromString(Context->Actor->GetName())
180 Вызывает UE_LOGF(LogTakeRecorderNamingTokens, Verbose, "Attempted to use 'actor' naming token but no context is available.")
182 Возвращает FText::GetEmpty()
```

<a id="sym-909089"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560c02

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 189 · function

```
UTakeRecorderNamingTokens::OnCreateDefaultTokens::__anon8a4e96560c02
```

Лямбда AST · строки 189–198

```
189 Захват лямбды — [this]
190 Если (Context)
192   Возвращает FText::FromString(FString::FromInt(Context->AudioInputDeviceChannel))
195 Вызывает UE_LOGF(LogTakeRecorderNamingTokens, Verbose, "Attempted to use 'channel' naming token but no context is available.")
197 Возвращает FText::GetEmpty()
```

<a id="sym-909090"></a>

## UTakeRecorderNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 202 · function

```
void UTakeRecorderNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 202–238

```
204 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
206 Объявляет — UTakeRecorderNamingTokensContext* MatchingContext = nullptr;
207 Вызывает InEvaluationData.Contexts.FindItemByClass<UTakeRecorderNamingTokensContext>(&MatchingContext)
208 Записывает в Context значение MatchingContext
211 Записывает в TakeMetaData значение (Context && Context->TakeMetaData != nullptr) ? Context->TakeMetaData : TWeakObjectPtr<UTakeMetaData>(UTakeMetaData::GetMostRecentMetaData())
213 Если (TakeMetaData == nullptr)
220   Объявляет — UTakeMetaData* TransientTakeMetaData = UTakeMetaData::CreateFromDefaults(GetTransientPackage(), NAME_None);
221   Вызывает TransientTakeMetaData->SetFlags(RF_Transactional | RF_Transient)
223   Объявляет — const FString DefaultSlate = GetDefault<UTakeRecorderProjectSettings>()->Settings.DefaultSlate;
224   Если (TransientTakeMetaData->GetSlate() != DefaultSlate)
226     Вызывает TransientTakeMetaData->SetSlate(DefaultSlate, false)
230   Объявляет — const int32 NextTakeNumber = UTakesCoreBlueprintLibrary::ComputeNextTakeNumber(TransientTakeMetaData->GetSlate());
231   Если (TransientTakeMetaData->GetTakeNumber() != NextTakeNumber)
233     Вызывает TransientTakeMetaData->SetTakeNumber(NextTakeNumber, false)
236   Записывает в TakeMetaData значение TransientTakeMetaData
```

<a id="sym-909091"></a>

## UTakeRecorderNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 240 · function

```
void UTakeRecorderNamingTokens::OnPostEvaluate_Implementation()
```

AST · строки 240–247

```
242 Вызывает Super::OnPostEvaluate_Implementation()
245 Записывает в TakeMetaData значение nullptr
246 Записывает в Context значение nullptr
```

<a id="sym-909092"></a>

## UTakeRecorderNamingTokens::GetCurrentDateTime_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.cpp, строка 249 · function

```
FDateTime UTakeRecorderNamingTokens::GetCurrentDateTime_Implementation() const
```

AST · строки 249–253

```
251 Объявляет — const FDateTime TakeTimestamp = TakeMetaData.IsValid() ? TakeMetaData->GetTimestamp() : FDateTime(0);
252 Возвращает TakeTimestamp == FDateTime(0) ? Super::GetCurrentDateTime_Implementation() : TakeTimestamp
```

<a id="sym-909093"></a>

## UTakeRecorderNamingTokens::UTakeRecorderNamingTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.h, строка 21 · prototype

```
UTakeRecorderNamingTokens::UTakeRecorderNamingTokens()
```

[Разбор связанной реализации](symbols-0910.md#sym-909075)

<a id="sym-909094"></a>

## UTakeRecorderNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.h, строка 26 · prototype

```
void UTakeRecorderNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0910.md#sym-909077)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-909095"></a>

## UTakeRecorderNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.h, строка 27 · prototype

```
void UTakeRecorderNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0910.md#sym-909090)

<a id="sym-909096"></a>

## UTakeRecorderNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.h, строка 28 · prototype

```
void UTakeRecorderNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0910.md#sym-909091)

<a id="sym-909097"></a>

## UTakeRecorderNamingTokens::GetCurrentDateTime_Implementation

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokens.h, строка 29 · prototype

```
FDateTime UTakeRecorderNamingTokens::GetCurrentDateTime_Implementation() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909092)

<a id="sym-909098"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokensLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTakeRecorderNamingTokens,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-909099"></a>

## FTakeRecorderNamingTokensModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokensModule.cpp, строка 8 · function

```
void FTakeRecorderNamingTokensModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-909100"></a>

## FTakeRecorderNamingTokensModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokensModule.cpp, строка 12 · function

```
void FTakeRecorderNamingTokensModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-909101"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokensModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FTakeRecorderNamingTokensModule,TakeRecorderNamingTokens)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-909102"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Private/TakeRecorderNamingTokensModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogTakeRecorderNamingTokens)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909103"></a>

## ITakeRecorderNamingTokensModule::GetTakeRecorderNamespace

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/Public/ITakeRecorderNamingTokensModule.h, строка 11 · function

```
FString ITakeRecorderNamingTokensModule::GetTakeRecorderNamespace()
```

Возвращает результат TEXT с аргументами "tr". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает TEXT("tr")
```

<a id="sym-909104"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::HandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.cpp, строка 17 · function

```
void UE::TakeRecorderSources::FActorTakeRecorderDropHandler::HandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

AST · строки 17–21

```
19 Объявляет — TArray<AActor*> ActorsToAdd = GetValidDropActors(InOperation, Sources);
20 Вызывает TakeRecorderSourceHelpers::AddActorSources(Sources, ActorsToAdd)
```

<a id="sym-909105"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::CanHandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.cpp, строка 23 · function

```
bool UE::TakeRecorderSources::FActorTakeRecorderDropHandler::CanHandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

AST · строки 23–88

```
25 Ветка препроцессора — #if WITH_EDITOR
26   Объявляет — bool bCanHandle = false;
27   Если (InOperation)
29     Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag = nullptr;
30     Объявляет — TSharedPtr<FFolderDragDropOp> FolderDrag = nullptr;
32     Если (!InOperation.IsValid())
34       Возвращает false
36     Если (InOperation->IsOfType<FActorDragDropOp>())
38       Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(InOperation)
40     Иначе
40       Если (InOperation->IsOfType<FFolderDragDropOp>())
42         Записывает в FolderDrag значение StaticCastSharedPtr<FFolderDragDropOp>(InOperation)
44       Иначе
44         Если (InOperation->IsOfType<FCompositeDragDropOp>())
46           Если (const TSharedPtr<FCompositeDragDropOp> CompositeDrag = StaticCastSharedPtr<FCompositeDragDropOp>(InOperation))
48             Записывает в ActorDrag значение CompositeDrag->GetSubOp<FActorDragDropOp>()
49             Записывает в FolderDrag значение CompositeDrag->GetSubOp<FFolderDragDropOp>()
53     Если (ActorDrag)
55       Перебор — for (TWeakObjectPtr<AActor> WeakActor : ActorDrag->Actors)
57         Если (AActor* Actor = WeakActor.Get())
59           Если (TakeRecorderSourcesUtils::IsActorRecordable(Actor))
61             Записывает в bCanHandle значение true
62             Выходит из ближайшего цикла или switch — break;
68     Если (FolderDrag && !bCanHandle)
70       Объявляет — TArray<AActor*> FolderActors;
71       Вызывает FActorFolders::GetActorsFromFolders(*GWorld, FolderDrag->Folders, FolderActors)
73       Перебор — for (AActor* ActorInFolder : FolderActors)
75         Если (TakeRecorderSourcesUtils::IsActorRecordable(ActorInFolder))
77           Записывает в bCanHandle значение true
78           Выходит из ближайшего цикла или switch — break;
84   Возвращает bCanHandle
85   Ветка препроцессора — #else // WITH_EDITOR
86     Возвращает false
```

<a id="sym-909106"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::GetValidDropActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.cpp, строка 90 · function

```
TArray<AActor * > UE::TakeRecorderSources::FActorTakeRecorderDropHandler::GetValidDropActors(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

AST · строки 90–192

```
92 Ветка препроцессора — #if WITH_EDITOR
93   Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag = nullptr;
94   Объявляет — TSharedPtr<FFolderDragDropOp> FolderDrag = nullptr;
96   Если (!InOperation.IsValid())
98     Возвращает TArray<AActor*>()
100   Если (InOperation->IsOfType<FActorDragDropOp>())
102     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(InOperation)
104   Иначе
104     Если (InOperation->IsOfType<FFolderDragDropOp>())
106       Записывает в FolderDrag значение StaticCastSharedPtr<FFolderDragDropOp>(InOperation)
108     Иначе
108       Если (InOperation->IsOfType<FCompositeDragDropOp>())
110         Если (const TSharedPtr<FCompositeDragDropOp> CompositeOp = StaticCastSharedPtr<FCompositeDragDropOp>(InOperation))
112           Записывает в ActorDrag значение CompositeOp->GetSubOp<FActorDragDropOp>()
113           Записывает в FolderDrag значение CompositeOp->GetSubOp<FFolderDragDropOp>()
117   Объявляет — TArray<AActor*> DraggedActors;
119   Если (ActorDrag)
121     Вызывает DraggedActors.Reserve(ActorDrag->Actors.Num())
122     Перебор — for (TWeakObjectPtr<AActor> WeakActor : ActorDrag->Actors)
124       Если (AActor* Actor = WeakActor.Get())
126         Если (TakeRecorderSourcesUtils::IsActorRecordable(Actor))
128           Вызывает DraggedActors.Add(Actor)
134   Если (FolderDrag)
136     Объявляет — TArray<AActor*> FolderActors;
137     Вызывает FActorFolders::GetActorsFromFolders(*GWorld, FolderDrag->Folders, FolderActors)
139     Перебор — for (AActor* ActorInFolder : FolderActors)
141       Если (TakeRecorderSourcesUtils::IsActorRecordable(ActorInFolder))
143         Вызывает DraggedActors.Add(ActorInFolder)
148   Объявляет — TArray<AActor*> ExistingActors;
149   Перебор — for (UTakeRecorderSource* Source : Sources->GetSources())
151     Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
152     Объявляет — AActor* ExistingActor = ActorSource ? ActorSource->Target.Get() : nullptr;
153     Если (ExistingActor)
155       Вызывает ExistingActors.Add(ExistingActor)
159   Если (ExistingActors.Num() && DraggedActors.Num())
163     Вызывает Algo::Sort(ExistingActors)
164     Вызывает Algo::Sort(DraggedActors)
166     Цикл — for (int32 DragIndex = 0, PredIndex = 0; DragIndex < DraggedActors.Num() && PredIndex < ExistingActors.Num(); /** noop*/)
170       Объявляет — AActor* Dragged = DraggedActors[DragIndex];
171       Объявляет — AActor* Predicate = ExistingActors[PredIndex];
173       Если (Dragged < Predicate)
175         Операция — ++DragIndex
177       Иначе
177         Если (Dragged == Predicate)
179           Вызывает DraggedActors.RemoveAt(DragIndex, EAllowShrinking::No)
181         Иначе
183           Операция — ++PredIndex
188   Возвращает DraggedActors
189   Ветка препроцессора — #else // WITH_EDITOR
190     Возвращает TArray<AActor*>()
```

<a id="sym-909107"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::HandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.h, строка 15 · prototype

```
void UE::TakeRecorderSources::FActorTakeRecorderDropHandler::HandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909104)

<a id="sym-909108"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::CanHandleOperation

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.h, строка 16 · prototype

```
bool UE::TakeRecorderSources::FActorTakeRecorderDropHandler::CanHandleOperation(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909105)

<a id="sym-909109"></a>

## UE::TakeRecorderSources::FActorTakeRecorderDropHandler::GetValidDropActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/ActorTakeRecorderDropHandler.h, строка 18 · prototype

```
TArray<AActor * > UE::TakeRecorderSources::FActorTakeRecorderDropHandler::GetValidDropActors(TSharedPtr<FDragDropOperation> InOperation,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909106)

<a id="sym-909110"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 70 · prototype

```
DEFINE_LOG_CATEGORY(ActorSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909111"></a>

## UE::TakeRecorderActorSource::Private::TryLocateBoundActorByGuid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 87 · function

```
AActor * UE::TakeRecorderActorSource::Private::TryLocateBoundActorByGuid(UAssetEditorSubsystem * AssetEditorSubsystem,const ULevelSequence * SequenceToSkip,const ULevelSequence * RootSequenceToSkip,const FGuid & BindingGuid)
```

AST · строки 87–111

```
89 Перебор — for (ULevelSequence* OpenSequence : TObjectRange<ULevelSequence>())
91   Если (!OpenSequence || OpenSequence == SequenceToSkip || OpenSequence == RootSequenceToSkip)
93     Переходит к следующей итерации — continue;
95   Объявляет — IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(OpenSequence, false);
96   Если (const ILevelSequenceEditorToolkit* Toolkit = static_cast<ILevelSequenceEditorToolkit*>(EditorInstance))
98     Если (const TSharedPtr<ISequencer> FoundSequencer = Toolkit->GetSequencer())
100       Перебор — for (TWeakObjectPtr<> WeakObj : FoundSequencer->FindBoundObjects(BindingGuid, MovieSceneSequenceID::Root))
102         Если (AActor* BoundActor = Cast<AActor>(WeakObj.Get()))
104           Возвращает BoundActor
110 Возвращает nullptr
```

<a id="sym-909112"></a>

## UE::TakeRecorderActorSource::Private::TryLocateBoundActorBySpawnableLabel

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 113 · function

```
AActor * UE::TakeRecorderActorSource::Private::TryLocateBoundActorBySpawnableLabel(UAssetEditorSubsystem * AssetEditorSubsystem,const ULevelSequence * SequenceToSkip,const ULevelSequence * RootSequenceToSkip,const FString & ActorLabel)
```

AST · строки 113–146

```
115 Перебор — for (ULevelSequence* OpenSequence : TObjectRange<ULevelSequence>())
117   Если (!OpenSequence || OpenSequence == SequenceToSkip || OpenSequence == RootSequenceToSkip)
119     Переходит к следующей итерации — continue;
121   Объявляет — IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(OpenSequence, false);
122   Если (const ILevelSequenceEditorToolkit* Toolkit = static_cast<ILevelSequenceEditorToolkit*>(EditorInstance))
124     Если (const TSharedPtr<ISequencer> FoundSequencer = Toolkit->GetSequencer())
126       Объявляет — UMovieScene* MovieScene = OpenSequence->GetMovieScene();
127       Цикл — for (int32 Idx = 0; Idx < MovieScene->GetSpawnableCount(); ++Idx)
129         Объявляет — const FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(Idx);
130         Если (Spawnable.GetName() != ActorLabel)
132           Переходит к следующей итерации — continue;
134         Перебор — for (TWeakObjectPtr<> WeakObj : FoundSequencer->FindBoundObjects(Spawnable.GetGuid(), MovieSceneSequenceID::Root))
136           Если (AActor* BoundActor = Cast<AActor>(WeakObj.Get()))
138             Возвращает BoundActor
145 Возвращает nullptr
```

<a id="sym-909113"></a>

## UE::TakeRecorderActorSource::Private::TryLocateBoundActorByWorldLabel

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 148 · function

```
AActor * UE::TakeRecorderActorSource::Private::TryLocateBoundActorByWorldLabel(const FString & ActorLabel)
```

AST · строки 148–161

```
150 Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
152   Цикл — for (TActorIterator<AActor> ActorIt(World); ActorIt; ++ActorIt)
154     Если (ActorIt->GetActorLabel() == ActorLabel)
156       Возвращает *ActorIt
160 Возвращает nullptr
```

<a id="sym-909114"></a>

## UE::TakeRecorderActorSource::Private::TryLocateBoundActorInSequencerAndWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 163 · function

```
AActor * UE::TakeRecorderActorSource::Private::TryLocateBoundActorInSequencerAndWorld(const ULevelSequence * SequenceToSkip,const ULevelSequence * RootSequenceToSkip,const FGuid & BindingGuid,const FString & ActorLabel)
```

AST · строки 163–180

```
165 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
166 Если (BindingGuid.IsValid())
168   Если (AActor* Found = TryLocateBoundActorByGuid(AssetEditorSubsystem, SequenceToSkip, RootSequenceToSkip, BindingGuid))
170     Возвращает Found
174 Если (AActor* Found = TryLocateBoundActorBySpawnableLabel(AssetEditorSubsystem, SequenceToSkip, RootSequenceToSkip, ActorLabel))
176   Возвращает Found
179 Возвращает TryLocateBoundActorByWorldLabel(ActorLabel)
```

<a id="sym-909115"></a>

## UE::TakeRecorderActorSource::Private::IsActorSpawnedInActiveSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 182 · function

```
bool UE::TakeRecorderActorSource::Private::IsActorSpawnedInActiveSequence(AActor * InActor)
```

AST · строки 182–193

```
184 Объявляет — UTakeRecorderSubsystem* TRSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>();
185 Объявляет — ULevelSequence* PendingSequence = TRSubsystem ? TRSubsystem->GetLevelSequence() : nullptr;
186 Если (!PendingSequence || !PendingSequence->GetMovieScene() || !GEditor)
188   Возвращает false
191 Объявляет — UE::TakesCore::FActorSequenceInformation ActorInfo(PendingSequence, InActor);
192 Возвращает ActorInfo.IsSpawnable()
```

<a id="sym-909116"></a>

## UE::TakeRecorderActorSource::Private::FindSequencerForRootSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 195 · function

```
TSharedPtr<ISequencer> UE::TakeRecorderActorSource::Private::FindSequencerForRootSequence(const ULevelSequence * RootSequence)
```

AST · строки 195–206

```
197 Перебор — for (const TWeakPtr<ISequencer>& Weak : FLevelEditorSequencerIntegration::Get().GetSequencers())
199   Объявляет — TSharedPtr<ISequencer> Pinned = Weak.Pin();
200   Если (Pinned.IsValid() && Pinned->GetRootMovieSceneSequence() == RootSequence)
202     Возвращает Pinned
205 Возвращает nullptr
```

<a id="sym-909117"></a>

## UE::TakeRecorderActorSource::Private::DetachChildPreservingWorldTransform

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 220 · function

```
bool UE::TakeRecorderActorSource::Private::DetachChildPreservingWorldTransform(AActor * InChild,AActor * ExpectedParent)
```

AST · строки 220–243

```
222 Объявляет — USceneComponent* ChildRoot = InChild->GetRootComponent();
223 Если (!ChildRoot)
225   Возвращает false
228 Объявляет — USceneComponent* CurrentAttachParent = ChildRoot->GetAttachParent();
229 Если (!CurrentAttachParent)
232   Возвращает ExpectedParent == nullptr
237 Если (CurrentAttachParent->GetOwner() != ExpectedParent)
239   Возвращает false
241 Вызывает ChildRoot->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
242 Возвращает true
```

<a id="sym-909118"></a>

## UE::TakeRecorderActorSource::Private::HasExistingAttachSectionBinding

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 245 · function

```
bool UE::TakeRecorderActorSource::Private::HasExistingAttachSectionBinding(const UE::TakesCore::FActorSequenceInformation & ChildInfo)
```

AST · строки 245–275

```
248 Если (!ChildInfo.IsControlledBySequence())
250   Возвращает false
254 Вызывает check(ChildInfo.GetControllingSequence().IsValid())
255 Объявляет — UMovieScene* ControllingMovieScene = ChildInfo.GetControllingSequence()->GetMovieScene();
256 Перебор — for (UMovieSceneTrack* ExistingTrack : ControllingMovieScene->FindTracks(UMovieScene3DAttachTrack::StaticClass(), ChildInfo.GetCachedObjectBindingGuid()))
258   Если (!ExistingTrack)
260     Переходит к следующей итерации — continue;
263   Перебор — for (UMovieSceneSection* ExistingSection : ExistingTrack->GetAllSections())
265     Если (UMovieScene3DAttachSection* ExistingAttachSection = Cast<UMovieScene3DAttachSection>(ExistingSection); ExistingAttachSection != nullptr && ExistingAttachSection->GetConstraintBindingID().GetGuid().IsValid())
270       Возвращает true
274 Возвращает false
```

<a id="sym-909119"></a>

## UE::TakeRecorderActorSource::Private::ResolveOrCreateRootBinding

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 277 · function

```
FGuid UE::TakeRecorderActorSource::Private::ResolveOrCreateRootBinding(TSharedPtr<ISequencer> Sequencer,ULevelSequence * RootSequence,const UE::TakesCore::FActorSequenceInformation & ActorInfo)
```

AST · строки 277–307

```
280 Если (ActorInfo.IsControlledBySequence())
282   Возвращает ActorInfo.GetCachedObjectBindingGuid()
285 Объявляет — AActor* TargetActor = ActorInfo.GetTargetActor();
286 Если (!TargetActor)
288   Возвращает FGuid()
291 Объявляет — UMovieScene* RootMovieScene = RootSequence->GetMovieScene();
292 Если (!RootMovieScene)
294   Возвращает FGuid()
297 Объявляет — UE::Sequencer::FCreateBindingParams Params;
298 Записывает в Params.bSetupDefaults значение false
299 Записывает в Params.BindingNameOverride значение TargetActor->GetActorLabel()
300 Объявляет — const FGuid NewGuid = FSequencerUtilities::CreateOrReplaceBinding(Sequencer, RootSequence, TargetActor, Params);
301 Если (!NewGuid.IsValid())
303   Возвращает FGuid()
306 Возвращает NewGuid
```

<a id="sym-909120"></a>

## UE::TakeRecorderActorSource::Private::DefaultTransformSectionToRelativeTransform

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 309 · function

```
void UE::TakeRecorderActorSource::Private::DefaultTransformSectionToRelativeTransform(UMovieScene3DTransformSection & Section,FFrameNumber StartFrame,FFrameNumber EndFrame,const FTransform & RelativeTransform)
```

AST · строки 309–334

```
311 Объявляет — const FVector Translation = RelativeTransform.GetTranslation();
312 Объявляет — const FVector EulerRotation = RelativeTransform.GetRotation().Rotator().Euler();
313 Объявляет — const FVector Scale = RelativeTransform.GetScale3D();
315 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = Section.GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
316 Если (DoubleChannels.Num() < 9)
318   Завершает вызов без значения
321 Вызывает Section.Modify()
323 Вызывает DoubleChannels[0]->SetDefault(Translation.X)
324 Вызывает DoubleChannels[1]->SetDefault(Translation.Y)
325 Вызывает DoubleChannels[2]->SetDefault(Translation.Z)
327 Вызывает DoubleChannels[3]->SetDefault(EulerRotation.X)
328 Вызывает DoubleChannels[4]->SetDefault(EulerRotation.Y)
329 Вызывает DoubleChannels[5]->SetDefault(EulerRotation.Z)
331 Вызывает DoubleChannels[6]->SetDefault(Scale.X)
332 Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
333 Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
```

<a id="sym-909121"></a>

## UE::TakeRecorderActorSource::Private::TryAuthorAttachTrackWithConstraint

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 336 · function

```
bool UE::TakeRecorderActorSource::Private::TryAuthorAttachTrackWithConstraint(UMovieScene * MovieScene,const FGuid & ChildGuid,const FGuid & ParentGuid,FMovieSceneSequenceID ParentSequenceID,FName SocketName,FName ComponentName,UTakeRecorderActorSource * AuthoringSource)
```

AST · строки 336–381

```
340 Если (!MovieScene)
342   Возвращает false
345 Вызывает MovieScene->Modify()
346 Объявляет — UMovieScene3DAttachTrack* AttachTrack = Cast<UMovieScene3DAttachTrack>( MovieScene->AddTrack(UMovieScene3DAttachTrack::StaticClass(), ChildGuid));
348 Если (!AttachTrack)
350   Возвращает false
352 Вызывает AttachTrack->Modify()
354 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
355 Объявляет — const FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
356 Объявляет — const int32 Duration = UE::MovieScene::DiscreteSize(PlaybackRange);
357 Объявляет — const FFrameNumber EndFrame = StartFrame + FFrameNumber(Duration);
358 Объявляет — const TRange<FFrameNumber> AttachRange(StartFrame, EndFrame);
360 Объявляет — UE::MovieScene::FRelativeObjectBindingID BindingID(ParentGuid, ParentSequenceID);
361 Объявляет — UMovieSceneSection* NewSection = AttachTrack->AddConstraint(StartFrame, Duration, SocketName, ComponentName, BindingID);
363 Если (!NewSection)
365   Возвращает false
367 Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
369 Записывает в Cast<UMovieScene3DAttachSection>(AttachTrack->GetAllSections().Top())->bFullRevertOnDetach значение true
374 Если (UMovieScene3DAttachSection* AttachSection = Cast<UMovieScene3DAttachSection>(NewSection))
376   Вызывает AttachSection->Modify()
377   Вызывает AttachSection->EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::RestoreState)
380 Возвращает true
```

<a id="sym-909122"></a>

## UE::TakeRecorderActorSource::Private::TryAuthorTransformTrack

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 388 · function

```
bool UE::TakeRecorderActorSource::Private::TryAuthorTransformTrack(UMovieScene * MovieScene,const FGuid & BindingGuid,const FTransform & ChildRelativeTransform,UTakeRecorderActorSource * AuthoringSource)
```

AST · строки 388–444

```
391 Если (!MovieScene)
393   Возвращает false
396 Вызывает MovieScene->Modify()
398 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
399 Объявляет — const FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
400 Объявляет — const FFrameNumber EndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
402 Объявляет — TArray<UMovieSceneTrack*> FoundTracks = MovieScene->FindTracks(UMovieScene3DTransformTrack::StaticClass(), BindingGuid);
404 Объявляет — UMovieScene3DTransformTrack* TransformTrack = !FoundTracks.IsEmpty() ? Cast<UMovieScene3DTransformTrack>(FoundTracks.Top()) : nullptr;
408 Если (TransformTrack)
411   Если (TakesUtils::DoesTrackHaveAnyKeys(*TransformTrack))
413     Возвращает false
416 Иначе
418   Записывает в TransformTrack значение MovieScene->AddTrack<UMovieScene3DTransformTrack>(BindingGuid)
421 Если (!TransformTrack)
423   Возвращает false
427 Вызывает TransformTrack->RemoveAllAnimationData()
429 Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection());
431 Если (!TransformSection)
433   Возвращает false
436 Вызывает TransformSection->Modify()
437 Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
438 Вызывает DefaultTransformSectionToRelativeTransform(*TransformSection, StartFrame, EndFrame, ChildRelativeTransform)
439 Вызывает TransformSection->EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::RestoreState)
441 Вызывает TransformTrack->AddSection(*TransformSection)
443 Возвращает true
```

<a id="sym-909123"></a>

## UE::TakeRecorderActorSource::Private::AddAttachTrackInActiveSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 446 · function

```
bool UE::TakeRecorderActorSource::Private::AddAttachTrackInActiveSequence(AActor * InChild,AActor * InParent,UTakeRecorderActorSource * InAuthoringSource,FName SocketName=NAME_None,FName ComponentName=NAME_None)
```

AST · строки 446–529

```
448 Если (!InChild || !InParent || !GEngine)
450   Возвращает false
453 Объявляет — UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>();
454 Объявляет — ULevelSequence* RootSequence = TakeRecorder ? TakeRecorder->GetLevelSequence() : nullptr;
455 Объявляет — UMovieScene* MovieScene = RootSequence ? RootSequence->GetMovieScene() : nullptr;
456 Если (!MovieScene || MovieScene->IsReadOnly())
458   Возвращает false
461 Объявляет — TSharedPtr<ISequencer> Sequencer = FindSequencerForRootSequence(RootSequence);
462 Если (!Sequencer.IsValid())
464   Возвращает false
467 Объявляет — const UE::TakesCore::FActorSequenceInformation ChildInfo(RootSequence, InChild);
468 Объявляет — const UE::TakesCore::FActorSequenceInformation ParentInfo(RootSequence, InParent);
470 Если (HasExistingAttachSectionBinding(ChildInfo))
472   Возвращает true
480 Объявляет — FTransform PreDetachCapturedChildRelativeTransform = FTransform::Identity;
481 Если (USceneComponent* ChildRoot = InChild->GetRootComponent())
483   Записывает в PreDetachCapturedChildRelativeTransform значение ChildRoot->GetRelativeTransform()
489 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer Defer(/*bInForceFlush=*/true);
491 Вызывает RootSequence->Modify()
499 Если (!DetachChildPreservingWorldTransform(InChild, InParent))
501   Возвращает false
507 Объявляет — const FGuid ChildGuid = ResolveOrCreateRootBinding(Sequencer, RootSequence, ChildInfo);
508 Объявляет — const FGuid ParentGuid = ResolveOrCreateRootBinding(Sequencer, RootSequence, ParentInfo);
509 Если (!ChildGuid.IsValid() || !ParentGuid.IsValid())
511   Возвращает false
514 Если (!TryAuthorAttachTrackWithConstraint(MovieScene, ChildGuid, ParentGuid, ParentInfo.GetControllingSequenceID(), SocketName, ComponentName, InAuthoringSource))
517   Возвращает false
521 Если (!TryAuthorTransformTrack(MovieScene, ChildGuid, PreDetachCapturedChildRelativeTransform, InAuthoringSource))
523   Возвращает false
527 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
528 Возвращает true
```

<a id="sym-909124"></a>

## UTakeRecorderActorSource::AddSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 535 · function

```
UTakeRecorderSource * UTakeRecorderActorSource::AddSourceForActor(AActor * InActor,UTakeRecorderSources * InSources)
```

AST · строки 535–606

```
537 Если (InSources == nullptr)
539   Вызывает FFrame::KismetExecutionMessage(TEXT("The Source is invalid."), ELogVerbosity::Error)
540   Возвращает nullptr
543 Если (InActor == nullptr)
545   Вызывает FFrame::KismetExecutionMessage(TEXT("The Actor is invalid."), ELogVerbosity::Error)
546   Возвращает nullptr
549 Если (!TakeRecorderSourcesUtils::IsActorRecordable(InActor))
551   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("The Actor: %s is not recordable."), *InActor->GetPathName()), ELogVerbosity::Error)
552   Возвращает nullptr
555 Ветка препроцессора — #if WITH_EDITOR
559   Объявляет — const bool bIsAlreadyPIEActor = InActor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
560   Объявляет — const AActor* InputActorEditor = EditorUtilities::GetEditorWorldCounterpartActor(InActor);
561   Объявляет — const AActor* InputActorPIE = EditorUtilities::GetSimWorldCounterpartActor(InActor);
563   Объявляет — TArray<UTakeRecorderSource*> SourceArray = InSources->GetSourcesCopy();
564   Перебор — for (UTakeRecorderSource* CurrentSource : SourceArray)
566     Объявляет — UTakeRecorderActorSource* CurrentActorSource = Cast<UTakeRecorderActorSource>(CurrentSource);
567     Если (CurrentActorSource != nullptr)
569       Объявляет — AActor* CurrentActor = CurrentActorSource->Target.Get();
570       Если (CurrentActor == nullptr)
572         Переходит к следующей итерации — continue;
575       Если (InActor == CurrentActor)
577         Возвращает CurrentActorSource
579       Иначе
581         Если (bIsAlreadyPIEActor)
584           Если (InputActorEditor == CurrentActor)
586             Возвращает CurrentActorSource
589         Иначе
592           Если (InputActorPIE == CurrentActor)
594             Возвращает CurrentActorSource
603 Объявляет — UTakeRecorderActorSource* NewSource = InSources->AddSource<UTakeRecorderActorSource>();
604 Вызывает NewSource->SetSourceActor(InActor)
605 Возвращает NewSource
```

<a id="sym-909125"></a>

## UTakeRecorderActorSource::RemoveActorFromSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 608 · function

```
void UTakeRecorderActorSource::RemoveActorFromSources(AActor * InActor,UTakeRecorderSources * InSources)
```

AST · строки 608–666

```
610 Если (InSources == nullptr)
612   Вызывает FFrame::KismetExecutionMessage(TEXT("The Source to remove from is invalid."), ELogVerbosity::Error)
613   Завершает вызов без значения
616 Если (InActor == nullptr)
618   Вызывает FFrame::KismetExecutionMessage(TEXT("The Actor to remove is invalid."), ELogVerbosity::Error)
619   Завершает вызов без значения
622 Ветка препроцессора — #if WITH_EDITOR
624   Объявляет — const bool bIsAlreadyPIEActor = InActor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
625   Объявляет — const AActor* InputActorEditor = EditorUtilities::GetEditorWorldCounterpartActor(InActor);
626   Объявляет — const AActor* InputActorPIE = EditorUtilities::GetSimWorldCounterpartActor(InActor);
628   Объявляет — TArray<UTakeRecorderSource*> SourceArray = InSources->GetSourcesCopy();
629   Перебор — for (UTakeRecorderSource* CurrentSource : SourceArray)
631     Объявляет — UTakeRecorderActorSource* CurrentActorSource = Cast<UTakeRecorderActorSource>(CurrentSource);
632     Если (CurrentActorSource != nullptr)
634       Объявляет — const AActor* CurrentActor = CurrentActorSource->Target.Get();
635       Если (CurrentActor == nullptr)
637         Переходит к следующей итерации — continue;
640       Если (InActor == CurrentActor)
642         Вызывает InSources->RemoveSource(CurrentSource)
644       Иначе
646         Если (bIsAlreadyPIEActor)
649           Если (InputActorEditor == CurrentActor)
651             Вызывает InSources->RemoveSource(CurrentSource)
654         Иначе
657           Если (InputActorPIE == CurrentActor)
659             Вызывает InSources->RemoveSource(CurrentSource)
```

<a id="sym-909126"></a>

## UTakeRecorderActorSource::AllowsSpawnableObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 673 · function

```
bool UTakeRecorderActorSource::AllowsSpawnableObjects()
```

AST · строки 673–673

```
673 Возвращает TakeRecorderActorSource::bAllowsSpawnableObjects
```

<a id="sym-909127"></a>

## UTakeRecorderActorSource::SetAllowsSpawnableObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 674 · function

```
void UTakeRecorderActorSource::SetAllowsSpawnableObjects(bool bInAllowsSpawnableObjects)
```

Выполняет присваивание TakeRecorderActorSource::bAllowsSpawnableObjects из bInAllowsSpawnableObjects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 674–674

```
674 Записывает в TakeRecorderActorSource::bAllowsSpawnableObjects значение bInAllowsSpawnableObjects
```

<a id="sym-909128"></a>

## UTakeRecorderActorSource::UTakeRecorderActorSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 676 · function

```
UTakeRecorderActorSource::UTakeRecorderActorSource(const FObjectInitializer & ObjInit)
```

AST · строки 676–688

```
677 Инициализирует — : Super(ObjInit)
679 Записывает в RecordType значение ETakeRecorderActorRecordType::ProjectDefault
680 Записывает в bReduceKeys значение true
681 Записывает в AttachRecordBehaviour значение ETakeRecorderAttachRecordBehaviour::ProjectDefault
682 Записывает в bShowProgressDialog значение true
684 Записывает в TargetSequenceID значение MovieSceneSequenceID::Invalid
687 Вызывает RebuildRecordedPropertyMap()
```

<a id="sym-909129"></a>

## UTakeRecorderActorSource::TickRecovery

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 690 · function

```
bool UTakeRecorderActorSource::TickRecovery(float)
```

AST · строки 690–699

```
692 Ветка препроцессора — #if WITH_EDITOR
693   Если (!Target.IsValid() && !CachedActorLabel.IsEmpty() && bTargetIsSequencerActor)
695     Вызывает TryRecoverTarget()
698 Возвращает true
```

<a id="sym-909130"></a>

## UTakeRecorderActorSource::TryRecoverTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 701 · function

```
void UTakeRecorderActorSource::TryRecoverTarget(const ULevelSequence * InSequenceToSkip,const ULevelSequence * InRootSequenceToSkip)
```

AST · строки 701–719

```
703 Ветка препроцессора — #if WITH_EDITOR
704   Если (CachedActorLabel.IsEmpty() || !GEditor)
706     Завершает вызов без значения
709   Если (AActor* RecoveredActor = UE::TakeRecorderActorSource::Private::TryLocateBoundActorInSequencerAndWorld( InSequenceToSkip, InRootSequenceToSkip, CachedObjectBindingGuid, CachedActorLabel))
712     Записывает в Target значение RecoveredActor
713     Если (UTakeRecorderActorSource* Original = WeakOriginalSource.Get())
715       Записывает в Original->Target значение RecoveredActor
```

<a id="sym-909131"></a>

## UTakeRecorderActorSource::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 721 · function

```
void UTakeRecorderActorSource::Initialize()
```

AST · строки 721–730

```
723 Ветка препроцессора — #if WITH_EDITOR
724   Если (!HasAnyFlags(RF_ClassDefaultObject) && GEngine)
726     Вызывает GEngine->OnLevelActorAttached().AddUObject(this, &UTakeRecorderActorSource::HandleActorAttached)
727     Вызывает GEngine->OnLevelActorDetached().AddUObject(this, &UTakeRecorderActorSource::HandleActorDetached)
```

<a id="sym-909132"></a>

## UTakeRecorderActorSource::IsValid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 732 · function

```
bool UTakeRecorderActorSource::IsValid() const
```

AST · строки 732–735

```
734 Возвращает (Target.IsValid())
```

<a id="sym-909133"></a>

## UTakeRecorderActorSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 737 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderActorSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST с фрагментами · строки 737–1044

```
740 Если (!Target.IsValid())
743   Если (CachedActorLabel.IsEmpty() || !bTargetIsSequencerActor)
745     Возвращает TArray<UTakeRecorderSource*>()
748   Вызывает TryRecoverTarget(InSequence, InRootSequence)
750   Если (Target.IsValid())
752     Вызывает UE_LOG(LogTakesCore, Warning, TEXT("Take Recorder: Actor source target '%s' was invalid (likely a Sequencer spawnable replaced when the recording sequence was opened). Recovered successfully."), *CachedActorLabel)
754   Иначе
756     Вызывает UE_LOG(LogTakesCore, Warning, TEXT("Take Recorder: Actor source target '%s' was invalid and could not be recovered. This source will be skipped."), *CachedActorLabel)
757     Возвращает TArray<UTakeRecorderSource*>()
761 Вызывает TrackRecorders.Empty()
764 Объявляет — AActor* ActorToRecord = Target.Get();
765 Записывает в TargetLevelSequence значение InSequence
766 Записывает в RootLevelSequence значение InRootSequence
767 Записывает в TargetSequenceID значение InSequenceID
769 Если (ResolveAttachRecordBehaviour() != ETakeRecorderAttachRecordBehaviour::None)
772   Если (UMovieSceneCompiledDataManager* CompiledDataManager = UMovieSceneCompiledDataManager::GetPrecompiledData())
775     Вызывает CompiledDataManager->Compile(InRootSequence)
780 Объявляет — UMovieScene* MovieScene = TargetLevelSequence->GetMovieScene();
782 Объявляет — FString ObjectBindingName = ActorToRecord->GetName();
784 Объявляет — UE::TakesCore::FActorSequenceInformation SequenceInfo(RootLevelSequence, ActorToRecord);
785 Записывает в bTargetIsSequencerActor значение SequenceInfo.IsControlledBySequence()
789 Записывает в CachedObjectBindingGuid значение SequenceInfo.GetCachedObjectBindingGuid()
792 Если (!CachedObjectBindingGuid.IsValid() && !GetRecordToPossessable() && ResolveSpawnableOverwriteBehaviour() == ETakeRecorderSpawnableOverwriteBehavior::OverwriteLegacy)
794   Ветка препроцессора — #if WITH_EDITOR
795     Объявляет — const FString ActorLabel = ActorToRecord->GetActorLabel();
796     Ветка препроцессора — #else
797       Объявляет — const FString ActorLabel = ActorToRecord->GetName();
799   Цикл — for (int32 i = 0; i < MovieScene->GetPossessableCount(); ++i)
801     Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(i);
802     Если (Possessable.GetName() == ActorLabel)
804       Записывает в CachedObjectBindingGuid значение Possessable.GetGuid()
805       Выходит из ближайшего цикла или switch — break;
810 Объявляет — bool bReuseExistingBinding = CheckIfBindingCanBeReused(SequenceInfo);
813 Объявляет — bool bRegenerateBindingGuid = SequenceInfo.IsSpawnable();
815 Если (UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>(); Sources != nullptr && Sources->GetSettings().bRecordSourcesIntoSubSequences)
818   Записывает в bRegenerateBindingGuid значение true
819   Записывает в bReuseExistingBinding значение false
828 Если (bTargetIsSequencerActor)
830   Перебор — for (UTakeRecorderActorSource* OtherSource : TObjectRange<UTakeRecorderActorSource>())
832     Если (OtherSource != this && OtherSource->CachedActorLabel == CachedActorLabel && OtherSource->GetTypedOuter<ULevelSequence>() != TargetLevelSequence)
836       Записывает в WeakOriginalSource значение OtherSource
837       Выходит из ближайшего цикла или switch — break;
842   Если (UTakeRecorderActorSource* Original = WeakOriginalSource.Get())
844     Записывает в Original->Target значение ActorToRecord
845     Записывает в Original->CachedObjectBindingGuid значение CachedObjectBindingGuid
850 Если (!bTargetIsSequencerActor && OverwriteExistingTrackData())
852   Вызывает CleanExistingDataFromSequence(CachedObjectBindingGuid, *TargetLevelSequence)
856   Вызывает CachedObjectBindingGuid.Invalidate()
860 Ветка препроцессора — #if WITH_EDITOR
861   Объявляет — const FString ActorId = ActorToRecord->GetActorLabel();
862   Ветка препроцессора — #else // WITH_EDITOR
863     Объявляет — const FString ActorId = ActorToRecord->GetName();
866 Объявляет — FName SerializedType("Actor");
867 Объявляет — FActorFileHeader Header(ObjectBindingName, ActorId, SerializedType, ActorToRecord->GetClass()->GetPathName(), false);
869 Если (GetRecordToPossessable())
872   Если (!CVarTakeRecorderAllowPossessablePIEObjects->GetBool() && Target->GetWorld()->WorldType != EWorldType::Editor #if WITH_EDITOR && GEditor && !GEditor->ObjectsThatExistInEditorWorld.Get(Target.Get()) #endif // WITH_EDITOR )
879     Вызывает UE_LOGF(LogTakesCore, Warning, "Attempted to record an actor that does not exist in the editor world to a possessable. Forcing recording of %ls as a Spawnable so that the resulting binding is not broken!", *Target->GetName())
880     Записывает в RecordType значение ETakeRecorderActorRecordType::Spawnable
882   Иначе
885     Если (!bTargetIsSequencerActor || bRegenerateBindingGuid)
887       Ветка препроцессора — #if WITH_EDITOR
888         Объявляет — const FString ActorID = ActorToRecord->GetActorLabel();
889         Ветка препроцессора — #else // WITH_EDITOR
890           Объявляет — const FString ActorID = ActorToRecord->GetName();
892       Записывает в CachedObjectBindingGuid значение MovieScene->AddPossessable(ActorID, ActorToRecord->GetClass())
893       Вызывает check(CachedObjectBindingGuid.IsValid())
894       Вызывает TargetLevelSequence->BindPossessableObject(CachedObjectBindingGuid, *ActorToRecord, ActorToRecord->GetWorld())
896     Иначе
900       Объявляет — ULevelSequence* TemplateSequence = InRootSequence ? InRootSequence : InSequence;
901       Записывает в CachedObjectTemplate значение Cast<AActor>(MovieSceneHelpers::GetObjectTemplate(TemplateSequence, CachedObjectBindingGuid, MovieSceneHelpers::CreateTransientSharedPlaybackState(ActorToRecord, TemplateSequence)))
904     Записывает в Header.bRecordToPossessable значение true
908 Если (!GetRecordToPossessable())
915   Если (SequenceInfo.IsSpawnable())
917     Если (TStrongObjectPtr<UMovieSceneSequence> StrongControllingSequence = SequenceInfo.GetControllingSequence().Pin())
920       Записывает в CachedObjectTemplate значение Cast<AActor>(MovieSceneHelpers::GetObjectTemplate(StrongControllingSequence.Get(), CachedObjectBindingGuid, MovieSceneHelpers::CreateTransientSharedPlaybackState(ActorToRecord, StrongControllingSequence.Get())))
925   Если (!SequenceInfo.IsSpawnable() || !CachedObjectBindingGuid.IsValid() || bRegenerateBindingGuid)
927     Ветка препроцессора — #if WITH_EDITOR
928       Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
929       Записывает в CreateBindingParams.bSpawnable значение true
930       Записывает в CreateBindingParams.bAllowCustomBinding значение true
931       Записывает в CreateBindingParams.BindingNameOverride значение ActorToRecord->GetActorLabel()
932       Записывает в CachedObjectBindingGuid значение FSequencerUtilities::CreateOrReplaceBinding(nullptr, InSequence, ActorToRecord, CreateBindingParams)
933       Ветка препроцессора — #else // WITH_EDITOR
934         Записывает в CachedObjectBindingGuid значение MovieSceneHelpers::TryCreateCustomSpawnableBinding(InSequence, ActorToRecord)
942     Если (UMovieScene* RecordingMovieScene = InSequence->GetMovieScene())
944       Если (UMovieSceneTrack* SpawnTrack = RecordingMovieScene->FindTrack( UMovieSceneSpawnTrack::StaticClass(), CachedObjectBindingGuid))
947         Вызывает RecordingMovieScene->RemoveTrack(*SpawnTrack)
948         Записывает в bRemovedSpawnTrack значение true
953   Если (!CachedObjectTemplate.IsValid())
956     Записывает в CachedObjectTemplate значение Cast<AActor>(MovieSceneHelpers::GetObjectTemplate(InSequence, CachedObjectBindingGuid, MovieSceneHelpers::CreateTransientSharedPlaybackState(ActorToRecord, InSequence)))
959   Если (CachedObjectTemplate.IsValid())
961     Записывает в Header.TemplateName значение CachedObjectTemplate->GetName()
962     Вызывает PostProcessCreatedObjectTemplateImpl(CachedObjectTemplate.Get())
966 Записывает в Header.Guid значение CachedObjectBindingGuid
967 Если (InManifestSerializer)
969   Объявляет — FManifestProperty ManifestProperty(ObjectBindingName, FName("Actor"), CachedObjectBindingGuid);
970   Вызывает InManifestSerializer->WriteFrameData(InManifestSerializer->FramesWritten, ManifestProperty)
972   Объявляет — FString AssetPath = InManifestSerializer->GetLocalCaptureDir();
974   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
975   Если (!PlatformFile.DirectoryExists(*AssetPath))
977     Вызывает PlatformFile.CreateDirectory(*AssetPath)
980   Записывает в AssetPath значение AssetPath / ObjectBindingName
981   Если (!PlatformFile.DirectoryExists(*AssetPath))
983     Вызывает PlatformFile.CreateDirectory(*AssetPath)
986   Вызывает ActorSerializer.SetLocalCaptureDir(AssetPath)
988   Объявляет — FText Error;
990   Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *SerializedType.ToString(), *ObjectBindingName);
992   Если (!ActorSerializer.OpenForWrite(FileName, Header, Error))
995     Вызывает UE_LOGF(ActorSerialization, Warning, "Error Opening Actor Sequencer File: Subject '%ls' Error '%ls'", *ObjectBindingName, *Error.ToString())
1005 Объявляет — bool bSkipSectionRecorders = false;
1006 Если (bTargetIsSequencerActor && !OverwriteExistingTrackData() && !bReuseExistingBinding)
1008   Объявляет — const UMovieScene* RecordingMovieScene = TargetLevelSequence ? TargetLevelSequence->GetMovieScene() : nullptr;
1009   Объявляет — const FMovieSceneBinding* ExistingBinding = RecordingMovieScene ? RecordingMovieScene->FindBinding(CachedObjectBindingGuid) : nullptr;
1012   Если (ExistingBinding == nullptr)
1014     Если (TStrongObjectPtr<UMovieSceneSequence> StrongControllingSequence = SequenceInfo.GetControllingSequence().Pin())
1016       Записывает в RecordingMovieScene значение StrongControllingSequence->GetMovieScene()
1017       Записывает в ExistingBinding значение RecordingMovieScene ? RecordingMovieScene->FindBinding(CachedObjectBindingGuid) : nullptr
1021   Записывает в bSkipSectionRecorders значение ExistingBinding && ExistingBinding->GetTracks().Num() > 0
1025 Вызывает GetAllComponents(CachedComponentList, false)
1029 Вызывает EnsureParentHierarchyIsReferenced(TargetLevelSequence)
1032 Вызывает CreateNewActorSourceForReferencedActors()
1034 Если (!bSkipSectionRecorders)
1036   Объявляет — TArray<UObject*> TraversedObjects;
1037   Вызывает CreateSectionRecordersRecursive(ActorToRecord, RecordedProperties, TraversedObjects)
1043 Возвращает AddedActorSources
```

<a id="sym-909134"></a>

## UTakeRecorderActorSource::OnAllSourcesPreRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1046 · function

```
void UTakeRecorderActorSource::OnAllSourcesPreRecordingFinished()
```

Передаёт управление DoCreatePendingTrackRecorders без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1046–1049

```
1048 Вызывает DoCreatePendingTrackRecorders()
```

<a id="sym-909135"></a>

## UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1051 · function

```
void UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced()
```

Передаёт управление EnsureParentHierarchyIsReferenced с аргументами TargetLevelSequence. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает EnsureParentHierarchyIsReferenced(TargetLevelSequence)
```

<a id="sym-909136"></a>

## UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1056 · function

```
void UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced(ULevelSequence * InLevelSequence)
```

AST · строки 1056–1087

```
1058 Если (ResolveAttachRecordBehaviour() != ETakeRecorderAttachRecordBehaviour::Hierarchy || InLevelSequence == nullptr)
1060   Завершает вызов без значения
1063 Если (!Target.IsValid())
1065   Завершает вызов без значения
1068 Если (!Target->GetRootComponent())
1070   Завершает вызов без значения
1075 Объявляет — USceneComponent* CurrentComponent = Target.IsValid() ? Target->GetRootComponent()->GetAttachParent() : nullptr;
1079 Цикл с условием — while (CurrentComponent)
1081   Объявляет — AActor* Owner = CurrentComponent->GetOwner();
1082   Вызывает NewReferencedActors.Add(Owner)
1085   Записывает в CurrentComponent значение Owner->GetRootComponent()->GetAttachParent()
```

<a id="sym-909137"></a>

## UTakeRecorderActorSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1089 · function

```
void UTakeRecorderActorSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 1089–1105

```
1093 Перебор — for (UMovieSceneTrackRecorder* Recorder : TrackRecorders)
1095   Если (!Recorder)
1097     Вызывает UE_LOGF(LogTakesCore, Error, "Start Recording: Actor source %ls has an invalid recorder.", *Target.GetAssetName())
1098     Переходит к следующей итерации — continue;
1103   Вызывает Recorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-909138"></a>

## UTakeRecorderActorSource::CreateSectionRecordersRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1107 · function

```
void UTakeRecorderActorSource::CreateSectionRecordersRecursive(UObject * ObjectToRecord,UActorRecorderPropertyMap * PropertyMap,TArray<UObject * > & TraversedObjects)
```

AST с фрагментами · строки 1107–1326

```
1109 Если (TraversedObjects.Contains(ObjectToRecord))
1111   Завершает вызов без значения
1114 Вызывает TraversedObjects.Add(ObjectToRecord)
1118 Объявляет — using namespace UE::TakeRecorderSources;
1119 Если (!FTakeRecorderSourcesModule::Get().CanRecord(FCanRecordArgs(ObjectToRecord)))
1121   Завершает вызов без значения
1124 Объявляет — FGuid Guid = CachedObjectBindingGuid;
1125 Если (ObjectToRecord->IsA<UActorComponent>())
1127   Объявляет — UActorComponent* Component = Cast<UActorComponent>(ObjectToRecord);
1136   Объявляет — UActorComponent* NewlyDuplicatedComponent = nullptr;
1137   Объявляет — bool bNewComponentAdded = EnsureObjectTemplateHasComponent(Component, NewlyDuplicatedComponent);
1140   Объявляет — UMovieScene* MovieScene = TargetLevelSequence->GetMovieScene();
1141   Записывает в Guid значение FGuid()
1142   Цикл — for (int32 PossessableCount = 0; PossessableCount < MovieScene->GetPossessableCount(); ++PossessableCount)
1144     Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableCount);
1145     Если (Possessable.GetParent() == CachedObjectBindingGuid && Possessable.GetName() == Component->GetName() #if WITH_EDITOR && Possessable.GetPossessedObjectClass() == Component->GetClass() #endif // WITH_EDITOR )
1151       Записывает в Guid значение Possessable.GetGuid()
1152       Выходит из ближайшего цикла или switch — break;
1156   Объявляет — UActorComponent* ComponentToRecord = bNewComponentAdded ? NewlyDuplicatedComponent : Component;
1158   Если (!Guid.IsValid())
1160     Записывает в Guid значение MovieScene->AddPossessable(ComponentToRecord->GetName(), ComponentToRecord->GetClass())
1164   Объявляет — FMovieScenePossessable* ChildPossessable = MovieScene->FindPossessable(Guid);
1165   Если (ensure(ChildPossessable))
1167     Вызывает ChildPossessable->SetParent(CachedObjectBindingGuid, MovieScene)
1171   Вызывает TargetLevelSequence->BindPossessableObject(Guid, *ComponentToRecord, bNewComponentAdded ? CachedObjectTemplate.Get() : Target.Get())
1173   Объявляет — FActorProperty ActorCompFrame(ComponentToRecord->GetName(), FName("Component"), Guid);
1174   Записывает в ActorCompFrame.Type значение EActoryPropertyType::ComponentType
1175   Записывает в ActorCompFrame.BindingName значение Target.Get()->GetName()
1176   Записывает в ActorCompFrame.ClassName значение ComponentToRecord->GetClass()->GetName()
1177   Вызывает ActorSerializer.WriteFrameData(ActorSerializer.FramesWritten, ActorCompFrame)
1180 Объявляет — auto AddSectionRecorder = [this, ObjectToRecord, Guid](UMovieSceneTrackRecorder* SectionRecorder, const TSubclassOf<UMovieSceneTrackRecorderSettings>& SettingsClass) { TrackRecorders.Add(SectionRecorder); FCreateTrackArgs CreateTrackArgs { SectionRecorder, ObjectToRecord, GetSettingsObjectForFactory(SettingsClass), Guid }; PendingTrackRecorders.Add(MoveTemp(CreateTrackArgs)); };
1199 Перебор — for (FActorRecordedProperty& Property : PropertyMap->Properties)
1202   Если (!Property.bEnabled)
1204     Переходит к следующей итерации — continue;
1207   Объявляет — TArray<IMovieSceneTrackRecorderFactory*> ModularFactories = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneTrackRecorderFactory>(MovieSceneSectionRecorderFactoryName);
1208   Объявляет — TArray<IMovieSceneTrackRecorderFactory*> PropertyInstanceFactories;
1209   Объявляет — bool bFoundRecorder = false;
1210   Перебор — for (IMovieSceneTrackRecorderFactory* Factory : ModularFactories)
1214     Если (Factory->GetDisplayName().ToString() == Property.RecorderName.ToString() && Factory->CanCreateTrackRecorderForHost(this, Target.Get()))
1216       Если (UMovieSceneTrackRecorder* SectionRecorder = Factory->CreateTrackRecorderForObject())
1218         Если (Factory->IsSerializable())
1220           Объявляет — AActor* ActorToRecord = Target.Get();
1221           Объявляет — FString Name = ObjectToRecord->GetName();
1222           Объявляет — FActorProperty ActorFrame(Name, Factory->GetSerializedType(), Guid);
1223           Вызывает ActorSerializer.WriteFrameData(ActorSerializer.FramesWritten, ActorFrame)
1224           Вызывает SectionRecorder->SetSavedRecordingDirectory(ActorSerializer.GetLocalCaptureDir())
1227         Вызывает AddSectionRecorder(SectionRecorder, Factory->GetSettingsClass())
1229         Записывает в bFoundRecorder значение true
1230         Выходит из ближайшего цикла или switch — break;
1234     Если (Factory->CanHandlePropertyInstance())
1236       Вызывает PropertyInstanceFactories.Add(Factory)
1240   Если (!bFoundRecorder)
1243     Объявляет — TArray<FString> PropertyNames;
1244     Вызывает Property.PropertyName.ToString().ParseIntoArray(PropertyNames, TEXT("."))
1246     Объявляет — FProperty* PropertyInstance = nullptr;
1247     Объявляет — UStruct* SearchStruct = ObjectToRecord->GetClass();
1248     Перебор — for (auto PropertyStringName : PropertyNames)
1250       Записывает в PropertyInstance значение SearchStruct ? SearchStruct->FindPropertyByName(FName(*PropertyStringName)) : nullptr
1251       Записывает в SearchStruct значение nullptr
1252       Если (PropertyInstance)
1254         Если (FStructProperty* AsStructProperty = CastField<FStructProperty>(PropertyInstance))
1256           Записывает в SearchStruct значение AsStructProperty->Struct
1259       Если (!PropertyInstance)
1259         Выходит из ближайшего цикла или switch — break;
1262     Если (PropertyInstance)
1264       Объявляет — auto CreateTrackRecorderForProperty = [&](const IMovieSceneTrackRecorderFactory& TrackRecorderFactory) { if (UMovieSceneTrackRecorder* SectionRecorder = TrackRecorderFactory.CreateTrackRecorderForProperty(ObjectToRecord, Property.PropertyName)) { if (TrackRecorderFactory.IsSerializable()) { AActor* ActorToRecord = Target.Get(); FString Name = ObjectToRecord->GetName(); FActorProperty ActorFrame(Name, TrackRecorderFactory.GetSerializedType(), Guid); ActorFrame.Type = EActoryPropertyType::PropertyType; ActorFrame.PropertyName = Property.PropertyName.ToString(); ActorSerializer.WriteFrameData(ActorSerializer.FramesWritten, ActorFrame); SectionRecorder->SetSavedRecordingDirectory(ActorSerializer.GetLocalCaptureDir()); } AddSectionRecorder(SectionRecorder, TrackRecorderFactory.GetSettingsClass()); } };
1283       Объявляет — auto FindPropertyInstanceFactoryLambda = [ObjectToRecord, PropertyInstance](const IMovieSceneTrackRecorderFactory* Factory) { return Factory->CanRecordProperty(ObjectToRecord, PropertyInstance); };
1289       Если (IMovieSceneTrackRecorderFactory** PropertyInstanceFactoryPtr = PropertyInstanceFactories.FindByPredicate(FindPropertyInstanceFactoryLambda))
1291         Объявляет — IMovieSceneTrackRecorderFactory* PropertyInstanceFactory = *PropertyInstanceFactoryPtr;
1292         Вызывает check(PropertyInstanceFactory->CanHandlePropertyInstance())
1293         Вызывает CreateTrackRecorderForProperty(*PropertyInstanceFactory)
1295       Иначе
1298         Объявляет — FMovieScenePropertyTrackRecorderFactory TrackRecorderFactory;
1299         Если (TrackRecorderFactory.CanRecordProperty(ObjectToRecord, PropertyInstance))
1301           Вызывает CreateTrackRecorderForProperty(TrackRecorderFactory)
1305     Иначе
1307       Вызывает UE_LOGF(LogTakesCore, Warning, "Unable to find property %ls. Cannot record.", *ObjectToRecord->GetName())
1313 Перебор — for (UActorRecorderPropertyMap* Child : PropertyMap->Children)
1315   Объявляет — UObject* ChildObject = Child->RecordedObject.Get();
1316   Если (ChildObject)
1318     Вызывает CreateSectionRecordersRecursive(ChildObject, Child, TraversedObjects)
1320   Иначе
1322     Вызывает UE_LOGF(LogTakesCore, Warning, "Attempted to resolve soft object path %ls but failed, skipping entire child hierarchy for recording. This is likely because the object only exists at edit time. Ideally we would filter out these and not create entries in the Property Map, but they may want to record editor-only objects at edit time.", *Child->RecordedObject.ToString())
```

<a id="sym-909139"></a>

## UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280102

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1182 · function

```
UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280102(UMovieSceneTrackRecorder* SectionRecorder, const TSubclassOf<UMovieSceneTrackRecorderSettings>& SettingsClass)
```

Лямбда AST · строки 1182–1193

```
1180 Захват лямбды — [this, ObjectToRecord, Guid]
1183 Вызывает TrackRecorders.Add(SectionRecorder)
1185 Объявляет — FCreateTrackArgs CreateTrackArgs { SectionRecorder, ObjectToRecord, GetSettingsObjectForFactory(SettingsClass), Guid };
1192 Вызывает PendingTrackRecorders.Add(MoveTemp(CreateTrackArgs))
```

<a id="sym-909140"></a>

## UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280202

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1265 · function

```
UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280202(const IMovieSceneTrackRecorderFactory& TrackRecorderFactory)
```

Лямбда AST · строки 1265–1281

```
1264 Захват лямбды — [&]
1266 Если (UMovieSceneTrackRecorder* SectionRecorder = TrackRecorderFactory.CreateTrackRecorderForProperty(ObjectToRecord, Property.PropertyName))
1268   Если (TrackRecorderFactory.IsSerializable())
1270     Объявляет — AActor* ActorToRecord = Target.Get();
1271     Объявляет — FString Name = ObjectToRecord->GetName();
1272     Объявляет — FActorProperty ActorFrame(Name, TrackRecorderFactory.GetSerializedType(), Guid);
1273     Записывает в ActorFrame.Type значение EActoryPropertyType::PropertyType
1274     Записывает в ActorFrame.PropertyName значение Property.PropertyName.ToString()
1275     Вызывает ActorSerializer.WriteFrameData(ActorSerializer.FramesWritten, ActorFrame)
1276     Вызывает SectionRecorder->SetSavedRecordingDirectory(ActorSerializer.GetLocalCaptureDir())
1279   Вызывает AddSectionRecorder(SectionRecorder, TrackRecorderFactory.GetSettingsClass())
```

<a id="sym-909141"></a>

## UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280302

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1284 · function

```
UTakeRecorderActorSource::CreateSectionRecordersRecursive::__anon382d15280302(const IMovieSceneTrackRecorderFactory* Factory)
```

Лямбда AST · строки 1284–1286

```
1283 Захват лямбды — [ObjectToRecord, PropertyInstance]
1285 Возвращает Factory->CanRecordProperty(ObjectToRecord, PropertyInstance)
```

<a id="sym-909142"></a>

## UTakeRecorderActorSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1328 · function

```
void UTakeRecorderActorSource::TickRecording(const FQualifiedFrameTime & CurrentSequenceTime)
```

AST · строки 1328–1429

```
1333 Объявляет — TSet<TWeakObjectPtr<UActorComponent>> CurrentComponentList;
1334 Вызывает GetAllComponents(CurrentComponentList, false)
1336 Объявляет — TArray<TWeakObjectPtr<UActorComponent>> NewComponentsAdded;
1337 Объявляет — TArray<TWeakObjectPtr<UActorComponent>> NewComponentsRemoved;
1339 Перебор — for (TWeakObjectPtr<UActorComponent> CurrentComponent : CurrentComponentList)
1342   Если (CurrentComponent.IsValid() && !CachedComponentList.Contains(CurrentComponent))
1344     Вызывает NewComponentsAdded.Add(CurrentComponent)
1348 Перебор — for (TWeakObjectPtr<UActorComponent> OldComponent : CachedComponentList)
1351   Если (OldComponent.IsValid() && !CurrentComponentList.Contains(OldComponent))
1353     Вызывает NewComponentsRemoved.Add(OldComponent)
1357 Объявляет — TArray<UObject*> TraversedObjects;
1358 Перебор — for (TWeakObjectPtr<UActorComponent> AddedComponent : NewComponentsAdded)
1360   Если (Target.IsValid() && AddedComponent.IsValid())
1362     Вызывает UE_LOGF(LogTakesCore, Log, "Detected newly added component %ls on Actor %ls, beginning to record component's properties now.", *AddedComponent->GetReadableName(), *Target->GetName())
1363     Объявляет — TSet<UMovieSceneTrackRecorder*> PreviousTrackRecorders = TSet<UMovieSceneTrackRecorder*>(TrackRecorders);
1367     Объявляет — UActorRecorderPropertyMap* ComponentPropertyMap = NewObject<UActorRecorderPropertyMap>(this, MakeUniqueObjectName(this, UActorRecorderPropertyMap::StaticClass(), AddedComponent->GetFName()), RF_Transactional);
1368     Записывает в ComponentPropertyMap->RecordedObject значение AddedComponent.Get()
1371     Объявляет — UActorRecorderPropertyMap* ParentPropertyMap = GetParentPropertyMapForComponent(AddedComponent.Get());
1372     Если (ParentPropertyMap)
1374       Вызывает ParentPropertyMap->Children.Add(ComponentPropertyMap)
1376     Иначе
1378       Вызывает UE_LOGF(LogTakesCore, Log, "A component %ls was added to actor %ls at runtime but we couldn't find the property map for the parent. Is the parent no longer valid?", *AddedComponent->GetName(), *Target->GetName())
1382     Вызывает RebuildRecordedPropertyMapRecursive(AddedComponent.Get(), ComponentPropertyMap)
1385     Вызывает CreateSectionRecordersRecursive(AddedComponent.Get(), ComponentPropertyMap, TraversedObjects)
1388     Вызывает DoCreatePendingTrackRecorders()
1391     Вызывает UpdateCachedNumberOfRecordedProperties()
1394     Перебор — for (UMovieSceneTrackRecorder* TrackRecorder : TrackRecorders)
1397       Если (!TrackRecorder || PreviousTrackRecorders.Contains(TrackRecorder))
1399         Переходит к следующей итерации — continue;
1403       Объявляет — FFrameNumber FirstFrameOfSequence = CurrentSequenceTime.ConvertTo(TargetLevelSequence->GetMovieScene()->GetTickResolution()).FloorToFrame();
1404       Вызывает TrackRecorder->SetSectionStartTimecode(FApp::GetTimecode(), FirstFrameOfSequence)
1409 Перебор — for (TWeakObjectPtr<UActorComponent> RemovedComponent : NewComponentsRemoved)
1411   Если (Target.IsValid() && RemovedComponent.IsValid())
1413     Вызывает UE_LOGF(LogTakesCore, Log, "Detected removed component %ls on Actor %ls, stopping recording of component's properties now.", *RemovedComponent->GetReadableName(), *Target->GetName())
1419 Перебор — for (UMovieSceneTrackRecorder* Recorder : TrackRecorders)
1421   Если (Recorder)
1423     Вызывает Recorder->RecordSample(CurrentSequenceTime)
1428 Записывает в CachedComponentList значение CurrentComponentList
```

<a id="sym-909143"></a>

## UTakeRecorderActorSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1431 · function

```
void UTakeRecorderActorSource::StopRecording(ULevelSequence * InSequence)
```

AST · строки 1431–1444

```
1433 Перебор — for (UMovieSceneTrackRecorder* TrackRecorder : TrackRecorders)
1435   Если (!TrackRecorder)
1437     Вызывает UE_LOGF(LogTakesCore, Error, "Stop Recording: Actor source %ls has an invalid recorder.", *Target.GetAssetName())
1438     Переходит к следующей итерации — continue;
1440   Вызывает TrackRecorder->StopRecording()
1443 Вызывает ActorSerializer.Close()
```

<a id="sym-909144"></a>

## UE::TakeRecorderActorSource::Private::GetFrameRange

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1448 · function

```
TOptional<TRange<FFrameNumber>> UE::TakeRecorderActorSource::Private::GetFrameRange(UMovieScene * MovieScene,FMovieSceneBinding * Binding)
```

AST · строки 1448–1476

```
1450 Объявляет — TOptional<TRange<FFrameNumber>> FrameRange;
1451 Вызывает check(Binding)
1456 Объявляет — const FMovieSceneTimecodeSource EarliestTimecodeSource = MovieScene->GetEarliestTimecodeSource();
1458 Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
1460   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
1462     Если (Section->HasStartFrame() && Section->HasEndFrame())
1464       Если (!FrameRange.IsSet())
1466         Записывает в FrameRange значение Section->GetRange()
1468       Иначе
1470         Записывает в FrameRange значение TRange<FFrameNumber>::Hull(FrameRange.GetValue(), Section->GetRange())
1475 Возвращает FrameRange
```

<a id="sym-909145"></a>

## UE::TakeRecorderActorSource::Private::FindOrAddTakeTrack

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1478 · function

```
UMovieSceneTakeTrack * UE::TakeRecorderActorSource::Private::FindOrAddTakeTrack(UMovieScene * MovieScene,const FGuid & CachedObjectBindingGuid)
```

AST · строки 1478–1486

```
1480 Объявляет — UMovieSceneTakeTrack* TakeTrack = MovieScene->FindTrack<UMovieSceneTakeTrack>(CachedObjectBindingGuid);
1481 Если (!TakeTrack)
1483   Записывает в TakeTrack значение MovieScene->AddTrack<UMovieSceneTakeTrack>(CachedObjectBindingGuid)
1485 Возвращает TakeTrack
```

<a id="sym-909146"></a>

## UTakeRecorderActorSource::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1489 · function

```
void UTakeRecorderActorSource::ProcessRecordedTimes(ULevelSequence * InSequence)
```

AST · строки 1489–1510

```
1491 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
1493 Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(CachedObjectBindingGuid);
1494 Если (!Binding)
1496   Завершает вызов без значения
1502 Объявляет — TOptional<TRange<FFrameNumber>> FrameRange = UE::TakeRecorderActorSource::Private::GetFrameRange(MovieScene, Binding);
1506 Объявляет — UMovieSceneTakeTrack* TakeTrack = UE::TakeRecorderActorSource::Private::FindOrAddTakeTrack(MovieScene, CachedObjectBindingGuid);
1509 Вызывает UE::TakesCore::ProcessRecordedTimes(InSequence, TakeTrack, FrameRange, UTakeRecorderSources::RecordedTimes)
```

<a id="sym-909147"></a>

## UTakeRecorderActorSource::GetBestTrackRecorderEditorSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1512 · function

```
UMovieSceneAnimationTrackRecorderEditorSettings * UTakeRecorderActorSource::GetBestTrackRecorderEditorSettings() const
```

AST · строки 1512–1523

```
1516 Если (UMovieSceneAnimationTrackRecorderEditorSettings* InstanceSettings = Cast<UMovieSceneAnimationTrackRecorderSettings>(GetSettingsObjectForFactory(UMovieSceneAnimationTrackRecorderSettings::StaticClass())))
1519   Возвращает InstanceSettings
1522 Возвращает GetMutableDefault<UMovieSceneAnimationTrackRecorderEditorSettings>()
```

<a id="sym-909148"></a>

## UTakeRecorderActorSource::DoCreatePendingTrackRecorders

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1525 · function

```
void UTakeRecorderActorSource::DoCreatePendingTrackRecorders()
```

AST · строки 1525–1538

```
1527 Перебор — for (const FCreateTrackArgs& PendingTrack : PendingTrackRecorders)
1529   Вызывает check(PendingTrack.TrackRecorder.IsValid())
1530   Вызывает check(PendingTrack.ObjectToRecord.IsValid())
1531   Вызывает check(PendingTrack.ObjectGuid.IsValid())
1533   Вызывает PendingTrack.TrackRecorder->CreateTrack(this, PendingTrack.ObjectToRecord.Get(), TargetLevelSequence->GetMovieScene(), PendingTrack.FactorySettings.Get(), PendingTrack.ObjectGuid)
1537 Вызывает PendingTrackRecorders.Empty()
```

<a id="sym-909149"></a>

## UTakeRecorderActorSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1540 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderActorSource::PostRecording(ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 1540–1642

```
1542 Объявляет — FTakeRecorderParameters Parameters;
1543 Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
1544 Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
1546 Объявляет — FString TargetId;
1548 Если (Target.IsValid())
1550   Ветка препроцессора — #if WITH_EDITOR
1551     Записывает в TargetId значение Target.Get()->GetActorLabel()
1552     Ветка препроцессора — #else // WITH_EDITOR
1553       Записывает в TargetId значение Target.Get()->GetName()
1557 Объявляет — FScopedSlowTask SlowTask((float)TrackRecorders.Num() + 1.0f, FText::Format(LOCTEXT("ProcessingActor", "Generating MovieScene Data for Actor {0}"), !TargetId.IsEmpty() ? FText::FromString(TargetId) : FText::GetEmpty()));
1558 Вызывает SlowTask.MakeDialog(false, bShowProgressDialog)
1562 Вызывает SlowTask.EnterProgressFrame(0.1f, LOCTEXT("PostProcessingTrackRecorder", "Post Processing Track Recorders"))
1563 Вызывает PostProcessTrackRecorders(InSequence)
1567 Объявляет — int32 SectionRecorderIndex = 0;
1568 Перебор — for (UMovieSceneTrackRecorder* SectionRecorder : TrackRecorders)
1570   Если (!SectionRecorder)
1572     Вызывает UE_LOGF(LogTakesCore, Error, "Post Recording: Actor source %ls has an invalid section recorder.", *Target.GetAssetName())
1573     Переходит к следующей итерации — continue;
1577   Операция — SectionRecorderIndex++
1580   Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("FinalizingTrackRecorder", "Finalizing Section Recorder {0}/{1}"), SectionRecorderIndex, TrackRecorders.Num()))
1581   Если (bCancelled)
1583     Вызывает SectionRecorder->CancelTrack()
1585   Иначе
1587     Вызывает SectionRecorder->FinalizeTrack()
1591 Если (!bCancelled)
1593   Если (Parameters.Project.bRecordTimecode)
1595     Вызывает ProcessRecordedTimes(InSequence)
1598   Если (Target.IsValid() && !ParentSource)
1601     Объявляет — AActor* TargetActor = Target.Get();
1603     Если (TargetActor->GetComponentByClass(UCameraComponent::StaticClass()))
1605       Объявляет — FGuid RecordedCameraGuid = GetRecordedActorGuid(Target.Get());
1606       Объявляет — FMovieSceneSequenceID RecordedCameraSequenceID = GetLevelSequenceID(Target.Get());
1607       Вызывает TakesUtils::CreateCameraCutTrack(InRootSequence, RecordedCameraGuid, RecordedCameraSequenceID, InRootSequence->GetMovieScene()->GetPlaybackRange())
1610     Ветка препроцессора — #if WITH_EDITOR
1612       Если (AActor* EditorActor = EditorUtilities::GetEditorWorldCounterpartActor(Target.Get()))
1614         Записывает в Target значение EditorActor
1621 Если (CachedObjectTemplate.IsValid() && !CachedObjectTemplate->HasAuthority())
1623   Вызывает CachedObjectTemplate->SetRole(ROLE_Authority)
1627 Если (!bTargetIsSequencerActor)
1629   Вызывает CachedObjectBindingGuid.Invalidate()
1631 Записывает в CachedObjectTemplate значение nullptr
1632 Вызывает CachedComponentList.Empty()
1634 Если (bIsTemporarySource)
1637   Вызывает AddedActorSources.Add(this)
1641 Возвращает AddedActorSources
```

<a id="sym-909150"></a>

## UTakeRecorderActorSource::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1644 · function

```
void UTakeRecorderActorSource::FinalizeRecording()
```

AST · строки 1644–1795

```
1646 Ветка препроцессора — #if WITH_EDITOR
1653   Если (!CachedActorLabel.IsEmpty() && bTargetIsSequencerActor)
1657     Объявляет — static const int32 RetargetTickDelay = 2;
1663     Если (UTakeRecorderActorSource* Original = WeakOriginalSource.Get())
1665       Записывает в Original->Target значение nullptr
1668     Объявляет — TWeakObjectPtr<UTakeRecorderActorSource> WeakThis(this);
1669     Объявляет — TWeakObjectPtr<UTakeRecorderActorSource> WeakOriginal = WeakOriginalSource;
1670     Объявляет — FString LabelToFind = CachedActorLabel;
1671     Объявляет — FGuid GuidToFind = CachedObjectBindingGuid;
1672     Объявляет — int32 TicksRemaining = RetargetTickDelay;
1674     Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([WeakThis, WeakOriginal, LabelToFind, GuidToFind, TicksRemaining](float) mutable -> bool { if (--TicksRemaining >= 0) { return true; // Keep ticking until delay has elapsed } UTakeRecorderActorSource* This = WeakThis.Get(); if (!This || !GEditor) { return false; } AActor* NewTarget = nullptr; // Primary: ISequencer binding cache - authoritative once the source sequence // has completed at least one evaluation cycle after the recording closed. UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); for (ULevelSequence* OpenSequence : TObjectRange<ULevelSequence>()) { if (!OpenSequence) { continue; } IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(OpenSequence, false); if (ILevelSequenceEditorToolkit* LevelSequenceToolkit = static_cast<ILevelSequenceEditorToolkit*>(EditorInstance)) { if (TSharedPtr<ISequencer> FoundSequencer = LevelSequenceToolkit->GetSequencer()) { for (TWeakObjectPtr<> WeakObj : FoundSequencer->FindBoundObjects(GuidToFind, MovieSceneSequenceID::Root)) { if (AActor* BoundActor = Cast<AActor>(WeakObj.Get())) { NewTarget = BoundActor; break; } } } } if (NewTarget) { break; } } // Fallback: world label search. if (!NewTarget) { if (UWorld* World = GEditor->GetEditorWorldContext().World()) { for (TActorIterator<AActor> ActorIt(World); ActorIt; ++ActorIt) { if (ActorIt->GetActorLabel() == LabelToFind) { NewTarget = *ActorIt; break; } } } } if (NewTarget) { // Update the copy (this source) and also the original source that the Take // Recorder panel is displaying - recording runs on a DuplicateObject copy, so // only the original is visible to the user after recording completes. // Also cache the GUID on the original so TryRecoverTarget()'s GUID-based // path can use it when the per-tick recovery check fires. This->Target = NewTarget; if (UTakeRecorderActorSource* Original = WeakOriginal.Get()) { Original->Target = NewTarget; Original->CachedObjectBindingGuid = GuidToFind; } } return false; // Done - remove this ticker }) )
1754     Записывает в WeakOriginalSource значение nullptr
1760   Если (bRemovedSpawnTrack && CachedObjectBindingGuid.IsValid() && TargetLevelSequence)
1762     Если (UMovieScene* RecordingMovieScene = TargetLevelSequence->GetMovieScene())
1764       Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>( RecordingMovieScene->FindTrack(UMovieSceneSpawnTrack::StaticClass(), CachedObjectBindingGuid));
1766       Если (!SpawnTrack)
1768         Записывает в SpawnTrack значение Cast<UMovieSceneSpawnTrack>( RecordingMovieScene->AddTrack(UMovieSceneSpawnTrack::StaticClass(), CachedObjectBindingGuid))
1771       Если (SpawnTrack && SpawnTrack->GetAllSections().IsEmpty())
1773         Вызывает SpawnTrack->Modify()
1774         Если (UMovieSceneSpawnSection* SpawnSection = Cast<UMovieSceneSpawnSection>(SpawnTrack->CreateNewSection()))
1776           Вызывает SpawnSection->GetChannel().SetDefault(true)
1777           Вызывает SpawnSection->SetRange(TRange<FFrameNumber>::All())
1778           Вызывает SpawnTrack->AddSection(*SpawnSection)
1779           Вызывает SpawnTrack->SetObjectId(CachedObjectBindingGuid)
1783     Записывает в bRemovedSpawnTrack значение false
1786   Вызывает CachedObjectBindingGuid.Invalidate()
1791 Записывает в TargetLevelSequence значение nullptr
1792 Записывает в RootLevelSequence значение nullptr
1794 Записывает в ParentSource значение nullptr
```

<a id="sym-909151"></a>

## UTakeRecorderActorSource::FinalizeRecording::__anon382d15280402

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1676 · function

```
UTakeRecorderActorSource::FinalizeRecording::__anon382d15280402(float)
```

Лямбда AST · строки 1676–1752

```
1675 Захват лямбды — [WeakThis, WeakOriginal, LabelToFind, GuidToFind, TicksRemaining]
1677 Если (--TicksRemaining >= 0)
1679   Возвращает true
1682 Объявляет — UTakeRecorderActorSource* This = WeakThis.Get();
1683 Если (!This || !GEditor)
1685   Возвращает false
1688 Объявляет — AActor* NewTarget = nullptr;
1692 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1693 Перебор — for (ULevelSequence* OpenSequence : TObjectRange<ULevelSequence>())
1695   Если (!OpenSequence)
1697     Переходит к следующей итерации — continue;
1699   Объявляет — IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(OpenSequence, false);
1700   Если (ILevelSequenceEditorToolkit* LevelSequenceToolkit = static_cast<ILevelSequenceEditorToolkit*>(EditorInstance))
1702     Если (TSharedPtr<ISequencer> FoundSequencer = LevelSequenceToolkit->GetSequencer())
1704       Перебор — for (TWeakObjectPtr<> WeakObj : FoundSequencer->FindBoundObjects(GuidToFind, MovieSceneSequenceID::Root))
1706         Если (AActor* BoundActor = Cast<AActor>(WeakObj.Get()))
1708           Записывает в NewTarget значение BoundActor
1709           Выходит из ближайшего цикла или switch — break;
1714   Если (NewTarget)
1716     Выходит из ближайшего цикла или switch — break;
1721 Если (!NewTarget)
1723   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
1725     Цикл — for (TActorIterator<AActor> ActorIt(World); ActorIt; ++ActorIt)
1727       Если (ActorIt->GetActorLabel() == LabelToFind)
1729         Записывает в NewTarget значение *ActorIt
1730         Выходит из ближайшего цикла или switch — break;
1736 Если (NewTarget)
1743   Записывает в This->Target значение NewTarget
1744   Если (UTakeRecorderActorSource* Original = WeakOriginal.Get())
1746     Записывает в Original->Target значение NewTarget
1747     Записывает в Original->CachedObjectBindingGuid значение GuidToFind
1751 Возвращает false
```

<a id="sym-909152"></a>

## UE::TakeRecorderActorSource::Private::GetTimecodeRecordingParameters

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1800 · function

```
FProcessRecordedTimeParams UE::TakeRecorderActorSource::Private::GetTimecodeRecordingParameters()
```

AST · строки 1800–1819

```
1802 Объявляет — FString HoursName = GetDefault<UMovieSceneTakeSettings>()->HoursName;
1803 Объявляет — FString MinutesName = GetDefault<UMovieSceneTakeSettings>()->MinutesName;
1804 Объявляет — FString SecondsName = GetDefault<UMovieSceneTakeSettings>()->SecondsName;
1805 Объявляет — FString FramesName = GetDefault<UMovieSceneTakeSettings>()->FramesName;
1806 Объявляет — FString SubFramesName = GetDefault<UMovieSceneTakeSettings>()->SubFramesName;
1807 Объявляет — FString RateName = GetDefault<UMovieSceneTakeSettings>()->RateName;
1808 Объявляет — FString SlateName = GetDefault<UMovieSceneTakeSettings>()->SlateName;
1810 Возвращает FProcessRecordedTimeParams { .HoursName = HoursName, .MinutesName = MinutesName, .SecondsName = SecondsName, .FramesName = FramesName, .SubFramesName = SubFramesName, .RateName = RateName, .SlateName = SlateName }
```

<a id="sym-909153"></a>

## UTakeRecorderActorSource::PostProcessTrackRecorders

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1822 · function

```
void UTakeRecorderActorSource::PostProcessTrackRecorders(ULevelSequence * InSequence)
```

AST с фрагментами · строки 1822–1934

```
1824 Объявляет — FTakeRecorderParameters Parameters;
1825 Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
1826 Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
1828 Объявляет — FProcessRecordedTimeParams RecordedTimeParams = UE::TakeRecorderActorSource::Private::GetTimecodeRecordingParameters();
1829 Ветка препроцессора — #if WITH_EDITOR
1830   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
1832     Записывает в RecordedTimeParams.Slate значение FString::Printf(TEXT("%s_%d"), *TakeMetaData->GetSlate(), TakeMetaData->GetTakeNumber())
1839 Объявляет — UMovieScene3DTransformTrackRecorder* RootTransformRecorder = nullptr;
1840 Объявляет — UMovieSceneAnimationTrackRecorder* FirstAnimationRecorder = nullptr;
1842 Перебор — for (UMovieSceneTrackRecorder* TrackRecorder : TrackRecorders)
1844   Если (!TrackRecorder)
1846     Вызывает UE_LOGF(LogTakesCore, Error, "Post Process Track Recorders: Actor source %ls has an invalid recorder.", *Target.GetAssetName())
1847     Переходит к следующей итерации — continue;
1849   Объявляет — AActor* SourceActor = Cast<AActor>(TrackRecorder->GetSourceObject());
1850   Фрагмент с неоднозначным синтаксисом — AActor* SourceEditorActor =
1851   Ветка препроцессора — #if WITH_EDITOR
1852     Операция — SourceActor ? EditorUtilities::GetEditorWorldCounterpartActor(SourceActor) : #endif // WITH_EDITOR nullptr
1855     Объявляет — AActor* TargetActor = Target.Get();
1857     Если (!RootTransformRecorder && TrackRecorder->IsA<UMovieScene3DTransformTrackRecorder>() && (TargetActor == SourceActor || TargetActor == SourceEditorActor))
1859       Записывает в RootTransformRecorder значение Cast<UMovieScene3DTransformTrackRecorder>(TrackRecorder)
1861     Если (!FirstAnimationRecorder && TrackRecorder->IsA<UMovieSceneAnimationTrackRecorder>())
1863       Записывает в FirstAnimationRecorder значение Cast<UMovieSceneAnimationTrackRecorder>(TrackRecorder)
1867     Если (RootTransformRecorder && FirstAnimationRecorder)
1869       Выходит из ближайшего цикла или switch — break;
1873 Если (RootTransformRecorder && FirstAnimationRecorder && FirstAnimationRecorder->RootWasRemoved())
1875   Вызывает RootTransformRecorder->PostProcessAnimationData(FirstAnimationRecorder)
1876   Вызывает FirstAnimationRecorder->RemoveRootMotion()
1880 Перебор — for (UMovieSceneTrackRecorder* TrackRecorder : TrackRecorders)
1882   Если (!TrackRecorder)
1884     Вызывает UE_LOGF(LogTakesCore, Error, "Post Process Track Recorders: Actor source %ls has an invalid recorder.", *Target.GetAssetName())
1885     Переходит к следующей итерации — continue;
1888   Если (TrackRecorder->IsA<UMovieSceneAnimationTrackRecorder>())
1890     Объявляет — UMovieSceneAnimationTrackRecorder* AnimationTrackRecorder = Cast<UMovieSceneAnimationTrackRecorder>(TrackRecorder);
1892     Если (TrackRecorder != FirstAnimationRecorder && AnimationTrackRecorder->RootWasRemoved())
1894       Вызывает AnimationTrackRecorder->RemoveRootMotion()
1897     Если (Parameters.Project.bRecordTimecode)
1899       Вызывает AnimationTrackRecorder->ProcessRecordedTimes(RecordedTimeParams)
1915 Если (FirstAnimationRecorder && !RootTransformRecorder)
1917   Если (CachedObjectTemplate.IsValid())
1919     Объявляет — AActor* ActorToRecord = Target.Get();
1920     Если (ActorToRecord)
1922       Объявляет — USceneComponent* RootComponent = ActorToRecord->GetRootComponent();
1923       Объявляет — USceneComponent* AttachParent = RootComponent ? RootComponent->GetAttachParent() : nullptr;
1924       Если (AttachParent && !IsOtherActorBeingRecorded(AttachParent->GetOwner()))
1929         Вызывает CachedObjectTemplate->GetRootComponent()->SetRelativeTransform_Direct(FTransform::Identity)
```

<a id="sym-909154"></a>

## UTakeRecorderActorSource::EnsureObjectTemplateHasComponent

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 1936 · function

```
bool UTakeRecorderActorSource::EnsureObjectTemplateHasComponent(UActorComponent * InComponent,UActorComponent * & OutComponent)
```

AST · строки 1936–2054

```
1938 Вызывает check(InComponent)
1943 Если (InComponent->CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
1945   Возвращает false
1949 Объявляет — FString NewComponentRelativePath = InComponent->GetFullName(InComponent->GetTypedOuter<AActor>());
1954 Объявляет — AActor* DestinationActor = (GetRecordToPossessable()) ? Target->GetClass()->GetDefaultObject<AActor>() : CachedObjectTemplate.Get();
1955 Вызывает check(DestinationActor)
1957 Объявляет — TInlineComponentArray<UActorComponent*> AllChildren;
1958 Вызывает DestinationActor->GetComponents(AllChildren)
1960 Объявляет — bool bFoundComponent = false;
1961 Перебор — for (UActorComponent* Child : AllChildren)
1963   Если (Child == nullptr)
1965     Переходит к следующей итерации — continue;
1968   Объявляет — FString ChildRelativePath = Child->GetFullName(DestinationActor);
1970   Если (NewComponentRelativePath == ChildRelativePath)
1972     Записывает в bFoundComponent значение true
1973     Выходит из ближайшего цикла или switch — break;
1979 Если (bFoundComponent)
1981   Возвращает false
1986 Если (GetRecordToPossessable())
1988   Вызывает UE_LOGF(LogTakesCore, Warning, "Actor %ls had dynamically added component at runtime (%ls) but this cannot be saved because we are recording to a possessable, component binding will be broken!", *Target->GetName(), *InComponent->GetName())
1990   Возвращает false
1994 Объявляет — USceneComponent* TemplateRoot = CachedObjectTemplate->GetRootComponent();
1995 Объявляет — USceneComponent* AttachToComponent = nullptr;
1998 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent);
1999 Если (SceneComponent)
2001   Объявляет — USceneComponent* AttachParent = SceneComponent->GetAttachParent();
2002   Если (AttachParent != nullptr)
2005     Объявляет — FString ParentRelativePath = AttachParent->GetFullName(Target.Get());
2007     Объявляет — TInlineComponentArray<USceneComponent*> AllTemplateChildren;
2008     Вызывает CachedObjectTemplate->GetComponents(AllTemplateChildren)
2010     Перебор — for (USceneComponent* Child : AllTemplateChildren)
2012       Если (Child == nullptr)
2014         Переходит к следующей итерации — continue;
2017       Объявляет — FString ChildRelativePath = Child->GetFullName(CachedObjectTemplate.Get());
2019       Если (ParentRelativePath == ChildRelativePath)
2021         Записывает в AttachToComponent значение Child
2022         Выходит из ближайшего цикла или switch — break;
2026     Если (!AttachToComponent)
2028       Вызывает UE_LOGF(LogTakesCore, Warning, "Dynamically added component %ls failed to find attach parent %ls in Object Template, attaching to root as fallback!", *InComponent->GetName(), *AttachParent->GetName())
2031       Записывает в AttachToComponent значение CachedObjectTemplate->GetRootComponent()
2039 Объявляет — FName UniqueComponentName = MakeUniqueObjectName(CachedObjectTemplate.Get(), InComponent->GetClass(), NAME_None);
2040 Записывает в OutComponent значение Cast<UActorComponent>(StaticDuplicateObject(InComponent, CachedObjectTemplate.Get(), UniqueComponentName, RF_AllFlags & ~RF_Transient))
2043 Если (SceneComponent && AttachToComponent && OutComponent->IsA<USceneComponent>())
2045   Объявляет — USceneComponent* NewSceneComponent = Cast<USceneComponent>(OutComponent);
2046   Вызывает NewSceneComponent->AttachToComponent(AttachToComponent, FAttachmentTransformRules::KeepRelativeTransform, SceneComponent->GetAttachSocketName())
2050 Вызывает UE_LOGF(LogTakesCore, Log, "Duplicating Component '%ls' to '%ls' and adding to Spawnable Object Template.", *InComponent->GetPathName(), *OutComponent->GetPathName())
2051 Вызывает CachedObjectTemplate->AddInstanceComponent(OutComponent)
2053 Возвращает true
```

<a id="sym-909155"></a>

## UTakeRecorderActorSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2057 · function

```
void UTakeRecorderActorSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2057–2065

```
2059 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2061 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTakeRecorderActorSource, Target))
2063   Вызывает SetSourceActor(Target)
```

<a id="sym-909156"></a>

## UTakeRecorderActorSource::PostEditUndo

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2067 · function

```
void UTakeRecorderActorSource::PostEditUndo()
```

AST · строки 2067–2071

```
2069 Вызывает Super::PostEditUndo()
2070 Вызывает UpdateCachedNumberOfRecordedProperties()
```

<a id="sym-909157"></a>

## UTakeRecorderActorSource::PostLoad

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2074 · function

```
void UTakeRecorderActorSource::PostLoad()
```

AST с фрагментами · строки 2074–2086

```
2076 Вызывает Super::PostLoad()
2078 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2079   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2084   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-909158"></a>

## UTakeRecorderActorSource::PostDuplicate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2088 · function

```
void UTakeRecorderActorSource::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 2088–2100

```
2090 Вызывает Super::PostDuplicate(bDuplicateForPIE)
2095 Вызывает UpdateCachedNumberOfRecordedProperties()
```

<a id="sym-909159"></a>

## UTakeRecorderActorSource::PostInitProperties

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2102 · function

```
void UTakeRecorderActorSource::PostInitProperties()
```

AST · строки 2102–2114

```
2104 Вызывает Super::PostInitProperties()
2105 Ветка препроцессора — #if WITH_EDITOR
2106   Если (!IsTemplate())
2109     Записывает в RecoveryTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateUObject(this, &UTakeRecorderActorSource::TickRecovery) )
```

<a id="sym-909160"></a>

## UTakeRecorderActorSource::BeginDestroy

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2116 · function

```
void UTakeRecorderActorSource::BeginDestroy()
```

AST · строки 2116–2125

```
2118 Ветка препроцессора — #if WITH_EDITOR
2119   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(RecoveryTickerHandle)
2121   Вызывает CleanupAttachedDelegates()
2124 Вызывает Super::BeginDestroy()
```

<a id="sym-909161"></a>

## UTakeRecorderActorSource::RebuildRecordedPropertyMap

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2127 · function

```
void UTakeRecorderActorSource::RebuildRecordedPropertyMap()
```

AST · строки 2127–2149

```
2131 Объявляет — FName RootName = Target.IsValid() ? Target->GetFName() : NAME_None;
2132 Записывает в RecordedProperties значение NewObject<UActorRecorderPropertyMap>(this, MakeUniqueObjectName(GetTransientPackage(), UActorRecorderPropertyMap::StaticClass(), RootName), RF_Transactional)
2136 Вызывает TrackRecorders.Empty()
2139 Объявляет — using namespace UE::TakeRecorderSources;
2140 Если (!Target.IsValid() || !FTakeRecorderSourcesModule::Get().CanRecord(FCanRecordArgs(Target.Get())))
2142   Завершает вызов без значения
2145 Записывает в RecordedProperties->RecordedObject значение Target.Get()
2146 Вызывает RebuildRecordedPropertyMapRecursive(Target.Get(), RecordedProperties)
2148 Вызывает UpdateCachedNumberOfRecordedProperties()
```

<a id="sym-909162"></a>

## UTakeRecorderActorSource::RebuildRecordedPropertyMapRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2151 · function

```
void UTakeRecorderActorSource::RebuildRecordedPropertyMapRecursive(const FFieldVariant & InObject,UActorRecorderPropertyMap * PropertyMap,const FString & OuterStructPath)
```

AST · строки 2151–2322

```
2153 Вызывает ensure(InObject)
2154 Вызывает ensure(PropertyMap)
2158 Объявляет — TArray<IMovieSceneTrackRecorderFactory*> ModularFactories = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneTrackRecorderFactory>(MovieSceneSectionRecorderFactoryName);
2159 Перебор — for (IMovieSceneTrackRecorderFactory* Factory : ModularFactories)
2161   Если (InObject.IsUObject() && Factory->CanRecordObject(InObject.ToUObject()))
2164     Объявляет — FName PropertyName = FName(*Factory->GetDisplayName().ToString());
2165     Объявляет — FActorRecordedProperty RecordedProperty(PropertyName, true, Factory->GetDisplayName());
2166     Вызывает PropertyMap->Properties.Add(RecordedProperty)
2169     Объявляет — TSubclassOf<UMovieSceneTrackRecorderSettings> FactorySettingsClass = Factory->GetSettingsClass();
2170     Если (FactorySettingsClass)
2172       Вызывает InitializeFactorySettingsObject(FactorySettingsClass)
2180 Объявляет — UStruct* ObjectClass = InObject.IsUObject() ? InObject.ToUObject()->GetClass() : nullptr;
2181 Если (FStructProperty* AsStructProperty = InObject.Get<FStructProperty>())
2183   Записывает в ObjectClass значение AsStructProperty->Struct
2185 Вызывает check(ObjectClass)
2186 Цикл — for (TFieldIterator<FProperty> It(ObjectClass); It; ++It)
2188   Объявляет — const bool bIsInterpField = It->HasAllPropertyFlags(CPF_Interp);
2190   Ветка препроцессора — #if WITH_METADATA
2191     Объявляет — const bool bHasTrackMetadata = It->HasMetaData(SequencerTrackClassMetadataName);
2192     Ветка препроцессора — #else // WITH_METADATA
2193       Объявляет — const bool bHasTrackMetadata = false;
2196   Объявляет — FString PropertyName = It->GetFName().ToString();
2197   Объявляет — FString PropertyPath = OuterStructPath + FString(*PropertyName);
2199   Если (bIsInterpField || bHasTrackMetadata)
2201     Объявляет — bool bFoundRecorder = false;
2202     Объявляет — FText DebugDisplayName;
2209     Перебор — for (IMovieSceneTrackRecorderFactory* Factory : ModularFactories)
2211       Если ((InObject.IsUObject() && Factory->CanRecordProperty(InObject.ToUObject(), *It)) || // A factory may have special handling for any property of this type. (Factory->CanHandlePropertyInstance() && Factory->CanRecordProperty(Target.Get(), *It)))
2216         Записывает в DebugDisplayName значение Factory->GetDisplayName()
2219         Объявляет — TSubclassOf<UMovieSceneTrackRecorderSettings> FactorySettingsClass = Factory->GetSettingsClass();
2220         Если (FactorySettingsClass)
2222           Вызывает InitializeFactorySettingsObject(FactorySettingsClass)
2226         Записывает в bFoundRecorder значение true
2227         Выходит из ближайшего цикла или switch — break;
2231     Если (!bFoundRecorder)
2234       Объявляет — FMovieScenePropertyTrackRecorderFactory TrackRecorderFactory;
2235       Если (TrackRecorderFactory.CanRecordProperty(Target.Get(), *It))
2237         Записывает в DebugDisplayName значение TrackRecorderFactory.GetDisplayName()
2238         Записывает в bFoundRecorder значение true
2241         Объявляет — TSubclassOf<UMovieSceneTrackRecorderSettings> FactorySettingsClass = TrackRecorderFactory.GetSettingsClass();
2242         Если (FactorySettingsClass)
2244           Вызывает InitializeFactorySettingsObject(FactorySettingsClass)
2249     Если (!bFoundRecorder)
2251       Если (FStructProperty* StructProperty = CastField<FStructProperty>(*It))
2253         Объявляет — FString NewOuterStructPath = OuterStructPath + PropertyName + TEXT(".");
2254         Вызывает RebuildRecordedPropertyMapRecursive(StructProperty, PropertyMap, NewOuterStructPath)
2258     Если (bFoundRecorder)
2261       Объявляет — FActorRecordedProperty RecordedProperty(*PropertyPath, true, DebugDisplayName);
2262       Вызывает PropertyMap->Properties.Add(RecordedProperty)
2266   Иначе
2266     Если (FStructProperty* StructProperty = CastField<FStructProperty>(*It))
2268       Объявляет — FString NewOuterStructPath = OuterStructPath + PropertyName + TEXT(".");
2269       Вызывает RebuildRecordedPropertyMapRecursive(StructProperty, PropertyMap, NewOuterStructPath)
2275 Объявляет — TSet<TWeakObjectPtr<UActorComponent>> PossibleComponents;
2276 Объявляет — TSet<AActor*> ExternalActorsReferenced;
2278 Если (InObject.IsA<AActor>())
2280   Объявляет — AActor* Actor = InObject.Get<AActor>();
2284   Если (Actor->GetRootComponent())
2286     Вызывает PossibleComponents.Add(Actor->GetRootComponent())
2288   Вызывает GetActorComponents(Actor, PossibleComponents)
2290 Иначе
2290   Если (InObject.IsA<USceneComponent>())
2292     Объявляет — USceneComponent* SceneComponent = InObject.Get<USceneComponent>();
2293     Вызывает GetChildSceneComponents(SceneComponent, PossibleComponents, true)
2296 Вызывает NewReferencedActors.Append(ExternalActorsReferenced)
2299 Перебор — for (TWeakObjectPtr<UActorComponent> Component : PossibleComponents)
2301   Если (!Component.IsValid())
2303     Переходит к следующей итерации — continue;
2306   Вызывает UE_LOGF(LogTakesCore, Log, "Component: %ls EditorOnly: %d Transient: %d", *Component->GetFName().ToString(), Component->IsEditorOnly(), Component->HasAnyFlags(RF_Transient))
2311   Если (Component->IsEditorOnly())
2313     Переходит к следующей итерации — continue;
2316   Объявляет — UActorRecorderPropertyMap* ComponentPropertyMap = NewObject<UActorRecorderPropertyMap>(this, MakeUniqueObjectName(this, UActorRecorderPropertyMap::StaticClass(), Component->GetFName()), RF_Transactional);
2317   Записывает в ComponentPropertyMap->RecordedObject значение Component.Get()
2318   Вызывает PropertyMap->Children.Add(ComponentPropertyMap)
2320   Вызывает RebuildRecordedPropertyMapRecursive(Component.Get(), ComponentPropertyMap)
```

<a id="sym-909163"></a>

## UTakeRecorderActorSource::UpdateCachedNumberOfRecordedProperties

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2324 · function

```
void UTakeRecorderActorSource::UpdateCachedNumberOfRecordedProperties()
```

AST · строки 2324–2330

```
2326 Если (RecordedProperties)
2328   Вызывает RecordedProperties->UpdateCachedValues()
```

<a id="sym-909164"></a>

## UTakeRecorderActorSource::CleanupAttachedDelegates

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2332 · function

```
void UTakeRecorderActorSource::CleanupAttachedDelegates()
```

AST · строки 2332–2341

```
2334 Ветка препроцессора — #if WITH_EDITOR
2335   Если (!IsEngineExitRequested() && GEngine)
2337     Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
2338     Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
```

<a id="sym-909165"></a>

## UTakeRecorderActorSource::HandleActorAttached

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2344 · function

```
void UTakeRecorderActorSource::HandleActorAttached(AActor * InChild,const AActor * InParent)
```

AST · строки 2344–2396

```
2346 Если (InChild == nullptr || InParent == nullptr)
2348   Завершает вызов без значения
2351 Если (const UTakeRecorderSubsystem* TRSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); TRSubsystem && TRSubsystem->IsRecording())
2354   Завершает вызов без значения
2357 Если (InChild != Target.Get())
2359   Завершает вызов без значения
2364 Если (InParent == WeakAttachParent)
2366   Завершает вызов без значения
2369 Объявляет — AActor* NonConstParent = const_cast<AActor*>(InParent);
2370 Если (UE::TakeRecorderActorSource::Private::IsActorSpawnedInActiveSequence(NonConstParent))
2376   Объявляет — TWeakObjectPtr<AActor> WeakChild(InChild);
2377   Объявляет — TWeakObjectPtr<AActor> WeakParent(NonConstParent);
2378   Объявляет — TWeakObjectPtr<UTakeRecorderActorSource> WeakSource(this);
2379   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [WeakSource, WeakChild, WeakParent](float) -> bool { TStrongObjectPtr<UTakeRecorderActorSource> StrongSource = WeakSource.Pin(); TStrongObjectPtr<AActor> StrongChild = WeakChild.Pin(); TStrongObjectPtr<AActor> StrongParent = WeakParent.Pin(); if (StrongSource.IsValid() && StrongChild.IsValid() && StrongParent.IsValid()) { if (UE::TakeRecorderActorSource::Private::AddAttachTrackInActiveSequence( StrongChild.Get(), StrongParent.Get(), StrongSource.Get())) { StrongSource->WeakAttachParent = StrongParent.Get(); } } return false; // one-shot }))
```

<a id="sym-909166"></a>

## UTakeRecorderActorSource::HandleActorAttached::__anon382d15280502

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2381 · function

```
bool UTakeRecorderActorSource::HandleActorAttached::__anon382d15280502(float)
```

Лямбда AST · строки 2381–2394

```
2380 Захват лямбды — [WeakSource, WeakChild, WeakParent]
2382 Объявляет — TStrongObjectPtr<UTakeRecorderActorSource> StrongSource = WeakSource.Pin();
2383 Объявляет — TStrongObjectPtr<AActor> StrongChild = WeakChild.Pin();
2384 Объявляет — TStrongObjectPtr<AActor> StrongParent = WeakParent.Pin();
2385 Если (StrongSource.IsValid() && StrongChild.IsValid() && StrongParent.IsValid())
2387   Если (UE::TakeRecorderActorSource::Private::AddAttachTrackInActiveSequence( StrongChild.Get(), StrongParent.Get(), StrongSource.Get()))
2390     Записывает в StrongSource->WeakAttachParent значение StrongParent.Get()
2393 Возвращает false
```

<a id="sym-909167"></a>

## UTakeRecorderActorSource::HandleActorDetached

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2398 · function

```
void UTakeRecorderActorSource::HandleActorDetached(AActor * InChild,const AActor * InParent)
```

AST · строки 2398–2416

```
2400 Если (InChild == nullptr || InParent == nullptr)
2402   Завершает вызов без значения
2405 Если (InChild != Target.Get())
2407   Завершает вызов без значения
2412 Если (InParent == WeakAttachParent)
2414   Вызывает WeakAttachParent.Reset()
```

<a id="sym-909168"></a>

## UTakeRecorderActorSource::ResolveAttachRecordBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2420 · function

```
ETakeRecorderAttachRecordBehaviour UTakeRecorderActorSource::ResolveAttachRecordBehaviour() const
```

AST · строки 2420–2425

```
2422 Возвращает AttachRecordBehaviour == ETakeRecorderAttachRecordBehaviour::ProjectDefault ? GetDefault<UTakeRecorderProjectSettings>()->Settings.AttachRecordBehaviour : AttachRecordBehaviour
```

<a id="sym-909169"></a>

## UTakeRecorderActorSource::ResolveSpawnableOverwriteBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2427 · function

```
ETakeRecorderSpawnableOverwriteBehavior UTakeRecorderActorSource::ResolveSpawnableOverwriteBehaviour() const
```

AST · строки 2427–2432

```
2429 Возвращает SpawnableOverwriteBehavior == ETakeRecorderSpawnableOverwriteBehavior::ProjectDefault ? GetDefault<UTakeRecorderProjectSettings>()->Settings.SpawnableOverwriteBehavior : SpawnableOverwriteBehavior
```

<a id="sym-909170"></a>

## UTakeRecorderActorSource::ResolveRecordType

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2434 · function

```
ETakeRecorderActorRecordType UTakeRecorderActorSource::ResolveRecordType() const
```

AST · строки 2434–2447

```
2436 Если (RecordType == ETakeRecorderActorRecordType::ProjectDefault)
2438   Если (UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>())
2440     Возвращает Sources->GetSettings().bRecordToPossessable ? ETakeRecorderActorRecordType::Possessable : ETakeRecorderActorRecordType::Spawnable
2446 Возвращает RecordType
```

<a id="sym-909171"></a>

## UTakeRecorderActorSource::GetDisplayIconImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2449 · function

```
const FSlateBrush * UTakeRecorderActorSource::GetDisplayIconImpl() const
```

AST · строки 2449–2458

```
2451 Объявляет — AActor* TargetActor = Target.Get();
2452 Если (TargetActor)
2454   Возвращает FSlateIconFinder::FindCustomIconBrushForClass(TargetActor->GetClass(), TEXT("ClassThumbnail"))
2457 Возвращает FSlateIconFinder::FindIcon("ClassIcon.Deleted").GetIcon()
```

<a id="sym-909172"></a>

## UTakeRecorderActorSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2460 · function

```
FText UTakeRecorderActorSource::GetDisplayTextImpl() const
```

AST · строки 2460–2473

```
2462 Объявляет — AActor* TargetActor = Target.Get();
2463 Если (TargetActor)
2465   Ветка препроцессора — #if WITH_EDITOR
2466     Возвращает FText::FromString(TargetActor->GetActorLabel())
2467     Ветка препроцессора — #else // WITH_EDITOR
2468       Возвращает FText::FromString(TargetActor->GetName())
2472 Возвращает LOCTEXT("ActorLabel", "Actor (None)")
```

<a id="sym-909173"></a>

## UTakeRecorderActorSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2475 · function

```
FText UTakeRecorderActorSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат LOCTEXT с аргументами "TakeRecorderDisplayName", "Actor Any". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2475–2478

```
2477 Возвращает LOCTEXT("TakeRecorderDisplayName", "Actor Any")
```

<a id="sym-909174"></a>

## UTakeRecorderActorSource::GetCategoryTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2480 · function

```
FText UTakeRecorderActorSource::GetCategoryTextImpl() const
```

AST · строки 2480–2489

```
2482 Объявляет — AActor* TargetActor = Target.Get();
2483 Если (TargetActor && TargetActor->GetComponentByClass(UCameraComponent::StaticClass()))
2485   Возвращает LOCTEXT("CamerasCategoryLabel", "Cameras")
2488 Возвращает FText()
```

<a id="sym-909175"></a>

## UTakeRecorderActorSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2492 · function

```
FText UTakeRecorderActorSource::GetDescriptionTextImpl() const
```

AST · строки 2492–2507

```
2494 Если (Target.IsValid())
2496   Объявляет — UActorRecorderPropertyMap::Cache CachedValues;
2497   Если (RecordedProperties)
2499     Записывает в CachedValues значение RecordedProperties->CachedPropertyComponentCount()
2501   Возвращает FText::Format(LOCTEXT("ActorDescriptionFormat", "{0} Properties {1} Components"), CachedValues.Properties, CachedValues.Components)
2503 Иначе
2505   Возвращает LOCTEXT("InvalidActorDescription", "No Target Specified")
```

<a id="sym-909176"></a>

## UTakeRecorderActorSource::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2509 · function

```
FGuid UTakeRecorderActorSource::ResolveActorFromSequence(AActor * InActor,ULevelSequence * CurrentSequence) const
```

Возвращает результат TakesUtils::ResolveActorFromSequence с аргументами InActor, CurrentSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2509–2512

```
2511 Возвращает TakesUtils::ResolveActorFromSequence(InActor, CurrentSequence)
```

<a id="sym-909177"></a>

## UTakeRecorderActorSource::PostProcessCreatedObjectTemplateImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2514 · function

```
void UTakeRecorderActorSource::PostProcessCreatedObjectTemplateImpl(AActor * ObjectTemplate)
```

AST · строки 2514–2546

```
2518 Объявляет — TInlineComponentArray<USkeletalMeshComponent*> SkeletalMeshComponents;
2519 Вызывает ObjectTemplate->GetComponents(SkeletalMeshComponents)
2520 Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
2522   Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
2523   Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение false
2524   Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
2525   Вызывает SkeletalMeshComponent->SetForcedLOD(1)
2530 Если (ObjectTemplate->IsA(APawn::StaticClass()))
2532   Объявляет — APawn* Pawn = CastChecked<APawn>(ObjectTemplate);
2533   Записывает в Pawn->AutoPossessPlayer значение EAutoReceiveInput::Disabled
2540 Объявляет — TInlineComponentArray<UMovementComponent*> MovementComponents;
2541 Вызывает ObjectTemplate->GetComponents(MovementComponents)
2542 Перебор — for (UMovementComponent* MovementComponent : MovementComponents)
2544   Записывает в MovementComponent->bAutoActivate значение false
```

<a id="sym-909178"></a>

## GetChildBindings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2548 · function

```
void GetChildBindings(UMovieScene * InMovieScene,const FGuid & InGuid,TArray<FGuid> & OutChildGuids)
```

AST · строки 2548–2560

```
2550 Цикл — for (int32 PossessableIndex = 0; PossessableIndex < InMovieScene->GetPossessableCount(); ++PossessableIndex)
2552   Объявляет — FMovieScenePossessable& Child = InMovieScene->GetPossessable(PossessableIndex);
2553   Если (Child.GetParent() == InGuid)
2555     Вызывает OutChildGuids.Add(Child.GetGuid())
2557     Вызывает GetChildBindings(InMovieScene, Child.GetGuid(), OutChildGuids)
```

<a id="sym-909179"></a>

## UTakeRecorderActorSource::CleanExistingDataFromSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2562 · function

```
void UTakeRecorderActorSource::CleanExistingDataFromSequence(const FGuid & ForGuid,ULevelSequence & InSequence)
```

AST · строки 2562–2596

```
2564 Если (ForGuid.IsValid())
2568   Объявляет — UMovieScene* MovieScene = InSequence.GetMovieScene();
2570   Ветка препроцессора — #if WITH_EDITOR
2572     Перебор — for (UMovieSceneFolder* RootFolder : MovieScene->GetRootFolders())
2574       Если (UMovieSceneFolder* ContainingFolder = RootFolder->FindFolderContaining(ForGuid))
2576         Вызывает ContainingFolder->RemoveChildObjectBinding(ForGuid)
2577         Выходит из ближайшего цикла или switch — break;
2582   Объявляет — TArray<FGuid> OutChildGuids;
2583   Вызывает GetChildBindings(MovieScene, ForGuid, OutChildGuids)
2585   Вызывает MovieScene->RemoveSpawnable(ForGuid)
2586   Вызывает MovieScene->RemovePossessable(ForGuid)
2588   Перебор — for (auto ChildGuid : OutChildGuids)
2590     Вызывает MovieScene->RemovePossessable(ChildGuid)
2595 Вызывает CleanExistingDataFromSequenceImpl(ForGuid, InSequence)
```

<a id="sym-909180"></a>

## UTakeRecorderActorSource::GetAllComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2598 · function

```
void UTakeRecorderActorSource::GetAllComponents(TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList)
```

AST · строки 2598–2605

```
2600 Если (Target.IsValid())
2602   Вызывает GetActorComponents(Target.Get(), OutArray)
2603   Вызывает GetSceneComponents(Target->GetRootComponent(), OutArray, bUpdateReferencedActorList)
```

<a id="sym-909181"></a>

## UTakeRecorderActorSource::GetSceneComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2607 · function

```
void UTakeRecorderActorSource::GetSceneComponents(USceneComponent * OnSceneComponent,TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList)
```

AST · строки 2607–2631

```
2609 Если (!OnSceneComponent)
2611   Завершает вызов без значения
2616 Если (OnSceneComponent->ComponentHasTag(DoNotRecordTag))
2618   Вызывает UE_LOGF(LogTakesCore, Verbose, "Skipping record component: %ls with do not record tag", *OnSceneComponent->GetName())
2619   Завершает вызов без значения
2622 Вызывает OutArray.Add(OnSceneComponent)
2624 Объявляет — TSet<TWeakObjectPtr<UActorComponent>> ChildComponents;
2625 Вызывает GetChildSceneComponents(OnSceneComponent, ChildComponents, bUpdateReferencedActorList)
2627 Перебор — for (TWeakObjectPtr<UActorComponent> Component : ChildComponents)
2629   Вызывает GetSceneComponents(Cast<USceneComponent>(Component), OutArray, bUpdateReferencedActorList)
```

<a id="sym-909182"></a>

## UTakeRecorderActorSource::GetChildSceneComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2633 · function

```
void UTakeRecorderActorSource::GetChildSceneComponents(USceneComponent * OnSceneComponent,TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList)
```

AST · строки 2633–2725

```
2635 Если (OnSceneComponent)
2637   Объявляет — const bool bIncludeAllDescendants = false;
2638   Объявляет — TArray<USceneComponent*> OutDirectChildren;
2639   Вызывает OnSceneComponent->GetChildrenComponents(bIncludeAllDescendants, OutDirectChildren)
2641   Объявляет — using namespace UE::TakeRecorderSources;
2642   Объявляет — FTakeRecorderSourcesModule& Module = FTakeRecorderSourcesModule::Get();
2645   Перебор — for (USceneComponent* SceneComponent : OutDirectChildren)
2647     Если (!SceneComponent)
2649       Переходит к следующей итерации — continue;
2666     Если (SceneComponent->GetOwner() != Target.Get())
2668       Ветка препроцессора — #if WITH_EDITOR
2669         Объявляет — const bool bActorIsTemporary = GEditor && (SceneComponent->GetOwner()->GetWorld()->WorldType == EWorldType::PIE && !GEditor->ObjectsThatExistInEditorWorld.Get(SceneComponent->GetOwner()));
2670         Ветка препроцессора — #else // WITH_EDITOR
2671           Объявляет — const bool bActorIsTemporary = false;
2674       Если (bActorIsTemporary)
2676         Если (bUpdateReferencedActorList)
2679           Вызывает UE_LOGF(LogTakesCore, Log, "Detected Runtime-Spawned Actor %ls that is attached to current hierarchy. Adding Actor to list to be recorded so we can re-create this hierarchy through Attach Tracks!", *SceneComponent->GetName())
2681           Вызывает NewReferencedActors.Add(SceneComponent->GetOwner())
2683         Переходит к следующей итерации — continue;
2686       Иначе
2686         Если (SceneComponent == SceneComponent->GetOwner()->GetRootComponent())
2688           Если (bUpdateReferencedActorList)
2691             Вызывает UE_LOGF(LogTakesCore, Warning, "Detected Root Component %ls on Actor %ls attached to current hierarchy. Skipping the automatic addition of this actor to the Recording to avoid recording hierarchies created in the World Outliner!", *SceneComponent->GetName(), *SceneComponent->GetOwner()->GetName())
2694           Переходит к следующей итерации — continue;
2696         Иначе
2698           Если (bUpdateReferencedActorList)
2701             Вызывает UE_LOGF(LogTakesCore, Log, "Detected Component %ls from Actor %ls that is attached to current hierarchy. Adding Actor to list to be recorded so we can re-create this hierarchy through Attach Tracks!", *SceneComponent->GetName(), *SceneComponent->GetOwner()->GetName())
2703             Вызывает NewReferencedActors.Add(SceneComponent->GetOwner())
2705           Переходит к следующей итерации — continue;
2709     Если (SceneComponent->ComponentHasTag(DoNotRecordTag))
2711       Вызывает UE_LOGF(LogTakesCore, Warning, "Skipping record component: %ls with do not record tag", *SceneComponent->GetName())
2712       Переходит к следующей итерации — continue;
2715     Если (!Module.CanRecord(FCanRecordArgs(SceneComponent)))
2717       Вызывает UE_LOGF(LogTakesCore, Warning, "Skipping record component: %ls because an external module skipped it", *SceneComponent->GetName())
2718       Переходит к следующей итерации — continue;
2722     Вызывает OutArray.Add(SceneComponent)
```

<a id="sym-909183"></a>

## UTakeRecorderActorSource::GetActorComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2727 · function

```
void UTakeRecorderActorSource::GetActorComponents(AActor * OnActor,TSet<TWeakObjectPtr<UActorComponent>> & OutArray) const
```

AST · строки 2727–2770

```
2729 Если (OnActor)
2731   Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents(OnActor);
2732   Вызывает OutArray.Reserve(ActorComponents.Num())
2734   Объявляет — using namespace UE::TakeRecorderSources;
2735   Объявляет — FTakeRecorderSourcesModule& Module = FTakeRecorderSourcesModule::Get();
2737   Перебор — for (UActorComponent* ActorComponent : ActorComponents)
2739     Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent);
2745     Если (!SceneComponent || !SceneComponent->GetAttachParent())
2747       Если (ActorComponent->GetOwner() != Target.Get())
2749         Вызывает UE_LOGF(LogTakesCore, Warning, "Unsupported Functionality: Actor Component: %ls is owned by another Actor: %ls, skipping record!", *ActorComponent->GetName(), *ActorComponent->GetOwner()->GetName())
2751         Переходит к следующей итерации — continue;
2754       Если (ActorComponent->ComponentHasTag(DoNotRecordTag))
2756         Вызывает UE_LOGF(LogTakesCore, Warning, "Skipping record component: %ls with do not record tag", *ActorComponent->GetName())
2757         Переходит к следующей итерации — continue;
2760       Если (!Module.CanRecord(FCanRecordArgs(ActorComponent)))
2762         Вызывает UE_LOGF(LogTakesCore, Warning, "Skipping record component: %ls because an external module skipped it", *ActorComponent->GetName())
2763         Переходит к следующей итерации — continue;
2766       Вызывает OutArray.Add(ActorComponent)
```

<a id="sym-909184"></a>

## UTakeRecorderActorSource::CreateNewActorSourceForReferencedActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2772 · function

```
void UTakeRecorderActorSource::CreateNewActorSourceForReferencedActors()
```

AST · строки 2772–2838

```
2774 Объявляет — UTakeRecorderSources* SourcesList = GetTypedOuter<UTakeRecorderSources>();
2775 Объявляет — TArray<UTakeRecorderSource*> NewSources;
2777 Объявляет — TSet<AActor*> ActorsWithEnabledSources;
2778 Объявляет — TSet<AActor*> ActorsWithDisabledSources;
2779 Перебор — for (UTakeRecorderSource* Source : SourcesList->GetSources())
2781   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
2783     Объявляет — AActor* TargetActor = ActorSource->Target.Get();
2784     Если (TargetActor)
2786       Если (ActorSource->bEnabled)
2788         Вызывает ActorsWithEnabledSources.Add(TargetActor)
2790       Иначе
2792         Вызывает ActorsWithDisabledSources.Add(TargetActor)
2798 Перебор — for (AActor* Actor : NewReferencedActors)
2802   Если (ActorsWithEnabledSources.Contains(Actor))
2804     Переходит к следующей итерации — continue;
2808   Если (ActorsWithDisabledSources.Contains(Actor))
2810     Вызывает UE_LOGF(LogTakesCore, Warning, "Disregarding automatically adding %ls as a recording source because it has been explicitly disabled.", *Actor->GetName())
2811     Переходит к следующей итерации — continue;
2814   Если (Actor == Target.Get())
2818     Переходит к следующей итерации — continue;
2823   Объявляет — UTakeRecorderActorSource* ActorSource = NewObject<UTakeRecorderActorSource>(SourcesList, UTakeRecorderActorSource::StaticClass(), NAME_None, RF_Transactional);
2824   Записывает в ActorSource->ParentSource значение this
2828   Вызывает NewSources.Add(ActorSource)
2829   Вызывает AddedActorSources.Add(ActorSource)
2832   Вызывает ActorSource->SetSourceActor(Actor)
2835   Записывает в ActorSource->RecordType значение RecordType
2837 Вызывает NewReferencedActors.Reset()
```

<a id="sym-909185"></a>

## UTakeRecorderActorSource::IsOtherActorBeingRecorded

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2840 · function

```
bool UTakeRecorderActorSource::IsOtherActorBeingRecorded(AActor * OtherActor) const
```

Возвращает результат TakeRecorderSourcesUtils::IsActorBeingRecorded с аргументами this, OtherActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2840–2843

```
2842 Возвращает TakeRecorderSourcesUtils::IsActorBeingRecorded(this, OtherActor)
```

<a id="sym-909186"></a>

## UTakeRecorderActorSource::GetRecordedActorGuid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2845 · function

```
FGuid UTakeRecorderActorSource::GetRecordedActorGuid(class AActor * OtherActor) const
```

Возвращает результат TakeRecorderSourcesUtils::GetRecordedActorGuid с аргументами this, OtherActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2845–2848

```
2847 Возвращает TakeRecorderSourcesUtils::GetRecordedActorGuid(this, OtherActor)
```

<a id="sym-909187"></a>

## UTakeRecorderActorSource::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2850 · function

```
ULevelSequence * UTakeRecorderActorSource::GetLevelSequence(const AActor * OtherActor)
```

Возвращает результат TakeRecorderSourcesUtils::GetLevelSequence с аргументами this, OtherActor, RootLevelSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2850–2853

```
2852 Возвращает TakeRecorderSourcesUtils::GetLevelSequence(this, OtherActor, RootLevelSequence)
```

<a id="sym-909188"></a>

## UTakeRecorderActorSource::GetRecordedActorAnimationInitialRootTransform

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2855 · function

```
FTransform UTakeRecorderActorSource::GetRecordedActorAnimationInitialRootTransform(class AActor * OtherActor) const
```

Возвращает результат TakeRecorderSourcesUtils::GetRecordedActorAnimationInitialRootTransform с аргументами this, OtherActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2855–2858

```
2857 Возвращает TakeRecorderSourcesUtils::GetRecordedActorAnimationInitialRootTransform(this, OtherActor)
```

<a id="sym-909189"></a>

## UTakeRecorderActorSource::GetLevelSequenceID

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2860 · function

```
FMovieSceneSequenceID UTakeRecorderActorSource::GetLevelSequenceID(class AActor * OtherActor)
```

Возвращает результат TakeRecorderSourcesUtils::GetLevelSequenceID с аргументами this, OtherActor, RootLevelSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2860–2863

```
2862 Возвращает TakeRecorderSourcesUtils::GetLevelSequenceID(this, OtherActor, RootLevelSequence)
```

<a id="sym-909190"></a>

## UTakeRecorderActorSource::GetTrackRecorderSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2865 · function

```
FTrackRecorderSettings UTakeRecorderActorSource::GetTrackRecorderSettings() const
```

AST · строки 2865–2899

```
2867 Объявляет — FTrackRecorderSettings TrackRecorderSettings;
2869 Объявляет — UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>();
2870 Если (!Sources)
2872   Возвращает TrackRecorderSettings
2875 Объявляет — FTakeRecorderParameters Parameters;
2876 Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
2877 Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
2879 Ветка препроцессора — #if WITH_EDITOR
2880   Объявляет — const bool bShouldSavedRecordedAssets = Sources->GetSettings().bSaveRecordedAssets || GEditor == nullptr;
2881   Ветка препроцессора — #else // WITH_EDITOR
2882     Объявляет — const bool bShouldSavedRecordedAssets = Sources->GetSettings().bSaveRecordedAssets;
2885 Записывает в TrackRecorderSettings.bRecordToPossessable значение GetRecordToPossessable()
2886 Записывает в TrackRecorderSettings.bReduceKeys значение bReduceKeys
2887 Записывает в TrackRecorderSettings.bRemoveRedundantTracks значение Parameters.User.bRemoveRedundantTracks
2888 Записывает в TrackRecorderSettings.bSaveRecordedAssets значение bShouldSavedRecordedAssets
2889 Записывает в TrackRecorderSettings.ReduceKeysTolerance значение Parameters.User.ReduceKeysTolerance
2890 Записывает в TrackRecorderSettings.AttachRecordBehaviour значение ResolveAttachRecordBehaviour()
2892 Записывает в TrackRecorderSettings.DefaultTracks значение Parameters.Project.DefaultTracks
2893 Записывает в TrackRecorderSettings.IncludeAnimationNames значение IncludeAnimationNames
2894 Записывает в TrackRecorderSettings.ExcludeAnimationNames значение ExcludeAnimationNames
2896 Записывает в TrackRecorderSettings.TransformOrigin значение Sources->GetSettings().TransformOrigin
2898 Возвращает TrackRecorderSettings
```

<a id="sym-909191"></a>

## UTakeRecorderActorSource::AsTrackRecorderHost

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2901 · function

```
const IMovieSceneTrackRecorderHost * UTakeRecorderActorSource::AsTrackRecorderHost() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2901–2904

```
2903 Возвращает this
```

<a id="sym-909192"></a>

## UTakeRecorderActorSource::IsActorSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2906 · function

```
bool UTakeRecorderActorSource::IsActorSourceForActor(const AActor * Actor) const
```

AST · строки 2906–2914

```
2908 Ветка препроцессора — #if WITH_EDITOR
2909   Возвращает Actor && Target.LoadSynchronous() && Actor->GetActorLabel() == Target->GetActorLabel()
2910   Ветка препроцессора — #else
2912     Возвращает Actor == Target
```

<a id="sym-909193"></a>

## UTakeRecorderActorSource::OverwriteExistingTrackData

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2916 · function

```
bool UTakeRecorderActorSource::OverwriteExistingTrackData() const
```

AST · строки 2916–2957

```
2918 Объявляет — const UTakeRecorderSubsystem* TakeRecorderSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>();
2919 Вызывает check(TakeRecorderSubsystem)
2924 Объявляет — const bool bIsTruePossessable = GetRecordToPossessable() && !bTargetIsSequencerActor;
2925 Если ((!TakeRecorderSubsystem->IsRecordingUsingExistingSequence() || bIsTruePossessable) && !bTargetIsSequencerActor)
2928   Возвращает true
2931 Выбор ветви — switch (SpawnableOverwriteBehavior)
2933   Ветка ETakeRecorderSpawnableOverwriteBehavior::OverwriteLegacy
2934     Возвращает true
2936   Ветка ETakeRecorderSpawnableOverwriteBehavior::CreateNew
2937     Возвращает false
2939   Ветка ETakeRecorderSpawnableOverwriteBehavior::ProjectDefault
2940     Если (bTargetIsSequencerActor)
2944       Возвращает false
2946     Если (const UTakeRecorderSources* SourcesList = GetTypedOuter<UTakeRecorderSources>())
2948       Возвращает SourcesList->GetSettings().SpawnableOverwriteBehavior == ETakeRecorderSpawnableOverwriteBehavior::OverwriteLegacy
2950     Выходит из ближайшего цикла или switch — break;
2952   Ветка default
2953     Выходит из ближайшего цикла или switch — break;
2956 Возвращает Super::OverwriteExistingTrackData()
```

<a id="sym-909194"></a>

## UTakeRecorderActorSource::PreRemove

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2959 · function

```
void UTakeRecorderActorSource::PreRemove()
```

Передаёт управление CleanupAttachedDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2959–2962

```
2961 Вызывает CleanupAttachedDelegates()
```

<a id="sym-909195"></a>

## UTakeRecorderActorSource::SetAttachRecordBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2964 · function

```
void UTakeRecorderActorSource::SetAttachRecordBehaviour(ETakeRecorderAttachRecordBehaviour InAttachRecordBehaviour)
```

AST с фрагментами · строки 2964–2970

```
2966 Записывает в AttachRecordBehaviour значение InAttachRecordBehaviour
2967 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bRecordParentHierarchy = (AttachRecordBehaviour == ETakeRecorderAttachRecordBehaviour::Hierarchy);
2969 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-909196"></a>

## UTakeRecorderActorSource::SetRecordParentHierarchy

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2972 · function

```
void UTakeRecorderActorSource::SetRecordParentHierarchy(bool bValue)
```

Передаёт управление SetAttachRecordBehaviour с аргументами bValue ? ETakeRecorderAttachRecordBehaviour::Hierarchy : ETakeRecorderAttachRecordBehaviour::None. Сам вызов записан как отдельная инструкция.

AST · строки 2972–2977

```
2974 Вызывает SetAttachRecordBehaviour(bValue ? ETakeRecorderAttachRecordBehaviour::Hierarchy : ETakeRecorderAttachRecordBehaviour::None)
```

<a id="sym-909197"></a>

## UTakeRecorderActorSource::SetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 2979 · function

```
void UTakeRecorderActorSource::SetSourceActor(TSoftObjectPtr<AActor> InTarget)
```

AST · строки 2979–3008

```
2981 Записывает в Target значение InTarget
2983 Записывает в TrackTint значение FColor(67, 148, 135)
2984 Если (AActor* Actor = InTarget.Get())
2986   Ветка препроцессора — #if WITH_EDITOR
2987     Записывает в CachedActorLabel значение Actor->GetActorLabel()
2990     Если (AActor* ParentActor = Actor->GetAttachParentActor())
2992       Вызывает HandleActorAttached(Actor, ParentActor)
2995     Ветка препроцессора — #else // WITH_EDITOR
2996       Записывает в CachedActorLabel значение Actor->GetName()
2998   Записывает в bTargetIsSequencerActor значение FMovieSceneSpawnableAnnotation::Find(Actor).IsSet()
2999   Если (Actor->GetComponentByClass(UCameraComponent::StaticClass()))
3001     Записывает в TrackTint значение FColor(148, 67, 108)
3007 Вызывает RebuildRecordedPropertyMap()
```

<a id="sym-909198"></a>

## UTakeRecorderActorSource::CheckIfBindingCanBeReused

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3010 · function

```
bool UTakeRecorderActorSource::CheckIfBindingCanBeReused(const UE::TakesCore::FActorSequenceInformation & SequenceInfo) const
```

AST · строки 3010–3013

```
3012 Возвращает SequenceInfo.IsPossessable() && SequenceInfo.GetControllingSequenceID() == MovieSceneSequenceID::Root
```

<a id="sym-909199"></a>

## UTakeRecorderActorSource::GetRecordToPossessable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3015 · function

```
bool UTakeRecorderActorSource::GetRecordToPossessable() const
```

AST · строки 3015–3030

```
3017 Если (TargetLevelSequence && !TargetLevelSequence->AllowsSpawnableObjects())
3019   Возвращает true
3024 Если (Target && Target->GetWorld() && Target->GetWorld()->WorldType == EWorldType::Editor && !AllowsSpawnableObjects())
3026   Возвращает true
3029 Возвращает ResolveRecordType() == ETakeRecorderActorRecordType::Possessable
```

<a id="sym-909200"></a>

## UTakeRecorderActorSource::SetIsTemporarySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3032 · function

```
void UTakeRecorderActorSource::SetIsTemporarySource(bool bValue)
```

Выполняет присваивание bIsTemporarySource из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3032–3035

```
3034 Записывает в bIsTemporarySource значение bValue
```

<a id="sym-909201"></a>

## UTakeRecorderActorSource::InitializeFactorySettingsObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3037 · function

```
void UTakeRecorderActorSource::InitializeFactorySettingsObject(TSubclassOf<UMovieSceneTrackRecorderSettings> InClass)
```

AST · строки 3037–3057

```
3039 Вызывает ensure(InClass)
3041 Объявляет — bool bHasExisting = false;
3042 Перебор — for (UObject* ExistingSetting : FactorySettings)
3044   Если (ExistingSetting->GetClass() == InClass)
3046     Записывает в bHasExisting значение true
3052 Если (!bHasExisting)
3054   Объявляет — UMovieSceneTrackRecorderSettings* NewSettingsObject = NewObject<UMovieSceneTrackRecorderSettings>(this, InClass, NAME_None, RF_Transactional);
3055   Вызывает FactorySettings.Add(NewSettingsObject)
```

<a id="sym-909202"></a>

## UTakeRecorderActorSource::GetSettingsObjectForFactory

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3059 · function

```
UMovieSceneTrackRecorderSettings * UTakeRecorderActorSource::GetSettingsObjectForFactory(TSubclassOf<UMovieSceneTrackRecorderSettings> InClass) const
```

AST · строки 3059–3071

```
3061 Перебор — for (UObject* ExistingSetting : FactorySettings)
3063   Если (ExistingSetting->GetClass() == InClass)
3065     Возвращает Cast<UMovieSceneTrackRecorderSettings>(ExistingSetting)
3070 Возвращает nullptr
```

<a id="sym-909203"></a>

## UTakeRecorderActorSource::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3073 · function

```
FString UTakeRecorderActorSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

AST · строки 3073–3097

```
3075 Ветка препроцессора — #if WITH_EDITOR
3076   Если (const UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
3078     Если (const UMovieSceneAnimationTrackRecorderEditorSettings* Settings = GetBestTrackRecorderEditorSettings())
3080       Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
3081       Записывает в Context->Actor значение Target.LoadSynchronous()
3082       Возвращает TakeMetaData->GenerateAssetPath(Settings->AnimationTrackName.ToString(), Context)
3087 Если (Target.IsValid())
3089   Ветка препроцессора — #if WITH_EDITOR
3090     Возвращает Target->GetActorLabel()
3091     Ветка препроцессора — #else // WITH_EDITOR
3092       Возвращает Target->GetName()
3096 Возвращает Super::GetSubsceneTrackName(InSequence)
```

<a id="sym-909204"></a>

## UTakeRecorderActorSource::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3099 · function

```
FString UTakeRecorderActorSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

AST · строки 3099–3123

```
3101 Ветка препроцессора — #if WITH_EDITOR
3102   Если (const UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
3104     Если (const UMovieSceneAnimationTrackRecorderEditorSettings* Settings = GetBestTrackRecorderEditorSettings())
3106       Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
3107       Записывает в Context->Actor значение Target.LoadSynchronous()
3108       Возвращает TakeMetaData->GenerateAssetPath(Settings->AnimationAssetName, Context)
3113 Если (Target.IsValid())
3115   Ветка препроцессора — #if WITH_EDITOR
3116     Возвращает Target->GetActorLabel()
3117     Ветка препроцессора — #else // WITH_EDITOR
3118       Возвращает Target->GetName()
3122 Возвращает Super::GetSubsceneAssetName(InSequence)
```

<a id="sym-909205"></a>

## UTakeRecorderActorSource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3125 · function

```
void UTakeRecorderActorSource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

Передаёт управление InFolder->AddChildObjectBinding с аргументами CachedObjectBindingGuid. Сам вызов записан как отдельная инструкция.

AST · строки 3125–3128

```
3127 Вызывает InFolder->AddChildObjectBinding(CachedObjectBindingGuid)
```

<a id="sym-909206"></a>

## UTakeRecorderActorSource::ShouldCreateFolderForContents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3130 · function

```
bool UTakeRecorderActorSource::ShouldCreateFolderForContents() const
```

AST · строки 3130–3134

```
3133 Возвращает !UE::TakesCore::FActorSequenceInformation(GetRootLevelSequence(), Target.Get()).IsControlledBySequence()
```

<a id="sym-909207"></a>

## UTakeRecorderActorSource::GetPropertyMapForComponentRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3136 · function

```
UActorRecorderPropertyMap * UTakeRecorderActorSource::GetPropertyMapForComponentRecursive(UActorComponent * InComponent,UActorRecorderPropertyMap * CurrentPropertyMap)
```

AST · строки 3136–3154

```
3138 Вызывает check(CurrentPropertyMap)
3139 Если (CurrentPropertyMap->RecordedObject.Get() == InComponent)
3141   Возвращает CurrentPropertyMap
3144 Перебор — for (UActorRecorderPropertyMap* Child : CurrentPropertyMap->Children)
3146   Объявляет — UActorRecorderPropertyMap* ChildMap = GetPropertyMapForComponentRecursive(InComponent, Child);
3147   Если (ChildMap)
3149     Возвращает ChildMap
3153 Возвращает nullptr
```

<a id="sym-909208"></a>

## UTakeRecorderActorSource::GetParentPropertyMapForComponent

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderActorSource.cpp, строка 3156 · function

```
UActorRecorderPropertyMap * UTakeRecorderActorSource::GetParentPropertyMapForComponent(UActorComponent * InComponent)
```

AST · строки 3156–3171

```
3158 Вызывает check(InComponent)
3160 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent))
3162   Объявляет — USceneComponent* AttachParent = SceneComponent->GetAttachParent();
3163   Если (AttachParent)
3165     Возвращает GetPropertyMapForComponentRecursive(AttachParent, RecordedProperties)
3170 Возвращает RecordedProperties
```

<a id="sym-909209"></a>

## UTakeRecorderCameraCutSource::UTakeRecorderCameraCutSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 28 · function

```
UTakeRecorderCameraCutSource::UTakeRecorderCameraCutSource(const FObjectInitializer & ObjInit)
```

AST · строки 28–32

```
29 Инициализирует — : Super(ObjInit)
31 Записывает в TrackTint значение FColor(160, 160, 160)
```

<a id="sym-909210"></a>

## UTakeRecorderCameraCutSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 34 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderCameraCutSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 34–40

```
36 Записывает в World значение TakeRecorderSourcesUtils::GetSourceWorld(InSequence)
37 Записывает в RootLevelSequence значение InRootSequence
39 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909211"></a>

## UTakeRecorderCameraCutSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 42 · function

```
void UTakeRecorderCameraCutSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

AST с фрагментами · строки 42–103

```
44 Объявляет — AActor* Target = nullptr;
45 Если (!World)
47   Завершает вызов без значения
50 Ветка препроцессора — #if WITH_EDITOR
51   Если (World->WorldType == EWorldType::Editor)
53     Если (GCurrentLevelEditingViewportClient)
55       Объявляет — UCameraComponent* CameraComponent = GCurrentLevelEditingViewportClient->GetCameraComponentForView();
56       Если (CameraComponent)
58         Записывает в Target значение CameraComponent->GetOwner()
62   Фрагмент с неоднозначным синтаксисом — else
65 Объявляет — APlayerController* PC = World->GetGameInstance() ? World->GetGameInstance()->GetFirstLocalPlayerController() : nullptr;
66 Объявляет — APlayerCameraManager* PlayerCameraManager = PC ? ToRawPtr(PC->PlayerCameraManager) : nullptr;
67 Если (PlayerCameraManager)
69   Записывает в Target значение PlayerCameraManager->ViewTarget.Target
73 Если (!Target)
75   Завершает вызов без значения
78 Если (!TakeRecorderSourcesUtils::IsActorBeingRecorded(this, Target))
80   Объявляет — UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(GetOuter());
82   Объявляет — UTakeRecorderActorSource* ActorSource = OwningSources->AddSource<UTakeRecorderActorSource>();
84   Вызывает ActorSource->SetSourceActor(Target)
88   Вызывает OwningSources->StartRecordingSource(TArray<UTakeRecorderSource*>({ ActorSource }), CurrentTime)
90   Вызывает NewActorSources.Add(ActorSource)
93 Объявляет — FGuid RecordedCameraGuid = TakeRecorderSourcesUtils::GetRecordedActorGuid(this, Target);
94 Объявляет — FMovieSceneSequenceID RecordedCameraSequenceID = TakeRecorderSourcesUtils::GetLevelSequenceID(this, Target, RootLevelSequence);
97 Если (CameraCutData.Num() && CameraCutData.Last().Guid == RecordedCameraGuid && CameraCutData.Last().SequenceID == RecordedCameraSequenceID)
99   Завершает вызов без значения
102 Вызывает CameraCutData.Add(FCameraCutData(RecordedCameraGuid, RecordedCameraSequenceID, CurrentTime))
```

<a id="sym-909212"></a>

## UTakeRecorderCameraCutSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 106 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderCameraCutSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 106–167

```
109 Если (!bCancelled && CameraCutData.Num())
111   Объявляет — UMovieSceneTrack* CameraCutTrack = InRootSequence->GetMovieScene()->GetCameraCutTrack();
112   Если (!CameraCutTrack)
114     Записывает в CameraCutTrack значение InRootSequence->GetMovieScene()->AddCameraCutTrack(UMovieSceneCameraCutTrack::StaticClass())
116   Иначе
118     Вызывает CameraCutTrack->RemoveAllAnimationData()
121   Объявляет — FFrameRate TickResolution = InRootSequence->GetMovieScene()->GetTickResolution();
123   Цикл — for (int32 CameraCutIndex = 0; CameraCutIndex < CameraCutData.Num(); ++CameraCutIndex)
125     Объявляет — FFrameNumber CameraCutTime = CameraCutData[CameraCutIndex].Time.ConvertTo(TickResolution).FloorToFrame();
126     Объявляет — TRange<FFrameNumber> Range;
128     Если (CameraCutIndex == 0)
130       Объявляет — FFrameNumber NextCameraCutTime = CameraCutIndex+1 < CameraCutData.Num() ? CameraCutData[CameraCutIndex+1].Time.ConvertTo(TickResolution).FloorToFrame() : InRootSequence->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue();
134       Записывает в Range значение TRange<FFrameNumber>(InRootSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue(), NextCameraCutTime)
136     Иначе
136       Если (CameraCutIndex == CameraCutData.Num()-1)
138         Записывает в Range значение TRange<FFrameNumber>(CameraCutTime, InRootSequence->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue())
140       Иначе
142         Объявляет — FFrameNumber NextCameraCutTime = CameraCutData[CameraCutIndex+1].Time.ConvertTo(TickResolution).FloorToFrame();
143         Записывает в Range значение TRange<FFrameNumber>(CameraCutTime, NextCameraCutTime)
146     Объявляет — UMovieSceneCameraCutSection* CameraCutSection = Cast<UMovieSceneCameraCutSection>(CameraCutTrack->CreateNewSection());
147     Объявляет — FMovieSceneObjectBindingID CameraCutBinding = UE::MovieScene::FRelativeObjectBindingID(CameraCutData[CameraCutIndex].Guid, CameraCutData[CameraCutIndex].SequenceID);
148     Вызывает CameraCutSection->SetCameraBindingID(CameraCutBinding)
149     Вызывает CameraCutSection->SetRange(Range)
150     Вызывает CameraCutTrack->AddSection(*CameraCutSection)
154 Объявляет — TArray<UTakeRecorderSource*> SourcesToRemove;
155 Перебор — for (auto NewActorSource : NewActorSources)
157   Если (NewActorSource.IsValid())
159     Вызывает SourcesToRemove.Add(NewActorSource.Get())
163 Записывает в World значение nullptr
164 Записывает в RootLevelSequence значение nullptr
166 Возвращает SourcesToRemove
```

<a id="sym-909213"></a>

## UTakeRecorderCameraCutSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 169 · function

```
FText UTakeRecorderCameraCutSource::GetDisplayTextImpl() const
```

Возвращает результат LOCTEXT с аргументами "Label", "Camera Cuts". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает LOCTEXT("Label", "Camera Cuts")
```

<a id="sym-909214"></a>

## UTakeRecorderCameraCutSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderCameraCutSource.cpp, строка 174 · function

```
FText UTakeRecorderCameraCutSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат GetDisplayTextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает GetDisplayTextImpl()
```

<a id="sym-909215"></a>

## UTakeRecorderLevelSequenceSource::UTakeRecorderLevelSequenceSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 12 · function

```
UTakeRecorderLevelSequenceSource::UTakeRecorderLevelSequenceSource(const FObjectInitializer & ObjInit)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjInit)
15 Записывает в TrackTint значение FColor(164, 74, 74)
```

<a id="sym-909216"></a>

## UTakeRecorderLevelSequenceSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 18 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderLevelSequenceSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 18–51

```
20 Объявляет — UWorld* World = TakesUtils::GetFirstPIEWorld();
21 Если (!World)
23   Возвращает TArray<UTakeRecorderSource*>()
26 Перебор — for (auto LevelSequence : LevelSequencesToTrigger)
28   Если (!LevelSequence)
30     Переходит к следующей итерации — continue;
34   Объявляет — ALevelSequenceActor* ActorToTrigger = World->SpawnActor<ALevelSequenceActor>();
35   Если (!ActorToTrigger)
37     Вызывает UE_LOGF(LogTakesCore, Display, "Unabled to spawn actor to trigger: (%ls)", *LevelSequence->GetPathName())
38     Переходит к следующей итерации — continue;
41   Объявляет — ULevelSequence* DupLevelSequence = CastChecked<ULevelSequence>(StaticDuplicateObject(LevelSequence, LevelSequence->GetOuter(), NAME_None, RF_AllFlags & ~RF_Transactional));
42   Вызывает ActorToTrigger->SetSequence(DupLevelSequence)
45   Вызывает ActorToTrigger->InitializePlayer()
47   Вызывает ActorsToTrigger.Add(ActorToTrigger)
50 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909217"></a>

## UTakeRecorderLevelSequenceSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 53 · function

```
void UTakeRecorderLevelSequenceSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 53–70

```
56 Перебор — for (auto ActorToTrigger : ActorsToTrigger)
58   Объявляет — ULevelSequencePlayer* SequencePlayer = ActorToTrigger->GetSequencePlayer();
59   Если (SequencePlayer)
61     Вызывает SequencePlayer->SetDisableCameraCuts(true)
62     Вызывает SequencePlayer->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(SequencePlayer->GetStartTime().Time, EUpdatePositionMethod::Jump))
63     Вызывает SequencePlayer->Play()
65   Иначе
67     Вызывает UE_LOGF(LogTakesCore, Display, "Level sequence (%ls) is not initialized for playback", *ActorToTrigger->GetPathName())
```

<a id="sym-909218"></a>

## UTakeRecorderLevelSequenceSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 72 · function

```
void UTakeRecorderLevelSequenceSource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 72–96

```
75 Перебор — for (auto Actor : ActorsToTrigger)
77   Если (!Actor.IsValid())
79     Переходит к следующей итерации — continue;
82   Объявляет — ALevelSequenceActor* ActorToTrigger = Actor.Get();
83   Объявляет — ULevelSequencePlayer* SequencePlayer = ActorToTrigger->GetSequencePlayer();
84   Если (SequencePlayer)
86     Вызывает SequencePlayer->SetDisableCameraCuts(false)
87     Вызывает SequencePlayer->Stop()
89   Если (ActorToTrigger->GetWorld())
91     Вызывает ActorToTrigger->GetWorld()->DestroyActor(ActorToTrigger)
95 Вызывает ActorsToTrigger.Empty()
```

<a id="sym-909219"></a>

## UTakeRecorderLevelSequenceSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 98 · function

```
FText UTakeRecorderLevelSequenceSource::GetDisplayTextImpl() const
```

AST · строки 98–125

```
100 Если (ActorsToTrigger.Num() == 1 && ActorsToTrigger[0].IsValid())
102   Ветка препроцессора — #if WITH_EDITOR
103     Возвращает FText::FromString(ActorsToTrigger[0].Get()->GetActorLabel())
104     Ветка препроцессора — #else // WITH_EDITOR
105       Возвращает FText::FromString(ActorsToTrigger[0].Get()->GetName())
109 Объявляет — uint32 NumValid = 0;
110 Перебор — for (auto LevelSequence : LevelSequencesToTrigger)
112   Если (!LevelSequence)
114     Переходит к следующей итерации — continue;
116   Операция — ++NumValid
119 Если (NumValid)
121   Возвращает FText::Format(FText::FromString("Level Sequences ({0})"), NumValid)
124 Возвращает NSLOCTEXT("UTakeRecorderLevelSequenceSource", "LevelSequenceLabel", "Level Sequence (None)")
```

<a id="sym-909220"></a>

## UTakeRecorderLevelSequenceSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 127 · function

```
FText UTakeRecorderLevelSequenceSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderLevelSequenceSource", "TakeRecorderDisplayName", "Level Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает NSLOCTEXT("UTakeRecorderLevelSequenceSource", "TakeRecorderDisplayName", "Level Sequence")
```

<a id="sym-909221"></a>

## UTakeRecorderLevelSequenceSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelSequenceSource.cpp, строка 132 · function

```
FText UTakeRecorderLevelSequenceSource::GetDescriptionTextImpl() const
```

AST · строки 132–162

```
134 Объявляет — uint32 NumQueued = 0;
135 Объявляет — uint32 NumPlaying = 0;
137 Перебор — for (auto LevelSequence : LevelSequencesToTrigger)
139   Если (!LevelSequence)
141     Переходит к следующей итерации — continue;
143   Операция — ++NumQueued
146 Перебор — for (auto Actor : ActorsToTrigger)
148   Если (!Actor.IsValid())
150     Переходит к следующей итерации — continue;
153   Объявляет — ALevelSequenceActor* ActorToTrigger = Actor.Get();
154   Объявляет — ULevelSequencePlayer* SequencePlayer = ActorToTrigger->GetSequencePlayer();
155   Если (SequencePlayer && SequencePlayer->IsPlaying())
157     Операция — ++NumPlaying
161 Возвращает FText::Format(FText::FromString("{0} Playing, {1} Queued"), NumPlaying, NumQueued)
```

<a id="sym-909222"></a>

## UTakeRecorderLevelVisibilitySourceSettings::UTakeRecorderLevelVisibilitySourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 21 · function

```
UTakeRecorderLevelVisibilitySourceSettings::UTakeRecorderLevelVisibilitySourceSettings(const FObjectInitializer & ObjInit)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjInit) , LevelVisibilityTrackName(NSLOCTEXT("UTakeRecorderLevelVisibilitySource", "DefaultLevelVisibilityTrackName", "Recorded Level Visibility"))
25 Записывает в TrackTint значение FColor(176, 117, 19)
```

<a id="sym-909223"></a>

## UTakeRecorderLevelVisibilitySourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 29 · function

```
void UTakeRecorderLevelVisibilitySourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 29–37

```
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Если (HasAnyFlags(RF_ClassDefaultObject))
35   Вызывает SaveConfig()
```

<a id="sym-909224"></a>

## UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 40 · function

```
FString UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

AST · строки 40–49

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
45     Возвращает FString::Printf(TEXT("Level Visibility_%s"), *TakeMetaData->GenerateAssetPath("{slate}"))
48 Возвращает TEXT("Level Visibility")
```

<a id="sym-909225"></a>

## UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 51 · function

```
FString UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

AST · строки 51–60

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
56     Возвращает FString::Printf(TEXT("Level Visibility_%s"), *TakeMetaData->GenerateAssetPath("{slate}_{take}"))
59 Возвращает TEXT("Level Visibility")
```

<a id="sym-909226"></a>

## UTakeRecorderLevelVisibilitySource::UTakeRecorderLevelVisibilitySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 62 · function

```
UTakeRecorderLevelVisibilitySource::UTakeRecorderLevelVisibilitySource(const FObjectInitializer & ObjInit)
```

AST · строки 62–64

```
63 Инициализирует — : Super(ObjInit)
64 Пустое тело функции.
```

<a id="sym-909227"></a>

## UTakeRecorderLevelVisibilitySource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 66 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderLevelVisibilitySource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST с фрагментами · строки 66–134

```
68 Объявляет — UWorld* World = TakeRecorderSourcesUtils::GetSourceWorld(InSequence);
70 Если (!World)
72   Возвращает TArray<UTakeRecorderSource*>()
75 Объявляет — TArray<FName> VisibleLevelNames;
76 Объявляет — TArray<FName> HiddenLevelNames;
78 Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
80   Если (LevelStreaming)
82     Объявляет — bool bVisible = LevelStreaming->IsLevelVisible();
84     Объявляет — FName ShortLevelName = FPackageName::GetShortFName(LevelStreaming->GetWorldAssetPackageFName());
86     Если (bVisible)
88       Вызывает VisibleLevelNames.Add(ShortLevelName)
90     Иначе
92       Вызывает HiddenLevelNames.Add(ShortLevelName)
97 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
98 Перебор — for (auto Track : MovieScene->GetTracks())
100   Если (Track->IsA(UMovieSceneLevelVisibilityTrack::StaticClass()) #if WITH_EDITOR && Track->GetDisplayName().EqualTo(LevelVisibilityTrackName) #endif // WITH_EDITOR )
106     Записывает в CachedLevelVisibilityTrack значение Cast<UMovieSceneLevelVisibilityTrack>(Track)
110 Если (!CachedLevelVisibilityTrack.IsValid())
112   Записывает в CachedLevelVisibilityTrack значение MovieScene->AddTrack<UMovieSceneLevelVisibilityTrack>()
113   Ветка препроцессора — #if WITH_EDITOR
114     Вызывает CachedLevelVisibilityTrack->SetDisplayName(LevelVisibilityTrackName)
118 Вызывает CachedLevelVisibilityTrack->RemoveAllAnimationData()
120 Объявляет — UMovieSceneLevelVisibilitySection* VisibleSection = NewObject<UMovieSceneLevelVisibilitySection>(CachedLevelVisibilityTrack.Get(), UMovieSceneLevelVisibilitySection::StaticClass());
121 Вызывает VisibleSection->SetVisibility(ELevelVisibility::Visible)
122 Вызывает VisibleSection->SetRowIndex(0)
123 Вызывает VisibleSection->SetLevelNames(VisibleLevelNames)
125 Объявляет — UMovieSceneLevelVisibilitySection* HiddenSection = NewObject<UMovieSceneLevelVisibilitySection>(CachedLevelVisibilityTrack.Get(), UMovieSceneLevelVisibilitySection::StaticClass());
126 Вызывает HiddenSection->SetVisibility(ELevelVisibility::Hidden)
127 Вызывает HiddenSection->SetRowIndex(1)
128 Вызывает HiddenSection->SetLevelNames(HiddenLevelNames)
130 Вызывает CachedLevelVisibilityTrack->AddSection(*VisibleSection)
131 Вызывает CachedLevelVisibilityTrack->AddSection(*HiddenSection)
133 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909228"></a>

## UTakeRecorderLevelVisibilitySource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 136 · function

```
void UTakeRecorderLevelVisibilitySource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 136–148

```
138 Если (CachedLevelVisibilityTrack.IsValid())
140   Объявляет — FFrameRate TickResolution = CachedLevelVisibilityTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
141   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
143   Перебор — for (UMovieSceneSection* Section : CachedLevelVisibilityTrack->GetAllSections())
145     Вызывает Section->ExpandToFrame(CurrentFrame)
```

<a id="sym-909229"></a>

## UTakeRecorderLevelVisibilitySource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 150 · function

```
void UTakeRecorderLevelVisibilitySource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

AST · строки 150–156

```
152 Если (CachedLevelVisibilityTrack.IsValid())
154   Вызывает InFolder->AddChildTrack(CachedLevelVisibilityTrack.Get())
```

<a id="sym-909230"></a>

## UTakeRecorderLevelVisibilitySource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 158 · function

```
FText UTakeRecorderLevelVisibilitySource::GetDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderLevelVisibilitySource", "Label", "Level Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает NSLOCTEXT("UTakeRecorderLevelVisibilitySource", "Label", "Level Visibility")
```

<a id="sym-909231"></a>

## UTakeRecorderLevelVisibilitySource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 163 · function

```
FText UTakeRecorderLevelVisibilitySource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderLevelVisibilitySource", "TakeRecorderDisplayName", "Level Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает NSLOCTEXT("UTakeRecorderLevelVisibilitySource", "TakeRecorderDisplayName", "Level Visibility")
```

<a id="sym-909232"></a>

## UTakeRecorderLevelVisibilitySource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderLevelVisibilitySource.cpp, строка 168 · function

```
bool UTakeRecorderLevelVisibilitySource::CanAddSource(UTakeRecorderSources * InSources) const
```

AST · строки 168–178

```
170 Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
172   Если (Source->IsA<UTakeRecorderLevelVisibilitySource>())
174     Возвращает false
177 Возвращает true
```

<a id="sym-909233"></a>

## UTakeRecorderMicrophoneAudioManager::UTakeRecorderMicrophoneAudioManager

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 17 · function

```
UTakeRecorderMicrophoneAudioManager::UTakeRecorderMicrophoneAudioManager(const FObjectInitializer & ObjInit)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjInit)
19 Пустое тело функции.
```

<a id="sym-909234"></a>

## UTakeRecorderMicrophoneAudioManager::CreateAudioRecorderObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 23 · function

```
TUniquePtr<IAudioCaptureEditor> UTakeRecorderMicrophoneAudioManager::CreateAudioRecorderObject()
```

AST · строки 23–27

```
25 Объявляет — IAudioCaptureEditorModule& Factory = FModuleManager::Get().LoadModuleChecked<IAudioCaptureEditorModule>("AudioCaptureEditor");
26 Возвращает Factory.CreateAudioRecorder()
```

<a id="sym-909235"></a>

## UTakeRecorderMicrophoneAudioManager::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 29 · function

```
void UTakeRecorderMicrophoneAudioManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 29–43

```
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Если (HasAnyFlags(RF_ClassDefaultObject))
35   Вызывает SaveConfig()
39 Вызывает GetOnNotifySourcesOfDeviceChange().Broadcast(GetDeviceChannelCount())
41 Вызывает GetOnAudioInputDeviceChanged().Broadcast()
42 Вызывает OnAudioInputDevicePropertyChanged.Broadcast(AudioInputDevice)
```

<a id="sym-909236"></a>

## UTakeRecorderMicrophoneAudioManager::GetAudioInputDevice

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 46 · function

```
FAudioInputDeviceProperty UTakeRecorderMicrophoneAudioManager::GetAudioInputDevice() const
```

AST · строки 46–49

```
48 Возвращает AudioInputDevice
```

<a id="sym-909237"></a>

## UTakeRecorderMicrophoneAudioManager::SetAudioInputDevice

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 51 · function

```
void UTakeRecorderMicrophoneAudioManager::SetAudioInputDevice(const FAudioInputDeviceProperty & InAudioInputDevice)
```

AST · строки 51–64

```
53 Записывает в AudioInputDevice значение InAudioInputDevice
55 Если (HasAnyFlags(RF_ClassDefaultObject))
57   Вызывает SaveConfig()
61 Вызывает GetOnNotifySourcesOfDeviceChange().Broadcast(GetDeviceChannelCount())
62 Вызывает GetOnAudioInputDeviceChanged().Broadcast()
63 Вызывает OnAudioInputDevicePropertyChanged.Broadcast(AudioInputDevice)
```

<a id="sym-909238"></a>

## UTakeRecorderMicrophoneAudioManager::EnumerateAudioDevices

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 66 · function

```
void UTakeRecorderMicrophoneAudioManager::EnumerateAudioDevices(bool InForceRefresh)
```

AST · строки 66–79

```
68 Ветка препроцессора — #if WITH_EDITOR
69   Если (!AudioRecorder.IsValid() || InForceRefresh)
71     Записывает в AudioRecorder значение CreateAudioRecorderObject()
75 Если (AudioInputDevice.DeviceInfoArray.Num() == 0 || InForceRefresh)
77   Вызывает BuildDeviceInfoArray()
```

<a id="sym-909239"></a>

## UTakeRecorderMicrophoneAudioManager::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 81 · function

```
void UTakeRecorderMicrophoneAudioManager::StartRecording(int32 InChannelCount)
```

AST с фрагментами · строки 81–117

```
83 Если (InChannelCount <= 0)
85   Вызывает UE_LOGF(LogTakesCore, Error, "Microphone Audio Source will not start. No active Mic Sources have been assigned audio device channels.")
86   Завершает вызов без значения
89 Если (!GIsEditor && !IsInAudioThread())
91   Вызывает UE_LOGF(LogTakesCore, Error, "Microphone Audio Source will not start. Running in game with audio thread. Audio thread is not supported with take recording set UseAudioThread=false in DefaultEngine.ini to record audio in -game.")
92   Завершает вызов без значения
95 Ветка препроцессора — #if WITH_EDITOR
96   Если (AudioRecorder.IsValid())
98     Если (AudioRecorder->IsReadyToRecord())
100       Вызывает UE_LOGF(LogTakesCore, Verbose, "Microphone Audio Source AudioRecorder Device: %ls", *(AudioInputDevice.DeviceId))
102       Объявляет — FTakeRecorderAudioSettings RecorderSettings;
103       Записывает в RecorderSettings.AudioCaptureDeviceId значение AudioInputDevice.DeviceId
104       Записывает в RecorderSettings.NumRecordChannels значение InChannelCount
105       Записывает в RecorderSettings.AudioInputBufferSize значение AudioInputDevice.AudioInputBufferSize
107       Вызывает AudioRecorder->Start(RecorderSettings)
110   Иначе
112     Вызывает UE_LOGF(LogTakesCore, Error, "Microphone Audio Source could not start. Please check that the AudioCapture plugin is enabled")
114   Ветка препроцессора — #else // WITH_EDITOR
115     Вызывает UE_LOG(LogTakesCore, Warning, TEXT("Microphone Audio Source is not currently supported in Cooked/Runtime builds. No microphone audio will be recorded."))
```

<a id="sym-909240"></a>

## UTakeRecorderMicrophoneAudioManager::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 119 · function

```
void UTakeRecorderMicrophoneAudioManager::StopRecording()
```

AST · строки 119–127

```
121 Ветка препроцессора — #if WITH_EDITOR
122   Если (AudioRecorder.IsValid() && AudioRecorder->IsRecording())
124     Вызывает AudioRecorder->Stop()
```

<a id="sym-909241"></a>

## UTakeRecorderMicrophoneAudioManager::GetRecordedSoundWave

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 130 · function

```
TObjectPtr<USoundWave> UTakeRecorderMicrophoneAudioManager::GetRecordedSoundWave(const FTakeRecorderAudioSourceSettings & InSourceSettings)
```

AST · строки 130–138

```
132 Если (AudioRecorder.IsValid() && AudioRecorder->IsStopped())
134   Возвращает AudioRecorder->GetRecordedSoundWave(InSourceSettings)
137 Возвращает nullptr
```

<a id="sym-909242"></a>

## UTakeRecorderMicrophoneAudioManager::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 141 · function

```
void UTakeRecorderMicrophoneAudioManager::FinalizeRecording()
```

AST · строки 141–155

```
143 Ветка препроцессора — #if WITH_EDITOR
144   Если (AudioRecorder.IsValid() && !AudioRecorder->IsReadyToRecord())
146     Вызывает AudioRecorder.Reset()
149   Если (!AudioRecorder.IsValid())
151     Записывает в AudioRecorder значение CreateAudioRecorderObject()
152     Вызывает check(AudioRecorder.IsValid())
```

<a id="sym-909243"></a>

## UTakeRecorderMicrophoneAudioManager::GetDeviceChannelCount

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 157 · function

```
int32 UTakeRecorderMicrophoneAudioManager::GetDeviceChannelCount()
```

AST · строки 157–171

```
159 Если (!AudioInputDevice.DeviceId.IsEmpty())
161   Перебор — for (const FAudioInputDeviceInfoProperty& DeviceInfo : AudioInputDevice.DeviceInfoArray)
163     Если (DeviceInfo.DeviceId == AudioInputDevice.DeviceId)
165       Возвращает DeviceInfo.InputChannels
170 Возвращает 0
```

<a id="sym-909244"></a>

## UTakeRecorderMicrophoneAudioManager::IsAudioDeviceAvailable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 173 · function

```
bool UTakeRecorderMicrophoneAudioManager::IsAudioDeviceAvailable(const FString & InDeviceId)
```

AST · строки 173–187

```
175 Если (!InDeviceId.IsEmpty())
177   Перебор — for (const FAudioInputDeviceInfoProperty& DeviceInfo : AudioInputDevice.DeviceInfoArray)
179     Если (DeviceInfo.DeviceId == InDeviceId)
181       Возвращает true
186 Возвращает false
```

<a id="sym-909245"></a>

## UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 189 · function

```
void UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray()
```

AST · строки 189–280

```
191 Вызывает AudioInputDevice.DeviceInfoArray.Empty()
193 Объявляет — FString DefaultDeviceId;
194 Объявляет — FString DefaultDeviceName;
196 Ветка препроцессора — #if WITH_EDITOR
197   Объявляет — FTakeRecorderAudioDeviceInfo DefaultDeviceInfo;
198   Объявляет — const bool bFoundDefaultDevice = AudioRecorder->GetCaptureDeviceInfo(DefaultDeviceInfo);
199   Записывает в DefaultDeviceId значение DefaultDeviceInfo.DeviceId
200   Записывает в DefaultDeviceName значение DefaultDeviceInfo.DeviceName
201   Ветка препроцессора — #else // WITH_EDITOR
202     Объявляет — const bool bFoundDefaultDevice = false;
205 Ветка препроцессора — #if WITH_EDITOR
206   Объявляет — TArray<FTakeRecorderAudioDeviceInfo> CaptureDevicesAvailable;
207   Вызывает AudioRecorder->GetCaptureDevicesAvailable(CaptureDevicesAvailable)
208   Перебор — for (const FTakeRecorderAudioDeviceInfo& DeviceInfo : CaptureDevicesAvailable)
210     Объявляет — const bool bIsDefaultDevice = bFoundDefaultDevice && (DeviceInfo.DeviceId == DefaultDeviceId);
211     Вызывает AudioInputDevice.DeviceInfoArray.Add(FAudioInputDeviceInfoProperty(DeviceInfo.DeviceName, DeviceInfo.DeviceId, DeviceInfo.InputChannels, DeviceInfo.PreferredSampleRate, bIsDefaultDevice))
217 Вызывает Algo::Sort(AudioInputDevice.DeviceInfoArray, [](const FAudioInputDeviceInfoProperty& Left, const FAudioInputDeviceInfoProperty& Right) -> bool { auto StrToNum = [](const FString& InString, int32& InIndex) -> int32 { const int32 StrLen = InString.Len(); int32 Value = InString[InIndex] - '0'; while ((InIndex + 1) < StrLen && FChar::IsDigit(InString[InIndex + 1])) { Value = (Value * 10) + (InString[++InIndex] - '0'); } return Value; }; const FString& LeftString = Left.DeviceName; const FString& RightString = Right.DeviceName; const int32 LeftLen = LeftString.Len(); const int32 RightLen = RightString.Len(); int32 LeftIndex = 0; int32 RightIndex = 0; while (LeftIndex < LeftLen && RightIndex < RightLen) { FString::ElementType LeftChar = LeftString[LeftIndex]; FString::ElementType RightChar = RightString[RightIndex]; if (FChar::IsDigit(LeftChar) && FChar::IsDigit(RightChar)) { int32 LeftValue = StrToNum(LeftString, LeftIndex); int32 RightValue = StrToNum(RightString, RightIndex); if (LeftValue != RightValue) { return LeftValue < RightValue; } } else if (LeftChar != RightChar) { return LeftChar < RightChar; } ++LeftIndex; ++RightIndex; } return LeftLen < RightLen; })
266 Если (bFoundDefaultDevice)
268   Если (AudioInputDevice.DeviceId.IsEmpty())
271     Записывает в AudioInputDevice.DeviceId значение DefaultDeviceId
273   Иначе
273     Если (!IsAudioDeviceAvailable(AudioInputDevice.DeviceId))
276       Записывает в AudioInputDevice.DeviceId значение DefaultDeviceId
277       Вызывает UE_LOGF(LogTakesCore, Error, "Previously saved audio input device unavailable. Falling back to default device \"%ls\"", *DefaultDeviceName)
```

<a id="sym-909246"></a>

## UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray::__anon3575ad7f0102

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 219 · function

```
bool UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray::__anon3575ad7f0102(const FAudioInputDeviceInfoProperty& Left, const FAudioInputDeviceInfoProperty& Right)
```

Лямбда AST · строки 219–264

```
218 Захват лямбды — []
220 Объявляет — auto StrToNum = [](const FString& InString, int32& InIndex) -> int32 { const int32 StrLen = InString.Len(); int32 Value = InString[InIndex] - '0'; while ((InIndex + 1) < StrLen && FChar::IsDigit(InString[InIndex + 1])) { Value = (Value * 10) + (InString[++InIndex] - '0'); } return Value; };
233 Объявляет — const FString& LeftString = Left.DeviceName;
234 Объявляет — const FString& RightString = Right.DeviceName;
235 Объявляет — const int32 LeftLen = LeftString.Len();
236 Объявляет — const int32 RightLen = RightString.Len();
237 Объявляет — int32 LeftIndex = 0;
238 Объявляет — int32 RightIndex = 0;
240 Цикл с условием — while (LeftIndex < LeftLen && RightIndex < RightLen)
242   Объявляет — FString::ElementType LeftChar = LeftString[LeftIndex];
243   Объявляет — FString::ElementType RightChar = RightString[RightIndex];
244   Если (FChar::IsDigit(LeftChar) && FChar::IsDigit(RightChar))
246     Объявляет — int32 LeftValue = StrToNum(LeftString, LeftIndex);
247     Объявляет — int32 RightValue = StrToNum(RightString, RightIndex);
249     Если (LeftValue != RightValue)
251       Возвращает LeftValue < RightValue
254   Иначе
254     Если (LeftChar != RightChar)
256       Возвращает LeftChar < RightChar
259   Операция — ++LeftIndex
260   Операция — ++RightIndex
263 Возвращает LeftLen < RightLen
```

<a id="sym-909247"></a>

## UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray::__anon3575ad7f0102::__anon3575ad7f0202

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioManager.cpp, строка 221 · function

```
int32 UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray::__anon3575ad7f0102::__anon3575ad7f0202(const FString& InString, int32& InIndex)
```

Лямбда AST · строки 221–231

```
220 Захват лямбды — []
222 Объявляет — const int32 StrLen = InString.Len();
223 Объявляет — int32 Value = InString[InIndex] - '0';
225 Цикл с условием — while ((InIndex + 1) < StrLen && FChar::IsDigit(InString[InIndex + 1]))
227   Записывает в Value значение (Value * 10) + (InString[++InIndex] - '0')
230 Возвращает Value
```

<a id="sym-909248"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::UTakeRecorderMicrophoneAudioSourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 33 · function

```
UTakeRecorderMicrophoneAudioSourceSettings::UTakeRecorderMicrophoneAudioSourceSettings(const FObjectInitializer & ObjInit)
```

AST · строки 33–42

```
34 Инициализирует — : Super(ObjInit) , AudioSourceName(NSLOCTEXT("UTakeRecorderMicrophoneAudioSource", "Label", "Microphone Audio")) , AudioTrackName(NSLOCTEXT("UTakeRecorderMicrophoneAudioSource", "DefaultAudioTrackName", "Recorded Audio")) , AudioAssetName(TEXT("Audio_{takeName}_Channel_{channel}")) , AudioSubDirectory(TEXT("Audio"))
40 Записывает в TrackTint значение FColor(75, 67, 148)
41 Записывает в AudioSourceName значение FText::Format(FText::FromString(TEXT("{0} {1}")), AudioSourceName, FText::FromString(TEXT("{channel}")))
```

<a id="sym-909249"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 45 · function

```
void UTakeRecorderMicrophoneAudioSourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–53

```
47 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
49 Если (HasAnyFlags(RF_ClassDefaultObject))
51   Вызывает SaveConfig()
```

<a id="sym-909250"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 56 · function

```
FString UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

AST · строки 56–68

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
63     Объявляет — const FString SubSceneTrackName = FString::Printf(TEXT("%s_%s"), *AudioTrackName.ToString(), *TakeMetaData->GenerateAssetPath("{slate}"));
64     Возвращает *TakeMetaData->GenerateAssetPath(SubSceneTrackName)
67 Возвращает TEXT("MicrophoneAudio")
```

<a id="sym-909251"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 70 · function

```
FString UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

AST · строки 70–79

```
72 Ветка препроцессора — #if WITH_EDITOR
73   Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
75     Возвращает TakeMetaData->GenerateAssetPath(AudioAssetName)
78 Возвращает TEXT("MicrophoneAudio")
```

<a id="sym-909252"></a>

## UTakeRecorderMicrophoneAudioSource::UTakeRecorderMicrophoneAudioSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 81 · function

```
UTakeRecorderMicrophoneAudioSource::UTakeRecorderMicrophoneAudioSource(const FObjectInitializer & ObjInit)
```

AST · строки 81–86

```
82 Инициализирует — : Super(ObjInit) , AudioGain(0.0f) , bReplaceRecordedAudio(true)
85 Пустое тело функции.
```

<a id="sym-909253"></a>

## UTakeRecorderMicrophoneAudioSource::DoAudioSetup

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 88 · function

```
void UTakeRecorderMicrophoneAudioSource::DoAudioSetup()
```

AST · строки 88–116

```
90 Объявляет — UTakeRecorderMicrophoneAudioManager* AudioInputManager = GetAudioInputManager();
91 Если (!bHaveDoneAudioSetup && AudioInputManager != nullptr)
93   Вызывает AudioInputManager->EnumerateAudioDevices(true)
95   Объявляет — TUniquePtr<TArray<bool>> ChannelsInUse = GetChannelsInUse(AudioInputManager->GetDeviceChannelCount());
96   Объявляет — int32 AvailableChannelNumber = INDEX_NONE;
98   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelsInUse->Num(); ++ChannelIndex)
100     Если (!(*ChannelsInUse)[ChannelIndex])
102       Записывает в AvailableChannelNumber значение ChannelIndex + 1
103       Выходит из ближайшего цикла или switch — break;
107   Если (AvailableChannelNumber != INDEX_NONE)
109     Вызывает SetCurrentInputChannel(AvailableChannelNumber)
112   Вызывает AudioInputManager->GetOnNotifySourcesOfDeviceChange().AddUObject(this, &UTakeRecorderMicrophoneAudioSource::OnNotifySourcesOfDeviceChange)
114   Записывает в bHaveDoneAudioSetup значение true
```

<a id="sym-909254"></a>

## UTakeRecorderMicrophoneAudioSource::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 118 · function

```
void UTakeRecorderMicrophoneAudioSource::Initialize()
```

Передаёт управление DoAudioSetup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает DoAudioSetup()
```

<a id="sym-909255"></a>

## UTakeRecorderMicrophoneAudioSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 124 · function

```
void UTakeRecorderMicrophoneAudioSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 124–128

```
126 Вызывает DoAudioSetup()
127 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-909256"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioInputManager

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 131 · function

```
UTakeRecorderMicrophoneAudioManager * UTakeRecorderMicrophoneAudioSource::GetAudioInputManager()
```

AST · строки 131–134

```
133 Возвращает GetMutableDefault<UTakeRecorderMicrophoneAudioManager>()
```

<a id="sym-909257"></a>

## UTakeRecorderMicrophoneAudioSource::OnNotifySourcesOfDeviceChange

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 136 · function

```
void UTakeRecorderMicrophoneAudioSource::OnNotifySourcesOfDeviceChange(int32 InChannelCount)
```

Передаёт управление SetAudioDeviceChannelCount с аргументами InChannelCount. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает SetAudioDeviceChannelCount(InChannelCount)
```

<a id="sym-909258"></a>

## UTakeRecorderMicrophoneAudioSource::GetChannelsInUse

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 141 · function

```
TUniquePtr<TArray<bool>> UTakeRecorderMicrophoneAudioSource::GetChannelsInUse(const int32 InDeviceChannelCount)
```

AST · строки 141–163

```
143 Объявляет — TUniquePtr<TArray<bool>> ChannelsInUse = MakeUnique<TArray<bool>>();
144 Вызывает ChannelsInUse->Init(false, InDeviceChannelCount)
146 Если (UTakeRecorderSources* SourcesList = GetTypedOuter<UTakeRecorderSources>())
148   Перебор — for (UTakeRecorderSource* Source : SourcesList->GetSources())
150     Если (UTakeRecorderMicrophoneAudioSource* MicSource = Cast<UTakeRecorderMicrophoneAudioSource>(Source))
152       Объявляет — int32 MicSourceChannelNumber = MicSource->AudioChannel.AudioInputDeviceChannel;
153       Объявляет — int32 ChannelIndex = MicSourceChannelNumber - 1;
154       Если (ChannelIndex >= 0 && ChannelIndex < InDeviceChannelCount)
156         Записывает в (*ChannelsInUse)[ChannelIndex] значение true
162 Возвращает ChannelsInUse
```

<a id="sym-909259"></a>

## UTakeRecorderMicrophoneAudioSource::SetAudioDeviceChannelCount

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 165 · function

```
void UTakeRecorderMicrophoneAudioSource::SetAudioDeviceChannelCount(int32 InChannelCount)
```

AST · строки 165–174

```
167 Если (ensure(InChannelCount >= 0))
169   Если (AudioChannel.AudioInputDeviceChannel > InChannelCount)
171     Записывает в AudioChannel.AudioInputDeviceChannel значение 0
```

<a id="sym-909260"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 176 · function

```
FString UTakeRecorderMicrophoneAudioSource::GetAudioTrackName(ULevelSequence * InSequence) const
```

AST · строки 176–185

```
178 Объявляет — FString EvaluatedAudioTrackName;
179 Если (TryEvaluateTokenString(AudioTrackName.ToString(), InSequence, EvaluatedAudioTrackName))
181   Возвращает EvaluatedAudioTrackName
184 Возвращает TEXT("MicrophoneAudio")
```

<a id="sym-909261"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 187 · function

```
FString UTakeRecorderMicrophoneAudioSource::GetAudioAssetName(ULevelSequence * InSequence) const
```

AST · строки 187–199

```
192 Объявляет — FString EvaluatedAudioAssetName;
193 Если (TryEvaluateTokenString(AudioAssetName, InSequence, EvaluatedAudioAssetName))
195   Возвращает TakesUtils::SanitizePackageName(EvaluatedAudioAssetName)
198 Возвращает TEXT("MicrophoneAudio")
```

<a id="sym-909262"></a>

## UTakeRecorderMicrophoneAudioSource::GetUniqueAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 201 · function

```
FString UTakeRecorderMicrophoneAudioSource::GetUniqueAudioAssetName(ULevelSequence * InSequence) const
```

AST · строки 201–211

```
203 Объявляет — FString TempStr = GetAudioAssetName(InSequence);
205 Если (UTakeRecorderSources* SourcesList = GetTypedOuter<UTakeRecorderSources>())
207   Записывает в TempStr значение CreateUniqueAudioAssetName(InSequence, SourcesList, TempStr, AudioChannel.AudioInputDeviceChannel)
210 Возвращает TempStr
```

<a id="sym-909263"></a>

## UTakeRecorderMicrophoneAudioSource::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 213 · function

```
FString UTakeRecorderMicrophoneAudioSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

Возвращает результат GetAudioTrackName с аргументами InSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает GetAudioTrackName(InSequence)
```

<a id="sym-909264"></a>

## UTakeRecorderMicrophoneAudioSource::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 218 · function

```
FString UTakeRecorderMicrophoneAudioSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

Возвращает результат GetUniqueAudioAssetName с аргументами InSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает GetUniqueAudioAssetName(InSequence)
```

<a id="sym-909265"></a>

## MakeNewAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 223 · function

```
FString MakeNewAssetName(const FString & BaseAssetPath,const FString & BaseAssetName)
```

AST · строки 223–247

```
225 Объявляет — const FString Dot(TEXT("."));
226 Объявляет — FString AssetPath = BaseAssetPath;
227 Объявляет — FString AssetName = BaseAssetName;
229 Обновляет AssetPath операцией /= с AssetName
230 Обновляет AssetPath операцией += с Dot + AssetName
232 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
233 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(AssetPath));
236 Объявляет — int32 ExtensionIndex = 0;
237 Цикл с условием — while (AssetData.IsValid())
239   Записывает в AssetName значение FString::Printf(TEXT("%s_%d"), *BaseAssetName, ExtensionIndex)
240   Записывает в AssetPath значение (BaseAssetPath / AssetName) + Dot + AssetName
241   Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(AssetPath))
243   Операция — ExtensionIndex++
246 Возвращает AssetName
```

<a id="sym-909266"></a>

## UTakeRecorderMicrophoneAudioSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 249 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderMicrophoneAudioSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 249–323

```
251 Если (AudioChannel.AudioInputDeviceChannel > 0)
253   Объявляет — FString TrackName = GetAudioTrackName(InSequence);
254   Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
258   Ветка препроцессора — #if WITH_EDITOR
259     Перебор — for (auto Track : ReverseIterate(MovieScene->GetTracks()))
261       Если (Track->IsA(UMovieSceneAudioTrack::StaticClass()) && Track->GetDisplayName().EqualTo(FText::FromString(TrackName)))
263         Объявляет — UMovieSceneAudioTrack* AudioTrack = Cast<UMovieSceneAudioTrack>(Track);
264         Если (!IsTrackAssociatedWithAnySource(AudioTrack))
266           Записывает в CachedAudioTrack значение AudioTrack
267           Выходит из ближайшего цикла или switch — break;
273   Если (!CachedAudioTrack.IsValid())
275     Записывает в CachedAudioTrack значение MovieScene->AddTrack<UMovieSceneAudioTrack>()
276     Ветка препроцессора — #if WITH_EDITOR
277       Вызывает CachedAudioTrack->SetDisplayName(FText::FromString(TrackName))
281   Если (bReplaceRecordedAudio)
283     Вызывает CachedAudioTrack->RemoveAllAnimationData()
286   Объявляет — FString PathToRecordTo = FPackageName::GetLongPackagePath(InSequence->GetOutermost()->GetPathName());
287   Объявляет — FString BaseName;
288   Объявляет — UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>();
293   Если (Sources && Sources->GetSettings().bRecordSourcesIntoSubSequences)
295     Записывает в BaseName значение InSequence->GetName()
297   Иначе
299     Записывает в BaseName значение GetUniqueAudioAssetName(InSequence)
302   Записывает в AudioDirectory.Path значение PathToRecordTo
303   Если (AudioSubDirectory.Len())
305     Объявляет — FString TempStr = AudioSubDirectory;
306     Если (TryEvaluateTokenString(TempStr, InSequence, TempStr))
308       Записывает в TempStr значение TakesUtils::SanitizePackageName(TempStr)
310     Обновляет AudioDirectory.Path операцией /= с TempStr
313   Записывает в AssetFileName значение MakeNewAssetName(AudioDirectory.Path, BaseName)
316   Объявляет — UMovieSceneAudioSection* NewAudioSection = NewObject<UMovieSceneAudioSection>(CachedAudioTrack.Get(), UMovieSceneAudioSection::StaticClass());
317   Вызывает NewAudioSection->SetRowIndex(0)
318   Вызывает NewAudioSection->SetLooping(false)
319   Вызывает CachedAudioTrack->AddSection(*NewAudioSection)
322 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909267"></a>

## UTakeRecorderMicrophoneAudioSource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 325 · function

```
void UTakeRecorderMicrophoneAudioSource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

AST · строки 325–331

```
327 Если (CachedAudioTrack.IsValid())
329   Вызывает InFolder->AddChildTrack(CachedAudioTrack.Get())
```

<a id="sym-909268"></a>

## UTakeRecorderMicrophoneAudioSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 334 · function

```
void UTakeRecorderMicrophoneAudioSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 334–365

```
336 Вызывает Super::StartRecording(InSectionStartTimecode, InSectionFirstFrame, InSequence)
338 Записывает в StartTimecode значение InSectionStartTimecode
340 Если (CachedAudioTrack.IsValid())
342   Объявляет — const TArray<UMovieSceneSection*>& AudioSections = CachedAudioTrack->GetAudioSections();
343   Если (AudioSections.Num() > 0)
345     Вызывает AudioSections[0]->SetRange(TRange<FFrameNumber>(InSectionFirstFrame, InSectionFirstFrame))
348   Объявляет — UTakeRecorderMicrophoneAudioManager* AudioInputManager = GetAudioInputManager();
349   Если (AudioInputManager != nullptr)
351     Объявляет — int32 LastChannelInUse = INDEX_NONE;
352     Объявляет — TUniquePtr<TArray<bool>> ChannelsInUse = GetChannelsInUse(AudioInputManager->GetDeviceChannelCount());
354     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelsInUse->Num(); ++ChannelIndex)
356       Если ((*ChannelsInUse)[ChannelIndex])
358         Записывает в LastChannelInUse значение FMath::Max(LastChannelInUse, ChannelIndex + 1)
362     Вызывает AudioInputManager->StartRecording(LastChannelInUse)
```

<a id="sym-909269"></a>

## UTakeRecorderMicrophoneAudioSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 367 · function

```
void UTakeRecorderMicrophoneAudioSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 367–384

```
369 Если (CachedAudioTrack.IsValid())
371   Объявляет — FFrameRate TickResolution = CachedAudioTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
372   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
374   Перебор — for (UMovieSceneSection* Section : CachedAudioTrack->GetAllSections())
376     Если (Section)
380       Вызывает Section->SetRange(TRange<FFrameNumber>::Hull(Section->GetRange(), TRange<FFrameNumber>::Inclusive(CurrentFrame, CurrentFrame)))
```

<a id="sym-909270"></a>

## UTakeRecorderMicrophoneAudioSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 386 · function

```
void UTakeRecorderMicrophoneAudioSource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 386–395

```
388 Вызывает Super::StopRecording(InSequence)
390 Объявляет — UTakeRecorderMicrophoneAudioManager* AudioInputManager = GetAudioInputManager();
391 Если (AudioInputManager != nullptr)
393   Вызывает AudioInputManager->StopRecording()
```

<a id="sym-909271"></a>

## UTakeRecorderMicrophoneAudioSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 397 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderMicrophoneAudioSource::PostRecording(ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 397–473

```
399 Объявляет — FTakeRecorderProjectParameters ProjectParameters = GetDefault<UTakeRecorderProjectSettings>()->Settings;
400 Если (ProjectParameters.bRecordTimecode)
402   Вызывает ProcessRecordedTimes(InSequence)
405 Вызывает GetRecordedSoundWave(InSequence)
407 Если (!RecordedSoundWave.IsValid())
409   Возвращает TArray<UTakeRecorderSource*>()
412 Объявляет — TArray<UObject*> AssetsToCleanUp;
413 Если (bCancelled)
415   Если (USoundWave* SoundWave = RecordedSoundWave.Get())
417     Вызывает AssetsToCleanUp.Add(SoundWave)
420 Иначе
422   Если (USoundWave* SoundWave = RecordedSoundWave.Get())
424     Вызывает SoundWave->MarkPackageDirty()
426     Вызывает FAssetRegistryModule::AssetCreated(SoundWave)
429   Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
430   Объявляет — UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>();
432   Если (ensure(CachedAudioTrack.IsValid()) && ensure(Sources != nullptr))
434     Если (USoundWave* SoundWave = RecordedSoundWave.Get())
436       Объявляет — const TArray<UMovieSceneSection*>& AudioSections = CachedAudioTrack->GetAudioSections();
437       Если (AudioSections.Num() > 0)
439         Объявляет — UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(AudioSections[0]);
440         Вызывает AudioSection->SetSound(SoundWave)
441         Записывает в AudioSection->TimecodeSource значение StartTimecode
444       Ветка препроцессора — #if WITH_EDITOR
445         Объявляет — const bool bEditorNotAvailable = GEditor == nullptr;
446         Ветка препроцессора — #else // WITH_EDITOR
447           Объявляет — const bool bEditorNotAvailable = true;
450       Если ((Sources->GetSettings().bSaveRecordedAssets) || bEditorNotAvailable)
452         Объявляет — const bool bIsPossessable = TakesUtils::IsSourcePossessable(this);
453         Вызывает TakesUtils::SaveAsset(SoundWave, bIsPossessable)
460 Вызывает CachedAudioTrack.Reset()
463 Вызывает RecordedSoundWave.Reset()
465 Ветка препроцессора — #if WITH_EDITOR
466   Если (GEditor && AssetsToCleanUp.Num() > 0)
468     Вызывает ObjectTools::ForceDeleteObjects(AssetsToCleanUp, false)
472 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909272"></a>

## UTakeRecorderMicrophoneAudioSource::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 475 · function

```
void UTakeRecorderMicrophoneAudioSource::FinalizeRecording()
```

AST · строки 475–482

```
477 Объявляет — UTakeRecorderMicrophoneAudioManager* AudioInputManager = GetAudioInputManager();
478 Если (AudioInputManager != nullptr)
480   Вызывает AudioInputManager->FinalizeRecording()
```

<a id="sym-909273"></a>

## UTakeRecorderMicrophoneAudioSource::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 484 · function

```
void UTakeRecorderMicrophoneAudioSource::ProcessRecordedTimes(ULevelSequence * InSequence)
```

AST · строки 484–503

```
486 Если (ensure(CachedAudioTrack.IsValid()))
488   Объявляет — const TArray<TPair<FQualifiedFrameTime, FQualifiedFrameTime>>& RecordedTimes = UTakeRecorderSources::RecordedTimes;
489   Объявляет — const TArray<UMovieSceneSection*>& AudioSections = CachedAudioTrack->GetAudioSections();
491   Объявляет — TRange<FFrameNumber> FrameRange = AudioSections[0]->GetRange();
493   Перебор — for (const TPair<FQualifiedFrameTime, FQualifiedFrameTime>& RecordedTimePair : RecordedTimes)
495     Объявляет — FFrameNumber FrameNumber = RecordedTimePair.Key.Time.FrameNumber;
496     Если (FrameRange.Contains(FrameNumber))
498       Записывает в StartTimecode значение RecordedTimePair.Value.ToTimecode()
499       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-909274"></a>

## UTakeRecorderMicrophoneAudioSource::GetRecordedSoundWave

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 505 · function

```
void UTakeRecorderMicrophoneAudioSource::GetRecordedSoundWave(ULevelSequence * InSequence)
```

AST · строки 505–535

```
507 Объявляет — UTakeRecorderMicrophoneAudioManager* AudioInputManager = GetAudioInputManager();
508 Если (AudioChannel.AudioInputDeviceChannel > 0 && AudioInputManager != nullptr)
510   Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
511   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
513   Ветка препроцессора — #if WITH_EDITOR
514     Объявляет — FTakeRecorderAudioSourceSettings AudioSettings;
515     Записывает в AudioSettings.Directory значение AudioDirectory
516     Записывает в AudioSettings.AssetName значение AssetFileName
517     Записывает в AudioSettings.GainDb значение AudioGain
518     Записывает в AudioSettings.InputChannelNumber значение AudioChannel.AudioInputDeviceChannel
519     Записывает в AudioSettings.StartTimecode значение StartTimecode
520     Записывает в AudioSettings.VideoFrameRate значение DisplayRate
522     Объявляет — TObjectPtr<USoundWave> SoundWave = AudioInputManager->GetRecordedSoundWave(AudioSettings);
523     Если (SoundWave != nullptr)
525       Объявляет — FSoundWaveTimecodeInfo TimecodeInfo;
526       Объявляет — FSoundTimecodeOffset TimecodeOffset;
528       Записывает в TimecodeOffset.NumOfSecondsSinceMidnight значение StartTimecode.ToTimespan(DisplayRate).GetTotalSeconds()
529       Вызывает SoundWave->SetTimecodeOffset(TimecodeOffset)
531       Записывает в RecordedSoundWave значение SoundWave
```

<a id="sym-909275"></a>

## UTakeRecorderMicrophoneAudioSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 537 · function

```
FText UTakeRecorderMicrophoneAudioSource::GetDisplayTextImpl() const
```

AST · строки 537–545

```
541 Объявляет — FFormatNamedArguments FormatArgs;
542 Вызывает FormatArgs.Add(TEXT("channel"), FText::FromString(FString::FromInt(AudioChannel.AudioInputDeviceChannel)))
544 Возвращает FText::Format(AudioSourceName, FormatArgs)
```

<a id="sym-909276"></a>

## UTakeRecorderMicrophoneAudioSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 547 · function

```
FText UTakeRecorderMicrophoneAudioSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderMicrophoneAudioSource", "TakeRecorderDisplayName", "Microphone Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает NSLOCTEXT("UTakeRecorderMicrophoneAudioSource", "TakeRecorderDisplayName", "Microphone Audio")
```

<a id="sym-909277"></a>

## UTakeRecorderMicrophoneAudioSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 552 · function

```
bool UTakeRecorderMicrophoneAudioSource::CanAddSource(UTakeRecorderSources * InSources) const
```

AST · строки 552–563

```
554 Объявляет — int32 MicrophoneSourceCount = 0;
555 Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
557   Если (Source->IsA<UTakeRecorderMicrophoneAudioSource>())
559     Операция — ++MicrophoneSourceCount
562 Возвращает MicrophoneSourceCount < FAudioInputDeviceProperty::MaxInputChannelCount
```

<a id="sym-909278"></a>

## UTakeRecorderMicrophoneAudioSource::SetCurrentInputChannel

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 565 · function

```
void UTakeRecorderMicrophoneAudioSource::SetCurrentInputChannel(int32 InChannelNumber)
```

AST · строки 565–571

```
567 Если (ensure(InChannelNumber >= 0 && InChannelNumber <= FAudioInputDeviceProperty::MaxInputChannelCount))
569   Записывает в AudioChannel.AudioInputDeviceChannel значение InChannelNumber
```

<a id="sym-909279"></a>

## UTakeRecorderMicrophoneAudioSource::IsTrackAssociatedWithAnySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 573 · function

```
bool UTakeRecorderMicrophoneAudioSource::IsTrackAssociatedWithAnySource(UMovieSceneAudioTrack * InAudioTrack)
```

AST · строки 573–588

```
575 Объявляет — UTakeRecorderSources* SourcesList = GetTypedOuter<UTakeRecorderSources>();
576 Перебор — for (UTakeRecorderSource* Source : SourcesList->GetSources())
578   Если (UTakeRecorderMicrophoneAudioSource* MicSource = Cast<UTakeRecorderMicrophoneAudioSource>(Source))
580     Если (MicSource->CachedAudioTrack == InAudioTrack)
582       Возвращает true
587 Возвращает false
```

<a id="sym-909280"></a>

## UTakeRecorderMicrophoneAudioSource::CreateUniqueAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 590 · function

```
FString UTakeRecorderMicrophoneAudioSource::CreateUniqueAudioAssetName(ULevelSequence * InSequence,UTakeRecorderSources * InSources,const FString & InAssetName,const int32 InChannelNumber)
```

AST · строки 590–616

```
592 Объявляет — FString NewAssetName = InAssetName;
594 Если (ensure(InSequence) && ensure(InSources) && ensure(InChannelNumber > 0))
599   Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
601     Если (UTakeRecorderMicrophoneAudioSource* MicSource = Cast<UTakeRecorderMicrophoneAudioSource>(Source))
603       Объявляет — int32 ChannelNumber = MicSource->AudioChannel.AudioInputDeviceChannel;
605       Если (ChannelNumber != InChannelNumber && NewAssetName == MicSource->GetAudioAssetName(InSequence))
608         Записывает в NewAssetName значение FString::Printf(TEXT("%s_%d"), *NewAssetName, InChannelNumber)
609         Выходит из ближайшего цикла или switch — break;
615 Возвращает NewAssetName
```

<a id="sym-909281"></a>

## UTakeRecorderMicrophoneAudioSource::TryEvaluateTokenString

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderMicrophoneAudioSource.cpp, строка 618 · function

```
bool UTakeRecorderMicrophoneAudioSource::TryEvaluateTokenString(const FString & InString,const ULevelSequence * InSequence,FString & OutString) const
```

AST · строки 618–630

```
620 Ветка препроцессора — #if WITH_EDITOR
621   Если (const UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
623     Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
624     Записывает в Context->AudioInputDeviceChannel значение AudioChannel.AudioInputDeviceChannel
625     Записывает в OutString значение TakeMetaData->GenerateAssetPath(InString, Context)
626     Возвращает true
629 Возвращает false
```

<a id="sym-909282"></a>

## UTakeRecorderNearbySpawnedActorSource::UTakeRecorderNearbySpawnedActorSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 21 · function

```
UTakeRecorderNearbySpawnedActorSource::UTakeRecorderNearbySpawnedActorSource(const FObjectInitializer & ObjInit)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjInit) , Proximity(0.f) , bFilterSpawnedActors(false)
26 Записывает в TrackTint значение FColor(167, 167, 59)
```

<a id="sym-909283"></a>

## UTakeRecorderNearbySpawnedActorSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 29 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderNearbySpawnedActorSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 29–45

```
32 Объявляет — UWorld* World = TakeRecorderSourcesUtils::GetSourceWorld(InSequence);
34 Если (World)
36   Объявляет — FDelegateHandle* FoundHandle = ActorSpawningDelegateHandles.Find(World);
37   Если (FoundHandle == nullptr)
39     Объявляет — FDelegateHandle NewHandle = World->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateUObject(this, &UTakeRecorderNearbySpawnedActorSource::HandleActorSpawned, InSequence));
40     Вызывает ActorSpawningDelegateHandles.Add(World, NewHandle)
44 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-909284"></a>

## UTakeRecorderNearbySpawnedActorSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 47 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderNearbySpawnedActorSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 47–70

```
50 Цикл — for (auto It = ActorSpawningDelegateHandles.CreateConstIterator(); It; ++It)
52   Объявляет — TWeakObjectPtr<UWorld> World = It->Key;
53   Если (World.IsValid())
55     Вызывает World->RemoveOnActorSpawnedHandler(It->Value)
59 Вызывает ActorSpawningDelegateHandles.Empty()
61 Объявляет — TArray<UTakeRecorderSource*> SourcesToRemove;
62 Перебор — for (auto SpawnedActorSource : SpawnedActorSources)
64   Если (SpawnedActorSource.IsValid())
66     Вызывает SourcesToRemove.Add(SpawnedActorSource.Get())
69 Возвращает SourcesToRemove
```

<a id="sym-909285"></a>

## UTakeRecorderNearbySpawnedActorSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 72 · function

```
FText UTakeRecorderNearbySpawnedActorSource::GetDisplayTextImpl() const
```

AST · строки 72–97

```
74 Если (!bFilterSpawnedActors)
76   Возвращает LOCTEXT("LabelAllActors", "All Nearby Spawned Actors")
79 Объявляет — bool bHasValidFilter = false;
80 Перебор — for (TSubclassOf<AActor> Subclass : FilterTypes)
82   Если (Subclass != nullptr)
84     Записывает в bHasValidFilter значение true
85     Выходит из ближайшего цикла или switch — break;
89 Если (!bHasValidFilter)
91   Возвращает LOCTEXT("LabelNoActors", "No Nearby Spawned Actors")
93 Иначе
95   Возвращает LOCTEXT("LabelFilteredActors", "Some Nearby Spawned Actors")
```

<a id="sym-909286"></a>

## UTakeRecorderNearbySpawnedActorSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 99 · function

```
FText UTakeRecorderNearbySpawnedActorSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат LOCTEXT с аргументами "TakeRecorderDisplayName", "Nearby Spawned Actors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("TakeRecorderDisplayName", "Nearby Spawned Actors")
```

<a id="sym-909287"></a>

## UTakeRecorderNearbySpawnedActorSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 104 · function

```
FText UTakeRecorderNearbySpawnedActorSource::GetDescriptionTextImpl() const
```

AST · строки 104–130

```
106 Объявляет — FNumericUnit<float> Unit(Proximity, EUnit::Centimeters);
107 Объявляет — FString ProximityString = LexToString(Unit.QuantizeUnitsToBestFit());
108 Если (SpawnedActorSources.Num())
110   Если (Proximity == 0.f)
112     Возвращает FText::Format(LOCTEXT("LabelSourceCountInfiniteProximityFormat", "{0} Actors"), SpawnedActorSources.Num())
114   Иначе
116     Возвращает FText::Format(LOCTEXT("LabelSourceCountBoundedProximityFormat", "{0} Actors (within {1})"), SpawnedActorSources.Num(), FText::FromString(ProximityString))
119 Иначе
121   Если (Proximity == 0.f)
123     Возвращает LOCTEXT("LabelInfiniteProximity", "(within any distance)")
125   Иначе
127     Возвращает FText::Format(LOCTEXT("LabelBoundedProximityFormat", "(within {0})"), FText::FromString(ProximityString))
```

<a id="sym-909288"></a>

## UTakeRecorderNearbySpawnedActorSource::IsActorValid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 132 · function

```
bool UTakeRecorderNearbySpawnedActorSource::IsActorValid(AActor * Actor)
```

AST · строки 132–170

```
134 Если (Proximity > 0.f)
136   Объявляет — APlayerController* Controller = GEngine->GetFirstLocalPlayerController(Actor->GetWorld());
137   Если (!Controller || !Controller->GetPawn())
139     Возвращает false
142   Объявляет — APawn* CurrentPlayer = Controller->GetPawn();
144   Объявляет — const FTransform ActorTransform = Actor->GetTransform();
145   Объявляет — const FVector ActorTranslation = ActorTransform.GetTranslation();
147   Объявляет — const FTransform OtherActorTransform = CurrentPlayer->GetTransform();
148   Объявляет — const FVector OtherActorTranslation = OtherActorTransform.GetTranslation();
150   Если ((OtherActorTranslation - ActorTranslation).Size() > Proximity)
152     Возвращает false
156 Если (!bFilterSpawnedActors)
158   Возвращает true
161 Перебор — for (auto FilterType : FilterTypes)
163   Если (*FilterType != nullptr && Actor->IsA(*FilterType))
165     Возвращает true
169 Возвращает false
```

<a id="sym-909289"></a>

## UTakeRecorderNearbySpawnedActorSource::HandleActorSpawned

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderNearbySpawnedActorSource.cpp, строка 172 · function

```
void UTakeRecorderNearbySpawnedActorSource::HandleActorSpawned(AActor * Actor,class ULevelSequence * InSequence)
```

AST · строки 172–190

```
174 Если (!InSequence)
176   Завершает вызов без значения
179 Если (!IsActorValid(Actor))
181   Завершает вызов без значения
184 Вызывает UE_LOGF(LogTakesCore, Log, "Actor: %ls IsValid: %d Unreachable: %d PendingKillPending: %d", *Actor->GetName(), ::IsValid(Actor), Actor->IsUnreachable(), Actor->IsPendingKillPending())
186 Если (UTakeRecorderActorSource* ActorSource = TakeRecorderSourcesUtils::StartRecordingActorDuringSession(Actor, InSequence))
188   Вызывает SpawnedActorSources.Add(ActorSource)
```

<a id="sym-909290"></a>

## UTakeRecorderPlayerSource::UTakeRecorderPlayerSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 17 · function

```
UTakeRecorderPlayerSource::UTakeRecorderPlayerSource(const FObjectInitializer & ObjInit)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjInit)
20 Записывает в TrackTint значение FColor(70, 148, 67)
```

<a id="sym-909291"></a>

## UTakeRecorderPlayerSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 24 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderPlayerSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 24–68

```
26 Объявляет — TArray<UTakeRecorderSource*> NewSources;
29 Объявляет — UWorld* PIEWorld = TakesUtils::GetFirstPIEWorld();
30 Если (!PIEWorld)
32   Возвращает NewSources
35 Объявляет — APlayerController* Controller = GEngine->GetFirstLocalPlayerController(PIEWorld);
36 Если (!Controller || !Controller->GetPawn())
38   Возвращает NewSources
41 Объявляет — APawn* CurrentPlayer = Controller->GetPawn();
42 Объявляет — UTakeRecorderSources* Sources = GetTypedOuter<UTakeRecorderSources>();
45 Перебор — for (auto Source : Sources->GetSources())
47   Если (Source->IsA<UTakeRecorderActorSource>())
49     Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
50     Если (ActorSource->Target.IsValid())
52       Если (ActorSource->Target.Get() == CurrentPlayer)
54         Возвращает NewSources
60 Объявляет — UTakeRecorderActorSource* ActorSource = NewObject<UTakeRecorderActorSource>(Sources, UTakeRecorderActorSource::StaticClass(), NAME_None, RF_Transactional);
61 Вызывает ActorSource->SetSourceActor(CurrentPlayer)
63 Вызывает NewSources.Add(ActorSource)
65 Записывает в PlayerActorSource значение ActorSource
67 Возвращает NewSources
```

<a id="sym-909292"></a>

## UTakeRecorderPlayerSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 70 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderPlayerSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 70–80

```
72 Объявляет — TArray<UTakeRecorderSource*> SourcesToRemove;
74 Если (PlayerActorSource.IsValid())
76   Вызывает SourcesToRemove.Add(PlayerActorSource.Get())
79 Возвращает SourcesToRemove
```

<a id="sym-909293"></a>

## UTakeRecorderPlayerSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 82 · function

```
FText UTakeRecorderPlayerSource::GetDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderPlayerSource", "Label", "Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает NSLOCTEXT("UTakeRecorderPlayerSource", "Label", "Player")
```

<a id="sym-909294"></a>

## UTakeRecorderPlayerSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 87 · function

```
FText UTakeRecorderPlayerSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат GetDisplayTextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetDisplayTextImpl()
```

<a id="sym-909295"></a>

## UTakeRecorderPlayerSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderPlayerSource.cpp, строка 92 · function

```
bool UTakeRecorderPlayerSource::CanAddSource(UTakeRecorderSources * InSources) const
```

AST · строки 92–102

```
94 Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
96   Если (Source->IsA<UTakeRecorderPlayerSource>())
98     Возвращает false
101 Возвращает true
```

<a id="sym-909296"></a>

## TakeRecorderSourceHelpers::AddActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourceHelpers.cpp, строка 22 · function

```
void TakeRecorderSourceHelpers::AddActorSources(UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRecord,bool bReduceKeys,bool bShowProgress)
```

AST · строки 22–90

```
28 Если (ActorsToRecord.Num() > 0)
30   Ветка препроцессора — #if WITH_EDITOR
31     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("AddSources", "Add Recording {0}|plural(one=Source, other=Sources)"), ActorsToRecord.Num()));
34   Вызывает TakeRecorderSources->Modify()
36   Перебор — for (AActor* Actor : ActorsToRecord)
38     Если (!Actor)
40       Переходит к следующей итерации — continue;
42     Если (Actor->IsA<ALevelSequenceActor>())
44       Объявляет — ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(Actor);
46       Объявляет — UTakeRecorderLevelSequenceSource* LevelSequenceSource = nullptr;
48       Перебор — for (UTakeRecorderSource* Source : TakeRecorderSources->GetSources())
50         Если (Source->IsA<UTakeRecorderLevelSequenceSource>())
52           Записывает в LevelSequenceSource значение Cast<UTakeRecorderLevelSequenceSource>(Source)
53           Выходит из ближайшего цикла или switch — break;
57       Если (!LevelSequenceSource)
59         Записывает в LevelSequenceSource значение TakeRecorderSources->AddSource<UTakeRecorderLevelSequenceSource>()
62       Объявляет — ULevelSequence* Sequence = LevelSequenceActor->GetSequence();
63       Если (Sequence)
65         Если (!LevelSequenceSource->LevelSequencesToTrigger.Contains(Sequence))
67           Вызывает LevelSequenceSource->LevelSequencesToTrigger.Add(Sequence)
71     Иначе
73       Объявляет — UTakeRecorderActorSource* NewSource = TakeRecorderSources->AddSource<UTakeRecorderActorSource>();
74       Объявляет — AActor* TargetActor = Actor;
76       Ветка препроцессора — #if WITH_EDITOR
77         Если (AActor* EditorActor = EditorUtilities::GetEditorWorldCounterpartActor(Actor))
79           Записывает в TargetActor значение EditorActor
83       Вызывает NewSource->SetSourceActor(TargetActor)
85       Записывает в NewSource->bShowProgressDialog значение bShowProgress
86       Записывает в NewSource->bReduceKeys значение bReduceKeys
```

<a id="sym-909297"></a>

## TakeRecorderSourceHelpers::RemoveActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourceHelpers.cpp, строка 92 · function

```
void TakeRecorderSourceHelpers::RemoveActorSources(UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRemove)
```

AST · строки 92–116

```
94 Если (TakeRecorderSources->GetSources().IsEmpty())
96   Завершает вызов без значения
99 Ветка препроцессора — #if WITH_EDITOR
100   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT( "RemoveActorSources", "Remove Recording {0}|plural(one=Source, other=Sources)"), ActorsToRemove.Num()));
104 Вызывает TakeRecorderSources->Modify()
106 Перебор — for (UTakeRecorderSource* Source : TakeRecorderSources->GetSourcesCopy())
108   Если (const UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
110     Если (ActorsToRemove.Contains(ActorSource->Target))
112       Вызывает TakeRecorderSources->RemoveSource(Source)
```

<a id="sym-909298"></a>

## TakeRecorderSourceHelpers::RemoveAllActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourceHelpers.cpp, строка 118 · function

```
void TakeRecorderSourceHelpers::RemoveAllActorSources(UTakeRecorderSources * TakeRecorderSources)
```

AST · строки 118–136

```
120 Если (TakeRecorderSources->GetSources().IsEmpty())
122   Завершает вызов без значения
125 Ветка препроцессора — #if WITH_EDITOR
126   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT( "RemoveAllActorSources", "Remove Recording {0}|plural(one=Source, other=Sources)"), TakeRecorderSources->GetSources().Num()));
130 Вызывает TakeRecorderSources->Modify()
132 Цикл с условием — while (!TakeRecorderSources->GetSources().IsEmpty())
134   Вызывает TakeRecorderSources->RemoveSource(TakeRecorderSources->GetSources()[0])
```

<a id="sym-909299"></a>

## TakeRecorderSourceHelpers::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourceHelpers.cpp, строка 138 · function

```
AActor * TakeRecorderSourceHelpers::GetSourceActor(UTakeRecorderSource * Source)
```

AST · строки 138–146

```
140 Если (const UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
142   Возвращает ActorSource->Target.LoadSynchronous()
145 Возвращает nullptr
```

<a id="sym-909300"></a>

## TakeRecorderSourceHelpers::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourceHelpers.cpp, строка 148 · function

```
void TakeRecorderSourceHelpers::ProcessRecordedTimes(ULevelSequence * InSequence,UMovieSceneTakeTrack * TakeTrack,const TOptional<TRange<FFrameNumber>> & FrameRange,const TArray<TPair<FQualifiedFrameTime,FQualifiedFrameTime>> & RecordedTimes)
```

Возвращает результат UE::TakesCore::ProcessRecordedTimes с аргументами InSequence, TakeTrack, FrameRange, RecordedTimes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–154

```
153 Возвращает UE::TakesCore::ProcessRecordedTimes(InSequence, TakeTrack, FrameRange, RecordedTimes)
```

<a id="sym-909301"></a>

## FTakeRecorderSourcesCommands::FTakeRecorderSourcesCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesCommands.cpp, строка 8 · function

```
FTakeRecorderSourcesCommands::FTakeRecorderSourcesCommands()
```

AST · строки 8–11

```
9 Инициализирует — : TCommands<FTakeRecorderSourcesCommands>("TakeRecorderSources", LOCTEXT("Common", "Common"), NAME_None, FAppStyle::GetAppStyleSetName())
10 Пустое тело функции.
```

<a id="sym-909302"></a>

## FTakeRecorderSourcesCommands::RegisterCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesCommands.cpp, строка 13 · function

```
void FTakeRecorderSourcesCommands::RegisterCommands()
```

AST · строки 13–16

```
15 Вызывает UI_COMMAND(RecordSelectedActors, "Record Selected Actors", "Record selected actors", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::R) )
```

<a id="sym-909303"></a>

## FTakeRecorderSourcesCommands::FTakeRecorderSourcesCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesCommands.h, строка 11 · prototype

```
FTakeRecorderSourcesCommands::FTakeRecorderSourcesCommands()
```

[Разбор связанной реализации](symbols-0910.md#sym-909301)

<a id="sym-909304"></a>

## FTakeRecorderSourcesCommands::RegisterCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesCommands.h, строка 16 · prototype

```
void FTakeRecorderSourcesCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0910.md#sym-909302)

Комментарий исходника

```
Initialize commands
```

<a id="sym-909305"></a>

## __anon6005eb080111::FindActorByLabel

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 79 · function

```
AActor * __anon6005eb080111::FindActorByLabel(const FString & ActorNameStr,UWorld * InWorld,bool bFuzzy=false)
```

AST · строки 79–122

```
82 Перебор — for (ULevel* Level : InWorld->GetLevels())
84   Если (Level)
86     Перебор — for (AActor* Actor : Level->Actors)
88       Если (Actor)
90         Если (Actor->GetActorLabel() == ActorNameStr)
92           Возвращает Actor
101 Если (bFuzzy)
103   Перебор — for (ULevel* Level : InWorld->GetLevels())
105     Если (Level)
107       Перебор — for (AActor* Actor : Level->Actors)
109         Если (Actor)
111           Если (Actor->GetActorLabel().StartsWith(ActorNameStr))
113             Возвращает Actor
121 Возвращает nullptr
```

<a id="sym-909306"></a>

## __anon6005eb080111::FindActorsOfClass

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 125 · function

```
void __anon6005eb080111::FindActorsOfClass(UClass * Class,UWorld * InWorld,TArray<AActor * > & OutActors)
```

AST · строки 125–140

```
127 Перебор — for (ULevel* Level : InWorld->GetLevels())
129   Если (Level)
131     Перебор — for (AActor* Actor : Level->Actors)
133       Если (Actor && Actor->IsA(Class) && !Actor->IsA(ALevelScriptActor::StaticClass()) && !Actor->IsA(ALevelSequenceActor::StaticClass()) && !Actor->GetClass()->HasAnyClassFlags(CLASS_NotPlaceable))
135         Вызывает OutActors.AddUnique(Actor)
```

<a id="sym-909307"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 145 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::StartupModule()
```

AST · строки 145–178

```
147 Вызывает FTakeRecorderSourcesCommands::Register()
149 Вызывает BindCommands()
151 Вызывает RegisterMenuExtensions()
153 Вызывает IModularFeatures::Get().RegisterModularFeature(ITakeRecorderDropHandler::ModularFeatureName, &ActorDropHandler)
155 Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::Get().LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
157 Ветка препроцессора — #if WITH_EDITOR
158   Записывает в SourcesMenuExtension значение TakeRecorderModule.RegisterSourcesMenuExtension(FOnExtendSourcesMenu::CreateStatic(ExtendSourcesMenu))
161 Объявляет — ITakeRecorderModule::FSourceExtensionData ExtensionData;
162 Записывает в ExtensionData.OnAddActorSource значение ITakeRecorderModule::FSourceExtensionData::FAddActorSource::CreateStatic(TakeRecorderSourceHelpers::AddActorSources)
163 Записывает в ExtensionData.OnRemoveActorSource значение ITakeRecorderModule::FSourceExtensionData::FRemoveActorSource::CreateStatic(TakeRecorderSourceHelpers::RemoveActorSources)
164 Записывает в ExtensionData.OnGetSourceActor значение ITakeRecorderModule::FSourceExtensionData::FGetSourceActor::CreateStatic(TakeRecorderSourceHelpers::GetSourceActor)
165 Вызывает TakeRecorderModule.RegisterSourcesExtension(ExtensionData)
167 Вызывает TakeRecorderModule.RegisterSettingsObject(GetMutableDefault<UTakeRecorderMicrophoneAudioSourceSettings>())
168 Вызывает TakeRecorderModule.RegisterSettingsObject(GetMutableDefault<UTakeRecorderMicrophoneAudioManager>())
169 Вызывает TakeRecorderModule.RegisterSettingsObject(GetMutableDefault<UMovieSceneAnimationTrackRecorderEditorSettings>())
170 Вызывает TakeRecorderModule.RegisterSettingsObject(GetMutableDefault<UTakeRecorderWorldSourceSettings>())
172 Ветка препроцессора — #if WITH_EDITOR
173   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
174   Записывает в OnSequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated(FOnSequencerCreated::FDelegate::CreateRaw(this, &FTakeRecorderSourcesModule::OnSequencerCreated))
177 Вызывает UTakeRecorderSources::OnAddSourceForActorBinding().BindRaw(this, &FTakeRecorderSourcesModule::OnNewActorReferenceBindingAdded)
```

<a id="sym-909308"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 180 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::ShutdownModule()
```

AST · строки 180–204

```
182 Вызывает IModularFeatures::Get().UnregisterModularFeature(ITakeRecorderDropHandler::ModularFeatureName, &ActorDropHandler)
184 Ветка препроцессора — #if WITH_EDITOR
185   Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
186   Если (SequencerModule)
188     Вызывает SequencerModule->UnregisterOnSequencerCreated(OnSequencerCreatedHandle)
192 Объявляет — ITakeRecorderModule* TakeRecorderModule = FModuleManager::Get().GetModulePtr<ITakeRecorderModule>("TakeRecorder");
193 Если (TakeRecorderModule)
195   Вызывает TakeRecorderModule->UnregisterSourcesMenuExtension(SourcesMenuExtension)
196   Вызывает TakeRecorderModule->UnregisterSourcesExtension()
199 Вызывает FTakeRecorderSourcesCommands::Unregister()
201 Вызывает UnregisterMenuExtensions()
203 Вызывает UTakeRecorderSources::OnAddSourceForActorBinding().Unbind()
```

<a id="sym-909309"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 206 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterCanRecordDelegate(FName HandleId,FCanRecordDelegate InDelegate)
```

AST · строки 206–209

```
208 Вызывает CanRecordDelegates.Add(HandleId, MoveTemp(InDelegate))
```

<a id="sym-909310"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 210 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterCanRecordDelegate(FName HandleId)
```

Передаёт управление CanRecordDelegates.Remove с аргументами HandleId. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает CanRecordDelegates.Remove(HandleId)
```

<a id="sym-909311"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 215 · function

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord(const FCanRecordArgs & InArgs)
```

AST · строки 215–221

```
217 Возвращает Algo::AllOf(CanRecordDelegates, [&InArgs](const TPair<FName, FCanRecordDelegate>& Pair) { return Pair.Value.Execute(InArgs); })
```

<a id="sym-909312"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord::__anon6005eb080202

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 218 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord::__anon6005eb080202(const TPair<FName, FCanRecordDelegate>& Pair)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [&InArgs]
219 Возвращает Pair.Value.Execute(InArgs)
```

<a id="sym-909313"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterMenuExtensions

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 223 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterMenuExtensions()
```

AST · строки 223–236

```
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (GEditor)
229     Записывает в LevelEditorMenuExtenderDelegate значение FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu)
230     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
231     Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
232     Вызывает MenuExtenders.Add(LevelEditorMenuExtenderDelegate)
233     Записывает в LevelEditorExtenderDelegateHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-909314"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 238 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions()
```

AST · строки 238–250

```
240 Ветка препроцессора — #if WITH_EDITOR
242   Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
244     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
245     Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll([&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == LevelEditorExtenderDelegateHandle; })
```

<a id="sym-909315"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions::__anon6005eb080302

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 245 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions::__anon6005eb080302(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 245–247

```
245 Захват лямбды — [&]
246 Возвращает Delegate.GetHandle() == LevelEditorExtenderDelegateHandle
```

<a id="sym-909316"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 252 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands()
```

AST · строки 252–259

```
254 Записывает в CommandList значение MakeShareable(new FUICommandList)
256 Вызывает CommandList->MapAction( FTakeRecorderSourcesCommands::Get().RecordSelectedActors, FExecuteAction::CreateLambda( [this] { RecordSelectedActors(); } ) )
```

<a id="sym-909317"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands::__anon6005eb080402

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 258 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands::__anon6005eb080402
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Вызывает RecordSelectedActors()
```

<a id="sym-909318"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 261 · function

```
TSharedRef<FExtender> UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu(const TSharedRef<FUICommandList> InCommandList,const TArray<AActor * > SelectedActors)
```

AST · строки 261–297

```
263 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
265 Ветка препроцессора — #if WITH_EDITOR
266   Если (!TakeRecorderSources::AllowMenuExtensions)
268     Возвращает Extender
271 Если (SelectedActors.Num() > 0)
273   Вызывает Extender->AddMenuExtension("ActorUETools", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateLambda( [this, SelectedActors](FMenuBuilder& MenuBuilder) { FText RecordText; if (SelectedActors.Num() == 1) { #if WITH_EDITOR RecordText = FText::Format(LOCTEXT("RecordSingleSelectedActorText", "Record {0} with Take Recorder"), FText::FromString(SelectedActors[0]->GetActorLabel())); #else // WITH_EDITOR RecordText = FText::Format(LOCTEXT("RecordSingleSelectedActorText", "Record {0} with Take Recorder"), FText::FromString(SelectedActors[0]->GetName())); #endif // WITH_EDITOR } else { RecordText = FText::Format(LOCTEXT("RecordSelectedActorsText", "Record {0} actors with Take Recorder"), SelectedActors.Num()); } MenuBuilder.AddMenuEntry(FTakeRecorderSourcesCommands::Get().RecordSelectedActors, NAME_None, RecordText, TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Actors.TakeRecorder")); } ))
296 Возвращает Extender
```

<a id="sym-909319"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu::__anon6005eb080502

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 275 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu::__anon6005eb080502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 275–291

```
274 Захват лямбды — [this, SelectedActors]
276 Объявляет — FText RecordText;
277 Если (SelectedActors.Num() == 1)
279   Ветка препроцессора — #if WITH_EDITOR
280     Записывает в RecordText значение FText::Format(LOCTEXT("RecordSingleSelectedActorText", "Record {0} with Take Recorder"), FText::FromString(SelectedActors[0]->GetActorLabel()))
281     Ветка препроцессора — #else // WITH_EDITOR
282       Записывает в RecordText значение FText::Format(LOCTEXT("RecordSingleSelectedActorText", "Record {0} with Take Recorder"), FText::FromString(SelectedActors[0]->GetName()))
285 Иначе
287   Записывает в RecordText значение FText::Format(LOCTEXT("RecordSelectedActorsText", "Record {0} actors with Take Recorder"), SelectedActors.Num())
290 Вызывает MenuBuilder.AddMenuEntry(FTakeRecorderSourcesCommands::Get().RecordSelectedActors, NAME_None, RecordText, TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Actors.TakeRecorder"))
```

<a id="sym-909320"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 300 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendSourcesMenu(TSharedRef<FExtender> Extender,UTakeRecorderSources * Sources)
```

AST · строки 300–303

```
302 Вызывает Extender->AddMenuExtension("Sources", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateStatic(PopulateSourcesMenu, Sources))
```

<a id="sym-909321"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 305 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateSourcesMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 305–316

```
307 Объявляет — FName ExtensionName = "ActorSourceSubMenu";
308 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ActorList_Label", "From Actor"), LOCTEXT("ActorList_Tip", "Add a new recording source from an actor in the current world"), FNewMenuDelegate::CreateStatic(PopulateActorSubMenu, Sources), FUIAction(), ExtensionName, EUserInterfaceActionType::Button )
```

<a id="sym-909322"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 318 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 318–405

```
320 Объявляет — TSet<const AActor*> ExistingActors;
322 Перебор — for (UTakeRecorderSource* Source : Sources->GetSources())
324   Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
325   Объявляет — AActor* ExistingActor = ActorSource ? ActorSource->Target.Get() : nullptr;
327   Если (ExistingActor)
329     Вызывает ExistingActors.Add(ExistingActor)
333 Объявляет — auto OutlinerFilterPredicate = [InExistingActors = MoveTemp(ExistingActors)](const AActor* InActor) { return !InExistingActors.Contains(InActor) && TakeRecorderSourcesUtils::IsActorRecordable(InActor); };
339 Объявляет — TArray<AActor*> SelectedActors;
340 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
341 Вызывает SelectedActors.RemoveAll([&](const AActor* In){ return !OutlinerFilterPredicate(In); })
343 Объявляет — FText SelectedLabel;
344 Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(AActor::StaticClass());
345 Если (SelectedActors.Num() == 1)
347   Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddSpecificActor", "Add '{0}'"), FText::FromString(SelectedActors[0]->GetActorLabel()))
348   Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(SelectedActors[0]->GetClass())
350 Иначе
350   Если (SelectedActors.Num() > 1)
352     Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddCurrentActorSelection", "Add Current Selection ({0} actors)"), FText::AsNumber(SelectedActors.Num()))
355 Если (!SelectedLabel.IsEmpty())
357   Вызывает MenuBuilder.AddMenuEntry( SelectedLabel, FText(), ActorIcon, FExecuteAction::CreateLambda([Sources, SelectedActors]{ TakeRecorderSourceHelpers::AddActorSources(Sources, SelectedActors); }) )
367 Вызывает MenuBuilder.BeginSection("ChooseActorSection", LOCTEXT("ChooseActor", "Choose Actor:"))
370 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
373 Записывает в InitOptions.bShowHeaderRow значение false
374 Записывает в InitOptions.bShowSearchBox значение true
375 Записывает в InitOptions.bShowCreateNewFolder значение false
376 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
379 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
382 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(OutlinerFilterPredicate))
386 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
387 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([Sources](AActor* Actor){ // Create a new binding for this actor FSlateApplication::Get().DismissAllMenus(); TakeRecorderSourceHelpers::AddActorSources(Sources, MakeArrayView(&Actor, 1)); }) ) ];
402 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
404 Вызывает MenuBuilder.EndSection()
```

<a id="sym-909323"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080602

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 334 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080602(const AActor* InActor)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [InExistingActors = MoveTemp(ExistingActors)]
335 Возвращает !InExistingActors.Contains(InActor) && TakeRecorderSourcesUtils::IsActorRecordable(InActor)
```

<a id="sym-909324"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080702

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 341 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080702(const AActor* In)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [&]
341 Возвращает !OutlinerFilterPredicate(In)
```

<a id="sym-909325"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080802

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 361 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080802
```

Лямбда AST · строки 361–363

```
361 Захват лямбды — [Sources, SelectedActors]
362 Вызывает TakeRecorderSourceHelpers::AddActorSources(Sources, SelectedActors)
```

<a id="sym-909326"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080902

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 394 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu::__anon6005eb080902(AActor* Actor)
```

Лямбда AST · строки 394–398

```
394 Захват лямбды — [Sources]
396 Вызывает FSlateApplication::Get().DismissAllMenus()
397 Вызывает TakeRecorderSourceHelpers::AddActorSources(Sources, MakeArrayView(&Actor, 1))
```

<a id="sym-909327"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::Exec_Editor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 408 · function

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 408–425

```
410 Ветка препроцессора — #if WITH_EDITOR
411   Если (FParse::Command(&Cmd, TEXT("RecordTake")))
413     Возвращает HandleRecordTakeCommand(InWorld, Cmd, Ar)
415   Иначе
415     Если (FParse::Command(&Cmd, TEXT("StopRecordingTake")))
417       Возвращает HandleStopRecordTakeCommand(InWorld, Cmd, Ar)
419     Иначе
419       Если (FParse::Command(&Cmd, TEXT("CancelRecordingTake")))
421         Возвращает HandleCancelRecordTakeCommand(InWorld, Cmd, Ar)
424 Возвращает false
```

<a id="sym-909328"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 427 · function

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

AST · строки 427–567

```
429 Ветка препроцессора — #if WITH_EDITOR
430   Операция — enum class EFilterType : int32 { None, All, Actor, Class }
438   Объявляет — bool bShowUsage = false;
439   Объявляет — const TCHAR* Str = InStr;
440   Объявляет — EFilterType FilterType = EFilterType::None;
441   Объявляет — TCHAR Filter[128];
442   Если (FParse::Token(Str, Filter, UE_ARRAY_COUNT(Filter), 0))
444     Объявляет — FString const FilterStr = Filter;
445     Если (FilterStr == TEXT("all"))
447       Записывает в FilterType значение EFilterType::All
449     Иначе
449       Если (FilterStr == TEXT("actor"))
451         Записывает в FilterType значение EFilterType::Actor
453       Иначе
453         Если (FilterStr == TEXT("class"))
455           Записывает в FilterType значение EFilterType::Class
457         Иначе
459           Вызывает Ar.Log(ELogVerbosity::Error, TEXT("Couldn't parse recording filter, using actor filters from settings."))
460           Записывает в bShowUsage значение true
464   Объявляет — TArray<AActor*> ActorsToRecord;
466   Если (FilterType == EFilterType::Actor || FilterType == EFilterType::Class)
468     Объявляет — TCHAR Specifier[128];
469     Если (FParse::Token(Str, Specifier, UE_ARRAY_COUNT(Specifier), 0))
471       Объявляет — FString const SpecifierStr = FString(Specifier).TrimStart();
473       Объявляет — TArray<FString> Splits;
474       Вызывает SpecifierStr.ParseIntoArray(Splits, TEXT(","))
476       Перебор — for (FString Split : Splits)
478         Если (FilterType == EFilterType::Actor)
480           Объявляет — AActor* FoundActor = FindActorByLabel(Split, InWorld, true);
481           Если (FoundActor)
483             Вызывает ActorsToRecord.Add(FoundActor)
486         Иначе
488           Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(Split);
489           Если (FoundClass != nullptr)
491             Вызывает FindActorsOfClass(FoundClass, InWorld, ActorsToRecord)
493           Иначе
495             Вызывает Ar.Log(ELogVerbosity::Error, TEXT("Couldn't parse class filter, aborting recording."))
496             Записывает в bShowUsage значение true
502   Иначе
504     Вызывает FindActorsOfClass(AActor::StaticClass(), InWorld, ActorsToRecord)
507   Объявляет — TOptional<ULevelSequence*> LevelSequence;
508   Объявляет — TOptional<ULevelSequence*> RootLevelSequence;
510   Объявляет — TCHAR SequenceAsset[128];
511   Если (FParse::Token(Str, SequenceAsset, UE_ARRAY_COUNT(SequenceAsset), 0))
513     Объявляет — FString const SequenceAssetStr = SequenceAsset;
514     Объявляет — FString LeftS, RightS;
515     Если (SequenceAssetStr.Split(TEXT("sequence="), &LeftS, &RightS))
517       Записывает в LevelSequence значение LoadObject<ULevelSequence>(nullptr, *RightS)
519       Если (LevelSequence.IsSet() && !LevelSequence.GetValue())
521         Вызывает Ar.Log(ELogVerbosity::Error, FString::Printf(TEXT("Couldn't find level sequence with path: %s, aborting recording."), *RightS))
522         Записывает в bShowUsage значение true
527   Объявляет — TCHAR RootSequenceAsset[128];
528   Если (FParse::Token(Str, SequenceAsset, UE_ARRAY_COUNT(RootSequenceAsset), 0))
530     Объявляет — FString const RootSequenceAssetStr = RootSequenceAsset;
531     Объявляет — FString LeftS, RightS;
532     Если (RootSequenceAssetStr.Split(TEXT("root_sequence="), &LeftS, &RightS))
534       Записывает в RootLevelSequence значение LoadObject<ULevelSequence>(nullptr, *RightS)
536       Если (RootLevelSequence.IsSet() && !RootLevelSequence.GetValue())
538         Вызывает Ar.Log(ELogVerbosity::Error, FString::Printf(TEXT("Couldn't find root level sequence with path: %s, aborting recording."), *RightS))
539         Записывает в bShowUsage значение true
544   Если (ActorsToRecord.Num() == 0)
546     Вызывает Ar.Log(ELogVerbosity::Error, TEXT("Couldn't find any actors to record, aborting recording."))
547     Записывает в bShowUsage значение true
551   Если (bShowUsage)
553     Вызывает Ar.Log(TEXT("Usage: RecordTake filterType options sequence="))
554     Вызывает Ar.Log(TEXT("         filterType = all, actor, class"))
555     Вызывает Ar.Log(TEXT("         options = comma separated options for filterType"))
556     Вызывает Ar.Log(TEXT("         sequence (optional) = path to sequence to record into"))
557     Вызывает Ar.Log(TEXT("         root sequence (optional) = path to root of the sequence being recorded into"))
558     Вызывает Ar.Log(TEXT("         example: RecordTake actor cube,sphere sequence=/Game/RecordSequence"))
559     Возвращает false
562   Вызывает RecordActors(ActorsToRecord, LevelSequence, RootLevelSequence)
563   Возвращает true
564   Ветка препроцессора — #else
565     Возвращает false
```

<a id="sym-909329"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleStopRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 569 · function

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleStopRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

AST · строки 569–586

```
571 Ветка препроцессора — #if WITH_EDITOR
572   Если (UTakeRecorder* ActiveRecorder = UTakeRecorder::GetActiveRecorder())
574     Объявляет — ULevelSequence* ActiveSequence = ActiveRecorder->GetSequence();
575     Если (ActiveSequence)
577       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(ActiveSequence)
580     Вызывает ActiveRecorder->Stop()
582   Возвращает true
583   Ветка препроцессора — #else
584     Возвращает false
```

<a id="sym-909330"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleCancelRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 588 · function

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleCancelRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

AST · строки 588–605

```
590 Ветка препроцессора — #if WITH_EDITOR
591   Если (UTakeRecorder* ActiveRecorder = UTakeRecorder::GetActiveRecorder())
593     Объявляет — ULevelSequence* ActiveSequence = ActiveRecorder->GetSequence();
594     Если (ActiveSequence)
596       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(ActiveSequence)
599     Вызывает ActiveRecorder->Cancel()
601   Возвращает true
602   Ветка препроцессора — #else
603     Возвращает false
```

<a id="sym-909331"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 607 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordActors(const TArray<AActor * > & ActorsToRecord,TOptional<ULevelSequence * > LevelSequence,TOptional<ULevelSequence * > RootLevelSequence)
```

AST · строки 607–673

```
609 Объявляет — ETakeRecorderMode TakeRecorderMode = LevelSequence.IsSet() && LevelSequence.GetValue() != nullptr ? ETakeRecorderMode::RecordIntoSequence : ETakeRecorderMode::RecordNewSequence;
611 Объявляет — FString Slate = GetDefault<UTakeRecorderProjectSettings>()->Settings.DefaultSlate;
613 Объявляет — ULevelSequence* RecordLevelSequence = nullptr;
615 Если (!LevelSequence.IsSet() || LevelSequence.GetValue() == nullptr)
617   Записывает в RecordLevelSequence значение NewObject<ULevelSequence>(GetTransientPackage(), NAME_None, RF_Transient)
618   Вызывает RecordLevelSequence->Initialize()
620 Иначе
622   Записывает в Slate значение LevelSequence.GetValue()->GetName()
624   Если (RootLevelSequence.IsSet() && RootLevelSequence.GetValue() != nullptr)
626     Записывает в RecordLevelSequence значение RootLevelSequence.GetValue()
628   Иначе
630     Записывает в RecordLevelSequence значение LevelSequence.GetValue()
634 Объявляет — FText ErrorText = LOCTEXT("UnknownError", "An unknown error occurred when trying to start recording");
636 Если (!RecordLevelSequence)
638   Завершает вызов без значения
641 Объявляет — FTakeRecorderParameters Parameters;
642 Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
643 Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
644 Записывает в Parameters.TakeRecorderMode значение TakeRecorderMode
647 Записывает в Parameters.Project.bRecordToPossessable значение true
648 Записывает в Parameters.Project.bRecordSourcesIntoSubSequences значение false
650 Объявляет — UTakeMetaData* MetaData = UTakeMetaData::CreateFromDefaults(GetTransientPackage(), NAME_None);
651 Вызывает MetaData->SetFlags(RF_Transactional | RF_Transient)
653 Вызывает MetaData->SetSlate(Slate)
656 Объявляет — int32 NextTakeNumber = UTakesCoreBlueprintLibrary::ComputeNextTakeNumber(MetaData->GetSlate());
657 Вызывает MetaData->SetTakeNumber(NextTakeNumber)
659 Объявляет — UTakeRecorderSources* Sources = NewObject<UTakeRecorderSources>(GetTransientPackage(), NAME_None, RF_Transient);
661 Перебор — for (AActor* ActorToRecord : ActorsToRecord)
663   Вызывает UTakeRecorderActorSource::AddSourceForActor(ActorToRecord, Sources)
666 Объявляет — UTakeRecorder* NewRecorder = NewObject<UTakeRecorder>(GetTransientPackage(), NAME_None, RF_Transient);
667 Если (!NewRecorder->Initialize(RecordLevelSequence, Sources, MetaData, Parameters, &ErrorText))
669   Объявляет — FNotificationInfo Info(ErrorText);
670   Записывает в Info.bUseLargeFont значение false
671   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-909332"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordSelectedActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 675 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordSelectedActors()
```

AST · строки 675–694

```
677 Ветка препроцессора — #if WITH_EDITOR
678   Объявляет — TArray<AActor*> SelectedActors;
679   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
681   Если (SelectedActors.Num() == 0)
683     Завершает вызов без значения
686   Объявляет — ULevelSequence* TempLevelSequence = NewObject<ULevelSequence>(GetTransientPackage(), NAME_None, RF_Transient);
687   Вызывает TempLevelSequence->Initialize()
689   Объявляет — ULevelSequence* RootLevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
690   Объявляет — ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence();
692   Вызывает RecordActors(SelectedActors, LevelSequence, RootLevelSequence)
```

<a id="sym-909333"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 697 · function

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated(TSharedRef<ISequencer> Sequencer)
```

AST · строки 697–814

```
699 Объявляет — bool bSupportsSpawnableActorBinding = false;
700 Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& SupportedCustomBindingType : Sequencer->GetSupportedCustomBindingTypes())
702   Если (SupportedCustomBindingType && SupportedCustomBindingType->IsChildOf(UMovieSceneSpawnableActorBinding::StaticClass()))
704     Записывает в bSupportsSpawnableActorBinding значение true
708 Вызывает UTakeRecorderActorSource::SetAllowsSpawnableObjects(bSupportsSpawnableActorBinding)
710 Вызывает Sequencer->OnGetCanRecord().BindLambda([this] (FText& OutInfoText) { if (UTakeRecorderBlueprintLibrary::IsRecording()) { return true; // can toggle record button to stop } else { // If take recorder panel is open, the record button diverts to there. Any errors should be reported through the tooltip if (UTakeRecorderPanel* TakeRecorderPanel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel()) { bool bRetVal = TakeRecorderPanel->CanStartRecording(OutInfoText); if (!bRetVal && TakeRecorderPanel->GetLevelSequence() && TakeRecorderPanel->GetLevelSequence()->HasAnyFlags(RF_Transient)) { OutInfoText = FText::Join(FText::FromString(" "), OutInfoText, LOCTEXT("CloseTakeRecorderToRecordIntoSequence", "If you want to record directly into the current sequence, please close Take Recorder.")); } return bRetVal; } else { TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors); if (SelectedActors.Num() > 0) { OutInfoText = LOCTEXT("StartRecordingIntoSequence", "Start recording into the current sequence"); return true; } else { OutInfoText = LOCTEXT("SelectActorsToRecord", "Select actors to record into the current sequence"); } } } return false; } )
748 Вызывает Sequencer->OnGetIsRecording().BindLambda([this] { return UTakeRecorderBlueprintLibrary::GetActiveRecorder() || UTakeRecorderBlueprintLibrary::IsRecording(); } )
753 Вызывает Sequencer->OnRecordEvent().AddLambda([this] { if (UTakeRecorderBlueprintLibrary::GetActiveRecorder() != nullptr || UTakeRecorderBlueprintLibrary::IsRecording()) { // StopRecording finalizes the take and closes the editor for the recording sequence // (and may open the finalized take), which tears down the current sequencer toolkit. // Defer for the same reason as the StartRecording branch below: avoid running the // teardown while Slate's in-flight FWidgetPath from the Record button click is still
			// holding SSequencer strongly.
			GEditor->GetTimerManager()->SetTimerForNextTick([]()
			{
				UTakeRecorderBlueprintLibrary::StopRecording();
			});
			return;
		}

		// Pop open a dialog asking whether to record
		FSuppressableWarningDialog::FSetupInfo Info(
			LOCTEXT("ShouldRecordPrompt", "Are you sure you want to start recording?"),
			LOCTEXT("ShouldRecordTitle", "Record Actors?"),
			TEXT("RecordActors") );
		Info.ConfirmText = LOCTEXT("ShouldRecord_ConfirmText", "Record");
		Info.CancelText = LOCTEXT("ShouldRecord_CancelText", "Cancel");
		Info.CheckBoxText = LOCTEXT("ShouldRecord_CheckBoxText", "Don't Ask Again"); FSuppressableWarningDialog ShouldRecordDialog( Info ); if (ShouldRecordDialog.ShowModal() == FSuppressableWarningDialog::EResult::Cancel) { return; } // StartRecording opens a new level sequence, which closes the existing sequencer toolkit // and destroys SSequencer. Doing that synchronously from inside the Record button's click
		// handler trips the ensure in FSequencer::DestroySequencerWidget, because Slate's in-flight // FWidgetPath is still holding SSequencer strongly until the event-routing call unwinds. // Defer to next tick so the routing path has dropped before the teardown runs. GEditor->GetTimerManager()->SetTimerForNextTick([this]() { if (UTakeRecorderPanel* TakeRecorderPanel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel()) { FText ErrorText; if (TakeRecorderPanel->CanStartRecording(ErrorText)) { ULevelSequence* LevelSequence = TakeRecorderPanel->GetLevelSequence(); UTakeRecorderSources* Sources = TakeRecorderPanel->GetSources(); UTakeMetaData* MetaData = TakeRecorderPanel->GetTakeMetaData(); FTakeRecorderParameters Parameters; Parameters.User = GetDefault<UTakeRecorderUserSettings>()->Settings; Parameters.Project = GetDefault<UTakeRecorderProjectSettings>()->Settings; Parameters.TakeRecorderMode = TakeRecorderPanel->GetMode() == ETakeRecorderPanelMode::RecordingInto ? ETakeRecorderMode::RecordIntoSequence : ETakeRecorderMode::RecordNewSequence; UTakeRecorderBlueprintLibrary::StartRecording(LevelSequence, Sources, MetaData, Parameters); return; } } RecordSelectedActors(); }); })
```

<a id="sym-909334"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080a02

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 711 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080a02(FText& OutInfoText)
```

Лямбда AST · строки 711–746

```
710 Захват лямбды — [this]
712 Если (UTakeRecorderBlueprintLibrary::IsRecording())
714   Возвращает true
716 Иначе
719   Если (UTakeRecorderPanel* TakeRecorderPanel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel())
721     Объявляет — bool bRetVal = TakeRecorderPanel->CanStartRecording(OutInfoText);
722     Если (!bRetVal && TakeRecorderPanel->GetLevelSequence() && TakeRecorderPanel->GetLevelSequence()->HasAnyFlags(RF_Transient))
724       Записывает в OutInfoText значение FText::Join(FText::FromString(" "), OutInfoText, LOCTEXT("CloseTakeRecorderToRecordIntoSequence", "If you want to record directly into the current sequence, please close Take Recorder."))
727     Возвращает bRetVal
729   Иначе
731     Объявляет — TArray<AActor*> SelectedActors;
732     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
734     Если (SelectedActors.Num() > 0)
736       Записывает в OutInfoText значение LOCTEXT("StartRecordingIntoSequence", "Start recording into the current sequence")
737       Возвращает true
739     Иначе
741       Записывает в OutInfoText значение LOCTEXT("SelectActorsToRecord", "Select actors to record into the current sequence")
745 Возвращает false
```

<a id="sym-909335"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080b02

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 749 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080b02
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this]
750 Возвращает UTakeRecorderBlueprintLibrary::GetActiveRecorder() || UTakeRecorderBlueprintLibrary::IsRecording()
```

<a id="sym-909336"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 754 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02
```

Лямбда AST · строки 754–813

```
753 Захват лямбды — [this]
755 Если (UTakeRecorderBlueprintLibrary::GetActiveRecorder() != nullptr || UTakeRecorderBlueprintLibrary::IsRecording())
762   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([]() { UTakeRecorderBlueprintLibrary::StopRecording(); })
766   Завершает вызов без значения
770 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ShouldRecordPrompt", "Are you sure you want to start recording?"), LOCTEXT("ShouldRecordTitle", "Record Actors?"), TEXT("RecordActors") );
774 Записывает в Info.ConfirmText значение LOCTEXT("ShouldRecord_ConfirmText", "Record")
775 Записывает в Info.CancelText значение LOCTEXT("ShouldRecord_CancelText", "Cancel")
776 Записывает в Info.CheckBoxText значение LOCTEXT("ShouldRecord_CheckBoxText", "Don't Ask Again")
778 Объявляет — FSuppressableWarningDialog ShouldRecordDialog( Info );
780 Если (ShouldRecordDialog.ShowModal() == FSuppressableWarningDialog::EResult::Cancel)
782   Завершает вызов без значения
790 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { if (UTakeRecorderPanel* TakeRecorderPanel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel()) { FText ErrorText; if (TakeRecorderPanel->CanStartRecording(ErrorText)) { ULevelSequence* LevelSequence = TakeRecorderPanel->GetLevelSequence(); UTakeRecorderSources* Sources = TakeRecorderPanel->GetSources(); UTakeMetaData* MetaData = TakeRecorderPanel->GetTakeMetaData(); FTakeRecorderParameters Parameters; Parameters.User = GetDefault<UTakeRecorderUserSettings>()->Settings; Parameters.Project = GetDefault<UTakeRecorderProjectSettings>()->Settings; Parameters.TakeRecorderMode = TakeRecorderPanel->GetMode() == ETakeRecorderPanelMode::RecordingInto ? ETakeRecorderMode::RecordIntoSequence : ETakeRecorderMode::RecordNewSequence; UTakeRecorderBlueprintLibrary::StartRecording(LevelSequence, Sources, MetaData, Parameters); return; } } RecordSelectedActors(); })
```

<a id="sym-909337"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02::__anon6005eb080d02

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 763 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02::__anon6005eb080d02()
```

Лямбда AST · строки 763–765

```
762 Захват лямбды — []
764 Вызывает UTakeRecorderBlueprintLibrary::StopRecording()
```

<a id="sym-909338"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02::__anon6005eb080e02

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 791 · function

```
UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated::__anon6005eb080c02::__anon6005eb080e02()
```

Лямбда AST · строки 791–812

```
790 Захват лямбды — [this]
792 Если (UTakeRecorderPanel* TakeRecorderPanel = UTakeRecorderBlueprintLibrary::GetTakeRecorderPanel())
794   Объявляет — FText ErrorText;
795   Если (TakeRecorderPanel->CanStartRecording(ErrorText))
797     Объявляет — ULevelSequence* LevelSequence = TakeRecorderPanel->GetLevelSequence();
798     Объявляет — UTakeRecorderSources* Sources = TakeRecorderPanel->GetSources();
799     Объявляет — UTakeMetaData* MetaData = TakeRecorderPanel->GetTakeMetaData();
801     Объявляет — FTakeRecorderParameters Parameters;
802     Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
803     Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
804     Записывает в Parameters.TakeRecorderMode значение TakeRecorderPanel->GetMode() == ETakeRecorderPanelMode::RecordingInto ? ETakeRecorderMode::RecordIntoSequence : ETakeRecorderMode::RecordNewSequence
806     Вызывает UTakeRecorderBlueprintLibrary::StartRecording(LevelSequence, Sources, MetaData, Parameters)
807     Завершает вызов без значения
811 Вызывает RecordSelectedActors()
```

<a id="sym-909339"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnNewActorReferenceBindingAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 817 · function

```
UTakeRecorderSource * UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnNewActorReferenceBindingAdded(AActor * InActor,ULevelSequence * InLevelSequence)
```

AST · строки 817–826

```
819 Если (UTakeRecorderActorSource* ActorSource = TakeRecorderSourcesUtils::StartRecordingActorDuringSession(InActor, InLevelSequence))
821   Вызывает ActorSource->SetIsTemporarySource(true)
822   Возвращает ActorSource
825 Возвращает nullptr
```

<a id="sym-909340"></a>

## UE::TakeRecorderSources::IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.cpp, строка 828 · prototype

```
UE::TakeRecorderSources::IMPLEMENT_MODULE(FTakeRecorderSourcesModule,TakeRecorderSources)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-909341"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::Get

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 32 · function

```
FTakeRecorderSourcesModule & UE::TakeRecorderSources::FTakeRecorderSourcesModule::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::GetModuleChecked<FTakeRecorderSourcesModule>(TEXT("TakeRecorderSources"))
```

<a id="sym-909342"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 38 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0910.md#sym-909307)

Комментарий исходника

```
~ Begin ITakeRecorderSourcesModule Interface
```

<a id="sym-909343"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 39 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0910.md#sym-909308)

<a id="sym-909344"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 40 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterCanRecordDelegate(FName HandleId,FCanRecordDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0910.md#sym-909309)

<a id="sym-909345"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 41 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterCanRecordDelegate(FName HandleId)
```

[Разбор связанной реализации](symbols-0910.md#sym-909310)

<a id="sym-909346"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 44 · prototype

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::CanRecord(const FCanRecordArgs & InArgs)
```

[Разбор связанной реализации](symbols-0910.md#sym-909311)

<a id="sym-909347"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterMenuExtensions

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 65 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0910.md#sym-909313)

<a id="sym-909348"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 66 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::UnregisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0910.md#sym-909314)

<a id="sym-909349"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 67 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::BindCommands()
```

[Разбор связанной реализации](symbols-0910.md#sym-909316)

<a id="sym-909350"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 69 · prototype

```
TSharedRef<FExtender> UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendLevelViewportContextMenu(const TSharedRef<FUICommandList> InCommandList,const TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0910.md#sym-909318)

<a id="sym-909351"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 72 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::ExtendSourcesMenu(TSharedRef<FExtender> Extender,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909320)

<a id="sym-909352"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateSourcesMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 73 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateSourcesMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909321)

<a id="sym-909353"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 74 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::PopulateActorSubMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909322)

<a id="sym-909354"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::Exec_Editor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 78 · prototype

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0910.md#sym-909327)

Комментарий исходника

```
~ Begin FSelfRegisteringExec Interface
```

<a id="sym-909355"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 80 · prototype

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0910.md#sym-909328)

Комментарий исходника

```
~ End FSelfRegisteringExec Interface
```

<a id="sym-909356"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleStopRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 81 · prototype

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleStopRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0910.md#sym-909329)

<a id="sym-909357"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleCancelRecordTakeCommand

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 82 · prototype

```
bool UE::TakeRecorderSources::FTakeRecorderSourcesModule::HandleCancelRecordTakeCommand(UWorld * InWorld,const TCHAR * InStr,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0910.md#sym-909330)

<a id="sym-909358"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 84 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordActors(const TArray<AActor * > & ActorsToRecord,TOptional<ULevelSequence * > LevelSequence,TOptional<ULevelSequence * > RootLevelSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909331)

<a id="sym-909359"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordSelectedActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 85 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::RecordSelectedActors()
```

[Разбор связанной реализации](symbols-0910.md#sym-909332)

<a id="sym-909360"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 88 · prototype

```
void UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnSequencerCreated(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909333)

<a id="sym-909361"></a>

## UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnNewActorReferenceBindingAdded

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesModule.h, строка 91 · prototype

```
UTakeRecorderSource * UE::TakeRecorderSources::FTakeRecorderSourcesModule::OnNewActorReferenceBindingAdded(AActor * InActor,ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909339)

<a id="sym-909362"></a>

## TakeRecorderSourcesUtils::GetSourceWorld

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 26 · function

```
UWorld * TakeRecorderSourcesUtils::GetSourceWorld(ULevelSequence * InSequence)
```

AST · строки 26–65

```
29 Объявляет — UWorld* World = TakesUtils::GetFirstPIEWorld();
31 Если (World)
33   Возвращает World
37 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(InSequence);
38 Перебор — for (auto Source : Sources->GetSources())
40   Если (Source->IsA<UTakeRecorderActorSource>())
42     Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
43     Если (ActorSource->Target.IsValid())
45       Записывает в World значение ActorSource->Target.Get()->GetWorld()
46       Если (World)
48         Возвращает World
55 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
57   Записывает в World значение Context.World()
58   Если (World)
60     Возвращает World
64 Возвращает nullptr
```

<a id="sym-909363"></a>

## TakeRecorderSourcesUtils::IsActorBeingRecorded

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 73 · function

```
bool TakeRecorderSourcesUtils::IsActorBeingRecorded(const UTakeRecorderSource * InSource,AActor * Actor)
```

AST · строки 73–90

```
77 Объявляет — UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(InSource->GetOuter());
78 Перебор — for (UTakeRecorderSource* Source : OwningSources->GetSources())
80   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
82     Если (ActorSource->bEnabled && ActorSource->Target.Get() == Actor)
84       Возвращает true
89 Возвращает false
```

<a id="sym-909364"></a>

## TakeRecorderSourcesUtils::IsActorRecordable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 92 · function

```
bool TakeRecorderSourcesUtils::IsActorRecordable(const AActor * Actor)
```

AST · строки 92–95

```
94 Возвращает !Actor->GetClass()->HasAnyClassFlags(CLASS_NotPlaceable)
```

<a id="sym-909365"></a>

## TakeRecorderSourcesUtils::GetRecordedActorGuid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 105 · function

```
FGuid TakeRecorderSourcesUtils::GetRecordedActorGuid(const UTakeRecorderSource * InSource,class AActor * Actor)
```

AST · строки 105–123

```
109 Объявляет — UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(InSource->GetOuter());
110 Перебор — for (UTakeRecorderSource* Source : OwningSources->GetSources())
112   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
114     Объявляет — AActor* OtherTarget = ActorSource->Target.Get();
115     Если (OtherTarget == Actor)
117       Возвращает ActorSource->GetObjectBindingGuid()
122 Возвращает FGuid()
```

<a id="sym-909366"></a>

## TakeRecorderSourcesUtils::GetRecordedActorAnimationInitialRootTransform

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 129 · function

```
FTransform TakeRecorderSourcesUtils::GetRecordedActorAnimationInitialRootTransform(const UTakeRecorderSource * InSource,class AActor * Actor)
```

AST · строки 129–151

```
131 Объявляет — UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(InSource->GetOuter());
132 Перебор — for (UTakeRecorderSource* Source : OwningSources->GetSources())
134   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
136     Объявляет — AActor* OtherTarget = ActorSource->Target.Get();
137     Если (OtherTarget && Actor && (OtherTarget == Actor || OtherTarget->GetName() == Actor->GetName()))
139       Перебор — for (UMovieSceneTrackRecorder* TrackRecorder : ActorSource->TrackRecorders)
141         Если (TrackRecorder && TrackRecorder->IsA<UMovieSceneAnimationTrackRecorder>())
143           Возвращает CastChecked<UMovieSceneAnimationTrackRecorder>(TrackRecorder)->GetInitialRootTransform()
150 Возвращает FTransform::Identity
```

<a id="sym-909367"></a>

## TakeRecorderSourcesUtils::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 160 · function

```
ULevelSequence * TakeRecorderSourcesUtils::GetLevelSequence(const UTakeRecorderSource * InSource,const AActor * Actor,ULevelSequence * RootLevelSequence)
```

AST · строки 160–181

```
162 Вызывает check(InSource)
163 Объявляет — const UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(InSource->GetOuter());
165 Перебор — for (UTakeRecorderSource* Source : OwningSources->GetSources())
167   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
169     Объявляет — AActor* OtherTarget = ActorSource->Target.Get();
170     Если (OtherTarget && OtherTarget->GetName() == Actor->GetName())
172       Если (ActorSource->TargetLevelSequence != RootLevelSequence)
174         Возвращает ActorSource->TargetLevelSequence
180 Возвращает RootLevelSequence
```

<a id="sym-909368"></a>

## TakeRecorderSourcesUtils::GetLevelSequenceID

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 190 · function

```
FMovieSceneSequenceID TakeRecorderSourcesUtils::GetLevelSequenceID(const UTakeRecorderSource * InSource,class AActor * Actor,ULevelSequence * RootLevelSequence)
```

AST · строки 190–210

```
192 Объявляет — UTakeRecorderSources* OwningSources = CastChecked<UTakeRecorderSources>(InSource->GetOuter());
194 Перебор — for (UTakeRecorderSource* Source : OwningSources->GetSources())
196   Если (UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source))
198     Объявляет — AActor* OtherTarget = ActorSource->Target.Get();
199     Если (OtherTarget && OtherTarget->GetName() == Actor->GetName())
201       Если (ActorSource->TargetLevelSequence != RootLevelSequence)
203         Возвращает ActorSource->GetSequenceID()
209 Возвращает MovieSceneSequenceID::Root
```

<a id="sym-909369"></a>

## TakeRecorderSourcesUtils::StartRecordingActorDuringSession

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderSourcesUtils.h, строка 213 · function

```
UTakeRecorderActorSource * TakeRecorderSourcesUtils::StartRecordingActorDuringSession(AActor * InActor,ULevelSequence * InLevelSequence)
```

AST · строки 213–230

```
215 Если (!IsValid(InActor) || !IsValid(InLevelSequence))
217   Возвращает nullptr
220 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(InLevelSequence);
222 Объявляет — UTakeRecorderActorSource* ActorSource = Sources->AddSource<UTakeRecorderActorSource>();
224 Вызывает ActorSource->SetSourceActor(InActor)
228 Вызывает Sources->StartRecordingSource(TArray<UTakeRecorderSource*>({ ActorSource }), Sources->GetCachedFrameTime())
229 Возвращает ActorSource
```

<a id="sym-909370"></a>

## UTakeRecorderWorldSourceSettings::UTakeRecorderWorldSourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 23 · function

```
UTakeRecorderWorldSourceSettings::UTakeRecorderWorldSourceSettings(const FObjectInitializer & ObjInit)
```

AST · строки 23–30

```
24 Инициализирует — : Super(ObjInit) , bRecordWorldSettings(true) , bAutotrackActors(true) , bAllowEditorOnlyActors(false) , bOnlyRecordMoveableActors(true)
29 Пустое тело функции.
```

<a id="sym-909371"></a>

## UTakeRecorderWorldSourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 33 · function

```
void UTakeRecorderWorldSourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–41

```
35 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
37 Если (HasAnyFlags(RF_ClassDefaultObject))
39   Вызывает SaveConfig()
```

<a id="sym-909372"></a>

## UTakeRecorderWorldSource::UTakeRecorderWorldSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 44 · function

```
UTakeRecorderWorldSource::UTakeRecorderWorldSource(const FObjectInitializer & ObjInit)
```

AST · строки 44–48

```
45 Инициализирует — : Super(ObjInit)
47 Записывает в TrackTint значение FColor(129, 129, 129)
```

<a id="sym-909373"></a>

## UTakeRecorderWorldSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 50 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderWorldSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 50–109

```
52 Объявляет — TArray<UTakeRecorderSource*> NewSources;
54 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(InSequence);
57 Объявляет — UWorld* World = TakeRecorderSourcesUtils::GetSourceWorld(InSequence);
59 Если (!World)
61   Возвращает NewSources
64 Если (bRecordWorldSettings)
66   Объявляет — AWorldSettings* WorldSettings = World ? World->GetWorldSettings() : nullptr;
68   Если (!WorldSettings)
70     Возвращает NewSources
73   Перебор — for (auto Source : Sources->GetSources())
75     Если (Source->IsA<UTakeRecorderActorSource>())
77       Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
78       Если (ActorSource->Target.IsValid())
80         Если (ActorSource->Target.Get() == WorldSettings)
82           Возвращает NewSources
88   Объявляет — UTakeRecorderActorSource* ActorSource = NewObject<UTakeRecorderActorSource>(Sources, UTakeRecorderActorSource::StaticClass(), NAME_None, RF_Transactional);
90   Вызывает ActorSource->SetSourceActor(WorldSettings)
92   Вызывает NewSources.Add(ActorSource)
93   Записывает в WorldSource значение ActorSource
96 Если (bAutotrackActors)
98   Вызывает AutotrackActors(InSequence, World)
99   Перебор — for (const TWeakObjectPtr<UTakeRecorderActorSource>& Source : AutotrackedSources)
101     Если (Source.IsValid())
103       Вызывает NewSources.Add(Source.Get())
108 Возвращает NewSources
```

<a id="sym-909374"></a>

## UTakeRecorderWorldSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 111 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderWorldSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 111–129

```
113 Объявляет — TArray<UTakeRecorderSource*> SourcesToRemove;
115 Если (WorldSource.IsValid())
117   Вызывает SourcesToRemove.Add(WorldSource.Get())
120 Перебор — for (const TWeakObjectPtr<UTakeRecorderActorSource>& Source : AutotrackedSources)
122   Если (Source.IsValid())
124     Вызывает SourcesToRemove.Add(Source.Get())
128 Возвращает SourcesToRemove
```

<a id="sym-909375"></a>

## UTakeRecorderWorldSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 131 · function

```
FText UTakeRecorderWorldSource::GetDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderWorldSource", "Label", "World". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает NSLOCTEXT("UTakeRecorderWorldSource", "Label", "World")
```

<a id="sym-909376"></a>

## UTakeRecorderWorldSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 136 · function

```
FText UTakeRecorderWorldSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderWorldSource", "TakeRecorderDisplayName", "World Recorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает NSLOCTEXT("UTakeRecorderWorldSource", "TakeRecorderDisplayName", "World Recorder")
```

<a id="sym-909377"></a>

## UTakeRecorderWorldSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 141 · function

```
bool UTakeRecorderWorldSource::CanAddSource(UTakeRecorderSources * InSources) const
```

AST · строки 141–151

```
143 Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
145   Если (Source->IsA<UTakeRecorderWorldSource>())
147     Возвращает false
150 Возвращает true
```

<a id="sym-909378"></a>

## UTakeRecorderWorldSource::AutotrackActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 153 · function

```
void UTakeRecorderWorldSource::AutotrackActors(class ULevelSequence * InSequence,UWorld * InWorld)
```

AST · строки 153–225

```
155 Если (!InWorld)
157   Завершает вызов без значения
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (!GEditor)
163     Завершает вызов без значения
169   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InSequence, false);
170   Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
172   Объявляет — TSharedPtr<ISequencer> SequencerPtr = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr;
174   Если (!SequencerPtr.IsValid())
176     Завершает вызов без значения
180 Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(InSequence);
182 Объявляет — TArray<AActor*> ActorsBeingRecorded;
183 Если (WorldSource.IsValid() && WorldSource.Get()->Target.IsValid())
185   Вызывает ActorsBeingRecorded.Add(WorldSource.Get()->Target.Get())
188 Если (Sources)
190   Перебор — for (UTakeRecorderSource* Source : Sources->GetSources())
192     Если (Source->IsA<UTakeRecorderActorSource>())
194       Объявляет — UTakeRecorderActorSource* ActorSource = Cast<UTakeRecorderActorSource>(Source);
195       Если (ActorSource && ActorSource->Target.IsValid())
197         Вызывает ActorsBeingRecorded.Add(ActorSource->Target.Get())
203 Вызывает AutotrackedSources.Reset()
204 Перебор — for (ULevel* Level : InWorld->GetLevels())
206   Если (Level)
208     Перебор — for (AActor* Actor : Level->Actors)
210       Если (Actor && !ActorsBeingRecorded.Contains(Actor))
212         Если (CanRecordActor(Actor))
214           Объявляет — UTakeRecorderActorSource* ActorSource = NewObject<UTakeRecorderActorSource>(Sources, UTakeRecorderActorSource::StaticClass(), NAME_None, RF_Transactional);
216           Вызывает ActorSource->SetSourceActor(Actor)
219           Вызывает AutotrackedSources.Add(ActorSource)
```

<a id="sym-909379"></a>

## UTakeRecorderWorldSource::CanRecordActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Private/TakeRecorderWorldSource.cpp, строка 227 · function

```
bool UTakeRecorderWorldSource::CanRecordActor(AActor * Actor) const
```

AST · строки 227–250

```
229 Если (!::IsValid(Actor))
231   Возвращает false
235 Если (!bAllowEditorOnlyActors && Actor->IsEditorOnly())
237   Возвращает false
241 Если (bOnlyRecordMoveableActors)
243   Если (!Actor->GetRootComponent() || Actor->GetRootComponent()->Mobility == EComponentMobility::Static)
245     Возвращает false
249 Возвращает true
```

<a id="sym-909380"></a>

## UE::TakeRecorderSources::FCanRecordArgs::FCanRecordArgs

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 15 · function

```
UE::TakeRecorderSources::FCanRecordArgs::FCanRecordArgs(TNotNull<UObject * > InObjectToRecord)
```

AST · строки 15–15

```
15 Инициализирует — : ObjectToRecord(InObjectToRecord)
15 Пустое тело функции.
```

<a id="sym-909381"></a>

## UE::TakeRecorderSources::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 17 · prototype

```
UE::TakeRecorderSources::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanRecordDelegate,const FCanRecordArgs &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRecordDelegate,const FCanRecordArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-909382"></a>

## UE::TakeRecorderSources::ITakeRecorderSourcesModule::Get

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 23 · function

```
ITakeRecorderSourcesModule & UE::TakeRecorderSources::ITakeRecorderSourcesModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::GetModuleChecked<ITakeRecorderSourcesModule>(TEXT("TakeRecorderSources"))
```

<a id="sym-909383"></a>

## UE::TakeRecorderSources::ITakeRecorderSourcesModule::IsAvailable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 28 · function

```
bool UE::TakeRecorderSources::ITakeRecorderSourcesModule::IsAvailable()
```

AST · строки 28–31

```
30 Возвращает FModuleManager::Get().IsModuleLoaded("TakeRecorderSources")
```

<a id="sym-909384"></a>

## UE::TakeRecorderSources::ITakeRecorderSourcesModule::RegisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 38 · prototype

```
void UE::TakeRecorderSources::ITakeRecorderSourcesModule::RegisterCanRecordDelegate(FName HandleId,FCanRecordDelegate InDelegate)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909385"></a>

## UE::TakeRecorderSources::ITakeRecorderSourcesModule::UnregisterCanRecordDelegate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/ITakeRecorderSourcesModule.h, строка 39 · prototype

```
void UE::TakeRecorderSources::ITakeRecorderSourcesModule::UnregisterCanRecordDelegate(FName HandleId)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909386"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(ActorSerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-909387"></a>

## UTakeRecorderActorSource::AddSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 142 · prototype

```
UE_API UTakeRecorderSource * UTakeRecorderActorSource::AddSourceForActor(AActor * InActor,UTakeRecorderSources * InSources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909124)

Комментарий исходника

```
Add a take recorder source for the given actor. 

@param InActor The actor to add a source for
@param InSources The sources to add the actor to
@return The added source or the source already present with the same actor
```

<a id="sym-909388"></a>

## UTakeRecorderActorSource::RemoveActorFromSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 151 · prototype

```
UE_API void UTakeRecorderActorSource::RemoveActorFromSources(AActor * InActor,UTakeRecorderSources * InSources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909125)

Комментарий исходника

```
Remove the given actor from TakeRecorderSources.

@param InActor The actor to remove from the sources
@param InSources The sources from where to remove the actor
```

<a id="sym-909389"></a>

## UTakeRecorderActorSource::AllowsSpawnableObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 156 · prototype

```
bool UTakeRecorderActorSource::AllowsSpawnableObjects()
```

[Разбор связанной реализации](symbols-0910.md#sym-909126)

Комментарий исходника

```
External Sequencers can set whether spawnables are allowed for this Take Recorder
```

<a id="sym-909390"></a>

## UTakeRecorderActorSource::SetAllowsSpawnableObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 157 · prototype

```
void UTakeRecorderActorSource::SetAllowsSpawnableObjects(bool bInAllowsSpawnableObjects)
```

[Разбор связанной реализации](symbols-0910.md#sym-909127)

<a id="sym-909391"></a>

## UTakeRecorderActorSource::UTakeRecorderActorSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 160 · prototype

```
UE_API UTakeRecorderActorSource::UTakeRecorderActorSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909128)

<a id="sym-909392"></a>

## UTakeRecorderActorSource::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 163 · prototype

```
UE_API void UTakeRecorderActorSource::Initialize()
```

[Разбор связанной реализации](symbols-0910.md#sym-909131)

Комментарий исходника

```
UTakeRecorderSource Interface
```

<a id="sym-909393"></a>

## UTakeRecorderActorSource::IsValid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 164 · prototype

```
UE_API bool UTakeRecorderActorSource::IsValid() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909132)

<a id="sym-909394"></a>

## UTakeRecorderActorSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 165 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderActorSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909133)

<a id="sym-909395"></a>

## UTakeRecorderActorSource::OnAllSourcesPreRecordingFinished

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 166 · prototype

```
UE_API void UTakeRecorderActorSource::OnAllSourcesPreRecordingFinished()
```

[Разбор связанной реализации](symbols-0910.md#sym-909134)

<a id="sym-909396"></a>

## UTakeRecorderActorSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 167 · prototype

```
UE_API void UTakeRecorderActorSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909137)

<a id="sym-909397"></a>

## UTakeRecorderActorSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 168 · prototype

```
UE_API void UTakeRecorderActorSource::TickRecording(const FQualifiedFrameTime & CurrentSequenceTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909142)

<a id="sym-909398"></a>

## UTakeRecorderActorSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 169 · prototype

```
UE_API void UTakeRecorderActorSource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909143)

<a id="sym-909399"></a>

## UTakeRecorderActorSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 170 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderActorSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909149)

<a id="sym-909400"></a>

## UTakeRecorderActorSource::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 171 · prototype

```
UE_API void UTakeRecorderActorSource::FinalizeRecording()
```

[Разбор связанной реализации](symbols-0910.md#sym-909150)

<a id="sym-909401"></a>

## UTakeRecorderActorSource::GetAdditionalSettingsObjects

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 172 · function

```
TArray<UObject * > UTakeRecorderActorSource::GetAdditionalSettingsObjects() const
```

AST · строки 172–172

```
172 Возвращает TArray<UObject*>(FactorySettings)
```

<a id="sym-909402"></a>

## UTakeRecorderActorSource::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 173 · prototype

```
UE_API FString UTakeRecorderActorSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909203)

<a id="sym-909403"></a>

## UTakeRecorderActorSource::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 174 · prototype

```
UE_API FString UTakeRecorderActorSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909204)

<a id="sym-909404"></a>

## UTakeRecorderActorSource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 175 · prototype

```
UE_API void UTakeRecorderActorSource::AddContentsToFolder(class UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0910.md#sym-909205)

<a id="sym-909405"></a>

## UTakeRecorderActorSource::ShouldCreateFolderForContents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 176 · prototype

```
UE_API bool UTakeRecorderActorSource::ShouldCreateFolderForContents() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909206)

<a id="sym-909406"></a>

## UTakeRecorderActorSource::GetSequenceID

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 177 · function

```
FMovieSceneSequenceID UTakeRecorderActorSource::GetSequenceID() const
```

AST · строки 177–177

```
177 Возвращает TargetSequenceID
```

<a id="sym-909407"></a>

## UTakeRecorderActorSource::AsTrackRecorderHost

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 178 · prototype

```
UE_API const IMovieSceneTrackRecorderHost * UTakeRecorderActorSource::AsTrackRecorderHost() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909191)

<a id="sym-909408"></a>

## UTakeRecorderActorSource::IsActorSourceForActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 179 · prototype

```
UE_API bool UTakeRecorderActorSource::IsActorSourceForActor(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909192)

<a id="sym-909409"></a>

## UTakeRecorderActorSource::OverwriteExistingTrackData

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 180 · prototype

```
UE_API bool UTakeRecorderActorSource::OverwriteExistingTrackData() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909193)

<a id="sym-909410"></a>

## UTakeRecorderActorSource::PreRemove

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 181 · prototype

```
UE_API void UTakeRecorderActorSource::PreRemove()
```

[Разбор связанной реализации](symbols-0910.md#sym-909194)

<a id="sym-909411"></a>

## UTakeRecorderActorSource::SetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 186 · prototype

```
UE_API void UTakeRecorderActorSource::SetSourceActor(TSoftObjectPtr<AActor> InTarget)
```

[Разбор связанной реализации](symbols-0910.md#sym-909197)

Комментарий исходника

```
Set the Target actor that we are going to record. Will reset the Recorded Property Map to defaults.
```

<a id="sym-909412"></a>

## UTakeRecorderActorSource::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 190 · function

```
TSoftObjectPtr<AActor> UTakeRecorderActorSource::GetSourceActor() const
```

AST · строки 190–190

```
190 Возвращает Target
```

<a id="sym-909413"></a>

## UTakeRecorderActorSource::GetAttachRecordBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 194 · function

```
ETakeRecorderAttachRecordBehaviour UTakeRecorderActorSource::GetAttachRecordBehaviour() const
```

Возвращает результат ResolveAttachRecordBehaviour без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает ResolveAttachRecordBehaviour()
```

<a id="sym-909414"></a>

## UTakeRecorderActorSource::SetAttachRecordBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 198 · prototype

```
UE_API void UTakeRecorderActorSource::SetAttachRecordBehaviour(ETakeRecorderAttachRecordBehaviour InAttachRecordBehaviour)
```

[Разбор связанной реализации](symbols-0910.md#sym-909195)

Комментарий исходника

```
Set the current attach record behaviour.
```

<a id="sym-909415"></a>

## UTakeRecorderActorSource::GetRecordParentHierarchy

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 202 · function

```
bool UTakeRecorderActorSource::GetRecordParentHierarchy() const
```

AST · строки 202–202

```
202 Возвращает ResolveAttachRecordBehaviour() == ETakeRecorderAttachRecordBehaviour::Hierarchy
```

<a id="sym-909416"></a>

## UTakeRecorderActorSource::SetRecordParentHierarchy

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 206 · prototype

```
UE_API void UTakeRecorderActorSource::SetRecordParentHierarchy(bool bValue)
```

[Разбор связанной реализации](symbols-0910.md#sym-909196)

Комментарий исходника

```
Set if the parent hierarchy should be recorded or not. Sets AttachRecordBehaviour.
```

<a id="sym-909417"></a>

## UTakeRecorderActorSource::GetObjectBindingGuid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 209 · function

```
FGuid UTakeRecorderActorSource::GetObjectBindingGuid() const
```

AST · строки 209–212

```
211 Возвращает CachedObjectBindingGuid
```

<a id="sym-909418"></a>

## UTakeRecorderActorSource::GetRecordToPossessable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 215 · prototype

```
UE_API bool UTakeRecorderActorSource::GetRecordToPossessable() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909199)

Комментарий исходника

```
Get the record type. If set to project default, gets the type from the project settings
```

<a id="sym-909419"></a>

## UTakeRecorderActorSource::SetIsTemporarySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 218 · prototype

```
void UTakeRecorderActorSource::SetIsTemporarySource(bool bValue)
```

[Разбор связанной реализации](symbols-0910.md#sym-909200)

Комментарий исходника

```
If this source should be cleaned up later.
```

<a id="sym-909420"></a>

## UTakeRecorderActorSource::RebuildRecordedPropertyMap

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 227 · prototype

```
void UTakeRecorderActorSource::RebuildRecordedPropertyMap()
```

[Разбор связанной реализации](symbols-0910.md#sym-909161)

Комментарий исходника

```
Request that we re-build the map of which properties to record. This should only be called when the target Actor is changed as it will
wipe out the users preference for which properties are going to get recorded and default them back to the Project Preferences for that
particular Actor/Component.
```

<a id="sym-909421"></a>

## UTakeRecorderActorSource::RebuildRecordedPropertyMapRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 228 · prototype

```
void UTakeRecorderActorSource::RebuildRecordedPropertyMapRecursive(const FFieldVariant & InObject,UActorRecorderPropertyMap * PropertyMap,const FString & OuterStructPath=FString ())
```

[Разбор связанной реализации](symbols-0910.md#sym-909162)

<a id="sym-909422"></a>

## UTakeRecorderActorSource::GetParentPropertyMapForComponent

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 237 · prototype

```
UActorRecorderPropertyMap * UTakeRecorderActorSource::GetParentPropertyMapForComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909208)

Комментарий исходника

```
Looks at the given component and determines what the parent of this component is. For the root component and Actor Components the
parent will be the root Property Map. For all other components, will attempt to find the Property Map which has a child Property Map
that references the given component.

Used to find which property map a new property map should be added to while respecting the component hierarchy.
```

<a id="sym-909423"></a>

## UTakeRecorderActorSource::GetPropertyMapForComponentRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 240 · prototype

```
UActorRecorderPropertyMap * UTakeRecorderActorSource::GetPropertyMapForComponentRecursive(UActorComponent * InComponent,UActorRecorderPropertyMap * CurrentPropertyMap)
```

[Разбор связанной реализации](symbols-0910.md#sym-909207)

Комментарий исходника

```
Looks through the given Property Map recursively to find a property map which references the given component.
```

<a id="sym-909424"></a>

## UTakeRecorderActorSource::CreateSectionRecordersRecursive

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 247 · prototype

```
void UTakeRecorderActorSource::CreateSectionRecordersRecursive(UObject * ObjectToRecord,UActorRecorderPropertyMap * PropertyMap,TArray<UObject * > & TraversedObjects)
```

[Разбор связанной реализации](symbols-0910.md#sym-909138)

Комментарий исходника

```
This is called when recording starts to generate the Section Recorders for the actor and all components that it currently has,
as well as again during runtime for any newly added components. This instantiates the TrackRecorders needed, but CreateTrack will
not be called until DoCreatePendingTrackRecorders() is called.
```

<a id="sym-909425"></a>

## UTakeRecorderActorSource::UpdateCachedNumberOfRecordedProperties

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 250 · prototype

```
void UTakeRecorderActorSource::UpdateCachedNumberOfRecordedProperties()
```

[Разбор связанной реализации](symbols-0910.md#sym-909163)

Комментарий исходника

```
Update our cached properties for what will be recorded. Done here so the UI doesn't have to iterate through map every frame.
```

<a id="sym-909426"></a>

## UTakeRecorderActorSource::ResolveActorFromSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 253 · prototype

```
FGuid UTakeRecorderActorSource::ResolveActorFromSequence(AActor * InActor,ULevelSequence * CurrentSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909176)

Комментарий исходника

```
Returns the Guid of the Possessable in the specified sequence that represents the given actor, or an invalid Guid if the actor has no object binding in the sequence.
```

<a id="sym-909427"></a>

## UTakeRecorderActorSource::CleanExistingDataFromSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 256 · prototype

```
void UTakeRecorderActorSource::CleanExistingDataFromSequence(const FGuid & ForGuid,ULevelSequence & InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909179)

Комментарий исходника

```
Remove the Possessable data for the given Guid from the sequence. Calls CleanExistingDataFromSequenceImpl afterwards for any other cleanup you may wish to do.
```

<a id="sym-909428"></a>

## UTakeRecorderActorSource::PostProcessTrackRecorders

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 259 · prototype

```
void UTakeRecorderActorSource::PostProcessTrackRecorders(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909153)

Комментарий исходника

```
Called as part of PostRecording before Track Recorders are finalized. Calls PostProcessTrackRecordersImpl afterwards for any other post processing you wish to do before Track recorders are finalized.
```

<a id="sym-909429"></a>

## UTakeRecorderActorSource::EnsureObjectTemplateHasComponent

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 267 · prototype

```
bool UTakeRecorderActorSource::EnsureObjectTemplateHasComponent(UActorComponent * InComponent,UActorComponent * & OutComponent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909154)

Комментарий исходника

```
Ensure that the Object Template this recording is recording into has the specified component. Used to initialize dynamically added components that don't exist in the CDO.
@param InComponent - The component on the object that we want to check to see if it's a new component.
@param OutComponent - The newly duplicated component for the CDO (if any)
@return True if the given component was duplicated and OutComponent is valid.
```

<a id="sym-909430"></a>

## UTakeRecorderActorSource::GetAllComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 274 · prototype

```
void UTakeRecorderActorSource::GetAllComponents(TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList=false)
```

[Разбор связанной реализации](symbols-0910.md#sym-909180)

Комментарий исходника

```
Gets all components (both Scene and Actor) on the recorded Actor.
@param OutArray - Set of components to add found components to.
@param bUpdateReferencedActorList - If true will add any external Actors referenced to the NewReferencedActors list, and possibly print warnings.
```

<a id="sym-909431"></a>

## UTakeRecorderActorSource::GetSceneComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 283 · prototype

```
void UTakeRecorderActorSource::GetSceneComponents(USceneComponent * OnSceneComponent,TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList=false)
```

[Разбор связанной реализации](symbols-0910.md#sym-909181)

Комментарий исходника

```
Gets all Scene components that are a child of the specified component. Use the Root Component if you want all
child components on an actor.
@param OnSceneComponent - The component who's children we look at.
@param OutArray - Set of components to add found components to.
@param bUpdateReferencedActorList - If true will add any external Actors referenced to the NewReferencedActors list, and possibly print warnings.
```

<a id="sym-909432"></a>

## UTakeRecorderActorSource::GetChildSceneComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 288 · prototype

```
void UTakeRecorderActorSource::GetChildSceneComponents(USceneComponent * OnSceneComponent,TSet<TWeakObjectPtr<UActorComponent>> & OutArray,bool bUpdateReferencedActorList=false)
```

[Разбор связанной реализации](symbols-0910.md#sym-909182)

Комментарий исходника

```
Returns the direct children of the specified scene component. Filters for ownership before returning.
```

<a id="sym-909433"></a>

## UTakeRecorderActorSource::GetActorComponents

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 293 · prototype

```
void UTakeRecorderActorSource::GetActorComponents(AActor * OnActor,TSet<TWeakObjectPtr<UActorComponent>> & OutArray) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909183)

Комментарий исходника

```
Gets all Actor components on the recorded actor, not including Scene components.
```

<a id="sym-909434"></a>

## UTakeRecorderActorSource::CreateNewActorSourceForReferencedActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 300 · prototype

```
void UTakeRecorderActorSource::CreateNewActorSourceForReferencedActors()
```

[Разбор связанной реализации](symbols-0910.md#sym-909184)

Комментарий исходника

```
Iterates through the NewReferencedActors set and creates a new UTakeRecorderActorSource for each one. Only creates
a new source if that actor is not already being recorded by another Actor Source, will not create an Actor source 
for the actor we currently target.
```

<a id="sym-909435"></a>

## UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 303 · prototype

```
void UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced()
```

[Разбор связанной реализации](symbols-0910.md#sym-909135)

<a id="sym-909436"></a>

## UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 310 · prototype

```
void UTakeRecorderActorSource::EnsureParentHierarchyIsReferenced(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909136)

Комментарий исходника

```
Walks the hierarchy of the Target actor and the given sequence to ensure all parents have been added to the NewReferencedActors set.
This allows us to ensure that we can record transforms in local space as all parents will be recorded and we can rebuild
the hierarchy through Attach Tracks in Sequencer.
```

<a id="sym-909437"></a>

## UTakeRecorderActorSource::IsOtherActorBeingRecorded

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 314 · prototype

```
UE_API bool UTakeRecorderActorSource::IsOtherActorBeingRecorded(AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909185)

Комментарий исходника

```
Returns true if the other actor is also being recorded by the owning UTakeRecorderSources. Useful for checking if we're recording something we own is attached to.
```

<a id="sym-909438"></a>

## UTakeRecorderActorSource::GetRecordedActorGuid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 316 · prototype

```
UE_API FGuid UTakeRecorderActorSource::GetRecordedActorGuid(class AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909186)

Комментарий исходника

```
Returns a valid guid if the other actor is also being recorded by the owning UTakeRecorderSources. Useful for knowing the guid of that Actor without knowing if it's a Possessable or a Spawnable.
```

<a id="sym-909439"></a>

## UTakeRecorderActorSource::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 318 · prototype

```
UE_API ULevelSequence * UTakeRecorderActorSource::GetLevelSequence(const AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0910.md#sym-909187)

Комментарий исходника

```
Returns active level sequence for the given Actor
```

<a id="sym-909440"></a>

## UTakeRecorderActorSource::GetLevelSequenceID

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 320 · prototype

```
UE_API FMovieSceneSequenceID UTakeRecorderActorSource::GetLevelSequenceID(class AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0910.md#sym-909189)

Комментарий исходника

```
Returns id of the active level sequence for the given Actor
```

<a id="sym-909441"></a>

## UTakeRecorderActorSource::GetTrackRecorderSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 322 · prototype

```
UE_API FTrackRecorderSettings UTakeRecorderActorSource::GetTrackRecorderSettings() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909190)

Комментарий исходника

```
Returns generic track recorder settings
```

<a id="sym-909442"></a>

## UTakeRecorderActorSource::GetRecordedActorAnimationInitialRootTransform

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 324 · prototype

```
UE_API FTransform UTakeRecorderActorSource::GetRecordedActorAnimationInitialRootTransform(class AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909188)

Комментарий исходника

```
Returns offset that may get set when recording a skeletal mesh animation. Needed to correctly transform attached children
```

<a id="sym-909443"></a>

## UTakeRecorderActorSource::GetRootLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 326 · function

```
ULevelSequence * UTakeRecorderActorSource::GetRootLevelSequence() const
```

AST · строки 326–326

```
326 Возвращает RootLevelSequence
```

<a id="sym-909444"></a>

## UTakeRecorderActorSource::InitializeFactorySettingsObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 330 · prototype

```
void UTakeRecorderActorSource::InitializeFactorySettingsObject(TSubclassOf<UMovieSceneTrackRecorderSettings> InClass)
```

[Разбор связанной реализации](symbols-0910.md#sym-909201)

Комментарий исходника

```
Initializes an instance of the specified class if we don't already have it in our Settings array.
```

<a id="sym-909445"></a>

## UTakeRecorderActorSource::GetSettingsObjectForFactory

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 332 · prototype

```
UMovieSceneTrackRecorderSettings * UTakeRecorderActorSource::GetSettingsObjectForFactory(TSubclassOf<UMovieSceneTrackRecorderSettings> InClass) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909202)

Комментарий исходника

```
Gets the already initialized instance of the specified class from the Settings array.
```

<a id="sym-909446"></a>

## UTakeRecorderActorSource::PostProcessCreatedObjectTemplateImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 335 · prototype

```
UE_API void UTakeRecorderActorSource::PostProcessCreatedObjectTemplateImpl(AActor * ObjectTemplate)
```

[Разбор связанной реализации](symbols-0910.md#sym-909177)

Комментарий исходника

```
This is called after a Spawnable object template is created. Use this to modify any settings on the template object that need to be changed (ie: disabling auto-possession of pawns).
```

<a id="sym-909447"></a>

## UTakeRecorderActorSource::CleanExistingDataFromSequenceImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 336 · function

```
void UTakeRecorderActorSource::CleanExistingDataFromSequenceImpl(const FGuid & ForGuid,ULevelSequence & InSequence)
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-909448"></a>

## UTakeRecorderActorSource::PostProcessTrackRecordersImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 337 · function

```
void UTakeRecorderActorSource::PostProcessTrackRecordersImpl()
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-909449"></a>

## UTakeRecorderActorSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 342 · prototype

```
UE_API void UTakeRecorderActorSource::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909155)

<a id="sym-909450"></a>

## UTakeRecorderActorSource::PostEditUndo

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 343 · prototype

```
UE_API void UTakeRecorderActorSource::PostEditUndo()
```

[Разбор связанной реализации](symbols-0910.md#sym-909156)

<a id="sym-909451"></a>

## UTakeRecorderActorSource::PostLoad

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 346 · prototype

```
UE_API void UTakeRecorderActorSource::PostLoad()
```

[Разбор связанной реализации](symbols-0910.md#sym-909157)

<a id="sym-909452"></a>

## UTakeRecorderActorSource::PostDuplicate

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 347 · prototype

```
UE_API void UTakeRecorderActorSource::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0910.md#sym-909158)

<a id="sym-909453"></a>

## UTakeRecorderActorSource::PostInitProperties

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 348 · prototype

```
UE_API void UTakeRecorderActorSource::PostInitProperties()
```

[Разбор связанной реализации](symbols-0910.md#sym-909159)

<a id="sym-909454"></a>

## UTakeRecorderActorSource::BeginDestroy

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 349 · prototype

```
UE_API void UTakeRecorderActorSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0910.md#sym-909160)

<a id="sym-909455"></a>

## UTakeRecorderActorSource::CleanupAttachedDelegates

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 354 · prototype

```
void UTakeRecorderActorSource::CleanupAttachedDelegates()
```

[Разбор связанной реализации](symbols-0910.md#sym-909164)

Комментарий исходника

```
Cleanup any attached delegates this source is connected to.
```

<a id="sym-909456"></a>

## UTakeRecorderActorSource::HandleActorAttached

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 361 · prototype

```
void UTakeRecorderActorSource::HandleActorAttached(AActor * InChild,const AActor * InParent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909165)

Комментарий исходника

```
Functions for handling when actors are attached or detatched in the level.
```

<a id="sym-909457"></a>

## UTakeRecorderActorSource::HandleActorDetached

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 362 · prototype

```
void UTakeRecorderActorSource::HandleActorDetached(AActor * InChild,const AActor * InParent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909167)

<a id="sym-909458"></a>

## UTakeRecorderActorSource::ResolveAttachRecordBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 365 · prototype

```
ETakeRecorderAttachRecordBehaviour UTakeRecorderActorSource::ResolveAttachRecordBehaviour() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909168)

<a id="sym-909459"></a>

## UTakeRecorderActorSource::ResolveSpawnableOverwriteBehaviour

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 366 · prototype

```
ETakeRecorderSpawnableOverwriteBehavior UTakeRecorderActorSource::ResolveSpawnableOverwriteBehaviour() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909169)

<a id="sym-909460"></a>

## UTakeRecorderActorSource::ResolveRecordType

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 367 · prototype

```
ETakeRecorderActorRecordType UTakeRecorderActorSource::ResolveRecordType() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909170)

<a id="sym-909461"></a>

## UTakeRecorderActorSource::CheckIfBindingCanBeReused

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 369 · prototype

```
bool UTakeRecorderActorSource::CheckIfBindingCanBeReused(const UE::TakesCore::FActorSequenceInformation & SequenceInfo) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909198)

<a id="sym-909462"></a>

## UTakeRecorderActorSource::GetDisplayIconImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 371 · prototype

```
UE_API const FSlateBrush * UTakeRecorderActorSource::GetDisplayIconImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909171)

<a id="sym-909463"></a>

## UTakeRecorderActorSource::GetCategoryTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 372 · prototype

```
UE_API FText UTakeRecorderActorSource::GetCategoryTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909174)

<a id="sym-909464"></a>

## UTakeRecorderActorSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 373 · prototype

```
UE_API FText UTakeRecorderActorSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909172)

<a id="sym-909465"></a>

## UTakeRecorderActorSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 374 · prototype

```
UE_API FText UTakeRecorderActorSource::GetDescriptionTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909175)

<a id="sym-909466"></a>

## UTakeRecorderActorSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 375 · prototype

```
UE_API FText UTakeRecorderActorSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909173)

<a id="sym-909467"></a>

## UTakeRecorderActorSource::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 377 · prototype

```
void UTakeRecorderActorSource::ProcessRecordedTimes(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909146)

<a id="sym-909468"></a>

## UTakeRecorderActorSource::GetBestTrackRecorderEditorSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 380 · prototype

```
UMovieSceneAnimationTrackRecorderEditorSettings * UTakeRecorderActorSource::GetBestTrackRecorderEditorSettings() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909147)

Комментарий исходника

```
Return either instance or global animation track recorder editor settings.
```

<a id="sym-909469"></a>

## UTakeRecorderActorSource::DoCreatePendingTrackRecorders

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 383 · prototype

```
void UTakeRecorderActorSource::DoCreatePendingTrackRecorders()
```

[Разбор связанной реализации](symbols-0910.md#sym-909148)

Комментарий исходника

```
Create all pending TrackRecorders.
```

<a id="sym-909470"></a>

## UTakeRecorderActorSource::TryRecoverTarget

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 386 · prototype

```
void UTakeRecorderActorSource::TryRecoverTarget(const ULevelSequence * InSequenceToSkip=nullptr,const ULevelSequence * InRootSequenceToSkip=nullptr)
```

[Разбор связанной реализации](symbols-0910.md#sym-909130)

Комментарий исходника

```
Attempt to recover the target actor with most current actor. Generally used to repair sequencer spawnable targets.
```

<a id="sym-909471"></a>

## UTakeRecorderActorSource::TickRecovery

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderActorSource.h, строка 389 · prototype

```
bool UTakeRecorderActorSource::TickRecovery(float DeltaTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909129)

Комментарий исходника

```
Ticker callback: calls TryRecoverTarget while Target is invalid and CachedActorLabel is set.
```

<a id="sym-909472"></a>

## UTakeRecorderCameraCutSource::UTakeRecorderCameraCutSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 25 · prototype

```
UE_API UTakeRecorderCameraCutSource::UTakeRecorderCameraCutSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909209)

<a id="sym-909473"></a>

## UTakeRecorderCameraCutSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 30 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderCameraCutSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909210)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909474"></a>

## UTakeRecorderCameraCutSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 31 · prototype

```
UE_API void UTakeRecorderCameraCutSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909211)

<a id="sym-909475"></a>

## UTakeRecorderCameraCutSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 32 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderCameraCutSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909212)

<a id="sym-909476"></a>

## UTakeRecorderCameraCutSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 33 · prototype

```
UE_API FText UTakeRecorderCameraCutSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909213)

<a id="sym-909477"></a>

## UTakeRecorderCameraCutSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 34 · prototype

```
UE_API FText UTakeRecorderCameraCutSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909214)

<a id="sym-909478"></a>

## UTakeRecorderCameraCutSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 36 · function

```
bool UTakeRecorderCameraCutSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-909479"></a>

## UTakeRecorderCameraCutSource::FCameraCutData::FCameraCutData

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderCameraCutSource.h, строка 50 · function

```
UTakeRecorderCameraCutSource::FCameraCutData::FCameraCutData(FGuid InGuid,FMovieSceneSequenceID InSequenceID,FQualifiedFrameTime InTime)
```

AST · строки 50–53

```
51 Инициализирует — : Guid(InGuid) , SequenceID(InSequenceID) , Time(InTime)
53 Пустое тело функции.
```

<a id="sym-909480"></a>

## UTakeRecorderLevelSequenceSource::UTakeRecorderLevelSequenceSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 22 · prototype

```
UE_API UTakeRecorderLevelSequenceSource::UTakeRecorderLevelSequenceSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909215)

<a id="sym-909481"></a>

## UTakeRecorderLevelSequenceSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 30 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderLevelSequenceSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909216)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909482"></a>

## UTakeRecorderLevelSequenceSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 31 · prototype

```
UE_API void UTakeRecorderLevelSequenceSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909217)

<a id="sym-909483"></a>

## UTakeRecorderLevelSequenceSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 32 · prototype

```
UE_API void UTakeRecorderLevelSequenceSource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909218)

<a id="sym-909484"></a>

## UTakeRecorderLevelSequenceSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 33 · prototype

```
UE_API FText UTakeRecorderLevelSequenceSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909219)

<a id="sym-909485"></a>

## UTakeRecorderLevelSequenceSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 34 · prototype

```
UE_API FText UTakeRecorderLevelSequenceSource::GetDescriptionTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909221)

<a id="sym-909486"></a>

## UTakeRecorderLevelSequenceSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 35 · prototype

```
UE_API FText UTakeRecorderLevelSequenceSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909220)

<a id="sym-909487"></a>

## UTakeRecorderLevelSequenceSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelSequenceSource.h, строка 38 · function

```
bool UTakeRecorderLevelSequenceSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-909488"></a>

## UTakeRecorderLevelVisibilitySourceSettings::UTakeRecorderLevelVisibilitySourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 19 · prototype

```
UE_API UTakeRecorderLevelVisibilitySourceSettings::UTakeRecorderLevelVisibilitySourceSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909222)

<a id="sym-909489"></a>

## UTakeRecorderLevelVisibilitySourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 22 · prototype

```
UE_API void UTakeRecorderLevelVisibilitySourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909223)

<a id="sym-909490"></a>

## UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 26 · prototype

```
UE_API FString UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909224)

Комментарий исходника

```
UTakeRecorderSource Interface
```

<a id="sym-909491"></a>

## UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 27 · prototype

```
UE_API FString UTakeRecorderLevelVisibilitySourceSettings::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909225)

<a id="sym-909492"></a>

## UTakeRecorderLevelVisibilitySource::UTakeRecorderLevelVisibilitySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 42 · prototype

```
UE_API UTakeRecorderLevelVisibilitySource::UTakeRecorderLevelVisibilitySource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909226)

<a id="sym-909493"></a>

## UTakeRecorderLevelVisibilitySource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 47 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderLevelVisibilitySource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909227)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909494"></a>

## UTakeRecorderLevelVisibilitySource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 48 · prototype

```
UE_API void UTakeRecorderLevelVisibilitySource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909228)

<a id="sym-909495"></a>

## UTakeRecorderLevelVisibilitySource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 49 · prototype

```
UE_API void UTakeRecorderLevelVisibilitySource::AddContentsToFolder(class UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0910.md#sym-909229)

<a id="sym-909496"></a>

## UTakeRecorderLevelVisibilitySource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 50 · prototype

```
UE_API FText UTakeRecorderLevelVisibilitySource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909230)

<a id="sym-909497"></a>

## UTakeRecorderLevelVisibilitySource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 51 · prototype

```
UE_API FText UTakeRecorderLevelVisibilitySource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909231)

<a id="sym-909498"></a>

## UTakeRecorderLevelVisibilitySource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderLevelVisibilitySource.h, строка 52 · prototype

```
UE_API bool UTakeRecorderLevelVisibilitySource::CanAddSource(UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909232)

<a id="sym-909499"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNotifySourcesOfDeviceChange,int)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNotifySourcesOfDeviceChange,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-909500"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAudioInputDevicePropertyChanged,const FAudioInputDeviceProperty &,InAudioInputDevice)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioInputDevicePropertyChanged,const FAudioInputDeviceProperty &,InAudioInputDevice). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-909501"></a>

## UTakeRecorderMicrophoneAudioManager::UTakeRecorderMicrophoneAudioManager

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 33 · prototype

```
UE_API UTakeRecorderMicrophoneAudioManager::UTakeRecorderMicrophoneAudioManager(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909233)

<a id="sym-909502"></a>

## UTakeRecorderMicrophoneAudioManager::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 37 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909235)

<a id="sym-909503"></a>

## UTakeRecorderMicrophoneAudioManager::EnumerateAudioDevices

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 43 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::EnumerateAudioDevices(bool InForceRefresh=false)
```

[Разбор связанной реализации](symbols-0910.md#sym-909238)

Комментарий исходника

```
Enumerates the audio devices present on the current machine
```

<a id="sym-909504"></a>

## UTakeRecorderMicrophoneAudioManager::GetDeviceChannelCount

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 47 · prototype

```
UE_API int32 UTakeRecorderMicrophoneAudioManager::GetDeviceChannelCount()
```

[Разбор связанной реализации](symbols-0910.md#sym-909243)

Комментарий исходника

```
Returns input channel count for currently selected audio device
```

<a id="sym-909505"></a>

## UTakeRecorderMicrophoneAudioManager::GetAudioInputDevice

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 56 · prototype

```
UE_API FAudioInputDeviceProperty UTakeRecorderMicrophoneAudioManager::GetAudioInputDevice() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909236)

Комментарий исходника

```
Returns the currently configured audio input device settings (device id, buffer size, default-device flag, cached device list).
```

<a id="sym-909506"></a>

## UTakeRecorderMicrophoneAudioManager::SetAudioInputDevice

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 64 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::SetAudioInputDevice(const FAudioInputDeviceProperty & InAudioInputDevice)
```

[Разбор связанной реализации](symbols-0910.md#sym-909237)

Комментарий исходника

```
Sets the audio input device settings and notifies dependents — broadcasts OnNotifySourcesOfDeviceChange (so
every microphone source re-evaluates its channel) and OnAudioInputDeviceChanged (so UI customizations refresh).
Saves config when invoked on the CDO (the canonical instance returned by GetMutableDefault<>).
```

<a id="sym-909507"></a>

## UTakeRecorderMicrophoneAudioManager::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 70 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::StartRecording(int32 InChannelCount)
```

[Разбор связанной реализации](symbols-0910.md#sym-909239)

Комментарий исходника

```
Calls StartRecording on the AudioRecorder object. This is called multiple times (once for each
 microphone source, however, only the first call triggers the call to AudioRecorder.
```

<a id="sym-909508"></a>

## UTakeRecorderMicrophoneAudioManager::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 75 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::StopRecording()
```

[Разбор связанной реализации](symbols-0910.md#sym-909240)

Комментарий исходника

```
Calls StopRecording on the AudioRecorder object. This is called multiple times (once for each
microphone source, however, only the first call triggers the call to AudioRecorder.
```

<a id="sym-909509"></a>

## UTakeRecorderMicrophoneAudioManager::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 80 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::FinalizeRecording()
```

[Разбор связанной реализации](symbols-0910.md#sym-909242)

Комментарий исходника

```
Calls FinalizeRecording on the AudioRecorder object. This is called multiple times (once for each
 microphone source, however, only the first call triggers the call to AudioRecorder.
```

<a id="sym-909510"></a>

## UTakeRecorderMicrophoneAudioManager::GetRecordedSoundWave

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 84 · prototype

```
UE_API TObjectPtr<class USoundWave> UTakeRecorderMicrophoneAudioManager::GetRecordedSoundWave(const FTakeRecorderAudioSourceSettings & InSourceSettings)
```

[Разбор связанной реализации](symbols-0910.md#sym-909241)

Комментарий исходника

```
Fetches the USoundWave for this source after a Take has been recorded
```

<a id="sym-909511"></a>

## UTakeRecorderMicrophoneAudioManager::GetOnNotifySourcesOfDeviceChange

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 88 · function

```
FOnNotifySourcesOfDeviceChange & UTakeRecorderMicrophoneAudioManager::GetOnNotifySourcesOfDeviceChange()
```

Границы Ctags · строки 88–88

```
88 Возвращает OnNotifySourcesOfDeviceChange
```

<a id="sym-909512"></a>

## UTakeRecorderMicrophoneAudioManager::CreateAudioRecorderObject

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 101 · prototype

```
UE_API TUniquePtr<IAudioCaptureEditor> UTakeRecorderMicrophoneAudioManager::CreateAudioRecorderObject()
```

[Разбор связанной реализации](symbols-0910.md#sym-909234)

Комментарий исходника

```
Calls factory to create the AudioRecorder object
```

<a id="sym-909513"></a>

## UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 105 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioManager::BuildDeviceInfoArray()
```

[Разбор связанной реализации](symbols-0910.md#sym-909245)

Комментарий исходника

```
Builds the list of audio devices which will be used in the device menu
```

<a id="sym-909514"></a>

## UTakeRecorderMicrophoneAudioManager::IsAudioDeviceAvailable

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioManager.h, строка 108 · prototype

```
UE_API bool UTakeRecorderMicrophoneAudioManager::IsAudioDeviceAvailable(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-0910.md#sym-909244)

Комментарий исходника

```
Returns whether audio device with given Id was found during enumeration
```

<a id="sym-909515"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::UTakeRecorderMicrophoneAudioSourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 29 · prototype

```
UE_API UTakeRecorderMicrophoneAudioSourceSettings::UTakeRecorderMicrophoneAudioSourceSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909248)

<a id="sym-909516"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 32 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909249)

<a id="sym-909517"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 36 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909250)

Комментарий исходника

```
UTakeRecorderSource Interface
```

<a id="sym-909518"></a>

## UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 37 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSourceSettings::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909251)

<a id="sym-909519"></a>

## UTakeRecorderMicrophoneAudioSource::UTakeRecorderMicrophoneAudioSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 84 · prototype

```
UE_API UTakeRecorderMicrophoneAudioSource::UTakeRecorderMicrophoneAudioSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909252)

<a id="sym-909520"></a>

## UTakeRecorderMicrophoneAudioSource::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 88 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909255)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-909521"></a>

## UTakeRecorderMicrophoneAudioSource::Initialize

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 111 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::Initialize()
```

[Разбор связанной реализации](symbols-0910.md#sym-909254)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909522"></a>

## UTakeRecorderMicrophoneAudioSource::GetSubsceneTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 112 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909263)

<a id="sym-909523"></a>

## UTakeRecorderMicrophoneAudioSource::GetSubsceneAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 113 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909264)

<a id="sym-909524"></a>

## UTakeRecorderMicrophoneAudioSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 114 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderMicrophoneAudioSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909266)

<a id="sym-909525"></a>

## UTakeRecorderMicrophoneAudioSource::StartRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 115 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909268)

<a id="sym-909526"></a>

## UTakeRecorderMicrophoneAudioSource::TickRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 116 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909269)

<a id="sym-909527"></a>

## UTakeRecorderMicrophoneAudioSource::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 117 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909270)

<a id="sym-909528"></a>

## UTakeRecorderMicrophoneAudioSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 118 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderMicrophoneAudioSource::PostRecording(ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909271)

<a id="sym-909529"></a>

## UTakeRecorderMicrophoneAudioSource::FinalizeRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 119 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::FinalizeRecording()
```

[Разбор связанной реализации](symbols-0910.md#sym-909272)

<a id="sym-909530"></a>

## UTakeRecorderMicrophoneAudioSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 120 · prototype

```
UE_API FText UTakeRecorderMicrophoneAudioSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909275)

<a id="sym-909531"></a>

## UTakeRecorderMicrophoneAudioSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 121 · prototype

```
UE_API FText UTakeRecorderMicrophoneAudioSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909276)

<a id="sym-909532"></a>

## UTakeRecorderMicrophoneAudioSource::AddContentsToFolder

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 123 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::AddContentsToFolder(class UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0910.md#sym-909267)

<a id="sym-909533"></a>

## UTakeRecorderMicrophoneAudioSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 124 · prototype

```
UE_API bool UTakeRecorderMicrophoneAudioSource::CanAddSource(UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909277)

<a id="sym-909534"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioTrackName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 128 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::GetAudioTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909260)

Комментарий исходника

```
Returns track display name, replacing any tokens if needed
```

<a id="sym-909535"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 130 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::GetAudioAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909261)

Комментарий исходника

```
Returns the fully expanded asset name
```

<a id="sym-909536"></a>

## UTakeRecorderMicrophoneAudioSource::SetAudioDeviceChannelCount

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 133 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::SetAudioDeviceChannelCount(int32 InChannelCount)
```

[Разбор связанной реализации](symbols-0910.md#sym-909259)

Комментарий исходника

```
Sets the channel count supported by the currently selected audio device.
```

<a id="sym-909537"></a>

## UTakeRecorderMicrophoneAudioSource::OnNotifySourcesOfDeviceChange

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 135 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::OnNotifySourcesOfDeviceChange(int32 InChannelCount)
```

[Разбор связанной реализации](symbols-0910.md#sym-909257)

Комментарий исходника

```
Delegate which receives notifications when the audio input device changes.
```

<a id="sym-909538"></a>

## UTakeRecorderMicrophoneAudioSource::GetAudioInputManager

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 140 · prototype

```
UE_API UTakeRecorderMicrophoneAudioManager * UTakeRecorderMicrophoneAudioSource::GetAudioInputManager()
```

[Разбор связанной реализации](symbols-0910.md#sym-909256)

Комментарий исходника

```
Helper function for getting a pointer to the AudioInputManger object.
```

<a id="sym-909539"></a>

## UTakeRecorderMicrophoneAudioSource::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 143 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::ProcessRecordedTimes(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909273)

Комментарий исходника

```
Parses recorded timecode values
```

<a id="sym-909540"></a>

## UTakeRecorderMicrophoneAudioSource::GetChannelsInUse

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 146 · prototype

```
UE_API TUniquePtr<TArray<bool>> UTakeRecorderMicrophoneAudioSource::GetChannelsInUse(const int32 InDeviceChannelCount)
```

[Разбор связанной реализации](symbols-0910.md#sym-909258)

Комментарий исходника

```
Returns an array of booleans indicating which channel indexes are currently in use
```

<a id="sym-909541"></a>

## UTakeRecorderMicrophoneAudioSource::GetRecordedSoundWave

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 148 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::GetRecordedSoundWave(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909274)

Комментарий исходника

```
Fetches the USoundWave for this source after a Take has been recorded
```

<a id="sym-909542"></a>

## UTakeRecorderMicrophoneAudioSource::SetCurrentInputChannel

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 150 · prototype

```
UE_API void UTakeRecorderMicrophoneAudioSource::SetCurrentInputChannel(int32 InChannelNumber)
```

[Разбор связанной реализации](symbols-0910.md#sym-909278)

Комментарий исходника

```
Called when the user selects a new channel in the combobox for this source
```

<a id="sym-909543"></a>

## UTakeRecorderMicrophoneAudioSource::IsTrackAssociatedWithAnySource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 153 · prototype

```
UE_API bool UTakeRecorderMicrophoneAudioSource::IsTrackAssociatedWithAnySource(UMovieSceneAudioTrack * InAudioTrack)
```

[Разбор связанной реализации](symbols-0910.md#sym-909279)

Комментарий исходника

```
Returns whether given track is being used by any other source
```

<a id="sym-909544"></a>

## UTakeRecorderMicrophoneAudioSource::GetUniqueAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 156 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::GetUniqueAudioAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909262)

Комментарий исходника

```
Build asset name, appending channel name if needed for uniqueness
```

<a id="sym-909545"></a>

## UTakeRecorderMicrophoneAudioSource::CreateUniqueAudioAssetName

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 159 · prototype

```
UE_API FString UTakeRecorderMicrophoneAudioSource::CreateUniqueAudioAssetName(ULevelSequence * InSequence,UTakeRecorderSources * InSources,const FString & InAssetName,const int32 InChannelNumber)
```

[Разбор связанной реализации](symbols-0910.md#sym-909280)

Комментарий исходника

```
Static, parameterized helper function for buidling unique asset names
```

<a id="sym-909546"></a>

## UTakeRecorderMicrophoneAudioSource::TryEvaluateTokenString

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 162 · prototype

```
UE_API bool UTakeRecorderMicrophoneAudioSource::TryEvaluateTokenString(const FString & InString,const ULevelSequence * InSequence,FString & OutString) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909281)

Комментарий исходника

```
Evaluate our tokens and automatically create an appropriate context.
```

<a id="sym-909547"></a>

## UTakeRecorderMicrophoneAudioSource::DoAudioSetup

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderMicrophoneAudioSource.h, строка 165 · prototype

```
void UTakeRecorderMicrophoneAudioSource::DoAudioSetup()
```

[Разбор связанной реализации](symbols-0910.md#sym-909253)

<a id="sym-909548"></a>

## UTakeRecorderNearbySpawnedActorSource::UTakeRecorderNearbySpawnedActorSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 23 · prototype

```
UE_API UTakeRecorderNearbySpawnedActorSource::UTakeRecorderNearbySpawnedActorSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909282)

<a id="sym-909549"></a>

## UTakeRecorderNearbySpawnedActorSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 40 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderNearbySpawnedActorSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909283)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909550"></a>

## UTakeRecorderNearbySpawnedActorSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 41 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderNearbySpawnedActorSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909284)

<a id="sym-909551"></a>

## UTakeRecorderNearbySpawnedActorSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 42 · prototype

```
UE_API FText UTakeRecorderNearbySpawnedActorSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909285)

<a id="sym-909552"></a>

## UTakeRecorderNearbySpawnedActorSource::GetDescriptionTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 43 · prototype

```
UE_API FText UTakeRecorderNearbySpawnedActorSource::GetDescriptionTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909287)

<a id="sym-909553"></a>

## UTakeRecorderNearbySpawnedActorSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 44 · prototype

```
UE_API FText UTakeRecorderNearbySpawnedActorSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909286)

<a id="sym-909554"></a>

## UTakeRecorderNearbySpawnedActorSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 46 · function

```
bool UTakeRecorderNearbySpawnedActorSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-909555"></a>

## UTakeRecorderNearbySpawnedActorSource::HandleActorSpawned

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 49 · prototype

```
void UTakeRecorderNearbySpawnedActorSource::HandleActorSpawned(AActor * Actor,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0910.md#sym-909289)

Комментарий исходника

```
Handle actors being spawned
```

<a id="sym-909556"></a>

## UTakeRecorderNearbySpawnedActorSource::IsActorValid

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderNearbySpawnedActorSource.h, строка 52 · prototype

```
bool UTakeRecorderNearbySpawnedActorSource::IsActorValid(AActor * Actor)
```

[Разбор связанной реализации](symbols-0910.md#sym-909288)

Комментарий исходника

```
Is this actor valid for recording? Is it close enough? Is it a filtered type?
```

<a id="sym-909557"></a>

## UTakeRecorderPlayerSource::UTakeRecorderPlayerSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 21 · prototype

```
UE_API UTakeRecorderPlayerSource::UTakeRecorderPlayerSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909290)

<a id="sym-909558"></a>

## UTakeRecorderPlayerSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 26 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderPlayerSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909291)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909559"></a>

## UTakeRecorderPlayerSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 27 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderPlayerSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909292)

<a id="sym-909560"></a>

## UTakeRecorderPlayerSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 28 · prototype

```
UE_API FText UTakeRecorderPlayerSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909293)

<a id="sym-909561"></a>

## UTakeRecorderPlayerSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 29 · prototype

```
UE_API FText UTakeRecorderPlayerSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909294)

<a id="sym-909562"></a>

## UTakeRecorderPlayerSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 30 · prototype

```
UE_API bool UTakeRecorderPlayerSource::CanAddSource(UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909295)

<a id="sym-909563"></a>

## UTakeRecorderPlayerSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderPlayerSource.h, строка 33 · function

```
bool UTakeRecorderPlayerSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-909564"></a>

## TakeRecorderSourceHelpers::AddActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderSourceHelpers.h, строка 24 · prototype

```
void TakeRecorderSourceHelpers::AddActorSources(UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRecord,bool bReduceKeys=true,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0910.md#sym-909296)

Комментарий исходника

```
Adds a number of actors to the set of sources to record from.

@param TakeRecorderSources The list of sources used for the current take. 
@param ActorsToRecord The list of Actors that should be added to Sources. Note that this can include ALevelSequenceActors.
@param bReduceKeys Enable/disable key reduction on all the sources registered
@param bShowProgress Enable/disable the dialog box showing progress for the potentially slow parts of finalizing the take
```

<a id="sym-909565"></a>

## TakeRecorderSourceHelpers::RemoveActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderSourceHelpers.h, строка 35 · prototype

```
void TakeRecorderSourceHelpers::RemoveActorSources(UTakeRecorderSources * TakeRecorderSources,TArrayView<AActor * const> ActorsToRemove)
```

[Разбор связанной реализации](symbols-0910.md#sym-909297)

Комментарий исходника

```
Remove specific actors as a source.
@param TakeRecorderSources The list of sources used for the current take. 
@param ActorsToRemove The list of Actors to be removed from Sources.
```

<a id="sym-909566"></a>

## TakeRecorderSourceHelpers::RemoveAllActorSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderSourceHelpers.h, строка 40 · prototype

```
void TakeRecorderSourceHelpers::RemoveAllActorSources(UTakeRecorderSources * Sources)
```

[Разбор связанной реализации](symbols-0910.md#sym-909298)

Комментарий исходника

```
Removes all sources from a list of sources to record from.
```

<a id="sym-909567"></a>

## TakeRecorderSourceHelpers::GetSourceActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderSourceHelpers.h, строка 47 · prototype

```
AActor * TakeRecorderSourceHelpers::GetSourceActor(UTakeRecorderSource * Source)
```

[Разбор связанной реализации](symbols-0910.md#sym-909299)

Комментарий исходника

```
Retrieve the source actor if applicable.
@param Source The source to check.
@return The source actor, if one is set.
```

<a id="sym-909568"></a>

## TakeRecorderSourceHelpers::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderSourceHelpers.h, строка 55 · prototype

```
void TakeRecorderSourceHelpers::ProcessRecordedTimes(ULevelSequence * InSequence,UMovieSceneTakeTrack * TakeTrack,const TOptional<TRange<FFrameNumber>> & FrameRange,const FArrayOfRecordedTimePairs & RecordedTimes)
```

Комментарий исходника

```
Creates a takes track to store timecode data on a take recorder source.
```

<a id="sym-909569"></a>

## UTakeRecorderWorldSourceSettings::UTakeRecorderWorldSourceSettings

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 24 · prototype

```
UE_API UTakeRecorderWorldSourceSettings::UTakeRecorderWorldSourceSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909370)

<a id="sym-909570"></a>

## UTakeRecorderWorldSourceSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 27 · prototype

```
UE_API void UTakeRecorderWorldSourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909371)

<a id="sym-909571"></a>

## UTakeRecorderWorldSource::UTakeRecorderWorldSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 55 · prototype

```
UE_API UTakeRecorderWorldSource::UTakeRecorderWorldSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909372)

<a id="sym-909572"></a>

## UTakeRecorderWorldSource::PreRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 60 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderWorldSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909373)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-909573"></a>

## UTakeRecorderWorldSource::PostRecording

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 61 · prototype

```
UE_API TArray<UTakeRecorderSource * > UTakeRecorderWorldSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0910.md#sym-909374)

<a id="sym-909574"></a>

## UTakeRecorderWorldSource::SupportsTakeNumber

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 62 · function

```
bool UTakeRecorderWorldSource::SupportsTakeNumber() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-909575"></a>

## UTakeRecorderWorldSource::GetDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 63 · prototype

```
UE_API FText UTakeRecorderWorldSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909375)

<a id="sym-909576"></a>

## UTakeRecorderWorldSource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 64 · prototype

```
UE_API FText UTakeRecorderWorldSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909376)

<a id="sym-909577"></a>

## UTakeRecorderWorldSource::CanAddSource

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 65 · prototype

```
UE_API bool UTakeRecorderWorldSource::CanAddSource(UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909377)

<a id="sym-909578"></a>

## UTakeRecorderWorldSource::SupportsSubscenes

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 68 · function

```
bool UTakeRecorderWorldSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-909579"></a>

## UTakeRecorderWorldSource::AutotrackActors

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 75 · prototype

```
void UTakeRecorderWorldSource::AutotrackActors(class ULevelSequence * InSequence,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0910.md#sym-909378)

Комментарий исходника

```
Autotrack actors in the world that aren't already being recorded
```

<a id="sym-909580"></a>

## UTakeRecorderWorldSource::CanRecordActor

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/Public/TakeRecorderWorldSource.h, строка 80 · prototype

```
bool UTakeRecorderWorldSource::CanRecordActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909379)

Комментарий исходника

```
If Autotracked actors is enabled this helper will determine if the actor can be recorded.
```

<a id="sym-909581"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeSequencerModule.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FTakeSequencerModule,TakeSequencer)
```

Границы Ctags · строки 8–15

```
13 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
14 Записывает в TakeTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FTakeTrackEditor::CreateTrackEditor))
```

<a id="sym-909582"></a>

## FTakeSequencerModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeSequencerModule.cpp, строка 17 · function

```
void FTakeSequencerModule::ShutdownModule()
```

AST · строки 17–25

```
20 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>( "Sequencer" );
21 Если ( SequencerModule != nullptr )
23   Вызывает SequencerModule->UnRegisterTrackEditor( TakeTrackEditorHandle )
```

<a id="sym-909583"></a>

## FTakeSection::FTakeSection

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 14 · function

```
FTakeSection::FTakeSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 14–17

```
15 Инициализирует — : Section(*CastChecked<UMovieSceneTakeSection>(&InSection))
16 Пустое тело функции.
```

<a id="sym-909584"></a>

## FTakeSection::GetSectionObject

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 20 · function

```
UMovieSceneSection * FTakeSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 20–23

```
22 Возвращает &Section
```

<a id="sym-909585"></a>

## FTakeSection::GetSectionToolTip

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 25 · function

```
FText FTakeSection::GetSectionToolTip() const
```

AST · строки 25–32

```
27 Если (Section.Slate.GetDefault().IsSet() && !Section.Slate.GetDefault().GetValue().IsEmpty())
29   Возвращает FText::FromString(TEXT("Take (") + Section.Slate.GetDefault().GetValue() + TEXT(")"))
31 Возвращает FText::GetEmpty()
```

<a id="sym-909586"></a>

## FTakeSection::OnPaintSection

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 34 · function

```
int32 FTakeSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 34–39

```
36 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
38 Возвращает LayerId
```

<a id="sym-909587"></a>

## FTakeTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 42 · function

```
TSharedRef<ISequencerTrackEditor> FTakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 42–45

```
44 Возвращает MakeShareable( new FTakeTrackEditor( InSequencer ) )
```

<a id="sym-909588"></a>

## FTakeTrackEditor::SupportsType

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 47 · function

```
bool FTakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 47–50

```
49 Возвращает Type == UMovieSceneTakeTrack::StaticClass()
```

<a id="sym-909589"></a>

## FTakeTrackEditor::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 52 · function

```
FText FTakeTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TakeTrackEditor_DisplayName", "Take". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("TakeTrackEditor_DisplayName", "Take")
```

<a id="sym-909590"></a>

## FTakeTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 57 · function

```
TSharedRef<ISequencerSection> FTakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 57–62

```
59 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
61 Возвращает MakeShareable(new FTakeSection(SectionObject, GetSequencer()))
```

<a id="sym-909591"></a>

## FTakeTrackEditor::GetIconBrush

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 65 · function

```
const FSlateBrush * FTakeTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.GenericDivider". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FAppStyle::GetBrush("Sequencer.GenericDivider")
```

<a id="sym-909592"></a>

## FTakeTrackEditor::ImportAnimatedProperty

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 71 · function

```
bool FTakeTrackEditor::ImportAnimatedProperty(const FString & InPropertyName,const FRichCurve & InCurve,FGuid InBinding,UMovieScene * InMovieScene)
```

AST · строки 71–153

```
74 Если (InPropertyName != GetDefault<UMovieSceneTakeSettings>()->HoursName && InPropertyName != GetDefault<UMovieSceneTakeSettings>()->MinutesName && InPropertyName != GetDefault<UMovieSceneTakeSettings>()->SecondsName && InPropertyName != GetDefault<UMovieSceneTakeSettings>()->FramesName && InPropertyName != GetDefault<UMovieSceneTakeSettings>()->SubFramesName && InPropertyName != GetDefault<UMovieSceneTakeSettings>()->RateName)
81   Возвращает false
84 Объявляет — UMovieSceneTakeTrack* TakeTrack = InMovieScene->FindTrack<UMovieSceneTakeTrack>(InBinding);
85 Если (!TakeTrack)
87   Вызывает InMovieScene->Modify()
88   Записывает в TakeTrack значение InMovieScene->AddTrack<UMovieSceneTakeTrack>(InBinding)
90 Вызывает check(TakeTrack)
92 Объявляет — UMovieSceneTakeSection* TakeSection = nullptr;
93 Если (TakeTrack->GetAllSections().Num() == 0)
95   Записывает в TakeSection значение Cast<UMovieSceneTakeSection>(TakeTrack->CreateNewSection())
96   Вызывает TakeTrack->Modify()
97   Вызывает TakeTrack->AddSection(*TakeSection)
99 Иначе
101   Записывает в TakeSection значение Cast<UMovieSceneTakeSection>(TakeTrack->GetAllSections()[0])
103 Вызывает check(TakeSection)
105 Объявляет — FFrameRate FrameRate = InMovieScene->GetTickResolution();
106 Объявляет — TArray<FFrameNumber> KeyTimes;
107 Объявляет — TArray<int> KeyIntegerValues;
108 Объявляет — TArray<FMovieSceneFloatValue> KeyFloatValues;
109 Цикл — for (TArray<FKeyHandle>::TConstIterator KeyHandle = InCurve.GetKeyHandleIterator(); KeyHandle; ++KeyHandle)
111   Объявляет — const FRichCurveKey &Key = InCurve.GetKey(*KeyHandle);
112   Объявляет — FFrameNumber KeyTime = (Key.Time * FrameRate).RoundToFrame();
113   Объявляет — FMovieSceneFloatValue KeyValue(Key.Value);
114   Вызывает KeyTimes.Add(KeyTime)
115   Вызывает KeyIntegerValues.Add((int)Key.Value)
116   Вызывает KeyFloatValues.Add(KeyValue)
119 Вызывает TakeSection->Modify()
121 Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->HoursName)
123   Вызывает TakeSection->HoursCurve.Set(KeyTimes, KeyIntegerValues)
125 Иначе
125   Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->MinutesName)
127     Вызывает TakeSection->MinutesCurve.Set(KeyTimes, KeyIntegerValues)
129   Иначе
129     Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->SecondsName)
131       Вызывает TakeSection->SecondsCurve.Set(KeyTimes, KeyIntegerValues)
133     Иначе
133       Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->FramesName)
135         Вызывает TakeSection->FramesCurve.Set(KeyTimes, KeyIntegerValues)
137       Иначе
137         Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->SubFramesName)
139           Вызывает TakeSection->SubFramesCurve.Set(KeyTimes, KeyFloatValues)
141         Иначе
141           Если (InPropertyName == GetDefault<UMovieSceneTakeSettings>()->RateName)
143             Вызывает TakeSection->RateCurve.Set(KeyTimes, KeyFloatValues)
146 Объявляет — TOptional<TRange<FFrameNumber> > AutoSizeRange = TakeSection->GetAutoSizeRange();
147 Если (AutoSizeRange.IsSet())
149   Вызывает TakeSection->SetRange(AutoSizeRange.GetValue())
152 Возвращает true
```

<a id="sym-909593"></a>

## FTakeTrackEditor::ImportStringProperty

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.cpp, строка 155 · function

```
bool FTakeTrackEditor::ImportStringProperty(const FString & InPropertyName,const FString & InStringValue,FGuid InBinding,UMovieScene * InMovieScene)
```

AST · строки 155–188

```
158 Если (InPropertyName != GetDefault<UMovieSceneTakeSettings>()->SlateName)
160   Возвращает false
163 Объявляет — UMovieSceneTakeTrack* TakeTrack = InMovieScene->FindTrack<UMovieSceneTakeTrack>(InBinding);
164 Если (!TakeTrack)
166   Вызывает InMovieScene->Modify()
167   Записывает в TakeTrack значение InMovieScene->AddTrack<UMovieSceneTakeTrack>(InBinding)
169 Вызывает check(TakeTrack)
171 Объявляет — UMovieSceneTakeSection* TakeSection = nullptr;
172 Если (TakeTrack->GetAllSections().Num() == 0)
174   Записывает в TakeSection значение Cast<UMovieSceneTakeSection>(TakeTrack->CreateNewSection())
175   Вызывает TakeTrack->Modify()
176   Вызывает TakeTrack->AddSection(*TakeSection)
178 Иначе
180   Записывает в TakeSection значение Cast<UMovieSceneTakeSection>(TakeTrack->GetAllSections()[0])
182 Вызывает check(TakeSection)
184 Вызывает TakeSection->Modify()
185 Вызывает TakeSection->Slate.SetDefault(InStringValue)
187 Возвращает true
```

<a id="sym-909594"></a>

## FTakeTrackEditor::FTakeTrackEditor

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 25 · function

```
FTakeTrackEditor::FTakeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 25–29

```
26 Инициализирует — : FMovieSceneTrackEditor( InSequencer)
28 Вызывает FMovieSceneToolsModule::Get().RegisterTrackImporter(this)
```

<a id="sym-909595"></a>

## FTakeTrackEditor::~FTakeTrackEditor

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 31 · function

```
FTakeTrackEditor::~FTakeTrackEditor()
```

AST · строки 31–34

```
33 Вызывает FMovieSceneToolsModule::Get().UnregisterTrackImporter(this)
```

<a id="sym-909596"></a>

## FTakeTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 42 · prototype

```
TSharedRef<ISequencerTrackEditor> FTakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909587)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-909597"></a>

## FTakeTrackEditor::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 48 · prototype

```
FText FTakeTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909589)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-909598"></a>

## FTakeTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 49 · prototype

```
TSharedRef<ISequencerSection> FTakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0910.md#sym-909590)

<a id="sym-909599"></a>

## FTakeTrackEditor::SupportsType

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 50 · prototype

```
bool FTakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909588)

<a id="sym-909600"></a>

## FTakeTrackEditor::GetIconBrush

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 51 · prototype

```
const FSlateBrush * FTakeTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909591)

<a id="sym-909601"></a>

## FTakeTrackEditor::ImportAnimatedProperty

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 54 · prototype

```
bool FTakeTrackEditor::ImportAnimatedProperty(const FString & InPropertyName,const FRichCurve & InCurve,FGuid InBinding,UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-0910.md#sym-909592)

Комментарий исходника

```
IMovieSceneToolsTrackImporter
```

<a id="sym-909602"></a>

## FTakeTrackEditor::ImportStringProperty

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 55 · prototype

```
bool FTakeTrackEditor::ImportStringProperty(const FString & InPropertyName,const FString & InStringValue,FGuid InBinding,UMovieScene * InMovieScene)
```

[Разбор связанной реализации](symbols-0910.md#sym-909593)

<a id="sym-909603"></a>

## FTakeSection::FTakeSection

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 67 · prototype

```
FTakeSection::FTakeSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0910.md#sym-909583)

Комментарий исходника

```
Constructor.
```

<a id="sym-909604"></a>

## FTakeSection::~FTakeSection

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 70 · prototype

```
FTakeSection::~FTakeSection()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909605"></a>

## FTakeSection::GetSectionObject

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 76 · prototype

```
UMovieSceneSection * FTakeSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0910.md#sym-909584)

<a id="sym-909606"></a>

## FTakeSection::GetSectionToolTip

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 77 · prototype

```
FText FTakeSection::GetSectionToolTip() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909585)

<a id="sym-909607"></a>

## FTakeSection::OnPaintSection

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Private/TakeTrackEditor.h, строка 78 · prototype

```
int32 FTakeSection::OnPaintSection(FSequencerSectionPainter &) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909586)

<a id="sym-909608"></a>

## FTakeSequencerModule::FTakeSequencerModule

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Public/TakeSequencerModule.h, строка 15 · function

```
FTakeSequencerModule::FTakeSequencerModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-909609"></a>

## FTakeSequencerModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Public/TakeSequencerModule.h, строка 17 · prototype

```
void FTakeSequencerModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-909610"></a>

## FTakeSequencerModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Public/TakeSequencerModule.h, строка 18 · prototype

```
void FTakeSequencerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0910.md#sym-909582)

<a id="sym-909611"></a>

## FTakeSequencerModule::Get

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Public/TakeSequencerModule.h, строка 26 · function

```
FTakeSequencerModule & FTakeSequencerModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FTakeSequencerModule >("TakeSequencer")
```

<a id="sym-909612"></a>

## FTakeSequencerModule::IsAvailable

Plugins/VirtualProduction/Takes/Source/TakeSequencer/Public/TakeSequencerModule.h, строка 36 · function

```
bool FTakeSequencerModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "TakeSequencer" )
```

<a id="sym-909613"></a>

## FMovieScene3DAttachTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DAttachTrackRecorder.cpp, строка 14 · function

```
bool FMovieScene3DAttachTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 14–17

```
16 Возвращает InObjectToRecord->IsA<AActor>()
```

<a id="sym-909614"></a>

## FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DAttachTrackRecorder.cpp, строка 19 · function

```
UMovieSceneTrackRecorder * FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 19–22

```
21 Возвращает NewObject<UMovieScene3DAttachTrackRecorder>()
```

<a id="sym-909615"></a>

## FMovieScene3DAttachTrackRecorderFactory::CanCreateTrackRecorderForHost

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DAttachTrackRecorder.cpp, строка 24 · function

```
bool FMovieScene3DAttachTrackRecorderFactory::CanCreateTrackRecorderForHost(const IMovieSceneTrackRecorderHost * Host,UObject * ObjectToRecord) const
```

AST · строки 24–44

```
26 Если (Host == nullptr)
28   Возвращает IMovieSceneTrackRecorderFactory::CanCreateTrackRecorderForHost(Host, ObjectToRecord)
31 Если (!IsValid(ObjectToRecord))
33   Возвращает false
36 Объявляет — ETakeRecorderAttachRecordBehaviour AttachBehaviour = Host->GetTrackRecorderSettings().AttachRecordBehaviour;
38 Если (!ensure(AttachBehaviour != ETakeRecorderAttachRecordBehaviour::ProjectDefault))
40   Возвращает false
43 Возвращает AttachBehaviour != ETakeRecorderAttachRecordBehaviour::None
```

<a id="sym-909616"></a>

## UMovieScene3DAttachTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DAttachTrackRecorder.cpp, строка 46 · function

```
void UMovieScene3DAttachTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 46–129

```
48 Объявляет — AActor* ActorToRecord = Cast<AActor>(ObjectToRecord.Get());
49 Если (ActorToRecord)
51   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
52   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
54   Если (MovieSceneSection.IsValid())
56     Вызывает MovieSceneSection->SetEndFrame(CurrentFrame)
60   Объявляет — FName SocketName;
61   Объявляет — FName ComponentName;
62   Объявляет — AActor* AttachedToActor = UE::TakeTrackRecordersUtils::Private::GetAttachment(ActorToRecord, SocketName, ComponentName);
67   Объявляет — bool bIsControlledBySequence = false;
68   Объявляет — const bool bTargetActorChanged = AttachedToActor == nullptr || AttachedToActor != ActorAttachedTo.Get();
69   Если (bTargetActorChanged)
71     Вызывает Guid.Invalidate()
72     Вызывает CachedTargetSequenceID.Reset()
73     Если (AttachedToActor)
75       Объявляет — UE::TakesCore::FActorSequenceInformation SeqInfo(OwningTakeRecorderSource->GetRootLevelSequence(), AttachedToActor);
76       Если (OwningTakeRecorderSource->IsOtherActorBeingRecorded(AttachedToActor))
78         Записывает в Guid значение OwningTakeRecorderSource->GetRecordedActorGuid(AttachedToActor)
79         Записывает в CachedTargetSequenceID значение OwningTakeRecorderSource->GetLevelSequenceID(AttachedToActor)
81       Иначе
81         Если (SeqInfo.IsControlledBySequence())
83           Записывает в bIsControlledBySequence значение true
84           Записывает в Guid значение SeqInfo.GetCachedObjectBindingGuid()
85           Записывает в CachedTargetSequenceID значение SeqInfo.GetControllingSequenceID()
90   Если (Guid.IsValid())
93     Если (!AttachTrack.IsValid())
95       Записывает в AttachTrack значение MovieScene->AddTrack<UMovieScene3DAttachTrack>(ObjectGuid)
99     Если (!MovieSceneSection.IsValid() || bTargetActorChanged)
101       Записывает в MovieSceneSection значение Cast<UMovieScene3DAttachSection>(AttachTrack->CreateNewSection())
102       Вызывает AttachTrack->AddSection(*MovieSceneSection)
104       Записывает в MovieSceneSection->AttachSocketName значение SocketName
105       Записывает в MovieSceneSection->AttachComponentName значение ComponentName
107       Записывает в MovieSceneSection->TimecodeSource значение MovieScene->GetEarliestTimecodeSource()
108       Вызывает MovieSceneSection->SetRange(TRange<FFrameNumber>(CurrentFrame, CurrentFrame))
110       Объявляет — FMovieSceneSequenceID TargetSequenceID = CachedTargetSequenceID ? *CachedTargetSequenceID : OwningTakeRecorderSource->GetLevelSequenceID(AttachedToActor);
113       Объявляет — FMovieSceneSequenceID ThisSequenceID = OwningTakeRecorderSource->GetSequenceID();
115       Объявляет — FMovieSceneObjectBindingID NewBinding = UE::MovieScene::FRelativeObjectBindingID(ThisSequenceID, TargetSequenceID, Guid, OwningTakeRecorderSource->GetRootLevelSequence());
116       Вызывает MovieSceneSection->SetConstraintBindingID(NewBinding)
119     Записывает в ActorAttachedTo значение AttachedToActor
121   Иначе
124     Записывает в MovieSceneSection значение nullptr
126     Записывает в ActorAttachedTo значение nullptr
```

<a id="sym-909617"></a>

## UMovieScene3DAttachTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DAttachTrackRecorder.cpp, строка 131 · function

```
void UMovieScene3DAttachTrackRecorder::FinalizeTrackImpl()
```

AST · строки 131–164

```
133 Объявляет — AActor* ActorToRecord = Cast<AActor>(ObjectToRecord.Get());
134 Если (ActorToRecord)
136   Объявляет — FName SocketName;
137   Объявляет — FName ComponentName;
138   Объявляет — AActor* AttachedToActor = UE::TakeTrackRecordersUtils::Private::GetAttachment(ActorToRecord, SocketName, ComponentName);
142   Если (MovieSceneSection.IsValid() && AttachedToActor)
144     Если (!Guid.IsValid())
146       Ветка препроцессора — #if WITH_EDITOR
147         Объявляет — const FString ActorId = ActorToRecord->GetActorLabel();
148         Ветка препроцессора — #else // WITH_EDITOR
149           Объявляет — const FString ActorId = ActorToRecord->GetName();
152       Вызывает UE_LOGF(LogTemp, Warning, "Could not find binding to attach (%ls) to its parent (%ls), perhaps (%ls) was not recorded?", *ActorId, *ActorId, *ActorId)
155     Объявляет — FMovieSceneSequenceID TargetSequenceID = CachedTargetSequenceID ? *CachedTargetSequenceID : OwningTakeRecorderSource->GetLevelSequenceID(AttachedToActor);
158     Объявляет — FMovieSceneSequenceID ThisSequenceID = OwningTakeRecorderSource->GetSequenceID();
160     Объявляет — FMovieSceneObjectBindingID NewBinding = UE::MovieScene::FRelativeObjectBindingID(ThisSequenceID, TargetSequenceID, Guid, OwningTakeRecorderSource->GetRootLevelSequence());
161     Вызывает MovieSceneSection->SetConstraintBindingID(NewBinding)
```

<a id="sym-909618"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(TransformSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909619"></a>

## FMovieScene3DTransformTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 27 · function

```
bool FMovieScene3DTransformTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 27–45

```
29 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InObjectToRecord))
33   Объявляет — bool bIsCharacterSkelMesh = false;
34   Если (SceneComponent->IsA<USkeletalMeshComponent>() && SceneComponent->GetOwner()->IsA<ACharacter>())
36     Объявляет — ACharacter* Character = CastChecked<ACharacter>(SceneComponent->GetOwner());
37     Записывает в bIsCharacterSkelMesh значение SceneComponent == Character->GetMesh()
39   Возвращает (SceneComponent != SceneComponent->GetOwner()->GetRootComponent() && !bIsCharacterSkelMesh)
41 Иначе
43   Возвращает InObjectToRecord->IsA<AActor>()
```

<a id="sym-909620"></a>

## FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 47 · function

```
UMovieSceneTrackRecorder * FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 47–50

```
49 Возвращает NewObject<UMovieScene3DTransformTrackRecorder>()
```

<a id="sym-909621"></a>

## UMovieScene3DTransformTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 52 · function

```
void UMovieScene3DTransformTrackRecorder::CreateTrackImpl()
```

AST · строки 52–105

```
54 Записывает в bWasAttached значение false
55 Записывает в bSetFirstKey значение true
56 Объявляет — static const FName Transform("Transform");
57 Записывает в MovieSceneTrack значение MovieScene->FindTrack<UMovieScene3DTransformTrack>(ObjectGuid, Transform)
58 Если (!MovieSceneTrack.IsValid())
60   Записывает в MovieSceneTrack значение MovieScene->AddTrack<UMovieScene3DTransformTrack>(ObjectGuid)
62 Иначе
65   Если (TakesUtils::DoesTrackHaveAnyKeys(*MovieSceneTrack))
71     Перебор — for (UMovieSceneSection* Section : MovieSceneTrack->GetAllSections())
73       Вызывает SectionsToRemoveOnFinalize.Add(Section)
76   Иначе
78     Вызывает MovieSceneTrack->RemoveAllAnimationData()
82 Если (MovieSceneTrack.IsValid())
84   Записывает в MovieSceneSection значение Cast<UMovieScene3DTransformSection>(MovieSceneTrack->CreateNewSection())
87   Вызывает MovieSceneSection->SetIsActive(false)
89   Вызывает MovieSceneTrack->AddSection(*MovieSceneSection)
91   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
93   Объявляет — FText Error;
94   Объявляет — FString Name = ObjectToRecord.IsValid() ? ObjectToRecord->GetName() : TEXT("Unnamed_Actor");
95   Объявляет — FName SerializedType("Transform");
96   Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *(SerializedType.ToString()), *Name);
98   Объявляет — FTransformFileHeader Header(TickResolution, SerializedType, ObjectGuid);
99   Если (!TransformSerializer.OpenForWrite(FileName, Header, Error))
102     Вызывает UE_LOGF(TransformSerialization, Warning, "Error Opening Transform Sequencer File: Object '%ls' Error '%ls'", *(Name), *(Error.ToString()))
```

<a id="sym-909622"></a>

## UMovieScene3DTransformTrackRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 107 · function

```
bool UMovieScene3DTransformTrackRecorder::ShouldAddNewKey(const FTransform & TransformToRecord)
```

AST · строки 107–110

```
109 Возвращает (bSetFirstKey || !FTransform::AreTranslationsEqual(TransformToRecord, PreviousValue) || !FTransform::AreRotationsEqual(TransformToRecord, PreviousValue) || !FTransform::AreScale3DsEqual(TransformToRecord, PreviousValue))
```

<a id="sym-909623"></a>

## UMovieScene3DTransformTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 113 · function

```
void UMovieScene3DTransformTrackRecorder::StopRecordingImpl()
```

Передаёт управление TransformSerializer.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает TransformSerializer.Close()
```

<a id="sym-909624"></a>

## UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 118 · function

```
void UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl()
```

AST · строки 118–353

```
120 Если (!MovieSceneSection.IsValid())
122   Завершает вызов без значения
125 Объявляет — FScopedSlowTask SlowTask(5.0f, NSLOCTEXT("TakeRecorder", "ProcessingTransforms", "Processing Transforms"));
128 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : SectionsToRemoveOnFinalize)
130   Если (TStrongObjectPtr<UMovieSceneSection> StrongSection = WeakSection.Pin())
132     Вызывает MovieSceneTrack->RemoveSection(*StrongSection.Get())
135 Вызывает SectionsToRemoveOnFinalize.Reset()
137 Вызывает SlowTask.EnterProgressFrame()
139 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.LocationX.Num())
140 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.LocationY.Num())
141 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.LocationZ.Num())
142 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.RotationX.Num())
143 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.RotationY.Num())
144 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.RotationZ.Num())
145 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.ScaleX.Num())
146 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.ScaleY.Num())
147 Вызывает check ( BufferedTransforms.Times.Num() == BufferedTransforms.ScaleZ.Num())
149 Вызывает SlowTask.EnterProgressFrame()
151 Объявляет — FTransform InvParentAnimationRootTransform = FTransform::Identity;
152 Объявляет — FName SocketName;
153 Объявляет — FName ComponentName;
154 Объявляет — AActor* ActorToRecord = Cast<AActor>(ObjectToRecord.Get());
155 Если (ActorToRecord)
157   Объявляет — AActor* AttachedToActor = UE::TakeTrackRecordersUtils::Private::GetAttachment(ActorToRecord, SocketName, ComponentName);
160   Если (AttachedToActor && SocketName == NAME_None)
162     Записывает в InvParentAnimationRootTransform значение OwningTakeRecorderSource->GetRecordedActorAnimationInitialRootTransform(AttachedToActor).Inverse()
163     Если (!InvParentAnimationRootTransform.Equals(FTransform::Identity))
165       Если (DefaultTransform.IsSet())
167         Объявляет — FTransform DT = DefaultTransform.GetValue();
168         Записывает в DT значение DT * InvParentAnimationRootTransform
169         Записывает в DefaultTransform значение DT
170         Объявляет — FVector Translation = DT.GetTranslation();
171         Объявляет — FVector EulerRotation = DT.GetRotation().Rotator().Euler();
172         Объявляет — FVector Scale = DT.GetScale3D();
173         Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
174         Вызывает DoubleChannels[0]->SetDefault(Translation.X)
175         Вызывает DoubleChannels[1]->SetDefault(Translation.Y)
176         Вызывает DoubleChannels[2]->SetDefault(Translation.Z)
177         Вызывает DoubleChannels[3]->SetDefault(EulerRotation.X)
178         Вызывает DoubleChannels[4]->SetDefault(EulerRotation.Y)
179         Вызывает DoubleChannels[5]->SetDefault(EulerRotation.Z)
180         Вызывает DoubleChannels[6]->SetDefault(Scale.X)
181         Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
182         Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
184       Если (BufferedTransforms.Times.Num() > 0)
186         Вызывает BufferedTransforms.PostMultTransform(InvParentAnimationRootTransform)
190   Иначе
190     Если (BufferedTransforms.Times.Num() > 0)
192       Вызывает BufferedTransforms.PostMultTransform(OwningTakeRecorderSource->GetTrackRecorderSettings().TransformOrigin.Inverse())
201 Объявляет — int32 TransformCount = BufferedTransforms.Times.Num();
202 Цикл — for(int32 TransformIndex = 0; TransformIndex < TransformCount - 1; TransformIndex++)
204   Вызывает FMath::WindRelativeAnglesDegrees(BufferedTransforms.RotationZ[TransformIndex], BufferedTransforms.RotationZ[TransformIndex+1])
205   Вызывает FMath::WindRelativeAnglesDegrees(BufferedTransforms.RotationY[TransformIndex], BufferedTransforms.RotationY[TransformIndex+1])
206   Вызывает FMath::WindRelativeAnglesDegrees(BufferedTransforms.RotationX[TransformIndex], BufferedTransforms.RotationX[TransformIndex+1])
209 Вызывает SlowTask.EnterProgressFrame()
212 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
214 Объявляет — ERichCurveInterpMode LocalInterpMode = InterpolationMode;
215 Объявляет — auto Transformation = [LocalInterpMode](double In) { FMovieSceneDoubleValue NewValue(In); NewValue.InterpMode = LocalInterpMode; return NewValue; };
221 Объявляет — TArray<FMovieSceneDoubleValue> DoubleValues;
223 Вызывает DoubleValues.Reset(BufferedTransforms.LocationX.Num())
224 Вызывает Algo::Transform(BufferedTransforms.LocationX, DoubleValues, Transformation)
225 Вызывает DoubleChannels[0]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
227 Вызывает DoubleValues.Reset(BufferedTransforms.LocationY.Num())
228 Вызывает Algo::Transform(BufferedTransforms.LocationY, DoubleValues, Transformation)
229 Вызывает DoubleChannels[1]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
231 Вызывает DoubleValues.Reset(BufferedTransforms.LocationZ.Num())
232 Вызывает Algo::Transform(BufferedTransforms.LocationZ, DoubleValues, Transformation)
233 Вызывает DoubleChannels[2]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
235 Вызывает DoubleValues.Reset(BufferedTransforms.RotationX.Num())
236 Вызывает Algo::Transform(BufferedTransforms.RotationX, DoubleValues, Transformation)
237 Вызывает DoubleChannels[3]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
239 Вызывает DoubleValues.Reset(BufferedTransforms.RotationY.Num())
240 Вызывает Algo::Transform(BufferedTransforms.RotationY, DoubleValues, Transformation)
241 Вызывает DoubleChannels[4]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
243 Вызывает DoubleValues.Reset(BufferedTransforms.RotationZ.Num())
244 Вызывает Algo::Transform(BufferedTransforms.RotationZ, DoubleValues, Transformation)
245 Вызывает DoubleChannels[5]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
247 Вызывает DoubleValues.Reset(BufferedTransforms.ScaleX.Num())
248 Вызывает Algo::Transform(BufferedTransforms.ScaleX, DoubleValues, Transformation)
249 Вызывает DoubleChannels[6]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
251 Вызывает DoubleValues.Reset(BufferedTransforms.ScaleY.Num())
252 Вызывает Algo::Transform(BufferedTransforms.ScaleY, DoubleValues, Transformation)
253 Вызывает DoubleChannels[7]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
255 Вызывает DoubleValues.Reset(BufferedTransforms.ScaleZ.Num())
256 Вызывает Algo::Transform(BufferedTransforms.ScaleZ, DoubleValues, Transformation)
257 Вызывает DoubleChannels[8]->Set(BufferedTransforms.Times, MoveTemp(DoubleValues))
259 Объявляет — FTransform FirstTransform = FTransform::Identity;
260 Если (DefaultTransform.IsSet())
262   Записывает в FirstTransform значение DefaultTransform.GetValue()
264 Иначе
264   Если (BufferedTransforms.Times.Num())
266     Вызывает FirstTransform.SetTranslation(FVector(BufferedTransforms.LocationX[0], BufferedTransforms.LocationY[0], BufferedTransforms.LocationZ[0]))
267     Вызывает FirstTransform.SetRotation(FQuat(FRotator(BufferedTransforms.RotationY[0], BufferedTransforms.RotationZ[0], BufferedTransforms.RotationX[0])))
268     Вызывает FirstTransform.SetScale3D(FVector(BufferedTransforms.ScaleX[0], BufferedTransforms.ScaleY[0], BufferedTransforms.ScaleZ[0]))
271 Записывает в BufferedTransforms значение UE::TrackRecorders::FBufferedTransformKeys()
273 Вызывает SlowTask.EnterProgressFrame()
275 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
277 Если (TrackRecorderSettings.bReduceKeys)
279   Объявляет — FKeyDataOptimizationParams Params;
280   Записывает в Params.bAutoSetInterpolation значение true
281   Записывает в Params.Tolerance значение TrackRecorderSettings.ReduceKeysTolerance
282   Перебор — for (FMovieSceneDoubleChannel* Channel : DoubleChannels)
284     Вызывает Channel->Optimize(Params)
287 Иначе
289   Перебор — for (FMovieSceneDoubleChannel* Channel : DoubleChannels)
291     Вызывает Channel->AutoSetTangents()
295 Если (TrackRecorderSettings.bRemoveRedundantTracks)
299   Если (!bWasAttached)
301     Объявляет — bool bCanReset = true;
302     Перебор — for (FMovieSceneDoubleChannel* Channel : MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>())
304       Если (Channel->GetNumKeys() > 1)
306         Записывает в bCanReset значение false
307         Выходит из ближайшего цикла или switch — break;
311     Если (bCanReset)
313       Перебор — for (FMovieSceneDoubleChannel* Channel : MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>())
315         Вызывает Channel->Reset()
318       Вызывает DoubleChannels[0]->SetDefault(FirstTransform.GetTranslation()[0])
319       Вызывает DoubleChannels[1]->SetDefault(FirstTransform.GetTranslation()[1])
320       Вызывает DoubleChannels[2]->SetDefault(FirstTransform.GetTranslation()[2])
321       Вызывает DoubleChannels[3]->SetDefault(FirstTransform.GetRotation().Euler().X)
322       Вызывает DoubleChannels[4]->SetDefault(FirstTransform.GetRotation().Euler().Y)
323       Вызывает DoubleChannels[5]->SetDefault(FirstTransform.GetRotation().Euler().Z)
324       Вызывает DoubleChannels[6]->SetDefault(FirstTransform.GetScale3D()[0])
325       Вызывает DoubleChannels[7]->SetDefault(FirstTransform.GetScale3D()[1])
326       Вызывает DoubleChannels[8]->SetDefault(FirstTransform.GetScale3D()[2])
333 Вызывает SlowTask.EnterProgressFrame()
336 Если (MovieScene.IsValid() && ObjectGuid.IsValid())
338   Объявляет — UMovieSceneSequence* ThisSequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
339   Объявляет — UObject* WorldContext = ObjectToRecord.Get() ? ObjectToRecord.Get() : GWorld.GetReference();
340   Если (WorldContext)
342     Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(WorldContext, ThisSequence);
344     Если (AActor* ActorTemplatePtr = Cast<AActor>(MovieSceneHelpers::GetObjectTemplate(ThisSequence, ObjectGuid, TransientPlaybackState, 0)))
346       Если (USceneComponent* RootComponent = ActorTemplatePtr->GetRootComponent())
348         Вызывает RootComponent->SetRelativeTransform(FirstTransform)
```

<a id="sym-909625"></a>

## UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl::__anon787a5f330102

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 216 · function

```
UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl::__anon787a5f330102(double In)
```

Лямбда AST · строки 216–220

```
215 Захват лямбды — [LocalInterpMode]
217 Объявляет — FMovieSceneDoubleValue NewValue(In);
218 Записывает в NewValue.InterpMode значение LocalInterpMode
219 Возвращает NewValue
```

<a id="sym-909626"></a>

## UMovieScene3DTransformTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 355 · function

```
void UMovieScene3DTransformTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 355–413

```
357 Если (!MovieSceneTrack.IsValid())
359   Завершает вызов без значения
362 Если (ObjectToRecord.IsValid() && MovieSceneSection.IsValid())
364   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
365   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
367   Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
369   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectToRecord.Get()))
372     Если (!SceneComponent->IsRegistered())
374       Завершает вызов без значения
377   Если (!DefaultTransform.IsSet())
379     Вызывает SetUpDefaultTransform()
382   Объявляет — FTransform TransformThisFrame = FTransform::Identity;
383   Если (ResolveTransformToRecord(TransformThisFrame))
385     Если (ShouldAddNewKey(TransformThisFrame))
387       Если (PreviousFrame.IsSet())
389         Вызывает BufferedTransforms.Add(PreviousValue, PreviousFrame.GetValue())
390         Объявляет — FSerializedTransform SerializedTransform(PreviousValue, PreviousFrame.GetValue());
391         Вызывает TransformSerializer.WriteFrameData(TransformSerializer.FramesWritten, SerializedTransform)
393       Вызывает BufferedTransforms.Add(TransformThisFrame, CurrentFrame)
394       Объявляет — FSerializedTransform SerializedTransform(TransformThisFrame, CurrentFrame);
395       Вызывает TransformSerializer.WriteFrameData(TransformSerializer.FramesWritten, SerializedTransform)
397       Записывает в PreviousValue значение TransformThisFrame
398       Вызывает PreviousFrame.Reset()
400     Иначе
402       Если (bSetFirstKey)
404         Объявляет — FSerializedTransform SerializedTransform(PreviousValue, CurrentFrame);
405         Вызывает TransformSerializer.WriteFrameData(TransformSerializer.FramesWritten, SerializedTransform)
407       Записывает в PreviousFrame значение CurrentFrame
409     Записывает в bSetFirstKey значение false
```

<a id="sym-909627"></a>

## UMovieScene3DTransformTrackRecorder::SetUpDefaultTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 415 · function

```
void UMovieScene3DTransformTrackRecorder::SetUpDefaultTransform()
```

AST · строки 415–436

```
417 Объявляет — FTransform DT = FTransform::Identity;
418 Вызывает ResolveTransformToRecord(DT)
420 Объявляет — FVector Translation = DT.GetTranslation();
421 Объявляет — FVector EulerRotation = DT.GetRotation().Rotator().Euler();
422 Объявляет — FVector Scale = DT.GetScale3D();
424 Записывает в DefaultTransform значение DT
425 Записывает в PreviousValue значение DT
426 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
427 Вызывает DoubleChannels[0]->SetDefault(Translation.X)
428 Вызывает DoubleChannels[1]->SetDefault(Translation.Y)
429 Вызывает DoubleChannels[2]->SetDefault(Translation.Z)
430 Вызывает DoubleChannels[3]->SetDefault(EulerRotation.X)
431 Вызывает DoubleChannels[4]->SetDefault(EulerRotation.Y)
432 Вызывает DoubleChannels[5]->SetDefault(EulerRotation.Z)
433 Вызывает DoubleChannels[6]->SetDefault(Scale.X)
434 Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
435 Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
```

<a id="sym-909628"></a>

## UMovieScene3DTransformTrackRecorder::ResolveTransformToRecord

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 438 · function

```
bool UMovieScene3DTransformTrackRecorder::ResolveTransformToRecord(FTransform & OutTransform)
```

AST · строки 438–532

```
440 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectToRecord.Get()))
442   Записывает в OutTransform значение SceneComponent->GetRelativeTransform()
444   Возвращает true
446 Иначе
446   Если (AActor* Actor = Cast<AActor>(ObjectToRecord.Get()))
448     Объявляет — bool bCaptureWorldSpaceTransform = false;
450     Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
451     Объявляет — USceneComponent* AttachParent = RootComponent ? RootComponent->GetAttachParent() : nullptr;
454     Если (AttachParent != ActiveAttachParent)
456       Если (AttachParent != nullptr && OwningTakeRecorderSource != nullptr)
458         Записывает в ActiveAttachParent значение AttachParent
459         Записывает в AttachParentSequenceInformation значение MakeShared<UE::TakesCore::FActorSequenceInformation>(OwningTakeRecorderSource->GetRootLevelSequence(), AttachParent->GetOwner())
461       Иначе
463         Записывает в ActiveAttachParent значение nullptr
464         Вызывает AttachParentSequenceInformation.Reset()
469     Если (!bWasAttached)
471       Записывает в bWasAttached значение AttachParent != nullptr
474     Если (AttachParent && OwningTakeRecorderSource)
476       Объявляет — const bool bIsAttachParentControlledBySequence = AttachParentSequenceInformation.IsValid() ? AttachParentSequenceInformation->IsControlledBySequence() : false;
479       Объявляет — const bool bIsAttachParentBeingRecorded = OwningTakeRecorderSource->IsOtherActorBeingRecorded(AttachParent->GetOwner());
482       Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
483       Объявляет — ETakeRecorderAttachRecordBehaviour AttachRecordBehaviour = TrackRecorderSettings.AttachRecordBehaviour;
485       Выбор ветви — switch (AttachRecordBehaviour)
487         Ветка ETakeRecorderAttachRecordBehaviour::None
489           Записывает в bCaptureWorldSpaceTransform значение bIsAttachParentBeingRecorded || bIsAttachParentControlledBySequence ? !TrackRecorderSettings.bRecordToPossessable : true
492           Выходит из ближайшего цикла или switch — break;
493         Ветка ETakeRecorderAttachRecordBehaviour::Attachments
495           Записывает в bCaptureWorldSpaceTransform значение !bIsAttachParentBeingRecorded && !bIsAttachParentControlledBySequence
496           Выходит из ближайшего цикла или switch — break;
497         Ветка default
497           Записывает в bCaptureWorldSpaceTransform значение false
497           Выходит из ближайшего цикла или switch — break;
501     Если (!RootComponent)
503       Возвращает false
506     Если (bCaptureWorldSpaceTransform)
508       Записывает в OutTransform значение Actor->ActorToWorld()
510     Иначе
524       Записывает в OutTransform значение RootComponent->GetRelativeTransform()
528     Возвращает true
531 Возвращает false
```

<a id="sym-909629"></a>

## UMovieScene3DTransformTrackRecorder::PostProcessAnimationData

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 534 · function

```
void UMovieScene3DTransformTrackRecorder::PostProcessAnimationData(UMovieSceneAnimationTrackRecorder * AnimTrackRecorder)
```

AST · строки 534–642

```
538 Ветка препроцессора — #if WITH_EDITOR
539   Вызывает ensure(AnimTrackRecorder)
541   Если (!MovieSceneSection.IsValid() || !AnimTrackRecorder)
543     Завершает вызов без значения
545   Если (AnimTrackRecorder->RootWasRemoved())
548     Объявляет — UE::TrackRecorders::FBufferedTransformKeys AnimationKeys;
550     Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = AnimTrackRecorder->GetSkeletalMeshComponent();
551     Объявляет — bool bLayerCurrentBuffered = false;
552     Если (SkeletalMeshComponent)
554       Объявляет — FTransform Relative = FTransform::Identity;
555       Если (AActor* Actor = Cast<AActor>(ObjectToRecord.Get()))
557         Если (bWasAttached && OwningTakeRecorderSource && DefaultTransform.IsSet())
559           Если (BufferedTransforms.Num() == 0)
561             Записывает в Relative значение DefaultTransform.GetValue()
563           Иначе
565             Записывает в bLayerCurrentBuffered значение true
571       Объявляет — const USkinnedAsset* SkinnedAsset = SkeletalMeshComponent->LeaderPoseComponent != nullptr ? SkeletalMeshComponent->LeaderPoseComponent->GetSkinnedAsset() : SkeletalMeshComponent->GetSkeletalMeshAsset();
574       Объявляет — const UAnimSequence* AnimSequence = AnimTrackRecorder->GetAnimSequence();
575       Если (AnimSequence && SkinnedAsset && AnimSequence->GetSkeleton())
578         Объявляет — int32 RootIndex = INDEX_NONE;
579         Объявляет — USkeleton* AnimSkeleton = AnimSequence->GetSkeleton();
581         Объявляет — TArray<FName> TrackNames;
583         Вызывает AnimSequence->GetDataModelInterface()->GetBoneTrackNames(TrackNames)
585         Объявляет — FName RootBoneName = NAME_None;
586         Перебор — for (const FName& TrackName : TrackNames)
589           Объявляет — const int32 BoneTreeIndex = AnimSequence->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(TrackName);
590           Если (BoneTreeIndex != INDEX_NONE)
592             Объявляет — const int32 BoneIndex = AnimSkeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkinnedAsset, BoneTreeIndex);
593             Объявляет — const int32 ParentIndex = SkinnedAsset->GetRefSkeleton().GetParentIndex(BoneIndex);
594             Если (ParentIndex == INDEX_NONE)
597               Записывает в RootIndex значение BoneIndex
598               Записывает в RootBoneName значение TrackName
599               Выходит из ближайшего цикла или switch — break;
604         Если (RootBoneName == NAME_None)
606           Объявляет — FString ObjectToRecordName = ObjectToRecord.IsValid() ? ObjectToRecord->GetName() : TEXT("Unnamed_Actor");
607           Вызывает UE_LOGF(LogTakesCore, Log, "No Root Found for (%ls)", *ObjectToRecordName)
608           Завершает вызов без значения
611         Объявляет — const FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
612         Объявляет — const FFrameNumber StartTime = MovieSceneSection->GetInclusiveStartFrame();
614         Объявляет — FTransform InvComponentTransform = AnimTrackRecorder->GetComponentTransform().Inverse();
617         Цикл — for (int32 KeyIndex = 0; KeyIndex < AnimSequence->GetDataModelInterface()->GetNumberOfKeys(); KeyIndex++)
619           Объявляет — const FTransform Transform = AnimSequence->GetDataModelInterface()->GetBoneTrackTransform(RootBoneName, FFrameNumber(KeyIndex));
620           Объявляет — FFrameNumber AnimationFrame = (AnimSequence->GetTimeAtFrame(KeyIndex) * TickResolution).FloorToFrame();
621           Объявляет — FTransform Total = InvComponentTransform * Transform * Relative;
622           Вызывает AnimationKeys.Add(Total, StartTime + AnimationFrame)
623           Если (KeyIndex == 0)
625             Записывает в DefaultTransform значение Total
631     Если (!bLayerCurrentBuffered)
633       Записывает в BufferedTransforms значение MoveTemp(AnimationKeys)
635     Иначе
638       Записывает в BufferedTransforms значение AnimationKeys.Collapse(BufferedTransforms)
```

<a id="sym-909630"></a>

## UMovieScene3DTransformTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 644 · function

```
bool UMovieScene3DTransformTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 644–786

```
646 Объявляет — bool bFileExists = TransformSerializer.DoesFileExist(FileName);
647 Если (bFileExists)
649   Объявляет — FText Error;
650   Объявляет — FTransformFileHeader Header;
652   Если (TransformSerializer.OpenForRead(FileName, Header, Error))
654     Вызывает TransformSerializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FTransformSerializedFrame> &InFrames = TransformSerializer.ResultData; if (InFrames.Num() > 0) { static FName Transform("Transform"); MovieSceneTrack = InMovieScene->FindTrack<UMovieScene3DTransformTrack>(Header.Guid, Transform); if (!MovieSceneTrack.IsValid()) { MovieSceneTrack = InMovieScene->AddTrack<UMovieScene3DTransformTrack>(Header.Guid); } else { MovieSceneTrack->RemoveAllAnimationData(); } if (MovieSceneTrack.IsValid()) { FFrameRate FileTickResolution = Header.TickResolution; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime; FFrameNumber CurrentFrame; MovieSceneSection = Cast<UMovieScene3DTransformSection>(MovieSceneTrack->CreateNewSection()); MovieSceneTrack->AddSection(*MovieSceneSection); TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>(); bool InFirst = true; // @todo: sequencer-timecode: this was previously never actually used - should it be?? const ERichCurveInterpMode Interpolation = RCIM_Cubic;//AnimRecorder.IsValid() ? RCIM_Linear : RCIM_Cubic; TArray<FMovieSceneDoubleValue> TransX; TransX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> TransY; TransY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> TransZ; TransZ.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotX; RotX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotY; RotY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotZ; RotZ.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleX; ScaleX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleY; ScaleY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleZ; ScaleZ.SetNumUninitialized(InFrames.Num()); TArray<FFrameNumber> Times; Times.SetNumUninitialized(InFrames.Num()); int Index = 0; FMovieSceneDoubleValue NewValue; NewValue.InterpMode = RCIM_Cubic; //Linear if animation ? mz for (const FTransformSerializedFrame& SerializedFrame : InFrames) { const FSerializedTransform &Frame = SerializedFrame.Frame; FrameTime = FFrameRate::TransformTime(Frame.Time, FileTickResolution, TickResolution); CurrentFrame = FrameTime.FrameNumber; Times[Index] = CurrentFrame; if (InFirst) { MovieSceneSection->SetRange(TRange<FFrameNumber>::Inclusive(CurrentFrame, CurrentFrame)); DoubleChannels[0]->SetDefault(Frame.Values[0]); DoubleChannels[1]->SetDefault(Frame.Values[1]); DoubleChannels[2]->SetDefault(Frame.Values[2]); DoubleChannels[3]->SetDefault(Frame.Values[3]); DoubleChannels[4]->SetDefault(Frame.Values[4]); DoubleChannels[5]->SetDefault(Frame.Values[5]); DoubleChannels[6]->SetDefault(Frame.Values[6]); DoubleChannels[7]->SetDefault(Frame.Values[7]); DoubleChannels[8]->SetDefault(Frame.Values[8]); InFirst = false; } NewValue.Value = Frame.Values[0]; TransX[Index] = NewValue; NewValue.Value = Frame.Values[1]; TransY[Index] = NewValue; NewValue.Value = Frame.Values[2]; TransZ[Index] = NewValue; NewValue.Value = Frame.Values[3]; RotX[Index] = NewValue; NewValue.Value = Frame.Values[4]; RotY[Index] = NewValue; NewValue.Value = Frame.Values[5]; RotZ[Index] = NewValue; NewValue.Value = Frame.Values[6]; ScaleX[Index] = NewValue; NewValue.Value = Frame.Values[7]; ScaleY[Index] = NewValue; NewValue.Value = Frame.Values[8]; ScaleZ[Index] = NewValue; MovieSceneSection->ExpandToFrame(CurrentFrame); ++Index; } DoubleChannels[0]->Set(Times, MoveTemp(TransX)); DoubleChannels[1]->Set(Times, MoveTemp(TransY)); DoubleChannels[2]->Set(Times, MoveTemp(TransZ)); DoubleChannels[3]->Set(Times, MoveTemp(RotX)); DoubleChannels[4]->Set(Times, MoveTemp(RotY)); DoubleChannels[5]->Set(Times, MoveTemp(RotZ)); DoubleChannels[6]->Set(Times, MoveTemp(ScaleX)); DoubleChannels[7]->Set(Times, MoveTemp(ScaleY)); DoubleChannels[8]->Set(Times, MoveTemp(ScaleZ)); } } TransformSerializer.Close(); InCompletionCallback(); }; //callback TransformSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
778     Возвращает true
780   Иначе
782     Вызывает TransformSerializer.Close()
785 Возвращает false
```

<a id="sym-909631"></a>

## UMovieScene3DTransformTrackRecorder::LoadRecordedFile::__anon787a5f330202

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 655 · function

```
UMovieScene3DTransformTrackRecorder::LoadRecordedFile::__anon787a5f330202(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 655–777

```
654 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
656 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FTransformSerializedFrame> &InFrames = TransformSerializer.ResultData; if (InFrames.Num() > 0) { static FName Transform("Transform"); MovieSceneTrack = InMovieScene->FindTrack<UMovieScene3DTransformTrack>(Header.Guid, Transform); if (!MovieSceneTrack.IsValid()) { MovieSceneTrack = InMovieScene->AddTrack<UMovieScene3DTransformTrack>(Header.Guid); } else { MovieSceneTrack->RemoveAllAnimationData(); } if (MovieSceneTrack.IsValid()) { FFrameRate FileTickResolution = Header.TickResolution; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime; FFrameNumber CurrentFrame; MovieSceneSection = Cast<UMovieScene3DTransformSection>(MovieSceneTrack->CreateNewSection()); MovieSceneTrack->AddSection(*MovieSceneSection); TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>(); bool InFirst = true; // @todo: sequencer-timecode: this was previously never actually used - should it be?? const ERichCurveInterpMode Interpolation = RCIM_Cubic;//AnimRecorder.IsValid() ? RCIM_Linear : RCIM_Cubic; TArray<FMovieSceneDoubleValue> TransX; TransX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> TransY; TransY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> TransZ; TransZ.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotX; RotX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotY; RotY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> RotZ; RotZ.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleX; ScaleX.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleY; ScaleY.SetNumUninitialized(InFrames.Num()); TArray<FMovieSceneDoubleValue> ScaleZ; ScaleZ.SetNumUninitialized(InFrames.Num()); TArray<FFrameNumber> Times; Times.SetNumUninitialized(InFrames.Num()); int Index = 0; FMovieSceneDoubleValue NewValue; NewValue.InterpMode = RCIM_Cubic; //Linear if animation ? mz for (const FTransformSerializedFrame& SerializedFrame : InFrames) { const FSerializedTransform &Frame = SerializedFrame.Frame; FrameTime = FFrameRate::TransformTime(Frame.Time, FileTickResolution, TickResolution); CurrentFrame = FrameTime.FrameNumber; Times[Index] = CurrentFrame; if (InFirst) { MovieSceneSection->SetRange(TRange<FFrameNumber>::Inclusive(CurrentFrame, CurrentFrame)); DoubleChannels[0]->SetDefault(Frame.Values[0]); DoubleChannels[1]->SetDefault(Frame.Values[1]); DoubleChannels[2]->SetDefault(Frame.Values[2]); DoubleChannels[3]->SetDefault(Frame.Values[3]); DoubleChannels[4]->SetDefault(Frame.Values[4]); DoubleChannels[5]->SetDefault(Frame.Values[5]); DoubleChannels[6]->SetDefault(Frame.Values[6]); DoubleChannels[7]->SetDefault(Frame.Values[7]); DoubleChannels[8]->SetDefault(Frame.Values[8]); InFirst = false; } NewValue.Value = Frame.Values[0]; TransX[Index] = NewValue; NewValue.Value = Frame.Values[1]; TransY[Index] = NewValue; NewValue.Value = Frame.Values[2]; TransZ[Index] = NewValue; NewValue.Value = Frame.Values[3]; RotX[Index] = NewValue; NewValue.Value = Frame.Values[4]; RotY[Index] = NewValue; NewValue.Value = Frame.Values[5]; RotZ[Index] = NewValue; NewValue.Value = Frame.Values[6]; ScaleX[Index] = NewValue; NewValue.Value = Frame.Values[7]; ScaleY[Index] = NewValue; NewValue.Value = Frame.Values[8]; ScaleZ[Index] = NewValue; MovieSceneSection->ExpandToFrame(CurrentFrame); ++Index; } DoubleChannels[0]->Set(Times, MoveTemp(TransX)); DoubleChannels[1]->Set(Times, MoveTemp(TransY)); DoubleChannels[2]->Set(Times, MoveTemp(TransZ)); DoubleChannels[3]->Set(Times, MoveTemp(RotX)); DoubleChannels[4]->Set(Times, MoveTemp(RotY)); DoubleChannels[5]->Set(Times, MoveTemp(RotZ)); DoubleChannels[6]->Set(Times, MoveTemp(ScaleX)); DoubleChannels[7]->Set(Times, MoveTemp(ScaleY)); DoubleChannels[8]->Set(Times, MoveTemp(ScaleZ)); } } TransformSerializer.Close(); InCompletionCallback(); };
775 Вызывает TransformSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909632"></a>

## UMovieScene3DTransformTrackRecorder::LoadRecordedFile::__anon787a5f330202::__anon787a5f330302

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScene3DTransformTrackRecorder.cpp, строка 657 · function

```
UMovieScene3DTransformTrackRecorder::LoadRecordedFile::__anon787a5f330202::__anon787a5f330302()
```

Лямбда AST · строки 657–773

```
656 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
658 Объявляет — TArray<FTransformSerializedFrame> &InFrames = TransformSerializer.ResultData;
659 Если (InFrames.Num() > 0)
661   Объявляет — static FName Transform("Transform");
662   Записывает в MovieSceneTrack значение InMovieScene->FindTrack<UMovieScene3DTransformTrack>(Header.Guid, Transform)
663   Если (!MovieSceneTrack.IsValid())
665     Записывает в MovieSceneTrack значение InMovieScene->AddTrack<UMovieScene3DTransformTrack>(Header.Guid)
667   Иначе
669     Вызывает MovieSceneTrack->RemoveAllAnimationData()
672   Если (MovieSceneTrack.IsValid())
675     Объявляет — FFrameRate FileTickResolution = Header.TickResolution;
676     Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
677     Объявляет — FFrameTime FrameTime;
678     Объявляет — FFrameNumber CurrentFrame;
680     Записывает в MovieSceneSection значение Cast<UMovieScene3DTransformSection>(MovieSceneTrack->CreateNewSection())
682     Вызывает MovieSceneTrack->AddSection(*MovieSceneSection)
683     Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = MovieSceneSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
685     Объявляет — bool InFirst = true;
687     Объявляет — const ERichCurveInterpMode Interpolation = RCIM_Cubic;
688     Объявляет — TArray<FMovieSceneDoubleValue> TransX;
689     Вызывает TransX.SetNumUninitialized(InFrames.Num())
690     Объявляет — TArray<FMovieSceneDoubleValue> TransY;
691     Вызывает TransY.SetNumUninitialized(InFrames.Num())
692     Объявляет — TArray<FMovieSceneDoubleValue> TransZ;
693     Вызывает TransZ.SetNumUninitialized(InFrames.Num())
694     Объявляет — TArray<FMovieSceneDoubleValue> RotX;
695     Вызывает RotX.SetNumUninitialized(InFrames.Num())
696     Объявляет — TArray<FMovieSceneDoubleValue> RotY;
697     Вызывает RotY.SetNumUninitialized(InFrames.Num())
698     Объявляет — TArray<FMovieSceneDoubleValue> RotZ;
699     Вызывает RotZ.SetNumUninitialized(InFrames.Num())
700     Объявляет — TArray<FMovieSceneDoubleValue> ScaleX;
701     Вызывает ScaleX.SetNumUninitialized(InFrames.Num())
702     Объявляет — TArray<FMovieSceneDoubleValue> ScaleY;
703     Вызывает ScaleY.SetNumUninitialized(InFrames.Num())
704     Объявляет — TArray<FMovieSceneDoubleValue> ScaleZ;
705     Вызывает ScaleZ.SetNumUninitialized(InFrames.Num())
706     Объявляет — TArray<FFrameNumber> Times;
707     Вызывает Times.SetNumUninitialized(InFrames.Num())
709     Объявляет — int Index = 0;
710     Объявляет — FMovieSceneDoubleValue NewValue;
711     Записывает в NewValue.InterpMode значение RCIM_Cubic
713     Перебор — for (const FTransformSerializedFrame& SerializedFrame : InFrames)
715       Объявляет — const FSerializedTransform &Frame = SerializedFrame.Frame;
717       Записывает в FrameTime значение FFrameRate::TransformTime(Frame.Time, FileTickResolution, TickResolution)
718       Записывает в CurrentFrame значение FrameTime.FrameNumber
719       Записывает в Times[Index] значение CurrentFrame
721       Если (InFirst)
723         Вызывает MovieSceneSection->SetRange(TRange<FFrameNumber>::Inclusive(CurrentFrame, CurrentFrame))
725         Вызывает DoubleChannels[0]->SetDefault(Frame.Values[0])
726         Вызывает DoubleChannels[1]->SetDefault(Frame.Values[1])
727         Вызывает DoubleChannels[2]->SetDefault(Frame.Values[2])
728         Вызывает DoubleChannels[3]->SetDefault(Frame.Values[3])
729         Вызывает DoubleChannels[4]->SetDefault(Frame.Values[4])
730         Вызывает DoubleChannels[5]->SetDefault(Frame.Values[5])
731         Вызывает DoubleChannels[6]->SetDefault(Frame.Values[6])
732         Вызывает DoubleChannels[7]->SetDefault(Frame.Values[7])
733         Вызывает DoubleChannels[8]->SetDefault(Frame.Values[8])
734         Записывает в InFirst значение false
737       Записывает в NewValue.Value значение Frame.Values[0]
738       Записывает в TransX[Index] значение NewValue
739       Записывает в NewValue.Value значение Frame.Values[1]
740       Записывает в TransY[Index] значение NewValue
741       Записывает в NewValue.Value значение Frame.Values[2]
742       Записывает в TransZ[Index] значение NewValue
743       Записывает в NewValue.Value значение Frame.Values[3]
744       Записывает в RotX[Index] значение NewValue
745       Записывает в NewValue.Value значение Frame.Values[4]
746       Записывает в RotY[Index] значение NewValue
747       Записывает в NewValue.Value значение Frame.Values[5]
748       Записывает в RotZ[Index] значение NewValue
749       Записывает в NewValue.Value значение Frame.Values[6]
750       Записывает в ScaleX[Index] значение NewValue
751       Записывает в NewValue.Value значение Frame.Values[7]
752       Записывает в ScaleY[Index] значение NewValue
753       Записывает в NewValue.Value значение Frame.Values[8]
754       Записывает в ScaleZ[Index] значение NewValue
756       Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
757       Операция — ++Index
759     Вызывает DoubleChannels[0]->Set(Times, MoveTemp(TransX))
760     Вызывает DoubleChannels[1]->Set(Times, MoveTemp(TransY))
761     Вызывает DoubleChannels[2]->Set(Times, MoveTemp(TransZ))
762     Вызывает DoubleChannels[3]->Set(Times, MoveTemp(RotX))
763     Вызывает DoubleChannels[4]->Set(Times, MoveTemp(RotY))
764     Вызывает DoubleChannels[5]->Set(Times, MoveTemp(RotZ))
765     Вызывает DoubleChannels[6]->Set(Times, MoveTemp(ScaleX))
766     Вызывает DoubleChannels[7]->Set(Times, MoveTemp(ScaleY))
767     Вызывает DoubleChannels[8]->Set(Times, MoveTemp(ScaleZ))
771 Вызывает TransformSerializer.Close()
772 Вызывает InCompletionCallback()
```

<a id="sym-909633"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 20 · function

```
bool FMovieSceneActorReferenceTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-909634"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 25 · function

```
UMovieSceneTrackRecorder * FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-909635"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 30 · function

```
bool FMovieSceneActorReferenceTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,FProperty * InPropertyToRecord) const
```

AST · строки 30–37

```
32 Если (InPropertyToRecord && (InPropertyToRecord->IsA<FSoftObjectProperty>() || InPropertyToRecord->IsA<FObjectProperty>()))
34   Возвращает true
36 Возвращает false
```

<a id="sym-909636"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 39 · function

```
UMovieSceneTrackRecorder * FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

AST · строки 39–45

```
42 Объявляет — UMovieSceneActorReferenceTrackRecorder* TrackRecorder = NewObject<UMovieSceneActorReferenceTrackRecorder>();
43 Вызывает TrackRecorder->CreateBinding(InPropertyToRecord)
44 Возвращает TrackRecorder
```

<a id="sym-909637"></a>

## UMovieSceneActorReferenceTrackRecorder::CreateBinding

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 47 · function

```
void UMovieSceneActorReferenceTrackRecorder::CreateBinding(const FName & InPropertyToRecord)
```

AST · строки 47–50

```
49 Записывает в PropertyBinding значение MakeShared<FTrackInstancePropertyBindings>(InPropertyToRecord, InPropertyToRecord.ToString())
```

<a id="sym-909638"></a>

## UMovieSceneActorReferenceTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 52 · function

```
void UMovieSceneActorReferenceTrackRecorder::CreateTrackImpl()
```

AST с фрагментами · строки 52–99

```
54 Записывает в bSetFirstKey значение true
56 Вызывает check(PropertyBinding.IsValid())
57 Вызывает check(MovieScene.IsValid())
58 Вызывает check(ObjectGuid.IsValid())
60 Объявляет — const TStrongObjectPtr<UMovieScene> MovieScenePin = MovieScene.Pin();
62 Объявляет — const FName TrackName = *PropertyBinding->GetPropertyPath();
63 Объявляет — UMovieSceneActorReferenceTrack* Track = MovieScenePin->FindTrack<UMovieSceneActorReferenceTrack>(ObjectGuid, TrackName);
64 Если (!Track)
66   Записывает в Track значение MovieScenePin->AddTrack<UMovieSceneActorReferenceTrack>(ObjectGuid)
68 Иначе
70   Вызывает Track->RemoveAllAnimationData()
72 Если (!Track)
74   Записывает в Track значение MovieScenePin->AddTrack<UMovieSceneActorReferenceTrack>(ObjectGuid)
76 Иначе
78   Вызывает Track->RemoveAllAnimationData()
80 Если (Track)
82   Вызывает Track->SetPropertyNameAndPath(PropertyBinding->GetPropertyName(), PropertyBinding->GetPropertyPath())
83   Записывает в MovieSceneSection значение Cast<UMovieSceneActorReferenceSection>(Track->CreateNewSection())
87   Объявляет — AActor* ActorValue = EvaluateBinding();
88   Записывает в LastBindingValue значение ActorValue
90   Объявляет — const FMovieSceneActorReferenceKey ReferenceKey = ActorToReferenceKey(ActorValue);
91   Объявляет — FMovieSceneActorReferenceChannel* ActorReferenceChannel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneActorReferenceChannel>(0);
92   Если (ensure(ActorReferenceChannel))
94     Вызывает ActorReferenceChannel->SetDefault(ReferenceKey)
97   Вызывает Track->AddSection(*MovieSceneSection)
```

<a id="sym-909639"></a>

## UMovieSceneActorReferenceTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 101 · function

```
void UMovieSceneActorReferenceTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 101–143

```
103 Если (!MovieSceneSection.IsValid())
105   Завершает вызов без значения
108 Записывает в bIsRecording значение true
110 Если (ObjectToRecord.IsValid())
112   Если (bSetFirstKey)
114     Записывает в bSetFirstKey значение false
115     Объявляет — FMovieSceneActorReferenceChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneActorReferenceChannel>(0);
116     Если (ensure(Channel))
118       Если (MovieSceneSection->HasStartFrame())
120         Объявляет — const FMovieSceneActorReferenceKey ReferenceKey = ActorToReferenceKey(LastBindingValue.Get());
121         Вызывает Channel->GetData().AddKey(MovieSceneSection->GetInclusiveStartFrame(), ReferenceKey)
126   Объявляет — const FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
127   Объявляет — const FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
129   Вызывает MovieSceneSection->SetEndFrame(CurrentFrame)
131   Объявляет — AActor* ActorValue = EvaluateBinding();
132   Если (LastBindingValue.Get() != ActorValue)
134     Записывает в LastBindingValue значение ActorValue
135     Объявляет — FMovieSceneActorReferenceChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneActorReferenceChannel>(0);
136     Если (ensure(Channel))
138       Объявляет — const FMovieSceneActorReferenceKey ReferenceKey = ActorToReferenceKey(ActorValue);
139       Вызывает Channel->GetData().AddKey(CurrentFrame, ReferenceKey)
```

<a id="sym-909640"></a>

## UMovieSceneActorReferenceTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 146 · function

```
void UMovieSceneActorReferenceTrackRecorder::FinalizeTrackImpl()
```

AST · строки 146–166

```
148 Записывает в bIsRecording значение false
150 Если (!MovieSceneSection.IsValid())
152   Завершает вызов без значения
155 Если (!ObjectToRecord.IsValid())
157   Завершает вызов без значения
160 Объявляет — const FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
162 Если (TrackRecorderSettings.bRemoveRedundantTracks)
164   Вызывает RemoveRedundantTracks()
```

<a id="sym-909641"></a>

## UMovieSceneActorReferenceTrackRecorder::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 168 · function

```
void UMovieSceneActorReferenceTrackRecorder::RemoveRedundantTracks()
```

AST · строки 168–246

```
170 Если (!ObjectToRecord.IsValid() || !MovieSceneSection.IsValid() || !PropertyBinding.IsValid() || !MovieScene.IsValid())
172   Завершает вызов без значения
175 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
178 Объявляет — bool bRemoveSection = true;
180 Объявляет — bool bExclude = FTrackRecorderSettings::IsExcludePropertyTrack(ObjectToRecord.Get(), PropertyBinding->GetPropertyPath(), TrackRecorderSettings.DefaultTracks);
181 Если (!bExclude)
184   Перебор — for (const FMovieSceneChannelEntry& Entry : MovieSceneSection->GetChannelProxy().GetAllEntries())
186     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
188     Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
190       Если (Channels[Index]->GetNumKeys() > 1)
192         Завершает вызов без значения
198   Объявляет — FMovieSceneActorReferenceChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneActorReferenceChannel>(0);
199   Объявляет — const FMovieSceneActorReferenceKey DefaultReferenceKey = Channel->GetDefault();
202   Перебор — for (const FMovieSceneChannelEntry& Entry : MovieSceneSection->GetChannelProxy().GetAllEntries())
204     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
206     Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
208       Вызывает Channels[Index]->Reset()
212   Вызывает Channel->SetDefault(DefaultReferenceKey)
218   Записывает в bRemoveSection значение false
220   Если (UObject* DefaultObject = ObjectToRecord->GetClass()->GetDefaultObject())
222     Объявляет — AActor* CurrentActorValue = EvaluateBinding(DefaultObject);
223     Объявляет — const FMovieSceneActorReferenceKey ActorReferenceKey = ActorToReferenceKey(CurrentActorValue);
224     Если (ActorReferenceKey == DefaultReferenceKey)
226       Записывает в bRemoveSection значение true
230   Если (bRemoveSection && FTrackRecorderSettings::IsDefaultPropertyTrack(ObjectToRecord.Get(), PropertyBinding->GetPropertyPath(), TrackRecorderSettings.DefaultTracks))
232     Записывает в bRemoveSection значение false
237 Если (bRemoveSection || bExclude)
239   Объявляет — UMovieSceneTrack* MovieSceneTrack = CastChecked<UMovieSceneTrack>(MovieSceneSection->GetOuter());
241   Вызывает UE_LOGF(LogTakesCore, Log, "Removed unused track (%ls) for (%ls)", *MovieSceneTrack->GetTrackName().ToString(), *ObjectToRecord->GetName())
243   Вызывает MovieSceneTrack->RemoveSection(*MovieSceneSection)
244   Вызывает MovieScene->RemoveTrack(*MovieSceneTrack)
```

<a id="sym-909642"></a>

## UMovieSceneActorReferenceTrackRecorder::ActorToReferenceKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 248 · function

```
FMovieSceneActorReferenceKey UMovieSceneActorReferenceTrackRecorder::ActorToReferenceKey(AActor * InActor) const
```

AST · строки 248–326

```
250 Если (InActor != nullptr)
252   Объявляет — ULevelSequence* RootLevelSequence = OwningTakeRecorderSource->GetRootLevelSequence();
253   Вызывает check(RootLevelSequence)
255   Объявляет — FMovieSceneObjectBindingID Binding;
257   Объявляет — ULevelSequence* TargetLevelSequence = OwningTakeRecorderSource->GetLevelSequence(InActor);
258   Если (ensure(TargetLevelSequence))
260     Объявляет — bool bIsActorBeingRecorded = false;
261     Если (UTakeRecorderSources* RootSources = ITakeRecorderSourcesManager::GetChecked().FindSources(RootLevelSequence))
263       Перебор — for (const UTakeRecorderSource* Source : RootSources->GetSources())
265         Если (Source && Source->IsActorSourceForActor(InActor))
267           Записывает в bIsActorBeingRecorded значение true
268           Выходит из ближайшего цикла или switch — break;
273     Объявляет — UE::TakesCore::FActorSequenceInformation InActorSeqInfo(TargetLevelSequence, InActor);
274     Объявляет — FGuid ActorId = InActorSeqInfo.GetCachedObjectBindingGuid();
276     Если (!ActorId.IsValid())
279       Записывает в ActorId значение TakesUtils::ResolveActorFromSequence(InActor, TargetLevelSequence)
289     Если (!bIsActorBeingRecorded)
292       Объявляет — UTakeRecorderSources* Sources = ITakeRecorderSourcesManager::GetChecked().FindOrAddSources(TargetLevelSequence);
293       Объявляет — ULevelSequence* RecordingSequence = TargetLevelSequence = Sources->AddSourceForActorBinding(InActor, TargetLevelSequence);
298       Если (!ActorId.IsValid())
300         Вызывает check(RecordingSequence)
301         Записывает в TargetLevelSequence значение RecordingSequence
302         Записывает в ActorId значение TakesUtils::ResolveActorFromSequence(InActor, TargetLevelSequence)
307     Если (ensure(ActorId.IsValid()))
309       Объявляет — const FMovieSceneSequenceID TargetSequenceID = OwningTakeRecorderSource->GetLevelSequenceID(InActor);
310       Объявляет — const FMovieSceneSequenceID ThisSequenceID = OwningTakeRecorderSource->GetSequenceID();
313       Записывает в Binding значение UE::MovieScene::FRelativeObjectBindingID(ThisSequenceID, TargetSequenceID, ActorId, OwningTakeRecorderSource->GetRootLevelSequence())
317   Если (Binding.IsValid())
319     Объявляет — FMovieSceneActorReferenceKey NewKey;
320     Записывает в NewKey.Object значение MoveTemp(Binding)
321     Возвращает NewKey
325 Возвращает FMovieSceneActorReferenceKey()
```

<a id="sym-909643"></a>

## UMovieSceneActorReferenceTrackRecorder::EvaluateBinding

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneActorReferenceTrackRecorder.cpp, строка 328 · function

```
AActor * UMovieSceneActorReferenceTrackRecorder::EvaluateBinding(const UObject * OwningObject) const
```

AST · строки 328–352

```
330 Если (OwningObject == nullptr)
332   Записывает в OwningObject значение ObjectToRecord.Get()
335 Вызывает check(OwningObject)
337 Объявляет — const FProperty* PropertyToRecord = PropertyBinding->GetProperty(*OwningObject);
338 Вызывает check(PropertyToRecord)
340 Объявляет — AActor* ActorValue = nullptr;
341 Если (PropertyToRecord->IsA<FSoftObjectProperty>())
343   Объявляет — const TSoftObjectPtr<AActor> ActorValueSoftObjectPtr = PropertyBinding->GetCurrentValue<TSoftObjectPtr<AActor>>(*OwningObject);
344   Записывает в ActorValue значение ActorValueSoftObjectPtr.LoadSynchronous()
346 Иначе
346   Если (PropertyToRecord->IsA<FObjectProperty>())
348     Записывает в ActorValue значение Cast<AActor>(PropertyBinding->GetCurrentValue<TObjectPtr<UObject>>(*OwningObject))
351 Возвращает ActorValue
```

<a id="sym-909644"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(AnimationSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909645"></a>

## FMovieSceneAnimationTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 42 · function

```
bool FMovieSceneAnimationTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 42–53

```
44 Если (InObjectToRecord->IsA<USkeletalMeshComponent>())
46   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InObjectToRecord);
47   Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset())
49     Возвращает true
52 Возвращает false
```

<a id="sym-909646"></a>

## FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 55 · function

```
UMovieSceneTrackRecorder * FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 55–58

```
57 Возвращает NewObject<UMovieSceneAnimationTrackRecorder>()
```

<a id="sym-909647"></a>

## UMovieSceneAnimationTrackRecorder::CreateAnimationAssetAndSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 60 · function

```
void UMovieSceneAnimationTrackRecorder::CreateAnimationAssetAndSequence(const AActor * Actor,const FDirectoryPath & AnimationDirectory)
```

AST · строки 60–108

```
62 Объявляет — UMovieSceneAnimationTrackRecorderSettings* AnimSettings = CastChecked<UMovieSceneAnimationTrackRecorderSettings>(Settings.Get());
64 Объявляет — TStrongObjectPtr<USkeletalMeshComponent> StrongSkeletalMeshComponent = SkeletalMeshComponent.Pin();
65 Если (!StrongSkeletalMeshComponent.IsValid())
67   Завершает вызов без значения
70 Записывает в SkeletalMesh значение StrongSkeletalMeshComponent->GetSkeletalMeshAsset()
72 Если (SkeletalMesh.IsValid())
74   Записывает в ComponentTransform значение StrongSkeletalMeshComponent->GetComponentToWorld().GetRelativeTransform(Actor->GetTransform())
75   Ветка препроцессора — #if WITH_EDITOR
76     Объявляет — FString AnimationAssetName = Actor->GetActorLabel();
77     Ветка препроцессора — #else // WITH_EDITOR
78       Объявляет — FString AnimationAssetName = Actor->GetName();
81   Объявляет — FString DirectoryPath = AnimationDirectory.Path;
83   Если (ULevelSequence* LeaderLevelSequence = OwningTakeRecorderSource->GetRootLevelSequence())
85     Ветка препроцессора — #if WITH_EDITOR
86       Объявляет — UTakeMetaData* AssetMetaData = LeaderLevelSequence->FindMetaData<UTakeMetaData>();
88       Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
89       Записывает в Context->Actor значение Actor
91       Записывает в AnimationAssetName значение AssetMetaData->GenerateAssetPath(AnimSettings->AnimationAssetName, Context)
92       Записывает в DirectoryPath значение AssetMetaData->GenerateAssetPath(DirectoryPath, Context)
96   Записывает в AnimSequence значение TakesUtils::MakeNewAsset<UAnimSequence>(DirectoryPath, AnimationAssetName)
97   Если (AnimSequence.IsValid())
99     Вызывает AnimSequence.Get()->MarkPackageDirty()
101     Вызывает FAssetRegistryModule::AssetCreated(AnimSequence.Get())
104     Вызывает AnimSequence->SetSkeleton(StrongSkeletalMeshComponent->GetSkeletalMeshAsset()->GetSkeleton())
```

<a id="sym-909648"></a>

## GetActorInSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 110 · function

```
FGuid GetActorInSequence(AActor * InActor,UMovieScene * MovieScene)
```

AST · строки 110–127

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — FString ActorTargetName = InActor->GetActorLabel();
114   Ветка препроцессора — #else // WITH_EDITOR
115     Объявляет — FString ActorTargetName = InActor->GetName();
118 Цикл — for (int32 PossessableCount = 0; PossessableCount < MovieScene->GetPossessableCount(); ++PossessableCount)
120   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableCount);
121   Если (Possessable.GetName() == ActorTargetName || Possessable.Tags.Contains(*ActorTargetName))
123     Возвращает Possessable.GetGuid()
126 Возвращает FGuid()
```

<a id="sym-909649"></a>

## UMovieSceneAnimationTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 129 · function

```
void UMovieSceneAnimationTrackRecorder::CreateTrackImpl()
```

AST · строки 129–244

```
131 Если (MovieScene.IsValid())
133   Если (TStrongObjectPtr<UObject> StrongObjectToRecord = ObjectToRecord.Pin())
135     Объявляет — AActor* Actor = nullptr;
136     Записывает в SkeletalMeshComponent значение CastChecked<USkeletalMeshComponent>(StrongObjectToRecord.Get())
137     Записывает в Actor значение SkeletalMeshComponent->GetOwner()
140     Объявляет — FString PathToRecordTo = FPackageName::GetLongPackagePath(MovieScene->GetOutermost()->GetPathName());
141     Объявляет — FString BaseName = MovieScene->GetName();
143     Объявляет — FDirectoryPath AnimationDirectory;
144     Записывает в AnimationDirectory.Path значение PathToRecordTo
146     Объявляет — UMovieSceneAnimationTrackRecorderSettings* AnimSettings = CastChecked<UMovieSceneAnimationTrackRecorderSettings>(Settings.Get());
147     Если (AnimSettings->AnimationSubDirectory.Len())
149       Обновляет AnimationDirectory.Path операцией /= с AnimSettings->AnimationSubDirectory
152     Вызывает CreateAnimationAssetAndSequence(Actor, AnimationDirectory)
154     Если (AnimSequence.IsValid())
158       Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
159       Объявляет — FFrameRate SampleRate = CurrentFrameTime.IsSet() ? CurrentFrameTime.GetValue().Rate : MovieScene->GetDisplayRate();
161       Объявляет — FText Error;
162       Объявляет — FString Name = SkeletalMeshComponent->GetName();
163       Объявляет — FName SerializedType("Animation");
164       Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *(SerializedType.ToString()), *Name);
166       Объявляет — float IntervalTime = SampleRate.AsDecimal() > 0.0f ? 1.0f / SampleRate.AsDecimal() : FAnimationRecordingSettings::DefaultSampleFrameRate.AsInterval();
167       Объявляет — FAnimationFileHeader Header(SerializedType, ObjectGuid, IntervalTime);
169       Объявляет — USkeleton* AnimSkeleton = AnimSequence->GetSkeleton();
172       Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = SkeletalMeshComponent->LeaderPoseComponent.Get();
173       Объявляет — const TArray<FTransform>* SpaceBases;
174       Если (LeaderPoseComponentInst)
176         Записывает в SpaceBases значение &LeaderPoseComponentInst->GetComponentSpaceTransforms()
178       Иначе
180         Записывает в SpaceBases значение &SkeletalMeshComponent->GetComponentSpaceTransforms()
182       Цикл — for (int32 BoneIndex = 0; BoneIndex < SpaceBases->Num(); ++BoneIndex)
185         Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetSkeletonBoneIndexFromMeshBoneIndex( SkeletalMeshComponent->LeaderPoseComponent != nullptr ? SkeletalMeshComponent->LeaderPoseComponent->GetSkinnedAsset() : SkeletalMeshComponent->GetSkinnedAsset(), BoneIndex);
189         Если (BoneTreeIndex != INDEX_NONE)
192           Объявляет — FName BoneTreeName = AnimSkeleton->GetReferenceSkeleton().GetBoneName(BoneTreeIndex);
193           Вызывает Header.AddNewRawTrack(BoneTreeName)
196       Записывает в Header.ActorGuid значение GetActorInSequence(Actor, MovieScene.Get())
197       Записывает в Header.StartTime значение 0.f
199       Если (!AnimationSerializer.OpenForWrite(FileName, Header, Error))
201         Ветка препроцессора — #if WITH_EDITOR
203           Вызывает UE_LOGF(AnimationSerialization, Warning, "Error Opening Animation Sequencer File: Object '%ls' Error '%ls'", *(Name), *(Error.ToString()))
206       Записывает в bAnimationRecorderCreated значение false
208       Объявляет — UMovieSceneSkeletalAnimationTrack* AnimTrack = MovieScene->FindTrack<UMovieSceneSkeletalAnimationTrack>(ObjectGuid);
209       Если (!AnimTrack)
211         Записывает в AnimTrack значение MovieScene->AddTrack<UMovieSceneSkeletalAnimationTrack>(ObjectGuid)
213       Иначе
215         Вызывает AnimTrack->RemoveAllAnimationData()
218       Если (AnimTrack)
220         Объявляет — FText AnimationTrackDisplayName = AnimSettings->AnimationTrackName;
221         Если (const ULevelSequence* LeaderLevelSequence = OwningTakeRecorderSource->GetRootLevelSequence())
223           Ветка препроцессора — #if WITH_EDITOR
224             Объявляет — const UTakeMetaData* AssetMetaData = LeaderLevelSequence->FindMetaData<UTakeMetaData>();
226             Объявляет — UTakeRecorderNamingTokensContext* Context = NewObject<UTakeRecorderNamingTokensContext>();
227             Записывает в Context->Actor значение Actor
229             Записывает в AnimationTrackDisplayName значение FText::FromString(AssetMetaData->GenerateAssetPath(AnimationTrackDisplayName.ToString(), Context))
233         Ветка препроцессора — #if WITH_EDITOR
234           Вызывает AnimTrack->SetDisplayName(AnimationTrackDisplayName)
237         Вызывает AnimTrack->AddNewAnimation(FFrameNumber(0), AnimSequence.Get())
238         Записывает в MovieSceneSection значение Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->GetAllSections()[0])
239         Записывает в MovieSceneSection->Params.bForceCustomMode значение true
```

<a id="sym-909650"></a>

## UMovieSceneAnimationTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 246 · function

```
void UMovieSceneAnimationTrackRecorder::StopRecordingImpl()
```

AST · строки 246–259

```
248 Вызывает AnimationSerializer.Close()
250 Ветка препроцессора — #if WITH_EDITOR
251   Если (AnimationRecorder.IsValid())
254     Объявляет — const bool bShowAnimationAssetCreatedToast = false;
255     Записывает в InitialRootTransform значение AnimationRecorder->GetRecorder().Get()->GetInitialRootTransform()
256     Вызывает AnimationRecorder->FinishRecording(bShowAnimationAssetCreatedToast)
```

<a id="sym-909651"></a>

## UMovieSceneAnimationTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 261 · function

```
void UMovieSceneAnimationTrackRecorder::FinalizeTrackImpl()
```

AST · строки 261–287

```
263 Если (MovieSceneSection.IsValid() && AnimSequence.IsValid() && MovieSceneSection->HasStartFrame())
265   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
266   Объявляет — FFrameNumber SequenceLength = (AnimSequence->GetPlayLength() * TickResolution).FloorToFrame();
268   Вызывает MovieSceneSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(MovieSceneSection->GetInclusiveStartFrame() + SequenceLength))
271 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
272 Если (TrackRecorderSettings.bSaveRecordedAssets)
274   Вызывает TakesUtils::SaveAsset(GetAnimSequence(), TrackRecorderSettings.bRecordToPossessable)
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (bRecordingFailedToStart)
280     Объявляет — FMessageLog TakeRecorderMessageLog("TakeRecorder");
281     Вызывает TakeRecorderMessageLog.Warning(FText::Format( LOCTEXT("AnimRecorderInitFailed", "Animation recorder failed to be created, possibly due to the target object no longer being valid. Binding: '{0}'."), FText::FromString(ObjectGuid.ToString())))
284     Вызывает TakeRecorderMessageLog.Notify(LOCTEXT("AnimRecorderInitFailedNotify", "Animation recording was skipped for one or more bindings."))
```

<a id="sym-909652"></a>

## UMovieSceneAnimationTrackRecorder::CancelTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 289 · function

```
void UMovieSceneAnimationTrackRecorder::CancelTrackImpl()
```

AST · строки 289–304

```
291 Объявляет — TArray<UObject*> AssetsToCleanUp;
292 Если (UAnimSequence* Anim = GetAnimSequence())
294   Вызывает AssetsToCleanUp.Add(Anim)
298 Ветка препроцессора — #if WITH_EDITOR
299   Если (GEditor && AssetsToCleanUp.Num() > 0)
301     Вызывает ObjectTools::ForceDeleteObjects(AssetsToCleanUp, false)
```

<a id="sym-909653"></a>

## UMovieSceneAnimationTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 306 · function

```
void UMovieSceneAnimationTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 306–409

```
308 Ветка препроцессора — #if WITH_EDITOR
311   Объявляет — float CurrentSeconds = CurrentTime.AsSeconds();
313   Если (!bAnimationRecorderCreated && !bRecordingFailedToStart)
334     Если (TStrongObjectPtr<UObject> StrongObjectToRecord = ObjectToRecord.Pin())
336       Записывает в bAnimationRecorderCreated значение true
337       Объявляет — AActor* Actor = nullptr;
338       Записывает в SkeletalMeshComponent значение CastChecked<USkeletalMeshComponent>(StrongObjectToRecord.Get())
339       Записывает в Actor значение SkeletalMeshComponent->GetOwner()
340       Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
341       Объявляет — USceneComponent* AttachParent = RootComponent ? RootComponent->GetAttachParent() : nullptr;
343       Объявляет — UMovieSceneAnimationTrackRecorderSettings* AnimSettings = CastChecked<UMovieSceneAnimationTrackRecorderSettings>(Settings.Get());
347       Записывает в bRootWasRemoved значение SkeletalMeshComponent->CreationMethod != EComponentCreationMethod::Native ? false : AnimSettings->bRemoveRootAnimation
350       Объявляет — bool bRecordInWorldSpace = bRootWasRemoved == false ? false : true;
352       Объявляет — FTrackRecorderSettings TrackRecorderSettings;
353       Если (OwningTakeRecorderSource)
355         Записывает в TrackRecorderSettings значение OwningTakeRecorderSource->GetTrackRecorderSettings()
358       Если (bRecordInWorldSpace && AttachParent && OwningTakeRecorderSource)
361         Записывает в bRecordInWorldSpace значение !OwningTakeRecorderSource->IsOtherActorBeingRecorded(AttachParent->GetOwner())
364       Объявляет — FFrameRate SampleRate = MovieScene->GetDisplayRate();
367       Объявляет — FAnimationRecordingSettings RecordingSettings;
368       Записывает в RecordingSettings.SampleFrameRate значение SampleRate
369       Записывает в RecordingSettings.InterpMode значение AnimSettings->InterpMode
370       Записывает в RecordingSettings.TangentMode значение AnimSettings->TangentMode
371       Записывает в RecordingSettings.bSetRetargetSourceAsset значение AnimSettings->bSetRetargetSourceAsset
372       Записывает в RecordingSettings.Length значение 0
373       Записывает в RecordingSettings.bRecordInWorldSpace значение bRecordInWorldSpace
374       Записывает в RecordingSettings.bRemoveRootAnimation значение bRootWasRemoved
375       Записывает в RecordingSettings.bCheckDeltaTimeAtBeginning значение false
376       Записывает в RecordingSettings.IncludeAnimationNames значение TrackRecorderSettings.IncludeAnimationNames
377       Записывает в RecordingSettings.ExcludeAnimationNames значение TrackRecorderSettings.ExcludeAnimationNames
379       Записывает в AnimationRecorder значение MakeShared<FAnimRecorderInstance>()
381       Вызывает AnimationRecorder->Init(SkeletalMeshComponent.Get(), AnimSequence.Get(), &AnimationSerializer, RecordingSettings)
382       Вызывает AnimationRecorder->BeginRecording()
384     Иначе
387       Записывает в bRecordingFailedToStart значение true
388       Ветка препроцессора — #if WITH_EDITOR
389         Вызывает UE_LOGF(AnimationSerialization, Warning, "Animation recorder failed to be created, possibly due to the target object no longer being valid.")
393   Иначе
393     Если (bAnimationRecorderCreated)
395       Объявляет — float DeltaTime = CurrentSeconds - PreviousSeconds;
396       Вызывает AnimationRecorder->Update(DeltaTime)
399   Записывает в PreviousSeconds значение CurrentSeconds
402   Если (SkeletalMeshComponent.IsValid())
405     Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение false
406     Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
```

<a id="sym-909654"></a>

## UMovieSceneAnimationTrackRecorder::RemoveRootMotion

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 411 · function

```
void UMovieSceneAnimationTrackRecorder::RemoveRootMotion()
```

AST · строки 411–425

```
413 Если (AnimSequence.IsValid())
415   Если (bRootWasRemoved)
421     Записывает в AnimSequence->bForceRootLock значение true
422     Записывает в AnimSequence->RootMotionRootLock значение ERootMotionRootLock::Zero
```

<a id="sym-909655"></a>

## UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 427 · function

```
void UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes(const FString & HoursName,const FString & MinutesName,const FString & SecondsName,const FString & FramesName,const FString & SubFramesName,const FString & SlateName,const FString & Slate)
```

AST · строки 427–439

```
429 Объявляет — FProcessRecordedTimeParams Params{ .HoursName = HoursName, .MinutesName = MinutesName, .SecondsName = SecondsName, .FramesName = FramesName, .SubFramesName = SubFramesName, .SlateName = SlateName, .Slate = Slate, };
438 Вызывает ProcessRecordedTimes(Params)
```

<a id="sym-909656"></a>

## UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 440 · function

```
void UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes(const FProcessRecordedTimeParams & InParams)
```

AST · строки 440–449

```
442 Ветка препроцессора — #if WITH_EDITOR
443   Если (AnimationRecorder.IsValid())
445     Объявляет — UMovieSceneAnimationTrackRecorderSettings* AnimSettings = CastChecked<UMovieSceneAnimationTrackRecorderSettings>(Settings.Get());
446     Вызывает AnimationRecorder->ProcessRecordedTimes(AnimSequence.Get(), SkeletalMeshComponent.Get(), AnimSettings->TimecodeBoneMethod, InParams)
```

<a id="sym-909657"></a>

## UMovieSceneAnimationTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 451 · function

```
bool UMovieSceneAnimationTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 451–583

```
454 Объявляет — bool bFileExists = AnimationSerializer.DoesFileExist(FileName);
455 Если (bFileExists)
457   Объявляет — FText Error;
458   Объявляет — FAnimationFileHeader Header;
460   Если (AnimationSerializer.OpenForRead(FileName, Header, Error))
462     Вызывает AnimationSerializer.GetDataRanges([this, InMovieScene, FileName, Header, ActorGuidToActorMap, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, FileName, Header, ActorGuidToActorMap, InCompletionCallback]() { TArray<FAnimationSerializedFrame> &InFrames = AnimationSerializer.ResultData; if (InFrames.Num() > 0) { UMovieSceneSkeletalAnimationTrack* AnimTrack = InMovieScene->FindTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid); if (!AnimTrack) { AnimTrack = InMovieScene->AddTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid); } else { AnimTrack->RemoveAllAnimationData(); } if (AnimTrack) { AActor*const* Actors = ActorGuidToActorMap.Find(Header.ActorGuid); if (Actors && Actors[0]->FindComponentByClass<USkeletalMeshComponent>()) { const AActor* Actor = Actors[0]; ObjectToRecord = Actor->FindComponentByClass<USkeletalMeshComponent>(); MovieScene = InMovieScene; SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(ObjectToRecord.Get()); FString PathToRecordTo = FPackageName::GetLongPackagePath(MovieScene->GetOutermost()->GetPathName()); FString BaseName = MovieScene->GetName(); FDirectoryPath AnimationDirectory; AnimationDirectory.Path = PathToRecordTo; CreateAnimationAssetAndSequence(Actor,AnimationDirectory); // Recording the curve data is only possible at editor time and not at runtime. As this is part of a load, // which is not going to be something that will be supported at runtime, for now this can simply be guarded. #if WITH_EDITOR AnimSequence->DeleteNotifyTrackData(); IAnimationDataController& Controller = AnimSequence->GetController(); { IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("LoadRecordedFile_Bracket", "Loading recorded animation file")); Controller.InitializeModel(); Controller.ResetModel(); const float FloatDenominator = 1000.0f; const float Numerator = FloatDenominator / Header.IntervalTime; const FFrameRate FrameRate(Numerator, FloatDenominator); Controller.SetFrameRate(FrameRate); int32 MaxNumberOfKeys = 0; for (int32 TrackIndex = 0; TrackIndex < Header.AnimationTrackNames.Num(); ++TrackIndex) { Controller.AddBoneCurve(Header.AnimationTrackNames[TrackIndex]); TArray<FVector3f> PosKeys; TArray<FQuat4f> RotKeys; TArray<FVector3f> ScaleKeys; // Generate key arrays for (const FAnimationSerializedFrame& SerializedFrame : InFrames) { const FSerializedAnimation& Frame = SerializedFrame.Frame; PosKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].PosKey)); RotKeys.Add(FQuat4f(Frame.AnimationData[TrackIndex].RotKey)); ScaleKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].ScaleKey)); } MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, PosKeys.Num()); MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, RotKeys.Num()); MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, ScaleKeys.Num()); Controller.SetBoneTrackKeys(Header.AnimationTrackNames[TrackIndex], PosKeys, RotKeys, ScaleKeys); } const FFrameNumber FrameNumber = FrameRate.AsFrameNumber((MaxNumberOfKeys > 1) ? (MaxNumberOfKeys - 1) * Header.IntervalTime : FrameRate.AsInterval()); Controller.SetNumberOfFrames(FrameNumber); Controller.NotifyPopulated(); } #endif // WITH_EDITOR AnimSequence->MarkPackageDirty(); FFrameRate TickResolution = InMovieScene->GetTickResolution();; // save the package to disk, for convenience and so we can run this in standalone mod UPackage* const Package = AnimSequence->GetOutermost(); FString const PackageName = Package->GetName(); FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension()); FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Standalone; SaveArgs.SaveFlags = SAVE_NoError; UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs); FFrameNumber SequenceLength = (AnimSequence->GetPlayLength() * TickResolution).FloorToFrame(); FFrameNumber StartFrame = (Header.StartTime * TickResolution).FloorToFrame(); AnimTrack->AddNewAnimation(StartFrame, AnimSequence.Get()); MovieSceneSection = Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->GetAllSections()[0]); MovieSceneSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(MovieSceneSection->GetInclusiveStartFrame() + SequenceLength)); } } } AnimationSerializer.Close(); InCompletionCallback(); }; //callback AnimationSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
574     Возвращает true
576   Иначе
578     Вызывает AnimationSerializer.Close()
582 Возвращает false
```

<a id="sym-909658"></a>

## UMovieSceneAnimationTrackRecorder::LoadRecordedFile::__anond145e6400102

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 463 · function

```
UMovieSceneAnimationTrackRecorder::LoadRecordedFile::__anond145e6400102(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 463–573

```
462 Захват лямбды — [this, InMovieScene, FileName, Header, ActorGuidToActorMap, InCompletionCallback]
464 Объявляет — auto OnReadComplete = [this, InMovieScene, FileName, Header, ActorGuidToActorMap, InCompletionCallback]() { TArray<FAnimationSerializedFrame> &InFrames = AnimationSerializer.ResultData; if (InFrames.Num() > 0) { UMovieSceneSkeletalAnimationTrack* AnimTrack = InMovieScene->FindTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid); if (!AnimTrack) { AnimTrack = InMovieScene->AddTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid); } else { AnimTrack->RemoveAllAnimationData(); } if (AnimTrack) { AActor*const* Actors = ActorGuidToActorMap.Find(Header.ActorGuid); if (Actors && Actors[0]->FindComponentByClass<USkeletalMeshComponent>()) { const AActor* Actor = Actors[0]; ObjectToRecord = Actor->FindComponentByClass<USkeletalMeshComponent>(); MovieScene = InMovieScene; SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(ObjectToRecord.Get()); FString PathToRecordTo = FPackageName::GetLongPackagePath(MovieScene->GetOutermost()->GetPathName()); FString BaseName = MovieScene->GetName(); FDirectoryPath AnimationDirectory; AnimationDirectory.Path = PathToRecordTo; CreateAnimationAssetAndSequence(Actor,AnimationDirectory); // Recording the curve data is only possible at editor time and not at runtime. As this is part of a load, // which is not going to be something that will be supported at runtime, for now this can simply be guarded. #if WITH_EDITOR AnimSequence->DeleteNotifyTrackData(); IAnimationDataController& Controller = AnimSequence->GetController(); { IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("LoadRecordedFile_Bracket", "Loading recorded animation file")); Controller.InitializeModel(); Controller.ResetModel(); const float FloatDenominator = 1000.0f; const float Numerator = FloatDenominator / Header.IntervalTime; const FFrameRate FrameRate(Numerator, FloatDenominator); Controller.SetFrameRate(FrameRate); int32 MaxNumberOfKeys = 0; for (int32 TrackIndex = 0; TrackIndex < Header.AnimationTrackNames.Num(); ++TrackIndex) { Controller.AddBoneCurve(Header.AnimationTrackNames[TrackIndex]); TArray<FVector3f> PosKeys; TArray<FQuat4f> RotKeys; TArray<FVector3f> ScaleKeys; // Generate key arrays for (const FAnimationSerializedFrame& SerializedFrame : InFrames) { const FSerializedAnimation& Frame = SerializedFrame.Frame; PosKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].PosKey)); RotKeys.Add(FQuat4f(Frame.AnimationData[TrackIndex].RotKey)); ScaleKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].ScaleKey)); } MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, PosKeys.Num()); MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, RotKeys.Num()); MaxNumberOfKeys = FMath::Max(MaxNumberOfKeys, ScaleKeys.Num()); Controller.SetBoneTrackKeys(Header.AnimationTrackNames[TrackIndex], PosKeys, RotKeys, ScaleKeys); } const FFrameNumber FrameNumber = FrameRate.AsFrameNumber((MaxNumberOfKeys > 1) ? (MaxNumberOfKeys - 1) * Header.IntervalTime : FrameRate.AsInterval()); Controller.SetNumberOfFrames(FrameNumber); Controller.NotifyPopulated(); } #endif // WITH_EDITOR AnimSequence->MarkPackageDirty(); FFrameRate TickResolution = InMovieScene->GetTickResolution();; // save the package to disk, for convenience and so we can run this in standalone mod UPackage* const Package = AnimSequence->GetOutermost(); FString const PackageName = Package->GetName(); FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension()); FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Standalone; SaveArgs.SaveFlags = SAVE_NoError; UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs); FFrameNumber SequenceLength = (AnimSequence->GetPlayLength() * TickResolution).FloorToFrame(); FFrameNumber StartFrame = (Header.StartTime * TickResolution).FloorToFrame(); AnimTrack->AddNewAnimation(StartFrame, AnimSequence.Get()); MovieSceneSection = Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->GetAllSections()[0]); MovieSceneSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(MovieSceneSection->GetInclusiveStartFrame() + SequenceLength)); } } } AnimationSerializer.Close(); InCompletionCallback(); };
571 Вызывает AnimationSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909659"></a>

## UMovieSceneAnimationTrackRecorder::LoadRecordedFile::__anond145e6400102::__anond145e6400202

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorder.cpp, строка 465 · function

```
UMovieSceneAnimationTrackRecorder::LoadRecordedFile::__anond145e6400102::__anond145e6400202()
```

Лямбда AST · строки 465–569

```
464 Захват лямбды — [this, InMovieScene, FileName, Header, ActorGuidToActorMap, InCompletionCallback]
466 Объявляет — TArray<FAnimationSerializedFrame> &InFrames = AnimationSerializer.ResultData;
467 Если (InFrames.Num() > 0)
470   Объявляет — UMovieSceneSkeletalAnimationTrack* AnimTrack = InMovieScene->FindTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid);
471   Если (!AnimTrack)
473     Записывает в AnimTrack значение InMovieScene->AddTrack<UMovieSceneSkeletalAnimationTrack>(Header.Guid)
475   Иначе
477     Вызывает AnimTrack->RemoveAllAnimationData()
479   Если (AnimTrack)
481     Объявляет — AActor*const* Actors = ActorGuidToActorMap.Find(Header.ActorGuid);
482     Если (Actors && Actors[0]->FindComponentByClass<USkeletalMeshComponent>())
484       Объявляет — const AActor* Actor = Actors[0];
485       Записывает в ObjectToRecord значение Actor->FindComponentByClass<USkeletalMeshComponent>()
486       Записывает в MovieScene значение InMovieScene
487       Записывает в SkeletalMeshComponent значение CastChecked<USkeletalMeshComponent>(ObjectToRecord.Get())
489       Объявляет — FString PathToRecordTo = FPackageName::GetLongPackagePath(MovieScene->GetOutermost()->GetPathName());
490       Объявляет — FString BaseName = MovieScene->GetName();
491       Объявляет — FDirectoryPath AnimationDirectory;
492       Записывает в AnimationDirectory.Path значение PathToRecordTo
494       Вызывает CreateAnimationAssetAndSequence(Actor,AnimationDirectory)
498       Ветка препроцессора — #if WITH_EDITOR
499         Вызывает AnimSequence->DeleteNotifyTrackData()
501         Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
503         Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("LoadRecordedFile_Bracket", "Loading recorded animation file"));
504         Вызывает Controller.InitializeModel()
505         Вызывает Controller.ResetModel()
507         Объявляет — const float FloatDenominator = 1000.0f;
508         Объявляет — const float Numerator = FloatDenominator / Header.IntervalTime;
509         Объявляет — const FFrameRate FrameRate(Numerator, FloatDenominator);
510         Вызывает Controller.SetFrameRate(FrameRate)
512         Объявляет — int32 MaxNumberOfKeys = 0;
513         Цикл — for (int32 TrackIndex = 0; TrackIndex < Header.AnimationTrackNames.Num(); ++TrackIndex)
515           Вызывает Controller.AddBoneCurve(Header.AnimationTrackNames[TrackIndex])
517           Объявляет — TArray<FVector3f> PosKeys;
518           Объявляет — TArray<FQuat4f> RotKeys;
519           Объявляет — TArray<FVector3f> ScaleKeys;
522           Перебор — for (const FAnimationSerializedFrame& SerializedFrame : InFrames)
524             Объявляет — const FSerializedAnimation& Frame = SerializedFrame.Frame;
525             Вызывает PosKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].PosKey))
526             Вызывает RotKeys.Add(FQuat4f(Frame.AnimationData[TrackIndex].RotKey))
527             Вызывает ScaleKeys.Add(FVector3f(Frame.AnimationData[TrackIndex].ScaleKey))
530           Записывает в MaxNumberOfKeys значение FMath::Max(MaxNumberOfKeys, PosKeys.Num())
531           Записывает в MaxNumberOfKeys значение FMath::Max(MaxNumberOfKeys, RotKeys.Num())
532           Записывает в MaxNumberOfKeys значение FMath::Max(MaxNumberOfKeys, ScaleKeys.Num())
534           Вызывает Controller.SetBoneTrackKeys(Header.AnimationTrackNames[TrackIndex], PosKeys, RotKeys, ScaleKeys)
537         Объявляет — const FFrameNumber FrameNumber = FrameRate.AsFrameNumber((MaxNumberOfKeys > 1) ? (MaxNumberOfKeys - 1) * Header.IntervalTime : FrameRate.AsInterval());
538         Вызывает Controller.SetNumberOfFrames(FrameNumber)
540         Вызывает Controller.NotifyPopulated()
544       Вызывает AnimSequence->MarkPackageDirty()
545       Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
545       Операция — ;
548       Объявляет — UPackage* const Package = AnimSequence->GetOutermost();
549       Объявляет — FString const PackageName = Package->GetName();
550       Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
551       Объявляет — FSavePackageArgs SaveArgs;
552       Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
553       Записывает в SaveArgs.SaveFlags значение SAVE_NoError
554       Вызывает UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs)
557       Объявляет — FFrameNumber SequenceLength = (AnimSequence->GetPlayLength() * TickResolution).FloorToFrame();
558       Объявляет — FFrameNumber StartFrame = (Header.StartTime * TickResolution).FloorToFrame();
559       Вызывает AnimTrack->AddNewAnimation(StartFrame, AnimSequence.Get())
560       Записывает в MovieSceneSection значение Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->GetAllSections()[0])
561       Вызывает MovieSceneSection->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(MovieSceneSection->GetInclusiveStartFrame() + SequenceLength))
567 Вызывает AnimationSerializer.Close()
568 Вызывает InCompletionCallback()
```

<a id="sym-909660"></a>

## UMovieSceneAnimationTrackRecorderEditorSettings::UMovieSceneAnimationTrackRecorderEditorSettings

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorderSettings.cpp, строка 11 · function

```
UMovieSceneAnimationTrackRecorderEditorSettings::UMovieSceneAnimationTrackRecorderEditorSettings(const FObjectInitializer & ObjInit)
```

AST · строки 11–22

```
12 Инициализирует — : Super(ObjInit) , AnimationTrackName(NSLOCTEXT("UMovieSceneAnimationTrackRecorderSettings", "DefaultAnimationTrackName", "{actor}_anim")) , AnimationAssetName(TEXT("{actor}_{takeName}")) , AnimationSubDirectory(TEXT("Animation")) , InterpMode() , TangentMode() , bRemoveRootAnimation(true) , bSetRetargetSourceAsset(true)
21 Записывает в TimecodeBoneMethod.BoneMode значение ETimecodeBoneMode::Root
```

<a id="sym-909661"></a>

## UMovieSceneAnimationTrackRecorderEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneAnimationTrackRecorderSettings.cpp, строка 25 · function

```
void UMovieSceneAnimationTrackRecorderEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 25–33

```
27 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Если (HasAnyFlags(RF_ClassDefaultObject))
31   Вызывает SaveConfig()
```

<a id="sym-909662"></a>

## FMovieSceneParticleTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneParticleTrackRecorder.cpp, строка 10 · function

```
bool FMovieSceneParticleTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 10–13

```
12 Возвращает InObjectToRecord->IsA<UParticleSystemComponent>()
```

<a id="sym-909663"></a>

## FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneParticleTrackRecorder.cpp, строка 15 · function

```
UMovieSceneTrackRecorder * FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 15–18

```
17 Возвращает NewObject<UMovieSceneParticleTrackRecorder>()
```

<a id="sym-909664"></a>

## UMovieSceneParticleTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneParticleTrackRecorder.cpp, строка 20 · function

```
void UMovieSceneParticleTrackRecorder::CreateTrackImpl()
```

AST · строки 20–46

```
22 Записывает в SystemToRecord значение CastChecked<UParticleSystemComponent>(ObjectToRecord.Get())
24 Объявляет — UMovieSceneParticleTrack* ParticleTrack = MovieScene->FindTrack<UMovieSceneParticleTrack>(ObjectGuid);
25 Если (!ParticleTrack)
27   Записывает в ParticleTrack значение MovieScene->AddTrack<UMovieSceneParticleTrack>(ObjectGuid)
29 Иначе
31   Вызывает ParticleTrack->RemoveAllAnimationData()
34 Если (ParticleTrack)
36   Записывает в MovieSceneSection значение Cast<UMovieSceneParticleSection>(ParticleTrack->CreateNewSection())
37   Вызывает ParticleTrack->AddSection(*MovieSceneSection)
40   Записывает в bWasTriggered значение false
42   Вызывает UParticleSystemComponent::OnSystemPreActivationChange.AddUObject(this, &UMovieSceneParticleTrackRecorder::OnTriggered)
45 Записывает в PreviousState значение EParticleKey::Deactivate
```

<a id="sym-909665"></a>

## UMovieSceneParticleTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneParticleTrackRecorder.cpp, строка 48 · function

```
void UMovieSceneParticleTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 48–96

```
50 Если (!MovieSceneSection.IsValid())
52   Завершает вызов без значения
55 Если (SystemToRecord.IsValid())
57   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
58   Объявляет — FFrameNumber KeyTime = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
61   Вызывает MovieSceneSection->ExpandToFrame(KeyTime)
63   Объявляет — EParticleKey NewState = EParticleKey::Deactivate;
64   Если (SystemToRecord->IsRegistered() && SystemToRecord->IsActive() && !SystemToRecord->bWasDeactivated)
66     Если (bWasTriggered)
68       Записывает в NewState значение EParticleKey::Trigger
69       Записывает в bWasTriggered значение false
71     Иначе
73       Записывает в NewState значение EParticleKey::Activate
76   Иначе
78     Записывает в NewState значение EParticleKey::Deactivate
81   Если (NewState != PreviousState)
83     Объявляет — FMovieSceneParticleChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneParticleChannel>(0);
84     Если (ensure(Channel))
86       Вызывает Channel->GetData().AddKey(KeyTime, (uint8)NewState)
90   Если (NewState == EParticleKey::Trigger)
92     Записывает в NewState значение EParticleKey::Activate
94   Записывает в PreviousState значение NewState
```

<a id="sym-909666"></a>

## UMovieSceneParticleTrackRecorder::OnTriggered

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneParticleTrackRecorder.cpp, строка 98 · function

```
void UMovieSceneParticleTrackRecorder::OnTriggered(UParticleSystemComponent * Component,bool bActivating)
```

AST · строки 98–104

```
100 Если (SystemToRecord.Get() == Component)
102   Записывает в bWasTriggered значение bActivating
```

<a id="sym-909667"></a>

## FMovieScenePropertyTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 9 · function

```
bool FMovieScenePropertyTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,FProperty * InPropertyToRecord) const
```

AST · строки 9–57

```
11 Если (InPropertyToRecord->IsA<FBoolProperty>())
13   Возвращает true
15 Иначе
15   Если (InPropertyToRecord->IsA<FByteProperty>())
17     Возвращает true
19   Иначе
19     Если (InPropertyToRecord->IsA<FEnumProperty>())
21       Возвращает true
23     Иначе
23       Если (InPropertyToRecord->IsA<FIntProperty>())
25         Возвращает true
27       Иначе
27         Если (InPropertyToRecord->IsA<FStrProperty>())
29           Возвращает true
31         Иначе
31           Если (InPropertyToRecord->IsA<FFloatProperty>())
33             Возвращает true
35           Иначе
35             Если (InPropertyToRecord->IsA<FDoubleProperty>())
37               Возвращает true
39             Иначе
39               Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyToRecord))
41                 Если (StructProperty->Struct->GetFName() == NAME_Vector)
43                   Возвращает true
45                 Иначе
45                   Если (StructProperty->Struct->GetFName() == NAME_Color)
47                     Возвращает true
49                   Иначе
49                     Если (StructProperty->Struct->GetFName() == NAME_LinearColor)
51                       Возвращает true
56 Возвращает false
```

<a id="sym-909668"></a>

## FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 59 · function

```
UMovieSceneTrackRecorder * FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

AST · строки 59–64

```
61 Объявляет — UMovieScenePropertyTrackRecorder* TrackRecorder = NewObject<UMovieScenePropertyTrackRecorder>();
62 Записывает в TrackRecorder->PropertyToRecord значение InPropertyToRecord
63 Возвращает TrackRecorder
```

<a id="sym-909669"></a>

## FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForPropertyEnum

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 66 · function

```
UMovieSceneTrackRecorder * FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForPropertyEnum(ESerializedPropertyType PropertyType,const FName & InPropertyToRecord) const
```

AST · строки 66–110

```
68 Объявляет — UMovieScenePropertyTrackRecorder* TrackRecorder = NewObject<UMovieScenePropertyTrackRecorder>();
69 Записывает в TrackRecorder->PropertyToRecord значение InPropertyToRecord
71 Объявляет — FTrackInstancePropertyBindings Binding(InPropertyToRecord, InPropertyToRecord.ToString());
72 Выбор ветви — switch (PropertyType)
74   Ветка ESerializedPropertyType::BoolType
75     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<bool>(Binding))
76     Выходит из ближайшего цикла или switch — break;
77   Ветка ESerializedPropertyType::ByteType
78     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<uint8>(Binding))
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ESerializedPropertyType::EnumType
81     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<uint8>(Binding))
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ESerializedPropertyType::IntegerType
84     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<int32>(Binding))
85     Выходит из ближайшего цикла или switch — break;
86   Ветка ESerializedPropertyType::StringType
87     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FString>(Binding))
88     Выходит из ближайшего цикла или switch — break;
89   Ветка ESerializedPropertyType::FloatType
90     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<float>(Binding))
91     Выходит из ближайшего цикла или switch — break;
92   Ветка ESerializedPropertyType::DoubleType
93     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<double>(Binding))
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ESerializedPropertyType::Vector3fType
96     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FVector3f>(Binding))
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ESerializedPropertyType::Vector3dType
99     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FVector3d>(Binding))
100     Выходит из ближайшего цикла или switch — break;
101   Ветка ESerializedPropertyType::ColorType
102     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FColor>(Binding))
103     Выходит из ближайшего цикла или switch — break;
104   Ветка ESerializedPropertyType::LinearColorType
105     Записывает в TrackRecorder->PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FLinearColor>(Binding))
106     Выходит из ближайшего цикла или switch — break;
109 Возвращает TrackRecorder
```

<a id="sym-909670"></a>

## UMovieScenePropertyTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 112 · function

```
void UMovieScenePropertyTrackRecorder::CreateTrackImpl()
```

AST · строки 112–171

```
114 Объявляет — FTrackInstancePropertyBindings Binding(PropertyToRecord, PropertyToRecord.ToString());
115 Объявляет — FProperty* Property = Binding.GetProperty(*ObjectToRecord);
116 Если (Property != nullptr)
118   Если (Property->IsA<FBoolProperty>())
120     Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<bool>(Binding))
122   Иначе
122     Если (Property->IsA<FByteProperty>())
124       Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<uint8>(Binding))
126     Иначе
126       Если (Property->IsA<FEnumProperty>())
128         Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<uint8>(Binding))
130       Иначе
130         Если (Property->IsA<FIntProperty>())
132           Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<int32>(Binding))
134         Иначе
134           Если (Property->IsA<FStrProperty>())
136             Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FString>(Binding))
138           Иначе
138             Если (Property->IsA<FFloatProperty>())
140               Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<float>(Binding))
142             Иначе
142               Если (Property->IsA<FDoubleProperty>())
144                 Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<double>(Binding))
146               Иначе
146                 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
149                   Если (StructProperty->Struct->GetFName() == NAME_Vector3f)
151                     Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FVector3f>(Binding))
153                   Иначе
153                     Если (StructProperty->Struct->GetFName() == NAME_Vector3d || StructProperty->Struct->GetFName() == NAME_Vector )
156                       Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FVector3d>(Binding))
158                     Иначе
158                       Если (StructProperty->Struct->GetFName() == NAME_Color)
160                         Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FColor>(Binding))
162                       Иначе
162                         Если (StructProperty->Struct->GetFName() == NAME_LinearColor)
164                           Записывает в PropertyRecorder значение MakeShareable(new FMovieSceneTrackPropertyRecorder<FLinearColor>(Binding))
167   Вызывает ensure(PropertyRecorder)
168   Вызывает PropertyRecorder->SetSavedRecordingDirectory(Directory)
169   Вызывает PropertyRecorder->Create(OwningTakeRecorderSource, ObjectToRecord.Get(), MovieScene.Get(), ObjectGuid, true)
```

<a id="sym-909671"></a>

## UMovieScenePropertyTrackRecorder::SetSectionStartTimecodeImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 173 · function

```
void UMovieScenePropertyTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

Передаёт управление PropertyRecorder->SetSectionStartTimecode с аргументами InSectionStartTimecode, InSectionFirstFrame. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает PropertyRecorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-909672"></a>

## UMovieScenePropertyTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 178 · function

```
void UMovieScenePropertyTrackRecorder::FinalizeTrackImpl()
```

AST · строки 178–181

```
180 Вызывает PropertyRecorder->Finalize(ObjectToRecord.Get())
```

<a id="sym-909673"></a>

## UMovieScenePropertyTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 183 · function

```
void UMovieScenePropertyTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 183–186

```
185 Вызывает PropertyRecorder->Record(ObjectToRecord.Get(), CurrentTime)
```

<a id="sym-909674"></a>

## UMovieScenePropertyTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieScenePropertyTrackRecorder.cpp, строка 188 · function

```
bool UMovieScenePropertyTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 188–195

```
190 Если (PropertyRecorder)
192   Возвращает PropertyRecorder->LoadRecordedFile(InFileName, InMovieScene, ActorGuidToActorMap, InCompletionCallback)
194 Возвращает false
```

<a id="sym-909675"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(SpawnSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909676"></a>

## FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 18 · function

```
UMovieSceneTrackRecorder * FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 18–21

```
20 Возвращает NewObject<UMovieSceneSpawnTrackRecorder>()
```

<a id="sym-909677"></a>

## FMovieSceneSpawnTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 23 · function

```
bool FMovieSceneSpawnTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 23–26

```
25 Возвращает InObjectToRecord->IsA<AActor>()
```

<a id="sym-909678"></a>

## UMovieSceneSpawnTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 28 · function

```
void UMovieSceneSpawnTrackRecorder::CreateTrackImpl()
```

AST · строки 28–85

```
30 Объявляет — UMovieSceneSequence* Sequence = MovieScene->GetTypedOuter<UMovieSceneSequence>();
31 Если (!Sequence)
33   Завершает вызов без значения
35 Если (!MovieSceneHelpers::IsBoundToAnySpawnable(Sequence, ObjectGuid, MovieSceneHelpers::CreateTransientSharedPlaybackState(this, Sequence)))
37   Завершает вызов без значения
40 Объявляет — UMovieSceneSpawnTrack* SpawnTrack = MovieScene->FindTrack<UMovieSceneSpawnTrack>(ObjectGuid);
41 Если (!SpawnTrack)
43   Записывает в SpawnTrack значение MovieScene->AddTrack<UMovieSceneSpawnTrack>(ObjectGuid)
45 Иначе
45   Если (!SpawnTrack->GetAllSections().IsEmpty())
52     Если (TOptional<FMovieSceneSpawnableAnnotation> SpawnableAnnotation = FMovieSceneSpawnableAnnotation::Find(ObjectToRecord.Get()))
54       Завершает вызов без значения
56     Вызывает SpawnTrack->RemoveAllAnimationData()
59 Если (SpawnTrack)
61   Записывает в MovieSceneSection значение Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection())
62   Вызывает SpawnTrack->AddSection(*MovieSceneSection)
63   Вызывает SpawnTrack->SetObjectId(ObjectGuid)
65   Объявляет — FMovieSceneBoolChannel* BoolChannel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
66   Вызывает check(BoolChannel)
67   Записывает в bSetFirstKey значение true
68   Записывает в bWasSpawned значение ObjectToRecord.IsValid()
69   Вызывает BoolChannel->SetDefault(bWasSpawned)
70   Объявляет — FText Error;
71   Объявляет — FString Name = ObjectToRecord.IsValid() ? ObjectToRecord->GetName() : MovieSceneSection->GetName();
72   Объявляет — FName SerializedType("Spawn");
73   Объявляет — FString FileName = FString::Printf(TEXT("%s_%s"), *(SerializedType.ToString()), *Name);
75   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
77   Объявляет — FSpawnFileHeader Header(TickResolution, SerializedType, ObjectGuid);
78   Если (!SpawnSerializer.OpenForWrite(FileName, Header, Error))
81     Вызывает UE_LOGF(SpawnSerialization, Warning, "Error Opening Spawn Sequencer File: Object '%ls' Error '%ls'", *(Name), *(Error.ToString()))
```

<a id="sym-909679"></a>

## UMovieSceneSpawnTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 87 · function

```
void UMovieSceneSpawnTrackRecorder::FinalizeTrackImpl()
```

AST · строки 87–115

```
89 Если (!MovieSceneSection.IsValid())
91   Завершает вызов без значения
95 Если (MovieSceneSection->GetRange().IsDegenerate() && MovieSceneSection->HasEndFrame())
97   Объявляет — FMovieSceneBoolChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
98   Если (ensure(Channel))
100     Объявляет — FFrameTime OneFrame = FFrameRate::TransformTime(FFrameTime(1), FFrameRate(1, 1), MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution());
102     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
103     Объявляет — FFrameNumber StartTime = MovieSceneSection->GetExclusiveEndFrame() - OneFrame.GetFrame();
105     Вызывает Channel->GetData().AddKey(StartTime, true)
106     Вызывает MovieSceneSection->SetStartFrame(StartTime)
108     Объявляет — FSpawnProperty Property(StartTime, true);
109     Вызывает SpawnSerializer.WriteFrameData(SpawnSerializer.FramesWritten, Property)
113 Вызывает SpawnSerializer.Close()
```

<a id="sym-909680"></a>

## UMovieSceneSpawnTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 117 · function

```
void UMovieSceneSpawnTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 117–141

```
119 Если (!MovieSceneSection.IsValid())
121   Завершает вызов без значения
124 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
125 Объявляет — FFrameNumber FrameNumber = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
127 Объявляет — const bool bSpawned = ObjectToRecord.IsValid();
128 Если (bSpawned)
131   Вызывает MovieSceneSection->SetEndFrame(FrameNumber)
135 Если (bSpawned != bWasSpawned || bSetFirstKey)
137   Записывает в bSetFirstKey значение false
138   Объявляет — FSpawnProperty Property(FrameNumber, bSpawned);
139   Вызывает SpawnSerializer.WriteFrameData(SpawnSerializer.FramesWritten, Property)
```

<a id="sym-909681"></a>

## UMovieSceneSpawnTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 143 · function

```
bool UMovieSceneSpawnTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 143–210

```
145 Объявляет — bool bFileExists = SpawnSerializer.DoesFileExist(FileName);
146 Если (bFileExists)
148   Объявляет — FText Error;
149   Объявляет — FSpawnFileHeader Header;
151   Если (SpawnSerializer.OpenForRead(FileName, Header, Error))
153     Вызывает SpawnSerializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { UMovieSceneSpawnTrack* SpawnTrack = InMovieScene->FindTrack<UMovieSceneSpawnTrack>(Header.Guid); if (!SpawnTrack) { SpawnTrack = InMovieScene->AddTrack<UMovieSceneSpawnTrack>(Header.Guid); } else { SpawnTrack->RemoveAllAnimationData(); } if (SpawnTrack) { MovieSceneSection = Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection()); SpawnTrack->AddSection(*MovieSceneSection); SpawnTrack->SetObjectId(Header.Guid); FMovieSceneBoolChannel* BoolChannel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0); check(BoolChannel); BoolChannel->SetDefault(false); TArray<FSpawnSerializedFrame> &InFrames = SpawnSerializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; for (const FSpawnSerializedFrame& SerializedFrame : InFrames) { const FSpawnProperty& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; BoolChannel->GetData().AddKey(CurrentFrame, Frame.bVal); MovieSceneSection->ExpandToFrame(CurrentFrame); } } } SpawnSerializer.Close(); InCompletionCallback(); }; //callback SpawnSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
201     Возвращает true
203   Иначе
205     Вызывает SpawnSerializer.Close()
209 Возвращает false
```

<a id="sym-909682"></a>

## UMovieSceneSpawnTrackRecorder::LoadRecordedFile::__anon036474290102

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 154 · function

```
UMovieSceneSpawnTrackRecorder::LoadRecordedFile::__anon036474290102(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 154–200

```
153 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
155 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { UMovieSceneSpawnTrack* SpawnTrack = InMovieScene->FindTrack<UMovieSceneSpawnTrack>(Header.Guid); if (!SpawnTrack) { SpawnTrack = InMovieScene->AddTrack<UMovieSceneSpawnTrack>(Header.Guid); } else { SpawnTrack->RemoveAllAnimationData(); } if (SpawnTrack) { MovieSceneSection = Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection()); SpawnTrack->AddSection(*MovieSceneSection); SpawnTrack->SetObjectId(Header.Guid); FMovieSceneBoolChannel* BoolChannel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0); check(BoolChannel); BoolChannel->SetDefault(false); TArray<FSpawnSerializedFrame> &InFrames = SpawnSerializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; for (const FSpawnSerializedFrame& SerializedFrame : InFrames) { const FSpawnProperty& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; BoolChannel->GetData().AddKey(CurrentFrame, Frame.bVal); MovieSceneSection->ExpandToFrame(CurrentFrame); } } } SpawnSerializer.Close(); InCompletionCallback(); };
198 Вызывает SpawnSerializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909683"></a>

## UMovieSceneSpawnTrackRecorder::LoadRecordedFile::__anon036474290102::__anon036474290202

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneSpawnTrackRecorder.cpp, строка 156 · function

```
UMovieSceneSpawnTrackRecorder::LoadRecordedFile::__anon036474290102::__anon036474290202()
```

Лямбда AST · строки 156–196

```
155 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
157 Объявляет — UMovieSceneSpawnTrack* SpawnTrack = InMovieScene->FindTrack<UMovieSceneSpawnTrack>(Header.Guid);
158 Если (!SpawnTrack)
160   Записывает в SpawnTrack значение InMovieScene->AddTrack<UMovieSceneSpawnTrack>(Header.Guid)
162 Иначе
164   Вызывает SpawnTrack->RemoveAllAnimationData()
167 Если (SpawnTrack)
169   Записывает в MovieSceneSection значение Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection())
171   Вызывает SpawnTrack->AddSection(*MovieSceneSection)
172   Вызывает SpawnTrack->SetObjectId(Header.Guid)
174   Объявляет — FMovieSceneBoolChannel* BoolChannel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
175   Вызывает check(BoolChannel)
176   Вызывает BoolChannel->SetDefault(false)
178   Объявляет — TArray<FSpawnSerializedFrame> &InFrames = SpawnSerializer.ResultData;
179   Если (InFrames.Num() > 0)
181     Объявляет — FFrameRate InFrameRate = Header.TickResolution;
182     Перебор — for (const FSpawnSerializedFrame& SerializedFrame : InFrames)
184       Объявляет — const FSpawnProperty& Frame = SerializedFrame.Frame;
186       Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
187       Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
188       Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
189       Вызывает BoolChannel->GetData().AddKey(CurrentFrame, Frame.bVal)
190       Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
194 Вызывает SpawnSerializer.Close()
195 Вызывает InCompletionCallback()
```

<a id="sym-909684"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(PropertySerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-909685"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 30 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const bool & InNewValue) const
```

Результат определяет оператор != для левого операнда InNewValue и правого операнда PreviousValue.

AST · строки 30–33

```
32 Возвращает InNewValue != PreviousValue
```

<a id="sym-909686"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 36 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 36–77

```
38 Объявляет — FName TrackName = *Binding.GetPropertyPath();
39 Объявляет — UMovieSceneBoolTrack* Track = InMovieScene->FindTrack<UMovieSceneBoolTrack>(InGuid, TrackName);
40 Если (!Track)
42   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneBoolTrack>(InGuid)
44 Иначе
46   Вызывает Track->RemoveAllAnimationData()
48 Если (!Track)
50   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneBoolTrack>(InGuid)
52 Иначе
54   Вызывает Track->RemoveAllAnimationData()
57 Если (Track)
59   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
61   Объявляет — UMovieSceneBoolSection* Section = Cast<UMovieSceneBoolSection>(Track->CreateNewSection());
65   Если (bSetDefault)
67     Объявляет — FMovieSceneBoolChannel* BoolChannel = Section->GetChannelProxy().GetChannels<FMovieSceneBoolChannel>()[0];
68     Вызывает BoolChannel->SetDefault(PreviousValue)
71   Вызывает Track->AddSection(*Section)
73   Возвращает Section
76 Возвращает nullptr
```

<a id="sym-909687"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 80 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-909688"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 85 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<bool>> & InKeys)
```

AST · строки 85–99

```
87 Объявляет — TArray<FFrameNumber> Times;
88 Вызывает Times.SetNum(InKeys.Num())
89 Объявляет — TArray<bool> Values;
90 Вызывает Values.SetNum(InKeys.Num())
92 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
94   Записывает в Times[Index] значение InKeys[Index].Time
95   Записывает в Values[Index] значение InKeys[Index].Value
98 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909689"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 102 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-909690"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 108 · function

```
bool FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 108–122

```
110 Объявляет — FMovieSceneBoolChannel* BoolChannel = InSection->GetChannelProxy().GetChannels<FMovieSceneBoolChannel>()[0];
112 Если (BoolChannel->GetNumKeys() > 0)
114   Возвращает BoolChannel->GetValues()[0]
116 Иначе
116   Если (BoolChannel->GetDefault().IsSet())
118     Возвращает BoolChannel->GetDefault().GetValue()
121 Возвращает false
```

<a id="sym-909691"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 125 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const bool & InDefaultValue)
```

AST · строки 125–128

```
127 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909692"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 131 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 131–148

```
133 Объявляет — FName SerializedType("Property");
134 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
135 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
136 Записывает в Header.PropertyName значение InPropertyName
137 Записывает в Header.TrackDisplayName значение InTrackDisplayName
138 Записывает в Header.PropertyType значение ESerializedPropertyType::BoolType
139 Объявляет — FText Error;
140 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
142 Если (!Serializer.OpenForWrite(FileName, Header, Error))
144   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
145   Возвращает false
147 Возвращает true
```

<a id="sym-909693"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 151 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 151–205

```
153 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
154 Если (bFileExists)
156   Объявляет — FText Error;
157   Объявляет — FPropertyFileHeader Header;
159   Если (Serializer.OpenForRead(FileName, Header, Error))
161     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
162     Если (MovieSceneSection.IsValid())
164       Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedBoolFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<bool>> NewKeys; for (const FPropertySerializedBoolFrame& SerializedFrame : InFrames) { const FPropertySerializedBool& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<bool> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
195       Возвращает true
197     Возвращает false
199   Иначе
201     Вызывает Serializer.Close()
204 Возвращает false
```

<a id="sym-909694"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850102

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 165 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850102(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 165–194

```
164 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
166 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedBoolFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<bool>> NewKeys; for (const FPropertySerializedBoolFrame& SerializedFrame : InFrames) { const FPropertySerializedBool& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<bool> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
192 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909695"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850102::__anonc72b77850202

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 167 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850102::__anonc72b77850202()
```

Лямбда AST · строки 167–190

```
166 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
168 Объявляет — TArray<FPropertySerializedBoolFrame> &InFrames = Serializer.ResultData;
169 Если (InFrames.Num() > 0)
171   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
172   Объявляет — TArray<FPropertyKey<bool>> NewKeys;
173   Перебор — for (const FPropertySerializedBoolFrame& SerializedFrame : InFrames)
175     Объявляет — const FPropertySerializedBool& Frame = SerializedFrame.Frame;
177     Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
178     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
179     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
180     Объявляет — FPropertyKey<bool> Key;
181     Записывает в Key.Time значение CurrentFrame
182     Записывает в Key.Value значение Frame.Value
183     Вызывает NewKeys.Add(Key)
184     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
186   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
188 Вызывает Serializer.Close()
189 Вызывает InCompletionCallback()
```

<a id="sym-909696"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 210 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const uint8 & InNewValue) const
```

Результат определяет оператор != для левого операнда InNewValue и правого операнда PreviousValue.

AST · строки 210–213

```
212 Возвращает InNewValue != PreviousValue
```

<a id="sym-909697"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 217 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 217–250

```
219 Объявляет — FName TrackName = *Binding.GetPropertyPath();
220 Объявляет — UMovieSceneByteTrack* Track = InMovieScene->FindTrack<UMovieSceneByteTrack>(InGuid, TrackName);
221 Если (!Track)
223   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneByteTrack>(InGuid)
225 Иначе
227   Вызывает Track->RemoveAllAnimationData()
230 Если (Track)
232   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
234   Объявляет — UMovieSceneByteSection* Section = Cast<UMovieSceneByteSection>(Track->CreateNewSection());
238   Если (bSetDefault)
240     Объявляет — FMovieSceneByteChannel* Channel = Section->GetChannelProxy().GetChannel<FMovieSceneByteChannel>(0);
241     Вызывает Channel->SetDefault(PreviousValue)
244   Вызывает Track->AddSection(*Section)
246   Возвращает Section
249 Возвращает nullptr
```

<a id="sym-909698"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 253 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 253–271

```
255 Объявляет — UMovieSceneByteTrack* Track = Cast<UMovieSceneByteTrack>(MovieSceneSection->GetOuter());
256 Если (Track && !Track->GetEnum())
258   Объявляет — FProperty* PropertyToRecord = Binding.GetProperty(*InObjectToRecord);
259   Если (PropertyToRecord)
261     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyToRecord))
263       Вызывает Track->SetEnum(EnumProperty->GetEnum())
265     Иначе
265       Если (FByteProperty* ByteProperty = CastField<FByteProperty>(PropertyToRecord))
267         Вызывает Track->SetEnum(ByteProperty->Enum)
```

<a id="sym-909699"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 274 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<uint8>> & InKeys)
```

AST · строки 274–288

```
276 Объявляет — TArray<FFrameNumber> Times;
277 Вызывает Times.SetNum(InKeys.Num())
278 Объявляет — TArray<uint8> Values;
279 Вызывает Values.SetNum(InKeys.Num())
281 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
283   Записывает в Times[Index] значение InKeys[Index].Time
284   Записывает в Values[Index] значение InKeys[Index].Value
287 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneByteChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909700"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 291 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 291–294

```
292 Пустое тело функции.
```

<a id="sym-909701"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 297 · function

```
uint8 FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 297–311

```
299 Объявляет — FMovieSceneByteChannel* Channel = InSection->GetChannelProxy().GetChannel<FMovieSceneByteChannel>(0);
301 Если (Channel->GetNumKeys() > 0)
303   Возвращает Channel->GetValues()[0]
305 Иначе
305   Если (Channel->GetDefault().IsSet())
307     Возвращает Channel->GetDefault().GetValue()
310 Возвращает 0
```

<a id="sym-909702"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 314 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const uint8 & InDefaultValue)
```

AST · строки 314–317

```
316 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneByteChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909703"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 320 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 320–337

```
322 Объявляет — FName SerializedType("Property");
323 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
324 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
325 Записывает в Header.PropertyName значение InPropertyName
326 Записывает в Header.TrackDisplayName значение InTrackDisplayName
327 Записывает в Header.PropertyType значение ESerializedPropertyType::ByteType
328 Объявляет — FText Error;
329 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
331 Если (!Serializer.OpenForWrite(FileName, Header, Error))
333   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
334   Возвращает false
336 Возвращает true
```

<a id="sym-909704"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 340 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 340–390

```
342 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
343 Если (bFileExists)
345   Объявляет — FText Error;
346   Объявляет — FPropertyFileHeader Header;
348   Если (Serializer.OpenForRead(FileName, Header, Error))
350     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
352     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedByteFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<uint8>> NewKeys; for (const FPropertySerializedByteFrame& SerializedFrame : InFrames) { const FPropertySerializedByte& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<uint8> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
382     Возвращает true
384   Иначе
386     Вызывает Serializer.Close()
389 Возвращает false
```

<a id="sym-909705"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850302

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 353 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850302(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 353–381

```
352 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
354 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedByteFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<uint8>> NewKeys; for (const FPropertySerializedByteFrame& SerializedFrame : InFrames) { const FPropertySerializedByte& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<uint8> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
379 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909706"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850302::__anonc72b77850402

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 355 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850302::__anonc72b77850402()
```

Лямбда AST · строки 355–377

```
354 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
356 Объявляет — TArray<FPropertySerializedByteFrame> &InFrames = Serializer.ResultData;
357 Если (InFrames.Num() > 0)
359   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
360   Объявляет — TArray<FPropertyKey<uint8>> NewKeys;
361   Перебор — for (const FPropertySerializedByteFrame& SerializedFrame : InFrames)
363     Объявляет — const FPropertySerializedByte& Frame = SerializedFrame.Frame;
364     Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
365     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
366     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
367     Объявляет — FPropertyKey<uint8> Key;
368     Записывает в Key.Time значение CurrentFrame
369     Записывает в Key.Value значение Frame.Value
370     Вызывает NewKeys.Add(Key)
371     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
373   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
375 Вызывает Serializer.Close()
376 Вызывает InCompletionCallback()
```

<a id="sym-909707"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 393 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const double & InNewValue) const
```

AST · строки 393–396

```
395 Возвращает !FMath::IsNearlyEqual(PreviousValue, InNewValue)
```

<a id="sym-909708"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 399 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 399–432

```
401 Объявляет — FName TrackName = *Binding.GetPropertyPath();
402 Объявляет — UMovieSceneDoubleTrack* Track = InMovieScene->FindTrack<UMovieSceneDoubleTrack>(InGuid, TrackName);
403 Если (!Track)
405   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneDoubleTrack>(InGuid)
407 Иначе
409   Вызывает Track->RemoveAllAnimationData()
412 Если (Track)
414   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
416   Объявляет — UMovieSceneDoubleSection* Section = Cast<UMovieSceneDoubleSection>(Track->CreateNewSection());
420   Если (bSetDefault)
422     Объявляет — FMovieSceneDoubleChannel* Channel = Section->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0);
423     Вызывает Channel->SetDefault(PreviousValue)
426   Вызывает Track->AddSection(*Section)
428   Возвращает Section
431 Возвращает nullptr
```

<a id="sym-909709"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 435 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-909710"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 440 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<double>> & InKeys)
```

AST · строки 440–454

```
442 Объявляет — TArray<FFrameNumber> Times;
443 Вызывает Times.SetNum(InKeys.Num())
444 Объявляет — TArray<FMovieSceneDoubleValue> Values;
445 Вызывает Values.SetNum(InKeys.Num())
447 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
449   Записывает в Times[Index] значение InKeys[Index].Time
450   Записывает в Values[Index] значение FMovieSceneDoubleValue(InKeys[Index].Value)
453 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909711"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 457 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 457–463

```
459 Объявляет — FKeyDataOptimizationParams Params;
460 Записывает в Params.bAutoSetInterpolation значение true
461 Записывает в Params.Tolerance значение ReduceKeysTolerance
462 Вызывает UE::MovieScene::Optimize(InSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0), Params)
```

<a id="sym-909712"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 466 · function

```
double FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 466–480

```
468 Объявляет — FMovieSceneDoubleChannel* DoubleChannel = InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>()[0];
470 Если (DoubleChannel->GetNumKeys() > 0)
472   Возвращает DoubleChannel->GetValues()[0].Value
474 Иначе
474   Если (DoubleChannel->GetDefault().IsSet())
476     Возвращает DoubleChannel->GetDefault().GetValue()
479 Возвращает 0.f
```

<a id="sym-909713"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 483 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const double & InDefaultValue)
```

AST · строки 483–486

```
485 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909714"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 489 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 489–506

```
491 Объявляет — FName SerializedType("Property");
492 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
493 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
494 Записывает в Header.PropertyName значение InPropertyName
495 Записывает в Header.TrackDisplayName значение InTrackDisplayName
496 Записывает в Header.PropertyType значение ESerializedPropertyType::DoubleType
497 Объявляет — FText Error;
498 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
500 Если (!Serializer.OpenForWrite(FileName, Header, Error))
502   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
503   Возвращает false
505 Возвращает true
```

<a id="sym-909715"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 509 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 509–559

```
511 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
512 Если (bFileExists)
514   Объявляет — FText Error;
515   Объявляет — FPropertyFileHeader Header;
517   Если (Serializer.OpenForRead(FileName, Header, Error))
519     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
521     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedDoubleFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<double>> NewKeys; for (const FPropertySerializedDoubleFrame& SerializedFrame : InFrames) { const FPropertySerializedDouble& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<double> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
551     Возвращает true
553   Иначе
555     Вызывает Serializer.Close()
558 Возвращает false
```

<a id="sym-909716"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850502

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 522 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850502(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 522–550

```
521 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
523 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedDoubleFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<double>> NewKeys; for (const FPropertySerializedDoubleFrame& SerializedFrame : InFrames) { const FPropertySerializedDouble& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<double> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
548 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909717"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850502::__anonc72b77850602

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 524 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850502::__anonc72b77850602()
```

Лямбда AST · строки 524–546

```
523 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
525 Объявляет — TArray<FPropertySerializedDoubleFrame> &InFrames = Serializer.ResultData;
526 Если (InFrames.Num() > 0)
528   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
529   Объявляет — TArray<FPropertyKey<double>> NewKeys;
530   Перебор — for (const FPropertySerializedDoubleFrame& SerializedFrame : InFrames)
532     Объявляет — const FPropertySerializedDouble& Frame = SerializedFrame.Frame;
533     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
534     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
535     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
536     Объявляет — FPropertyKey<double> Key;
537     Записывает в Key.Time значение CurrentFrame
538     Записывает в Key.Value значение Frame.Value
539     Вызывает NewKeys.Add(Key)
540     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
542   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
544 Вызывает Serializer.Close()
545 Вызывает InCompletionCallback()
```

<a id="sym-909718"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 562 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const float & InNewValue) const
```

AST · строки 562–565

```
564 Возвращает !FMath::IsNearlyEqual(PreviousValue, InNewValue)
```

<a id="sym-909719"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 568 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 568–601

```
570 Объявляет — FName TrackName = *Binding.GetPropertyPath();
571 Объявляет — UMovieSceneFloatTrack* Track = InMovieScene->FindTrack<UMovieSceneFloatTrack>(InGuid, TrackName);
572 Если (!Track)
574   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneFloatTrack>(InGuid)
576 Иначе
578   Вызывает Track->RemoveAllAnimationData()
581 Если (Track)
583   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
585   Объявляет — UMovieSceneFloatSection* Section = Cast<UMovieSceneFloatSection>(Track->CreateNewSection());
589   Если (bSetDefault)
591     Объявляет — FMovieSceneFloatChannel* Channel = Section->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(0);
592     Вызывает Channel->SetDefault(PreviousValue)
595   Вызывает Track->AddSection(*Section)
597   Возвращает Section
600 Возвращает nullptr
```

<a id="sym-909720"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 604 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 604–606

```
605 Пустое тело функции.
```

<a id="sym-909721"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 609 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<float>> & InKeys)
```

AST · строки 609–623

```
611 Объявляет — TArray<FFrameNumber> Times;
612 Вызывает Times.SetNum(InKeys.Num())
613 Объявляет — TArray<FMovieSceneFloatValue> Values;
614 Вызывает Values.SetNum(InKeys.Num())
616 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
618   Записывает в Times[Index] значение InKeys[Index].Time
619   Записывает в Values[Index] значение FMovieSceneFloatValue(InKeys[Index].Value)
622 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909722"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 626 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 626–632

```
628 Объявляет — FKeyDataOptimizationParams Params;
629 Записывает в Params.bAutoSetInterpolation значение true
630 Записывает в Params.Tolerance значение ReduceKeysTolerance
631 Вызывает UE::MovieScene::Optimize(InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(0), Params)
```

<a id="sym-909723"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 635 · function

```
float FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 635–649

```
637 Объявляет — FMovieSceneFloatChannel* FloatChannel = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[0];
639 Если (FloatChannel->GetNumKeys() > 0)
641   Возвращает FloatChannel->GetValues()[0].Value
643 Иначе
643   Если (FloatChannel->GetDefault().IsSet())
645     Возвращает FloatChannel->GetDefault().GetValue()
648 Возвращает 0.f
```

<a id="sym-909724"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 652 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const float & InDefaultValue)
```

AST · строки 652–655

```
654 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909725"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 658 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 658–675

```
660 Объявляет — FName SerializedType("Property");
661 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
662 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
663 Записывает в Header.PropertyName значение InPropertyName
664 Записывает в Header.TrackDisplayName значение InTrackDisplayName
665 Записывает в Header.PropertyType значение ESerializedPropertyType::FloatType
666 Объявляет — FText Error;
667 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
669 Если (!Serializer.OpenForWrite(FileName, Header, Error))
671   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
672   Возвращает false
674 Возвращает true
```

<a id="sym-909726"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 678 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 678–728

```
680 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
681 Если (bFileExists)
683   Объявляет — FText Error;
684   Объявляет — FPropertyFileHeader Header;
686   Если (Serializer.OpenForRead(FileName, Header, Error))
688     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
690     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedFloatFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<float>> NewKeys; for (const FPropertySerializedFloatFrame& SerializedFrame : InFrames) { const FPropertySerializedFloat& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<float> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
720     Возвращает true
722   Иначе
724     Вызывает Serializer.Close()
727 Возвращает false
```

<a id="sym-909727"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850702

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 691 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850702(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 691–719

```
690 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
692 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedFloatFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<float>> NewKeys; for (const FPropertySerializedFloatFrame& SerializedFrame : InFrames) { const FPropertySerializedFloat& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<float> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
717 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909728"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850702::__anonc72b77850802

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 693 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850702::__anonc72b77850802()
```

Лямбда AST · строки 693–715

```
692 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
694 Объявляет — TArray<FPropertySerializedFloatFrame> &InFrames = Serializer.ResultData;
695 Если (InFrames.Num() > 0)
697   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
698   Объявляет — TArray<FPropertyKey<float>> NewKeys;
699   Перебор — for (const FPropertySerializedFloatFrame& SerializedFrame : InFrames)
701     Объявляет — const FPropertySerializedFloat& Frame = SerializedFrame.Frame;
702     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
703     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
704     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
705     Объявляет — FPropertyKey<float> Key;
706     Записывает в Key.Time значение CurrentFrame
707     Записывает в Key.Value значение Frame.Value
708     Вызывает NewKeys.Add(Key)
709     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
711   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
713 Вызывает Serializer.Close()
714 Вызывает InCompletionCallback()
```

<a id="sym-909729"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 731 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const FColor & InNewValue) const
```

AST · строки 731–734

```
733 Возвращает PreviousValue.R != InNewValue.R || PreviousValue.G != InNewValue.G || PreviousValue.B != InNewValue.B
```

<a id="sym-909730"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 737 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 737–774

```
739 Объявляет — FName TrackName = *Binding.GetPropertyPath();
740 Объявляет — UMovieSceneColorTrack* Track = InMovieScene->FindTrack<UMovieSceneColorTrack>(InGuid, TrackName);
741 Если (!Track)
743   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneColorTrack>(InGuid)
745 Иначе
747   Вызывает Track->RemoveAllAnimationData()
750 Если (Track)
752   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
754   Объявляет — UMovieSceneColorSection* Section = Cast<UMovieSceneColorSection>(Track->CreateNewSection());
758   Если (bSetDefault)
760     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
762     Вызывает FloatChannels[0]->SetDefault(PreviousValue.R)
763     Вызывает FloatChannels[1]->SetDefault(PreviousValue.G)
764     Вызывает FloatChannels[2]->SetDefault(PreviousValue.B)
765     Вызывает FloatChannels[3]->SetDefault(PreviousValue.A)
768   Вызывает Track->AddSection(*Section)
770   Возвращает Section
773 Возвращает nullptr
```

<a id="sym-909731"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 777 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 777–779

```
778 Пустое тело функции.
```

<a id="sym-909732"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 782 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<FColor>> & InKeys)
```

AST · строки 782–806

```
784 Объявляет — TArray<FFrameNumber> Times;
785 Вызывает Times.SetNum(InKeys.Num())
786 Объявляет — TArray<FMovieSceneFloatValue> RedValues, GreenValues, BlueValues, AlphaValues;
787 Вызывает RedValues.SetNum(InKeys.Num())
788 Вызывает GreenValues.SetNum(InKeys.Num())
789 Вызывает BlueValues.SetNum(InKeys.Num())
790 Вызывает AlphaValues.SetNum(InKeys.Num())
792 Объявляет — static const float InvColor = 1.0f / 255.0f;
793 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
795   Записывает в Times[Index] значение InKeys[Index].Time
796   Записывает в RedValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.R * InvColor)
797   Записывает в GreenValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.G * InvColor)
798   Записывает в BlueValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.B * InvColor)
799   Записывает в AlphaValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.A * InvColor)
802 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(0)->AddKeys(Times, RedValues)
803 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(1)->AddKeys(Times, GreenValues)
804 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(2)->AddKeys(Times, BlueValues)
805 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(3)->AddKeys(Times, AlphaValues)
```

<a id="sym-909733"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 809 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 809–820

```
811 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
813 Объявляет — FKeyDataOptimizationParams Params;
814 Записывает в Params.bAutoSetInterpolation значение true
815 Записывает в Params.Tolerance значение ReduceKeysTolerance
816 Вызывает UE::MovieScene::Optimize(FloatChannels[0], Params)
817 Вызывает UE::MovieScene::Optimize(FloatChannels[1], Params)
818 Вызывает UE::MovieScene::Optimize(FloatChannels[2], Params)
819 Вызывает UE::MovieScene::Optimize(FloatChannels[3], Params)
```

<a id="sym-909734"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 823 · function

```
FColor FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 823–866

```
825 Объявляет — FLinearColor DefaultValue(0.f, 0.f, 0.f, 1.f);
827 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
829 Если (FloatChannels[0]->GetNumKeys() > 0)
831   Записывает в DefaultValue.R значение FloatChannels[0]->GetValues()[0].Value
833 Иначе
833   Если (FloatChannels[0]->GetDefault().IsSet())
835     Записывает в DefaultValue.R значение FloatChannels[0]->GetDefault().GetValue()
838 Если (FloatChannels[1]->GetNumKeys() > 0)
840   Записывает в DefaultValue.G значение FloatChannels[1]->GetValues()[0].Value
842 Иначе
842   Если (FloatChannels[1]->GetDefault().IsSet())
844     Записывает в DefaultValue.G значение FloatChannels[1]->GetDefault().GetValue()
847 Если (FloatChannels[2]->GetNumKeys() > 0)
849   Записывает в DefaultValue.B значение FloatChannels[2]->GetValues()[0].Value
851 Иначе
851   Если (FloatChannels[2]->GetDefault().IsSet())
853     Записывает в DefaultValue.B значение FloatChannels[2]->GetDefault().GetValue()
856 Если (FloatChannels[3]->GetNumKeys() > 0)
858   Записывает в DefaultValue.A значение FloatChannels[3]->GetValues()[0].Value
860 Иначе
860   Если (FloatChannels[3]->GetDefault().IsSet())
862     Записывает в DefaultValue.A значение FloatChannels[3]->GetDefault().GetValue()
865 Возвращает DefaultValue.ToFColor(false)
```

<a id="sym-909735"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 869 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const FColor & InDefaultValue)
```

AST · строки 869–876

```
871 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
872 Вызывает FloatChannels[0]->SetDefault(InDefaultValue.R)
873 Вызывает FloatChannels[1]->SetDefault(InDefaultValue.G)
874 Вызывает FloatChannels[2]->SetDefault(InDefaultValue.B)
875 Вызывает FloatChannels[3]->SetDefault(InDefaultValue.A)
```

<a id="sym-909736"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 880 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 880–897

```
882 Объявляет — FName SerializedType("Property");
883 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
884 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
885 Записывает в Header.PropertyName значение InPropertyName
886 Записывает в Header.TrackDisplayName значение InTrackDisplayName
887 Записывает в Header.PropertyType значение ESerializedPropertyType::ColorType
888 Объявляет — FText Error;
889 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
891 Если (!Serializer.OpenForWrite(FileName, Header, Error))
893   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
894   Возвращает false
896 Возвращает true
```

<a id="sym-909737"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 900 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 900–950

```
902 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
903 Если (bFileExists)
905   Объявляет — FText Error;
906   Объявляет — FPropertyFileHeader Header;
908   Если (Serializer.OpenForRead(FileName, Header, Error))
910     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
912     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedColorFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FColor>> NewKeys; for (const FPropertySerializedColorFrame& SerializedFrame : InFrames) { const FPropertySerializedColor& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FColor> Key; Key.Time = CurrentFrame; Key.Value = FColor(Frame.Value); NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
942     Возвращает true
944   Иначе
946     Вызывает Serializer.Close()
949 Возвращает false
```

<a id="sym-909738"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850902

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 913 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850902(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 913–941

```
912 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
914 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedColorFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FColor>> NewKeys; for (const FPropertySerializedColorFrame& SerializedFrame : InFrames) { const FPropertySerializedColor& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FColor> Key; Key.Time = CurrentFrame; Key.Value = FColor(Frame.Value); NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
939 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909739"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850902::__anonc72b77850a02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 915 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850902::__anonc72b77850a02()
```

Лямбда AST · строки 915–937

```
914 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
916 Объявляет — TArray<FPropertySerializedColorFrame> &InFrames = Serializer.ResultData;
917 Если (InFrames.Num() > 0)
919   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
920   Объявляет — TArray<FPropertyKey<FColor>> NewKeys;
921   Перебор — for (const FPropertySerializedColorFrame& SerializedFrame : InFrames)
923     Объявляет — const FPropertySerializedColor& Frame = SerializedFrame.Frame;
924     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
925     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
926     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
927     Объявляет — FPropertyKey<FColor> Key;
928     Записывает в Key.Time значение CurrentFrame
929     Записывает в Key.Value значение FColor(Frame.Value)
930     Вызывает NewKeys.Add(Key)
931     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
933   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
935 Вызывает Serializer.Close()
936 Вызывает InCompletionCallback()
```

<a id="sym-909740"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 953 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const FLinearColor & InNewValue) const
```

AST · строки 953–956

```
955 Возвращает PreviousValue.R != InNewValue.R || PreviousValue.G != InNewValue.G || PreviousValue.B != InNewValue.B
```

<a id="sym-909741"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 959 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 959–996

```
961 Объявляет — FName TrackName = *Binding.GetPropertyPath();
962 Объявляет — UMovieSceneColorTrack* Track = InMovieScene->FindTrack<UMovieSceneColorTrack>(InGuid, TrackName);
963 Если (!Track)
965   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneColorTrack>(InGuid)
967 Иначе
969   Вызывает Track->RemoveAllAnimationData()
972 Если (Track)
974   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
976   Объявляет — UMovieSceneColorSection* Section = Cast<UMovieSceneColorSection>(Track->CreateNewSection());
980   Если (bSetDefault)
982     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
984     Вызывает FloatChannels[0]->SetDefault(PreviousValue.R)
985     Вызывает FloatChannels[1]->SetDefault(PreviousValue.G)
986     Вызывает FloatChannels[2]->SetDefault(PreviousValue.B)
987     Вызывает FloatChannels[3]->SetDefault(PreviousValue.A)
990   Вызывает Track->AddSection(*Section)
992   Возвращает Section
995 Возвращает nullptr
```

<a id="sym-909742"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 999 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 999–1001

```
1000 Пустое тело функции.
```

<a id="sym-909743"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1004 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<FLinearColor>> & InKeys)
```

AST · строки 1004–1026

```
1006 Объявляет — TArray<FFrameNumber> Times;
1007 Вызывает Times.SetNum(InKeys.Num())
1008 Объявляет — TArray<FMovieSceneFloatValue> RedValues, GreenValues, BlueValues, AlphaValues;
1009 Вызывает RedValues.SetNum(InKeys.Num())
1010 Вызывает GreenValues.SetNum(InKeys.Num())
1011 Вызывает BlueValues.SetNum(InKeys.Num())
1012 Вызывает AlphaValues.SetNum(InKeys.Num())
1014 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
1016   Записывает в Times[Index] значение InKeys[Index].Time
1017   Записывает в RedValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.R)
1018   Записывает в GreenValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.G)
1019   Записывает в BlueValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.B)
1020   Записывает в AlphaValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.A)
1022 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[0]->AddKeys(Times, RedValues)
1023 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[1]->AddKeys(Times, GreenValues)
1024 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[2]->AddKeys(Times, BlueValues)
1025 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[3]->AddKeys(Times, AlphaValues)
```

<a id="sym-909744"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1029 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 1029–1040

```
1031 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1033 Объявляет — FKeyDataOptimizationParams Params;
1034 Записывает в Params.bAutoSetInterpolation значение true
1035 Записывает в Params.Tolerance значение ReduceKeysTolerance
1036 Вызывает UE::MovieScene::Optimize(FloatChannels[0], Params)
1037 Вызывает UE::MovieScene::Optimize(FloatChannels[1], Params)
1038 Вызывает UE::MovieScene::Optimize(FloatChannels[2], Params)
1039 Вызывает UE::MovieScene::Optimize(FloatChannels[3], Params)
```

<a id="sym-909745"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1043 · function

```
FLinearColor FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 1043–1086

```
1045 Объявляет — FLinearColor DefaultValue(0.f, 0.f, 0.f, 1.f);
1047 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1049 Если (FloatChannels[0]->GetNumKeys() > 0)
1051   Записывает в DefaultValue.R значение FloatChannels[0]->GetValues()[0].Value
1053 Иначе
1053   Если (FloatChannels[0]->GetDefault().IsSet())
1055     Записывает в DefaultValue.R значение FloatChannels[0]->GetDefault().GetValue()
1058 Если (FloatChannels[1]->GetNumKeys() > 0)
1060   Записывает в DefaultValue.G значение FloatChannels[1]->GetValues()[0].Value
1062 Иначе
1062   Если (FloatChannels[1]->GetDefault().IsSet())
1064     Записывает в DefaultValue.G значение FloatChannels[1]->GetDefault().GetValue()
1067 Если (FloatChannels[2]->GetNumKeys() > 0)
1069   Записывает в DefaultValue.B значение FloatChannels[2]->GetValues()[0].Value
1071 Иначе
1071   Если (FloatChannels[2]->GetDefault().IsSet())
1073     Записывает в DefaultValue.B значение FloatChannels[2]->GetDefault().GetValue()
1076 Если (FloatChannels[3]->GetNumKeys() > 0)
1078   Записывает в DefaultValue.A значение FloatChannels[3]->GetValues()[0].Value
1080 Иначе
1080   Если (FloatChannels[3]->GetDefault().IsSet())
1082     Записывает в DefaultValue.A значение FloatChannels[3]->GetDefault().GetValue()
1085 Возвращает DefaultValue
```

<a id="sym-909746"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1089 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const FLinearColor & InDefaultValue)
```

AST · строки 1089–1096

```
1091 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1092 Вызывает FloatChannels[0]->SetDefault(InDefaultValue.R)
1093 Вызывает FloatChannels[1]->SetDefault(InDefaultValue.G)
1094 Вызывает FloatChannels[2]->SetDefault(InDefaultValue.B)
1095 Вызывает FloatChannels[3]->SetDefault(InDefaultValue.A)
```

<a id="sym-909747"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1100 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1100–1119

```
1118 Возвращает true
```

<a id="sym-909748"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1122 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1122–1174

```
1173 Возвращает false
```

<a id="sym-909749"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1177 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const FVector3f & InNewValue) const
```

AST · строки 1177–1180

```
1179 Возвращает !FMath::IsNearlyEqual(PreviousValue.X, InNewValue.X) || !FMath::IsNearlyEqual(PreviousValue.Y, InNewValue.Y) || !FMath::IsNearlyEqual(PreviousValue.Z, InNewValue.Z)
```

<a id="sym-909750"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1183 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 1183–1219

```
1185 Объявляет — FName TrackName = *Binding.GetPropertyPath();
1186 Объявляет — UMovieSceneFloatVectorTrack* Track = InMovieScene->FindTrack<UMovieSceneFloatVectorTrack>(InGuid, TrackName);
1187 Если (!Track)
1189   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneFloatVectorTrack>(InGuid)
1191 Иначе
1193   Вызывает Track->RemoveAllAnimationData()
1197 Если (Track)
1199   Вызывает Track->SetNumChannelsUsed(3)
1200   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
1202   Объявляет — UMovieSceneFloatVectorSection* Section = Cast<UMovieSceneFloatVectorSection>(Track->CreateNewSection());
1206   Если (bSetDefault)
1208     Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1209     Вызывает FloatChannels[0]->SetDefault(PreviousValue.X)
1210     Вызывает FloatChannels[1]->SetDefault(PreviousValue.Y)
1211     Вызывает FloatChannels[2]->SetDefault(PreviousValue.Z)
1214   Вызывает Track->AddSection(*Section)
1215   Возвращает Section
1218 Возвращает nullptr
```

<a id="sym-909751"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1222 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 1222–1224

```
1223 Пустое тело функции.
```

<a id="sym-909752"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1227 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<FVector3f>> & InKeys)
```

AST · строки 1227–1246

```
1229 Объявляет — TArray<FFrameNumber> Times;
1230 Вызывает Times.SetNum(InKeys.Num())
1231 Объявляет — TArray<FMovieSceneFloatValue> XValues, YValues, ZValues;
1232 Вызывает XValues.SetNum(InKeys.Num())
1233 Вызывает YValues.SetNum(InKeys.Num())
1234 Вызывает ZValues.SetNum(InKeys.Num())
1236 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
1238   Записывает в Times[Index] значение InKeys[Index].Time
1239   Записывает в XValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.X)
1240   Записывает в YValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.Y)
1241   Записывает в ZValues[Index] значение FMovieSceneFloatValue(InKeys[Index].Value.Z)
1243 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[0]->AddKeys(Times, XValues)
1244 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[1]->AddKeys(Times, YValues)
1245 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[2]->AddKeys(Times, ZValues)
```

<a id="sym-909753"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1249 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 1249–1259

```
1251 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1253 Объявляет — FKeyDataOptimizationParams Params;
1254 Записывает в Params.bAutoSetInterpolation значение true
1255 Записывает в Params.Tolerance значение ReduceKeysTolerance
1256 Вызывает UE::MovieScene::Optimize(FloatChannels[0], Params)
1257 Вызывает UE::MovieScene::Optimize(FloatChannels[1], Params)
1258 Вызывает UE::MovieScene::Optimize(FloatChannels[2], Params)
```

<a id="sym-909754"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1262 · function

```
FVector3f FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 1262–1281

```
1264 Объявляет — FVector3f DefaultValue(0.f);
1266 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1268 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
1270   Если (FloatChannels[ChannelIndex]->GetNumKeys() > 0)
1272     Записывает в DefaultValue[ChannelIndex] значение FloatChannels[ChannelIndex]->GetValues()[0].Value
1274   Иначе
1274     Если (FloatChannels[ChannelIndex]->GetDefault().IsSet())
1276       Записывает в DefaultValue[ChannelIndex] значение FloatChannels[ChannelIndex]->GetDefault().GetValue()
1280 Возвращает DefaultValue
```

<a id="sym-909755"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1284 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const FVector3f & InDefaultValue)
```

AST · строки 1284–1290

```
1286 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
1287 Вызывает FloatChannels[0]->SetDefault(InDefaultValue[0])
1288 Вызывает FloatChannels[1]->SetDefault(InDefaultValue[1])
1289 Вызывает FloatChannels[2]->SetDefault(InDefaultValue[2])
```

<a id="sym-909756"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1293 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 1293–1311

```
1295 Объявляет — FName SerializedType("Property");
1296 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1297 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
1298 Записывает в Header.PropertyName значение InPropertyName
1299 Записывает в Header.TrackDisplayName значение InTrackDisplayName
1300 Записывает в Header.PropertyType значение ESerializedPropertyType::Vector3fType
1302 Объявляет — FText Error;
1303 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
1305 Если (!Serializer.OpenForWrite(FileName, Header, Error))
1307   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object: '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
1308   Возвращает false
1310 Возвращает true
```

<a id="sym-909757"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1314 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 1314–1364

```
1316 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
1317 Если (bFileExists)
1319   Объявляет — FText Error;
1320   Объявляет — FPropertyFileHeader Header;
1322   Если (Serializer.OpenForRead(FileName, Header, Error))
1324     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
1326     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedVector3fFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FVector3f>> NewKeys; for (const FPropertySerializedVector3fFrame& SerializedFrame : InFrames) { const FPropertySerializedVector3f& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FVector3f> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
1356     Возвращает true
1358   Иначе
1360     Вызывает Serializer.Close()
1363 Возвращает false
```

<a id="sym-909758"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850b02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1327 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850b02(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 1327–1355

```
1326 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
1328 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedVector3fFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FVector3f>> NewKeys; for (const FPropertySerializedVector3fFrame& SerializedFrame : InFrames) { const FPropertySerializedVector3f& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FVector3f> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
1353 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909759"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850b02::__anonc72b77850c02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1329 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850b02::__anonc72b77850c02()
```

Лямбда AST · строки 1329–1351

```
1328 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
1330 Объявляет — TArray<FPropertySerializedVector3fFrame> &InFrames = Serializer.ResultData;
1331 Если (InFrames.Num() > 0)
1333   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
1334   Объявляет — TArray<FPropertyKey<FVector3f>> NewKeys;
1335   Перебор — for (const FPropertySerializedVector3fFrame& SerializedFrame : InFrames)
1337     Объявляет — const FPropertySerializedVector3f& Frame = SerializedFrame.Frame;
1338     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1339     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
1340     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
1341     Объявляет — FPropertyKey<FVector3f> Key;
1342     Записывает в Key.Time значение CurrentFrame
1343     Записывает в Key.Value значение Frame.Value
1344     Вызывает NewKeys.Add(Key)
1345     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
1347   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
1349 Вызывает Serializer.Close()
1350 Вызывает InCompletionCallback()
```

<a id="sym-909760"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1367 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const FVector3d & InNewValue) const
```

AST · строки 1367–1370

```
1369 Возвращает !FMath::IsNearlyEqual(PreviousValue.X, InNewValue.X) || !FMath::IsNearlyEqual(PreviousValue.Y, InNewValue.Y) || !FMath::IsNearlyEqual(PreviousValue.Z, InNewValue.Z)
```

<a id="sym-909761"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1373 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 1373–1409

```
1375 Объявляет — FName TrackName = *Binding.GetPropertyPath();
1376 Объявляет — UMovieSceneDoubleVectorTrack* Track = InMovieScene->FindTrack<UMovieSceneDoubleVectorTrack>(InGuid, TrackName);
1377 Если (!Track)
1379   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneDoubleVectorTrack>(InGuid)
1381 Иначе
1383   Вызывает Track->RemoveAllAnimationData()
1387 Если (Track)
1389   Вызывает Track->SetNumChannelsUsed(3)
1390   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
1392   Объявляет — UMovieSceneDoubleVectorSection* Section = Cast<UMovieSceneDoubleVectorSection>(Track->CreateNewSection());
1396   Если (bSetDefault)
1398     Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = Section->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
1399     Вызывает DoubleChannels[0]->SetDefault(PreviousValue.X)
1400     Вызывает DoubleChannels[1]->SetDefault(PreviousValue.Y)
1401     Вызывает DoubleChannels[2]->SetDefault(PreviousValue.Z)
1404   Вызывает Track->AddSection(*Section)
1405   Возвращает Section
1408 Возвращает nullptr
```

<a id="sym-909762"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1412 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 1412–1414

```
1413 Пустое тело функции.
```

<a id="sym-909763"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1417 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<FVector3d>> & InKeys)
```

AST · строки 1417–1436

```
1419 Объявляет — TArray<FFrameNumber> Times;
1420 Вызывает Times.SetNum(InKeys.Num())
1421 Объявляет — TArray<FMovieSceneDoubleValue> XValues, YValues, ZValues;
1422 Вызывает XValues.SetNum(InKeys.Num())
1423 Вызывает YValues.SetNum(InKeys.Num())
1424 Вызывает ZValues.SetNum(InKeys.Num())
1426 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
1428   Записывает в Times[Index] значение InKeys[Index].Time
1429   Записывает в XValues[Index] значение FMovieSceneDoubleValue(InKeys[Index].Value.X)
1430   Записывает в YValues[Index] значение FMovieSceneDoubleValue(InKeys[Index].Value.Y)
1431   Записывает в ZValues[Index] значение FMovieSceneDoubleValue(InKeys[Index].Value.Z)
1433 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>()[0]->AddKeys(Times, XValues)
1434 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>()[1]->AddKeys(Times, YValues)
1435 Вызывает InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>()[2]->AddKeys(Times, ZValues)
```

<a id="sym-909764"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1439 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 1439–1449

```
1441 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
1443 Объявляет — FKeyDataOptimizationParams Params;
1444 Записывает в Params.bAutoSetInterpolation значение true
1445 Записывает в Params.Tolerance значение ReduceKeysTolerance
1446 Вызывает UE::MovieScene::Optimize(DoubleChannels[0], Params)
1447 Вызывает UE::MovieScene::Optimize(DoubleChannels[1], Params)
1448 Вызывает UE::MovieScene::Optimize(DoubleChannels[2], Params)
```

<a id="sym-909765"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1452 · function

```
FVector3d FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 1452–1471

```
1454 Объявляет — FVector3d DefaultValue(0.f);
1456 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
1458 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
1460   Если (DoubleChannels[ChannelIndex]->GetNumKeys() > 0)
1462     Записывает в DefaultValue[ChannelIndex] значение DoubleChannels[ChannelIndex]->GetValues()[0].Value
1464   Иначе
1464     Если (DoubleChannels[ChannelIndex]->GetDefault().IsSet())
1466       Записывает в DefaultValue[ChannelIndex] значение DoubleChannels[ChannelIndex]->GetDefault().GetValue()
1470 Возвращает DefaultValue
```

<a id="sym-909766"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1474 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const FVector3d & InDefaultValue)
```

AST · строки 1474–1480

```
1476 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
1477 Вызывает DoubleChannels[0]->SetDefault(InDefaultValue[0])
1478 Вызывает DoubleChannels[1]->SetDefault(InDefaultValue[1])
1479 Вызывает DoubleChannels[2]->SetDefault(InDefaultValue[2])
```

<a id="sym-909767"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1483 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 1483–1501

```
1485 Объявляет — FName SerializedType("Property");
1486 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1487 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
1488 Записывает в Header.PropertyName значение InPropertyName
1489 Записывает в Header.TrackDisplayName значение InTrackDisplayName
1490 Записывает в Header.PropertyType значение ESerializedPropertyType::Vector3dType
1492 Объявляет — FText Error;
1493 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
1495 Если (!Serializer.OpenForWrite(FileName, Header, Error))
1497   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object: '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
1498   Возвращает false
1500 Возвращает true
```

<a id="sym-909768"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1504 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 1504–1554

```
1506 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
1507 Если (bFileExists)
1509   Объявляет — FText Error;
1510   Объявляет — FPropertyFileHeader Header;
1512   Если (Serializer.OpenForRead(FileName, Header, Error))
1514     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
1516     Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedVector3dFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FVector3d>> NewKeys; for (const FPropertySerializedVector3dFrame& SerializedFrame : InFrames) { const FPropertySerializedVector3d& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FVector3d> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
1546     Возвращает true
1548   Иначе
1550     Вызывает Serializer.Close()
1553 Возвращает false
```

<a id="sym-909769"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850d02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1517 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850d02(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 1517–1545

```
1516 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
1518 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedVector3dFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FVector3d>> NewKeys; for (const FPropertySerializedVector3dFrame& SerializedFrame : InFrames) { const FPropertySerializedVector3d& Frame = SerializedFrame.Frame; FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FVector3d> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
1543 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909770"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850d02::__anonc72b77850e02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1519 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850d02::__anonc72b77850e02()
```

Лямбда AST · строки 1519–1541

```
1518 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
1520 Объявляет — TArray<FPropertySerializedVector3dFrame> &InFrames = Serializer.ResultData;
1521 Если (InFrames.Num() > 0)
1523   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
1524   Объявляет — TArray<FPropertyKey<FVector3d>> NewKeys;
1525   Перебор — for (const FPropertySerializedVector3dFrame& SerializedFrame : InFrames)
1527     Объявляет — const FPropertySerializedVector3d& Frame = SerializedFrame.Frame;
1528     Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1529     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
1530     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
1531     Объявляет — FPropertyKey<FVector3d> Key;
1532     Записывает в Key.Time значение CurrentFrame
1533     Записывает в Key.Value значение Frame.Value
1534     Вызывает NewKeys.Add(Key)
1535     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
1537   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
1539 Вызывает Serializer.Close()
1540 Вызывает InCompletionCallback()
```

<a id="sym-909771"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1557 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const int32 & InNewValue) const
```

Результат определяет оператор != для левого операнда InNewValue и правого операнда PreviousValue.

AST · строки 1557–1560

```
1559 Возвращает InNewValue != PreviousValue
```

<a id="sym-909772"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1563 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 1563–1604

```
1565 Объявляет — FName TrackName = *Binding.GetPropertyPath();
1566 Объявляет — UMovieSceneIntegerTrack* Track = InMovieScene->FindTrack<UMovieSceneIntegerTrack>(InGuid, TrackName);
1567 Если (!Track)
1569   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneIntegerTrack>(InGuid)
1571 Иначе
1573   Вызывает Track->RemoveAllAnimationData()
1575 Если (!Track)
1577   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneIntegerTrack>(InGuid)
1579 Иначе
1581   Вызывает Track->RemoveAllAnimationData()
1584 Если (Track)
1586   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
1588   Объявляет — UMovieSceneIntegerSection* Section = Cast<UMovieSceneIntegerSection>(Track->CreateNewSection());
1592   Если (bSetDefault)
1594     Объявляет — FMovieSceneIntegerChannel* IntegerChannel = Section->GetChannelProxy().GetChannels<FMovieSceneIntegerChannel>()[0];
1595     Вызывает IntegerChannel->SetDefault(PreviousValue)
1598   Вызывает Track->AddSection(*Section)
1600   Возвращает Section
1603 Возвращает nullptr
```

<a id="sym-909773"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1607 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 1607–1609

```
1608 Пустое тело функции.
```

<a id="sym-909774"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1612 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<int32>> & InKeys)
```

AST · строки 1612–1626

```
1614 Объявляет — TArray<FFrameNumber> Times;
1615 Вызывает Times.SetNum(InKeys.Num())
1616 Объявляет — TArray<int32> Values;
1617 Вызывает Values.SetNum(InKeys.Num())
1619 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
1621   Записывает в Times[Index] значение InKeys[Index].Time
1622   Записывает в Values[Index] значение InKeys[Index].Value
1625 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneIntegerChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909775"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1629 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 1629–1632

```
1630 Пустое тело функции.
```

<a id="sym-909776"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1635 · function

```
int32 FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 1635–1649

```
1637 Объявляет — FMovieSceneIntegerChannel* IntegerChannel = InSection->GetChannelProxy().GetChannels<FMovieSceneIntegerChannel>()[0];
1639 Если (IntegerChannel->GetNumKeys() > 0)
1641   Возвращает IntegerChannel->GetValues()[0]
1643 Иначе
1643   Если (IntegerChannel->GetDefault().IsSet())
1645     Возвращает IntegerChannel->GetDefault().GetValue()
1648 Возвращает 0
```

<a id="sym-909777"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1652 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const int32 & InDefaultValue)
```

AST · строки 1652–1655

```
1654 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneIntegerChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909778"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1658 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 1658–1675

```
1660 Объявляет — FName SerializedType("Property");
1661 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1662 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
1663 Записывает в Header.PropertyName значение InPropertyName
1664 Записывает в Header.TrackDisplayName значение InTrackDisplayName
1665 Записывает в Header.PropertyType значение ESerializedPropertyType::IntegerType
1666 Объявляет — FText Error;
1667 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
1669 Если (!Serializer.OpenForWrite(FileName, Header, Error))
1671   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
1672   Возвращает false
1674 Возвращает true
```

<a id="sym-909779"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1678 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 1678–1732

```
1680 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
1681 Если (bFileExists)
1683   Объявляет — FText Error;
1684   Объявляет — FPropertyFileHeader Header;
1686   Если (Serializer.OpenForRead(FileName, Header, Error))
1688     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
1689     Если (MovieSceneSection.IsValid())
1691       Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedIntegerFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<int32>> NewKeys; for (const FPropertySerializedIntegerFrame& SerializedFrame : InFrames) { const FPropertySerializedInteger& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<int32> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
1722       Возвращает true
1724     Возвращает false
1726   Иначе
1728     Вызывает Serializer.Close()
1731 Возвращает false
```

<a id="sym-909780"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850f02

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1692 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850f02(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 1692–1721

```
1691 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
1693 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedIntegerFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<int32>> NewKeys; for (const FPropertySerializedIntegerFrame& SerializedFrame : InFrames) { const FPropertySerializedInteger& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<int32> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
1719 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909781"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850f02::__anonc72b77851002

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1694 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77850f02::__anonc72b77851002()
```

Лямбда AST · строки 1694–1717

```
1693 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
1695 Объявляет — TArray<FPropertySerializedIntegerFrame> &InFrames = Serializer.ResultData;
1696 Если (InFrames.Num() > 0)
1698   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
1699   Объявляет — TArray<FPropertyKey<int32>> NewKeys;
1700   Перебор — for (const FPropertySerializedIntegerFrame& SerializedFrame : InFrames)
1702     Объявляет — const FPropertySerializedInteger& Frame = SerializedFrame.Frame;
1704     Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
1705     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
1706     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
1707     Объявляет — FPropertyKey<int32> Key;
1708     Записывает в Key.Time значение CurrentFrame
1709     Записывает в Key.Value значение Frame.Value
1710     Вызывает NewKeys.Add(Key)
1711     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
1713   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
1715 Вызывает Serializer.Close()
1716 Вызывает InCompletionCallback()
```

<a id="sym-909782"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1736 · function

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const FString & InNewValue) const
```

Результат определяет оператор != для левого операнда InNewValue и правого операнда PreviousValue.

AST · строки 1736–1739

```
1738 Возвращает InNewValue != PreviousValue
```

<a id="sym-909783"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1742 · function

```
UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault)
```

AST · строки 1742–1783

```
1744 Объявляет — FName TrackName = *Binding.GetPropertyPath();
1745 Объявляет — UMovieSceneStringTrack* Track = InMovieScene->FindTrack<UMovieSceneStringTrack>(InGuid, TrackName);
1746 Если (!Track)
1748   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneStringTrack>(InGuid)
1750 Иначе
1752   Вызывает Track->RemoveAllAnimationData()
1754 Если (!Track)
1756   Записывает в Track значение InMovieScene->AddTrack<UMovieSceneStringTrack>(InGuid)
1758 Иначе
1760   Вызывает Track->RemoveAllAnimationData()
1763 Если (Track)
1765   Вызывает Track->SetPropertyNameAndPath(Binding.GetPropertyName(), Binding.GetPropertyPath())
1767   Объявляет — UMovieSceneStringSection* Section = Cast<UMovieSceneStringSection>(Track->CreateNewSection());
1771   Если (bSetDefault)
1773     Объявляет — FMovieSceneStringChannel* StringChannel = Section->GetChannelProxy().GetChannels<FMovieSceneStringChannel>()[0];
1774     Вызывает StringChannel->SetDefault(PreviousValue)
1777   Вызывает Track->AddSection(*Section)
1779   Возвращает Section
1782 Возвращает nullptr
```

<a id="sym-909784"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1786 · function

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 1786–1788

```
1787 Пустое тело функции.
```

<a id="sym-909785"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1791 · function

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<FString>> & InKeys)
```

AST · строки 1791–1805

```
1793 Объявляет — TArray<FFrameNumber> Times;
1794 Вызывает Times.SetNum(InKeys.Num())
1795 Объявляет — TArray<FString> Values;
1796 Вызывает Values.SetNum(InKeys.Num())
1798 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
1800   Записывает в Times[Index] значение InKeys[Index].Time
1801   Записывает в Values[Index] значение InKeys[Index].Value
1804 Вызывает InSection->GetChannelProxy().GetChannel<FMovieSceneStringChannel>(0)->AddKeys(Times, Values)
```

<a id="sym-909786"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1808 · function

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

AST · строки 1808–1811

```
1809 Пустое тело функции.
```

<a id="sym-909787"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1814 · function

```
FString FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

AST · строки 1814–1828

```
1816 Объявляет — FMovieSceneStringChannel* StringChannel = InSection->GetChannelProxy().GetChannels<FMovieSceneStringChannel>()[0];
1818 Если (StringChannel->GetNumKeys() > 0)
1820   Возвращает StringChannel->GetData().GetValues()[0]
1822 Иначе
1822   Если (StringChannel->GetDefault().IsSet())
1824     Возвращает StringChannel->GetDefault().GetValue()
1827 Возвращает FString()
```

<a id="sym-909788"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1831 · function

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const FString & InDefaultValue)
```

AST · строки 1831–1834

```
1833 Возвращает InSection->GetChannelProxy().GetChannel<FMovieSceneStringChannel>(0)->SetDefault(InDefaultValue)
```

<a id="sym-909789"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1837 · function

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

AST · строки 1837–1854

```
1839 Объявляет — FName SerializedType("Property");
1840 Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1841 Объявляет — FPropertyFileHeader Header(TickResolution, SerializedType, InGuid);
1842 Записывает в Header.PropertyName значение InPropertyName
1843 Записывает в Header.TrackDisplayName значение InTrackDisplayName
1844 Записывает в Header.PropertyType значение ESerializedPropertyType::StringType
1845 Объявляет — FText Error;
1846 Объявляет — FString FileName = FString::Printf(TEXT("%s_%s_%s"), *(SerializedType.ToString()), *InObjectName, *(InPropertyName.ToString()));
1848 Если (!Serializer.OpenForWrite(FileName, Header, Error))
1850   Вызывает UE_LOGF(PropertySerialization, Warning, "Error Opening Property File: Object '%ls' Property '%ls' Error: '%ls'", *InObjectName, *InPropertyName.ToString(), *Error.ToString())
1851   Возвращает false
1853 Возвращает true
```

<a id="sym-909790"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1857 · function

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 1857–1911

```
1859 Объявляет — bool bFileExists = Serializer.DoesFileExist(FileName);
1860 Если (bFileExists)
1862   Объявляет — FText Error;
1863   Объявляет — FPropertyFileHeader Header;
1865   Если (Serializer.OpenForRead(FileName, Header, Error))
1867     Записывает в MovieSceneSection значение AddSection(Header.TrackDisplayName, InMovieScene, Header.Guid, false)
1868     Если (MovieSceneSection.IsValid())
1870       Вызывает Serializer.GetDataRanges([this, InMovieScene, FileName, Header, InCompletionCallback](uint64 InMinFrameId, uint64 InMaxFrameId) { auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedStringFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FString>> NewKeys; for (const FPropertySerializedStringFrame& SerializedFrame : InFrames) { const FPropertySerializedString& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FString> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); }; //callback Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete); })
1901       Возвращает true
1903     Возвращает false
1905   Иначе
1907     Вызывает Serializer.Close()
1910 Возвращает false
```

<a id="sym-909791"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77851102

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1871 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77851102(uint64 InMinFrameId, uint64 InMaxFrameId)
```

Лямбда AST · строки 1871–1900

```
1870 Захват лямбды — [this, InMovieScene, FileName, Header, InCompletionCallback]
1872 Объявляет — auto OnReadComplete = [this, InMovieScene, Header, InCompletionCallback]() { TArray<FPropertySerializedStringFrame> &InFrames = Serializer.ResultData; if (InFrames.Num() > 0) { FFrameRate InFrameRate = Header.TickResolution; TArray<FPropertyKey<FString>> NewKeys; for (const FPropertySerializedStringFrame& SerializedFrame : InFrames) { const FPropertySerializedString& Frame = SerializedFrame.Frame; FFrameRate TickResolution = InMovieScene->GetTickResolution(); FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution); FFrameNumber CurrentFrame = FrameTime.FrameNumber; FPropertyKey<FString> Key; Key.Time = CurrentFrame; Key.Value = Frame.Value; NewKeys.Add(Key); MovieSceneSection->ExpandToFrame(CurrentFrame); } AddKeysToSection(MovieSceneSection.Get(), NewKeys); } Serializer.Close(); InCompletionCallback(); };
1898 Вызывает Serializer.ReadFramesAtFrameRange(InMinFrameId, InMaxFrameId, OnReadComplete)
```

<a id="sym-909792"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77851102::__anonc72b77851202

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneTrackPropertyRecorder.cpp, строка 1873 · function

```
FMovieSceneTrackPropertyRecorder::LoadRecordedFile::__anonc72b77851102::__anonc72b77851202()
```

Лямбда AST · строки 1873–1896

```
1872 Захват лямбды — [this, InMovieScene, Header, InCompletionCallback]
1874 Объявляет — TArray<FPropertySerializedStringFrame> &InFrames = Serializer.ResultData;
1875 Если (InFrames.Num() > 0)
1877   Объявляет — FFrameRate InFrameRate = Header.TickResolution;
1878   Объявляет — TArray<FPropertyKey<FString>> NewKeys;
1879   Перебор — for (const FPropertySerializedStringFrame& SerializedFrame : InFrames)
1881     Объявляет — const FPropertySerializedString& Frame = SerializedFrame.Frame;
1883     Объявляет — FFrameRate TickResolution = InMovieScene->GetTickResolution();
1884     Объявляет — FFrameTime FrameTime = FFrameRate::TransformTime(Frame.Time, InFrameRate, TickResolution);
1885     Объявляет — FFrameNumber CurrentFrame = FrameTime.FrameNumber;
1886     Объявляет — FPropertyKey<FString> Key;
1887     Записывает в Key.Time значение CurrentFrame
1888     Записывает в Key.Value значение Frame.Value
1889     Вызывает NewKeys.Add(Key)
1890     Вызывает MovieSceneSection->ExpandToFrame(CurrentFrame)
1892   Вызывает AddKeysToSection(MovieSceneSection.Get(), NewKeys)
1894 Вызывает Serializer.Close()
1895 Вызывает InCompletionCallback()
```

<a id="sym-909793"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 19 · function

```
bool FMovieSceneVisibilityTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

AST · строки 19–22

```
21 Возвращает InObjectToRecord->IsA<AActor>() || InObjectToRecord->IsA<USceneComponent>()
```

<a id="sym-909794"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 24 · function

```
bool FMovieSceneVisibilityTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

AST · строки 24–32

```
27 Если (InPropertyToRecord->GetFName() == ActorVisibilityTrackName || InPropertyToRecord->GetFName() == ComponentVisibilityTrackName)
29   Возвращает true
31 Возвращает false
```

<a id="sym-909795"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 34 · function

```
UMovieSceneTrackRecorder * FMovieSceneVisibilityTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 34–37

```
36 Возвращает NewObject<UMovieSceneVisibilityTrackRecorder>()
```

<a id="sym-909796"></a>

## UMovieSceneVisibilityTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 39 · function

```
void UMovieSceneVisibilityTrackRecorder::CreateTrackImpl()
```

AST · строки 39–85

```
41 Записывает в bSetFirstKey значение true
43 Объявляет — UMovieSceneVisibilityTrack* VisibilityTrack = MovieScene->FindTrack<UMovieSceneVisibilityTrack>(ObjectGuid);
44 Если (!VisibilityTrack)
46   Записывает в VisibilityTrack значение MovieScene->AddTrack<UMovieSceneVisibilityTrack>(ObjectGuid)
48 Иначе
50   Вызывает VisibilityTrack->RemoveAllAnimationData()
53 Если (VisibilityTrack)
55   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectToRecord.Get());
57   Если (SceneComponent)
59     Вызывает VisibilityTrack->SetPropertyNameAndPath(ComponentVisibilityTrackName, ComponentVisibilityTrackName.ToString())
61   Иначе
63     Вызывает VisibilityTrack->SetPropertyNameAndPath(ActorVisibilityTrackName, ActorVisibilityTrackName.ToString())
66   Записывает в MovieSceneSection значение Cast<UMovieSceneBoolSection>(VisibilityTrack->CreateNewSection())
67   Вызывает VisibilityTrack->AddSection(*MovieSceneSection)
69   Записывает в bWasVisible значение false
70   Если (SceneComponent)
72     Записывает в bWasVisible значение SceneComponent->IsVisible() && SceneComponent->IsRegistered()
74   Иначе
74     Если (AActor* Actor = Cast<AActor>(ObjectToRecord.Get()))
76       Записывает в bWasVisible значение !Actor->IsHidden()
79   Объявляет — FMovieSceneBoolChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
80   Если (ensure(Channel))
82     Вызывает Channel->SetDefault(bWasVisible)
```

<a id="sym-909797"></a>

## UMovieSceneVisibilityTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 87 · function

```
void UMovieSceneVisibilityTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 87–127

```
89 Если (!MovieSceneSection.IsValid())
91   Завершает вызов без значения
94 Если (ObjectToRecord.IsValid())
96   Если (bSetFirstKey)
100     Записывает в bSetFirstKey значение false
101     Объявляет — FMovieSceneBoolChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
102     Если (ensure(Channel))
104       Если (MovieSceneSection->HasStartFrame())
106         Вызывает Channel->GetData().AddKey(MovieSceneSection->GetInclusiveStartFrame(), bWasVisible)
111   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
112   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
114   Вызывает MovieSceneSection->SetEndFrame(CurrentFrame)
116   Объявляет — bool bVisible = IsObjectVisible();
117   Если (bVisible != bWasVisible)
119     Объявляет — FMovieSceneBoolChannel* Channel = MovieSceneSection->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
120     Если (ensure(Channel))
122       Вызывает Channel->GetData().AddKey(CurrentFrame, bVisible)
125   Записывает в bWasVisible значение bVisible
```

<a id="sym-909798"></a>

## UMovieSceneVisibilityTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 130 · function

```
void UMovieSceneVisibilityTrackRecorder::FinalizeTrackImpl()
```

AST · строки 130–150

```
132 Если (!MovieSceneSection.IsValid())
134   Завершает вызов без значения
137 Если (!ObjectToRecord.IsValid())
139   Завершает вызов без значения
142 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
146 Если (TrackRecorderSettings.bRemoveRedundantTracks)
148   Вызывает RemoveRedundantTracks()
```

<a id="sym-909799"></a>

## UMovieSceneVisibilityTrackRecorder::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 152 · function

```
void UMovieSceneVisibilityTrackRecorder::RemoveRedundantTracks()
```

AST · строки 152–206

```
154 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
156 Объявляет — FMovieSceneBoolChannel* Channel = MovieSceneSection.Get()->GetChannelProxy().GetChannel<FMovieSceneBoolChannel>(0);
157 Если (!Channel)
159   Завершает вызов без значения
163 Если (Channel->GetData().GetValues().Num() > 1)
165   Завершает вызов без значения
168 Объявляет — bool bDefaultValue = Channel->GetData().GetValues().Num() == 1 ? Channel->GetData().GetValues()[0] : Channel->GetDefault().GetValue();
169 Вызывает Channel->GetData().Reset()
170 Вызывает Channel->SetDefault(bDefaultValue)
173 Объявляет — bool bRemoveSection = !TrackRecorderSettings.bRecordToPossessable;
176 Если (!bRemoveSection)
178   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectToRecord.Get()))
180     Объявляет — USceneComponent* DefaultSceneComponent = CastChecked<USceneComponent>(SceneComponent->GetClass()->GetDefaultObject());
181     Если (DefaultSceneComponent->IsVisible() == bDefaultValue)
183       Записывает в bRemoveSection значение true
186   Иначе
186     Если (AActor* Actor = Cast<AActor>(ObjectToRecord.Get()))
188       Объявляет — AActor* DefaultActor = CastChecked<AActor>(Actor->GetClass()->GetDefaultObject());
189       Если (!DefaultActor->IsHidden() == bDefaultValue)
191         Записывает в bRemoveSection значение true
196 Если (bRemoveSection)
198   Объявляет — UMovieSceneTrack* MovieSceneTrack = CastChecked<UMovieSceneTrack>(MovieSceneSection->GetOuter());
199   Объявляет — FString ObjectToRecordName = ObjectToRecord.IsValid() ? ObjectToRecord->GetName() : TEXT("Unnamed_Actor");
201   Вызывает UE_LOGF(LogTakesCore, Log, "Removed unused track (%ls) for (%ls)", *MovieSceneTrack->GetTrackName().ToString(), *ObjectToRecordName)
203   Вызывает MovieSceneTrack->RemoveSection(*MovieSceneSection.Get())
204   Вызывает MovieScene->RemoveTrack(*MovieSceneTrack)
```

<a id="sym-909800"></a>

## UMovieSceneVisibilityTrackRecorder::IsObjectVisible

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/MovieSceneVisibilityTrackRecorder.cpp, строка 208 · function

```
bool UMovieSceneVisibilityTrackRecorder::IsObjectVisible() const
```

AST · строки 208–221

```
210 Объявляет — bool bVisible = false;
211 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ObjectToRecord.Get()))
213   Записывает в bVisible значение SceneComponent->IsVisible() && SceneComponent->IsRegistered()
215 Иначе
215   Если (AActor* Actor = Cast<AActor>(ObjectToRecord.Get()))
217     Записывает в bVisible значение !Actor->IsHidden()
220 Возвращает bVisible
```

<a id="sym-909801"></a>

## FTakeTrackRecordersModule::StartupModule

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/TakeTrackRecordersModule.cpp, строка 20 · function

```
void FTakeTrackRecordersModule::StartupModule()
```

AST · строки 20–30

```
23 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieScene3DTransformTrackRecorder)
24 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneAnimationTrackRecorder)
25 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieScene3DAttachTrackRecorder)
26 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneParticleTrackRecorder)
27 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneSpawnTrackRecorder)
28 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneVisibilityTrackRecorder)
29 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneActorReferenceTrackRecorder)
```

<a id="sym-909802"></a>

## FTakeTrackRecordersModule::ShutdownModule

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/TakeTrackRecordersModule.cpp, строка 32 · function

```
void FTakeTrackRecordersModule::ShutdownModule()
```

AST · строки 32–42

```
35 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieScene3DTransformTrackRecorder)
36 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneAnimationTrackRecorder)
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieScene3DAttachTrackRecorder)
38 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneParticleTrackRecorder)
39 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneSpawnTrackRecorder)
40 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneVisibilityTrackRecorder)
41 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &MovieSceneActorReferenceTrackRecorder)
```

<a id="sym-909803"></a>

## UE::TakeTrackRecordersUtils::Private::GetAttachment

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/TakeTrackRecordersUtils.cpp, строка 12 · function

```
AActor * UE::TakeTrackRecordersUtils::Private::GetAttachment(AActor * InActor,FName & SocketName,FName & ComponentName)
```

AST · строки 12–29

```
14 Объявляет — AActor* AttachedActor = nullptr;
15 Записывает в SocketName значение NAME_None
16 Записывает в ComponentName значение NAME_None
17 Если (InActor)
19   Объявляет — USceneComponent* RootComponent = InActor->GetRootComponent();
20   Если (RootComponent && RootComponent->GetAttachParent() != nullptr)
22     Записывает в AttachedActor значение RootComponent->GetAttachParent()->GetOwner()
23     Записывает в SocketName значение RootComponent->GetAttachSocketName()
24     Записывает в ComponentName значение RootComponent->GetAttachParent()->GetFName()
28 Возвращает AttachedActor
```

<a id="sym-909804"></a>

## UE::TakeTrackRecordersUtils::Private::GetAttachment

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Private/TakeTrackRecordersUtils.h, строка 20 · prototype

```
AActor * UE::TakeTrackRecordersUtils::Private::GetAttachment(AActor * InActor,FName & SocketName,FName & ComponentName)
```

[Разбор связанной реализации](symbols-0910.md#sym-909803)

Комментарий исходника

```
Get the attachment owner of the given actor.

@param InActor The actor to find the attachment for.
@param SocketName Out name of the socket of the attachment.
@param ComponentName Out name of the component of the attachment. 

@return The attach owning actor.
```

<a id="sym-909805"></a>

## IMovieSceneTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 32 · prototype

```
bool IMovieSceneTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909806"></a>

## IMovieSceneTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 40 · prototype

```
class:UMovieSceneTrackRecorder * IMovieSceneTrackRecorderFactory::CreateTrackRecorderForObject() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909807"></a>

## IMovieSceneTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 52 · prototype

```
bool IMovieSceneTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909808"></a>

## IMovieSceneTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 61 · prototype

```
class:UMovieSceneTrackRecorder * IMovieSceneTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909809"></a>

## IMovieSceneTrackRecorderFactory::CreateTrackRecorderForCacheTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 63 · function

```
class:UMovieSceneTrackRecorder * IMovieSceneTrackRecorderFactory::CreateTrackRecorderForCacheTrack(IMovieSceneCachedTrack * CachedTrack,const TObjectPtr<ULevelSequence> & Sequence,const TSharedPtr<ISequencer> & Sequencer) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-909810"></a>

## IMovieSceneTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 70 · prototype

```
FText IMovieSceneTrackRecorderFactory::GetDisplayName() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909811"></a>

## IMovieSceneTrackRecorderFactory::GetSettingsClass

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 75 · function

```
TSubclassOf<UMovieSceneTrackRecorderSettings> IMovieSceneTrackRecorderFactory::GetSettingsClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–75

```
75 Возвращает nullptr
```

<a id="sym-909812"></a>

## IMovieSceneTrackRecorderFactory::IsSerializable

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 80 · function

```
bool IMovieSceneTrackRecorderFactory::IsSerializable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-909813"></a>

## IMovieSceneTrackRecorderFactory::GetSerializedType

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 85 · function

```
FName IMovieSceneTrackRecorderFactory::GetSerializedType() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FName()
```

<a id="sym-909814"></a>

## IMovieSceneTrackRecorderFactory::CanHandlePropertyInstance

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 90 · function

```
bool IMovieSceneTrackRecorderFactory::CanHandlePropertyInstance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-909815"></a>

## IMovieSceneTrackRecorderFactory::CanCreateTrackRecorderForHost

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderFactory.h, строка 95 · function

```
bool IMovieSceneTrackRecorderFactory::CanCreateTrackRecorderForHost(const IMovieSceneTrackRecorderHost * Host,UObject * ObjectToRecord) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-909816"></a>

## FTrackRecorderSettings::IsDefaultPropertyTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 69 · function

```
bool FTrackRecorderSettings::IsDefaultPropertyTrack(UObject * InObjectToRecord,const FString & InPropertyPath,const TArray<FTakeRecorderTrackSettings> & DefaultTracks)
```

AST · строки 69–109

```
71 Перебор — for (const FTakeRecorderTrackSettings& DefaultTrack : DefaultTracks)
73   Объявляет — UClass* MatchingActorClass = DefaultTrack.MatchingActorClass.ResolveClass();
74   Если (!MatchingActorClass || (!InObjectToRecord->IsA(MatchingActorClass) && !InObjectToRecord->GetOuter()->IsA(MatchingActorClass)))
76     Переходит к следующей итерации — continue;
79   Перебор — for (const FTakeRecorderPropertyTrackSettings& PropertyTrackSetting : DefaultTrack.DefaultPropertyTracks)
81     Если (InPropertyPath != PropertyTrackSetting.PropertyPath)
83       Переходит к следующей итерации — continue;
86     Объявляет — TArray<FString> ComponentNames;
87     Вызывает PropertyTrackSetting.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
89     Если (ComponentNames.Num() == 0)
91       Возвращает true
94     Перебор — for (const FString& ComponentName : ComponentNames)
96       Если (FindObjectFast<UObject>(InObjectToRecord, *ComponentName) != nullptr)
98         Возвращает true
100       Если (FindObjectFast<UObject>(InObjectToRecord->GetOuter(), *ComponentName) != nullptr)
102         Возвращает true
108 Возвращает false
```

<a id="sym-909817"></a>

## FTrackRecorderSettings::IsExcludePropertyTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 111 · function

```
bool FTrackRecorderSettings::IsExcludePropertyTrack(UObject * InObjectToRecord,const FString & InPropertyPath,const TArray<FTakeRecorderTrackSettings> & DefaultTracks)
```

AST · строки 111–152

```
113 Перебор — for (const FTakeRecorderTrackSettings& DefaultTrack : DefaultTracks)
115   Объявляет — UClass* MatchingActorClass = DefaultTrack.MatchingActorClass.ResolveClass();
116   Если (!MatchingActorClass || (!InObjectToRecord->IsA(MatchingActorClass) && !InObjectToRecord->GetOuter()->IsA(MatchingActorClass)))
118     Переходит к следующей итерации — continue;
121   Перебор — for (const FTakeRecorderPropertyTrackSettings& PropertyTrackSetting : DefaultTrack.ExcludePropertyTracks)
124     Если (PropertyTrackSetting.PropertyPath.IsEmpty())
126       Возвращает true
129     Если (InPropertyPath != PropertyTrackSetting.PropertyPath)
131       Переходит к следующей итерации — continue;
134     Объявляет — TArray<FString> ComponentNames;
135     Вызывает PropertyTrackSetting.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
137     Перебор — for (const FString& ComponentName : ComponentNames)
139       Если (FindObjectFast<UObject>(InObjectToRecord, *ComponentName) != nullptr)
141         Возвращает true
143       Если (FindObjectFast<UObject>(InObjectToRecord->GetOuter(), *ComponentName) != nullptr)
145         Возвращает true
151 Возвращает false
```

<a id="sym-909818"></a>

## IMovieSceneTrackRecorderHost::~IMovieSceneTrackRecorderHost

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 159 · prototype

```
IMovieSceneTrackRecorderHost::~IMovieSceneTrackRecorderHost()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909819"></a>

## IMovieSceneTrackRecorderHost::IsOtherActorBeingRecorded

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 166 · prototype

```
bool IMovieSceneTrackRecorderHost::IsOtherActorBeingRecorded(class AActor * OtherActor) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909820"></a>

## IMovieSceneTrackRecorderHost::GetRecordedActorGuid

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 176 · prototype

```
FGuid IMovieSceneTrackRecorderHost::GetRecordedActorGuid(class AActor * OtherActor) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909821"></a>

## IMovieSceneTrackRecorderHost::GetLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 179 · function

```
ULevelSequence * IMovieSceneTrackRecorderHost::GetLevelSequence(const AActor * OtherActor)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 179–179

```
179 Возвращает nullptr
```

<a id="sym-909822"></a>

## IMovieSceneTrackRecorderHost::GetLevelSequenceID

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 188 · prototype

```
FMovieSceneSequenceID IMovieSceneTrackRecorderHost::GetLevelSequenceID(class AActor * OtherActor)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909823"></a>

## IMovieSceneTrackRecorderHost::GetTrackRecorderSettings

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 194 · prototype

```
FTrackRecorderSettings IMovieSceneTrackRecorderHost::GetTrackRecorderSettings() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909824"></a>

## IMovieSceneTrackRecorderHost::GetRecordedActorAnimationInitialRootTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 200 · prototype

```
FTransform IMovieSceneTrackRecorderHost::GetRecordedActorAnimationInitialRootTransform(class AActor * OtherActor) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909825"></a>

## IMovieSceneTrackRecorderHost::GetRootLevelSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 203 · prototype

```
ULevelSequence * IMovieSceneTrackRecorderHost::GetRootLevelSequence() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909826"></a>

## IMovieSceneTrackRecorderHost::GetSequenceID

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/IMovieSceneTrackRecorderHost.h, строка 206 · prototype

```
FMovieSceneSequenceID IMovieSceneTrackRecorderHost::GetSequenceID() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909827"></a>

## FMovieScene3DAttachTrackRecorderFactory::~FMovieScene3DAttachTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 22 · prototype

```
FMovieScene3DAttachTrackRecorderFactory::~FMovieScene3DAttachTrackRecorderFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909828"></a>

## FMovieScene3DAttachTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 24 · prototype

```
UE_API bool FMovieScene3DAttachTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909613)

<a id="sym-909829"></a>

## FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 25 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909614)

<a id="sym-909830"></a>

## FMovieScene3DAttachTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 28 · function

```
bool FMovieScene3DAttachTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-909831"></a>

## FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 29 · function

```
UMovieSceneTrackRecorder * FMovieScene3DAttachTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-909832"></a>

## FMovieScene3DAttachTrackRecorderFactory::CanCreateTrackRecorderForHost

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 31 · prototype

```
bool FMovieScene3DAttachTrackRecorderFactory::CanCreateTrackRecorderForHost(const IMovieSceneTrackRecorderHost * Host,UObject * ObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909615)

<a id="sym-909833"></a>

## FMovieScene3DAttachTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 33 · function

```
FText FMovieScene3DAttachTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieScene3DAttachTrackRecorderFactory", "DisplayName", "Attach Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает NSLOCTEXT("MovieScene3DAttachTrackRecorderFactory", "DisplayName", "Attach Track")
```

<a id="sym-909834"></a>

## UMovieScene3DAttachTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 42 · prototype

```
UE_API void UMovieScene3DAttachTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909616)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909835"></a>

## UMovieScene3DAttachTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DAttachTrackRecorder.h, строка 43 · prototype

```
UE_API void UMovieScene3DAttachTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909617)

<a id="sym-909836"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(TransformSerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-909837"></a>

## FMovieScene3DTransformTrackRecorderFactory::~FMovieScene3DTransformTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 34 · prototype

```
FMovieScene3DTransformTrackRecorderFactory::~FMovieScene3DTransformTrackRecorderFactory()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909838"></a>

## FMovieScene3DTransformTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 36 · prototype

```
UE_API bool FMovieScene3DTransformTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909619)

<a id="sym-909839"></a>

## FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 37 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909620)

<a id="sym-909840"></a>

## FMovieScene3DTransformTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 40 · function

```
bool FMovieScene3DTransformTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-909841"></a>

## FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 41 · function

```
UMovieSceneTrackRecorder * FMovieScene3DTransformTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-909842"></a>

## FMovieScene3DTransformTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 43 · function

```
FText FMovieScene3DTransformTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieScene3DTransformTrackRecorderFactory", "DisplayName", "Transform Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает NSLOCTEXT("MovieScene3DTransformTrackRecorderFactory", "DisplayName", "Transform Track")
```

<a id="sym-909843"></a>

## FMovieScene3DTransformTrackRecorderFactory::IsSerializable

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 45 · function

```
bool FMovieScene3DTransformTrackRecorderFactory::IsSerializable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-909844"></a>

## FMovieScene3DTransformTrackRecorderFactory::GetSerializedType

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 46 · function

```
FName FMovieScene3DTransformTrackRecorderFactory::GetSerializedType() const
```

Возвращает результат FName с аргументами "Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FName("Transform")
```

<a id="sym-909845"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Add

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 62 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::Add(const FTransform & InTransform,FFrameNumber InKeyTime)
```

AST · строки 62–66

```
64 Вызывает Times.Add(InKeyTime)
65 Вызывает Add(InTransform)
```

<a id="sym-909846"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Add

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 68 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::Add(const FTransform & InTransform)
```

AST · строки 68–82

```
70 Вызывает LocationX.Add(InTransform.GetTranslation().X)
71 Вызывает LocationY.Add(InTransform.GetTranslation().Y)
72 Вызывает LocationZ.Add(InTransform.GetTranslation().Z)
74 Объявляет — FRotator WoundRoation = InTransform.Rotator();
75 Вызывает RotationX.Add(WoundRoation.Roll)
76 Вызывает RotationY.Add(WoundRoation.Pitch)
77 Вызывает RotationZ.Add(WoundRoation.Yaw)
79 Вызывает ScaleX.Add(InTransform.GetScale3D().X)
80 Вызывает ScaleY.Add(InTransform.GetScale3D().Y)
81 Вызывает ScaleZ.Add(InTransform.GetScale3D().Z)
```

<a id="sym-909847"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Reset

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 85 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::Reset()
```

AST · строки 85–91

```
87 Вызывает Times.Reset()
88 Вызывает LocationX.Reset()
88 Вызывает LocationY.Reset()
88 Вызывает LocationZ.Reset()
89 Вызывает RotationX.Reset()
89 Вызывает RotationY.Reset()
89 Вызывает RotationZ.Reset()
90 Вызывает ScaleX.Reset()
90 Вызывает ScaleY.Reset()
90 Вызывает ScaleZ.Reset()
```

<a id="sym-909848"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Reserve

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 93 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::Reserve(int32 Num,bool bReserveTime=false)
```

AST · строки 93–102

```
95 Если (bReserveTime)
97   Вызывает Times.Reserve(Num)
99 Вызывает LocationX.Reserve(Num)
99 Вызывает LocationY.Reserve(Num)
99 Вызывает LocationZ.Reserve(Num)
100 Вызывает RotationX.Reserve(Num)
100 Вызывает RotationY.Reserve(Num)
100 Вызывает RotationZ.Reserve(Num)
101 Вызывает ScaleX.Reserve(Num)
101 Вызывает ScaleY.Reserve(Num)
101 Вызывает ScaleZ.Reserve(Num)
```

<a id="sym-909849"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Num

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 104 · function

```
int32 UE::TrackRecorders::FBufferedTransformKeys::Num() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Times.Num()
```

<a id="sym-909850"></a>

## UE::TrackRecorders::FBufferedTransformKeys::CreateCachedQuats

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 108 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::CreateCachedQuats()
```

AST · строки 108–115

```
110 Вызывает CachedQuats.SetNum(RotationX.Num())
111 Цикл — for (int32 Index = 0; Index < RotationX.Num(); ++Index)
113   Записывает в CachedQuats[Index] значение FQuat(FRotator(RotationY[Index], RotationZ[Index], RotationX[Index]))
```

<a id="sym-909851"></a>

## UE::TrackRecorders::FBufferedTransformKeys::GetValueFromIndex

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 118 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::GetValueFromIndex(int32 CurIndex,FVector & OutLocation,FQuat & OutQuat,FVector & OutScale)
```

AST · строки 118–129

```
120 Записывает в OutLocation.X значение LocationX[CurIndex]
121 Записывает в OutLocation.Y значение LocationY[CurIndex]
122 Записывает в OutLocation.Z значение LocationZ[CurIndex]
124 Записывает в OutQuat значение CachedQuats[CurIndex]
126 Записывает в OutScale.X значение ScaleX[CurIndex]
127 Записывает в OutScale.Y значение ScaleY[CurIndex]
128 Записывает в OutScale.Z значение ScaleZ[CurIndex]
```

<a id="sym-909852"></a>

## UE::TrackRecorders::FBufferedTransformKeys::GetU

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 132 · function

```
float UE::TrackRecorders::FBufferedTransformKeys::GetU(const FFrameNumber & Time,const FFrameNumber & PrevKeyTime,const FFrameNumber & NextKeyTime)
```

AST · строки 132–135

```
134 Возвращает (float)(Time.Value - PrevKeyTime.Value) / (float)(NextKeyTime.Value - PrevKeyTime.Value)
```

<a id="sym-909853"></a>

## UE::TrackRecorders::FBufferedTransformKeys::GetValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 140 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::GetValue(const FFrameNumber & Time,int32 & CurIndex,FVector & OutLocation,FQuat & OutQuat,FVector & OutScale)
```

AST · строки 140–189

```
142 Если (Time < Times[CurIndex])
144   Если (CurIndex == 0)
146     Вызывает GetValueFromIndex(CurIndex, OutLocation, OutQuat, OutScale)
148   Иначе
150     Объявляет — FVector PrevLocation, PrevScale;
151     Объявляет — FQuat PrevQuat;
152     Вызывает GetValueFromIndex(CurIndex - 1, PrevLocation, PrevQuat, PrevScale)
153     Вызывает GetValueFromIndex(CurIndex, OutLocation, OutQuat, OutScale)
154     Объявляет — float u = GetU(Time, Times[CurIndex - 1], Times[CurIndex]);
156     Записывает в OutLocation.X значение PrevLocation.X + (OutLocation.X - PrevLocation.X) * u
157     Записывает в OutLocation.Y значение PrevLocation.Y + (OutLocation.Y - PrevLocation.Y) * u
158     Записывает в OutLocation.Z значение PrevLocation.Z + (OutLocation.Z - PrevLocation.Z) * u
160     Записывает в OutQuat значение FQuat::Slerp(PrevQuat, OutQuat, u)
162     Записывает в OutScale.X значение PrevScale.X + (OutScale.X - PrevScale.X) * u
163     Записывает в OutScale.Y значение PrevScale.Y + (OutScale.Y - PrevScale.Y) * u
164     Записывает в OutScale.Z значение PrevScale.Z + (OutScale.Z - PrevScale.Z) * u
167 Иначе
167   Если (Time == Times[CurIndex])
169     Вызывает GetValueFromIndex(CurIndex, OutLocation, OutQuat, OutScale)
170     Если (CurIndex < (Times.Num() - 1))
172       Операция — ++CurIndex
176   Иначе
178     Если (CurIndex == Times.Num() - 1)
180       Вызывает GetValueFromIndex(CurIndex, OutLocation, OutQuat, OutScale)
182     Иначе
185       Вызывает UE_LOGF(LogTakesCore, Log, "Error When Collapsing Animation and Transform")
```

<a id="sym-909854"></a>

## UE::TrackRecorders::FBufferedTransformKeys::PostMultTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 191 · function

```
void UE::TrackRecorders::FBufferedTransformKeys::PostMultTransform(const FTransform & Transform)
```

AST · строки 191–217

```
193 Вызывает CreateCachedQuats()
194 Объявляет — FVector OurLocation, OurScale;
195 Объявляет — FQuat OurQuat;
196 Объявляет — FTransform OurTransform;
197 Цикл — for (int32 CurIndex = 0; CurIndex < Times.Num(); ++CurIndex)
199   Вызывает GetValueFromIndex(CurIndex, OurLocation, OurQuat, OurScale)
200   Записывает в OurTransform значение FTransform(OurQuat, OurLocation, OurScale)
202   Записывает в OurTransform значение OurTransform * Transform
204   Записывает в LocationX[CurIndex] значение OurTransform.GetTranslation().X
205   Записывает в LocationY[CurIndex] значение OurTransform.GetTranslation().Y
206   Записывает в LocationZ[CurIndex] значение OurTransform.GetTranslation().Z
208   Объявляет — FRotator WoundRoation = OurTransform.Rotator();
209   Записывает в RotationX[CurIndex] значение WoundRoation.Roll
210   Записывает в RotationY[CurIndex] значение WoundRoation.Pitch
211   Записывает в RotationZ[CurIndex] значение WoundRoation.Yaw
213   Записывает в ScaleX[CurIndex] значение OurTransform.GetScale3D().X
214   Записывает в ScaleY[CurIndex] значение OurTransform.GetScale3D().Y
215   Записывает в ScaleZ[CurIndex] значение OurTransform.GetScale3D().Z
```

<a id="sym-909855"></a>

## UE::TrackRecorders::FBufferedTransformKeys::Collapse

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 222 · function

```
FBufferedTransformKeys UE::TrackRecorders::FBufferedTransformKeys::Collapse(FBufferedTransformKeys & AddLayer)
```

AST · строки 222–283

```
224 Если (Num() >= 0 && AddLayer.Num() > 0)
226   Объявляет — FBufferedTransformKeys CollapsedTransforms;
228   Объявляет — TArray<FFrameNumber> NewTimes;
229   Вызывает NewTimes.Reserve(Num() + AddLayer.Num())
230   Объявляет — int32 OurIndex = 0;
231   Объявляет — int32 AddIndex = 0;
232   Цикл с условием — while (OurIndex < Num() && AddIndex < AddLayer.Num())
234     Если (Times[OurIndex] < AddLayer.Times[AddIndex])
236       Вызывает NewTimes.Add(Times[OurIndex++])
237       Если (OurIndex == Num())
239         Цикл с условием — while (AddIndex < AddLayer.Num())
241           Вызывает NewTimes.Add(AddLayer.Times[AddIndex++])
245     Иначе
247       Вызывает NewTimes.Add(AddLayer.Times[AddIndex++])
248       Если (AddIndex == AddLayer.Num())
250         Цикл с условием — while (OurIndex < Num())
252           Вызывает NewTimes.Add(Times[OurIndex++])
257   Вызывает CreateCachedQuats()
258   Вызывает AddLayer.CreateCachedQuats()
259   Записывает в OurIndex значение 0
260   Записывает в AddIndex значение 0
261   Объявляет — FVector OurLocation, OurScale, AddLocation, AddScale;
262   Объявляет — FQuat OurQuat, AddQuat;
263   Объявляет — FTransform OurTransform, AddTransform;
264   Вызывает CollapsedTransforms.Reserve(NewTimes.Num())
265   Перебор — for (FFrameNumber Time : NewTimes)
267     Вызывает GetValue(Time, OurIndex, OurLocation, OurQuat, OurScale)
268     Записывает в OurTransform значение FTransform(OurQuat, OurLocation, OurScale)
269     Вызывает AddLayer.GetValue(Time, AddIndex, AddLocation, AddQuat, AddScale)
270     Записывает в AddTransform значение FTransform(AddQuat, AddLocation, AddScale)
271     Обновляет OurTransform операцией *= с AddTransform
272     Вызывает CollapsedTransforms.Add(OurTransform)
274   Записывает в CollapsedTransforms.Times значение MoveTemp(NewTimes)
277   Возвращает CollapsedTransforms
279 Иначе
281   Возвращает *this
```

<a id="sym-909856"></a>

## UMovieScene3DTransformTrackRecorder::UMovieScene3DTransformTrackRecorder

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 292 · function

```
UMovieScene3DTransformTrackRecorder::UMovieScene3DTransformTrackRecorder(const FObjectInitializer & ObjInit)
```

AST · строки 292–296

```
293 Инициализирует — : Super(ObjInit) , InterpolationMode(ERichCurveInterpMode::RCIM_Cubic)
295 Пустое тело функции.
```

<a id="sym-909857"></a>

## UMovieScene3DTransformTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 299 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909621)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909858"></a>

## UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 300 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909624)

<a id="sym-909859"></a>

## UMovieScene3DTransformTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 301 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909623)

<a id="sym-909860"></a>

## UMovieScene3DTransformTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 302 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909626)

<a id="sym-909861"></a>

## UMovieScene3DTransformTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 303 · function

```
UMovieSceneSection * UMovieScene3DTransformTrackRecorder::GetMovieSceneSection() const
```

AST · строки 303–303

```
303 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-909862"></a>

## UMovieScene3DTransformTrackRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 307 · function

```
void UMovieScene3DTransformTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Передаёт управление TransformSerializer.SetLocalCaptureDir с аргументами InDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает TransformSerializer.SetLocalCaptureDir(InDirectory)
```

<a id="sym-909863"></a>

## UMovieScene3DTransformTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 311 · prototype

```
UE_API bool UMovieScene3DTransformTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0910.md#sym-909630)

<a id="sym-909864"></a>

## UMovieScene3DTransformTrackRecorder::PostProcessAnimationData

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 312 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::PostProcessAnimationData(class UMovieSceneAnimationTrackRecorder * AnimTrackRecorder)
```

[Разбор связанной реализации](symbols-0910.md#sym-909629)

<a id="sym-909865"></a>

## UMovieScene3DTransformTrackRecorder::ResolveTransformToRecord

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 314 · prototype

```
UE_API bool UMovieScene3DTransformTrackRecorder::ResolveTransformToRecord(FTransform & TransformToRecord)
```

[Разбор связанной реализации](symbols-0910.md#sym-909628)

<a id="sym-909866"></a>

## UMovieScene3DTransformTrackRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 315 · prototype

```
UE_API bool UMovieScene3DTransformTrackRecorder::ShouldAddNewKey(const FTransform & TransformToRecord)
```

[Разбор связанной реализации](symbols-0910.md#sym-909622)

<a id="sym-909867"></a>

## UMovieScene3DTransformTrackRecorder::SetUpDefaultTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScene3DTransformTrackRecorder.h, строка 316 · prototype

```
UE_API void UMovieScene3DTransformTrackRecorder::SetUpDefaultTransform()
```

[Разбор связанной реализации](symbols-0910.md#sym-909627)

<a id="sym-909868"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::~FMovieSceneActorReferenceTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 19 · prototype

```
FMovieSceneActorReferenceTrackRecorderFactory::~FMovieSceneActorReferenceTrackRecorderFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909869"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 21 · prototype

```
UE_API bool FMovieSceneActorReferenceTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909633)

<a id="sym-909870"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 22 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909634)

<a id="sym-909871"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 24 · prototype

```
UE_API bool FMovieSceneActorReferenceTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,FProperty * InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909635)

<a id="sym-909872"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 25 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneActorReferenceTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909636)

<a id="sym-909873"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 27 · function

```
FText FMovieSceneActorReferenceTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneActorReferenceTrackRecorderFactory", "DisplayName", "Actor Reference Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("MovieSceneActorReferenceTrackRecorderFactory", "DisplayName", "Actor Reference Track")
```

<a id="sym-909874"></a>

## FMovieSceneActorReferenceTrackRecorderFactory::CanHandlePropertyInstance

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 29 · function

```
bool FMovieSceneActorReferenceTrackRecorderFactory::CanHandlePropertyInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-909875"></a>

## UMovieSceneActorReferenceTrackRecorder::CreateBinding

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 38 · prototype

```
UE_API void UMovieSceneActorReferenceTrackRecorder::CreateBinding(const FName & InPropertyToRecord)
```

[Разбор связанной реализации](symbols-0910.md#sym-909637)

<a id="sym-909876"></a>

## UMovieSceneActorReferenceTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 42 · prototype

```
UE_API void UMovieSceneActorReferenceTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909638)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909877"></a>

## UMovieSceneActorReferenceTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 43 · prototype

```
UE_API void UMovieSceneActorReferenceTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909639)

<a id="sym-909878"></a>

## UMovieSceneActorReferenceTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 44 · prototype

```
UE_API void UMovieSceneActorReferenceTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909640)

<a id="sym-909879"></a>

## UMovieSceneActorReferenceTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 45 · function

```
UMovieSceneSection * UMovieSceneActorReferenceTrackRecorder::GetMovieSceneSection() const
```

AST · строки 45–45

```
45 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-909880"></a>

## UMovieSceneActorReferenceTrackRecorder::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 48 · prototype

```
UE_API void UMovieSceneActorReferenceTrackRecorder::RemoveRedundantTracks()
```

[Разбор связанной реализации](symbols-0910.md#sym-909641)

<a id="sym-909881"></a>

## UMovieSceneActorReferenceTrackRecorder::ActorToReferenceKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 52 · prototype

```
FMovieSceneActorReferenceKey UMovieSceneActorReferenceTrackRecorder::ActorToReferenceKey(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909642)

Комментарий исходника

```
Convert an actor to a reference key, locating or creating a binding as necessary, taking into account if the actor is a spawnable or not.
```

<a id="sym-909882"></a>

## UMovieSceneActorReferenceTrackRecorder::EvaluateBinding

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneActorReferenceTrackRecorder.h, строка 58 · prototype

```
AActor * UMovieSceneActorReferenceTrackRecorder::EvaluateBinding(const UObject * OwningObject=nullptr) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909643)

Комментарий исходника

```
Evaluate the current binding returning the actor value.
@param OwningObject Optional object to use for binding evaluation, defaults to the owning take recorder source.
```

<a id="sym-909883"></a>

## FMovieSceneAnimationTrackRecorderFactory::~FMovieSceneAnimationTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 29 · prototype

```
FMovieSceneAnimationTrackRecorderFactory::~FMovieSceneAnimationTrackRecorderFactory()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909884"></a>

## FMovieSceneAnimationTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 31 · prototype

```
UE_API bool FMovieSceneAnimationTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909645)

<a id="sym-909885"></a>

## FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 32 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909646)

<a id="sym-909886"></a>

## FMovieSceneAnimationTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 34 · function

```
bool FMovieSceneAnimationTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-909887"></a>

## FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 35 · function

```
UMovieSceneTrackRecorder * FMovieSceneAnimationTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-909888"></a>

## FMovieSceneAnimationTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 37 · function

```
FText FMovieSceneAnimationTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneAnimationTrackRecorderFactory", "DisplayName", "Animation Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("MovieSceneAnimationTrackRecorderFactory", "DisplayName", "Animation Track")
```

<a id="sym-909889"></a>

## FMovieSceneAnimationTrackRecorderFactory::GetSettingsClass

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 38 · function

```
TSubclassOf<UMovieSceneTrackRecorderSettings> FMovieSceneAnimationTrackRecorderFactory::GetSettingsClass() const
```

Возвращает результат UMovieSceneAnimationTrackRecorderSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает UMovieSceneAnimationTrackRecorderSettings::StaticClass()
```

<a id="sym-909890"></a>

## FMovieSceneAnimationTrackRecorderFactory::IsSerializable

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 40 · function

```
bool FMovieSceneAnimationTrackRecorderFactory::IsSerializable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-909891"></a>

## FMovieSceneAnimationTrackRecorderFactory::GetSerializedType

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 41 · function

```
FName FMovieSceneAnimationTrackRecorderFactory::GetSerializedType() const
```

Возвращает результат FName с аргументами "Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FName("Animation")
```

<a id="sym-909892"></a>

## UMovieSceneAnimationTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 50 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909649)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909893"></a>

## UMovieSceneAnimationTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 51 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909651)

<a id="sym-909894"></a>

## UMovieSceneAnimationTrackRecorder::CancelTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 52 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::CancelTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909652)

<a id="sym-909895"></a>

## UMovieSceneAnimationTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 53 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909653)

<a id="sym-909896"></a>

## UMovieSceneAnimationTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 54 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909650)

<a id="sym-909897"></a>

## UMovieSceneAnimationTrackRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 55 · function

```
void UMovieSceneAnimationTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Передаёт управление AnimationSerializer.SetLocalCaptureDir с аргументами InDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает AnimationSerializer.SetLocalCaptureDir(InDirectory)
```

<a id="sym-909898"></a>

## UMovieSceneAnimationTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 59 · prototype

```
UE_API bool UMovieSceneAnimationTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0910.md#sym-909657)

<a id="sym-909899"></a>

## UMovieSceneAnimationTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 60 · function

```
UMovieSceneSection * UMovieSceneAnimationTrackRecorder::GetMovieSceneSection() const
```

AST · строки 60–60

```
60 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-909900"></a>

## UMovieSceneAnimationTrackRecorder::RootWasRemoved

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 64 · function

```
bool UMovieSceneAnimationTrackRecorder::RootWasRemoved() const
```

AST · строки 64–64

```
64 Возвращает bRootWasRemoved
```

<a id="sym-909901"></a>

## UMovieSceneAnimationTrackRecorder::RemoveRootMotion

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 65 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::RemoveRootMotion()
```

[Разбор связанной реализации](symbols-0910.md#sym-909654)

<a id="sym-909902"></a>

## UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 67 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes(const FString & HoursName,const FString & MinutesName,const FString & SecondsName,const FString & FramesName,const FString & SubFramesName,const FString & SlateName,const FString & Slate)
```

[Разбор связанной реализации](symbols-0910.md#sym-909655)

<a id="sym-909903"></a>

## UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 70 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::ProcessRecordedTimes(const FProcessRecordedTimeParams & InParams)
```

[Разбор связанной реализации](symbols-0910.md#sym-909656)

Комментарий исходника

```
Apply time code data to the animation track.
```

<a id="sym-909904"></a>

## UMovieSceneAnimationTrackRecorder::GetAnimSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 72 · function

```
UAnimSequence * UMovieSceneAnimationTrackRecorder::GetAnimSequence() const
```

Возвращает результат AnimSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает AnimSequence.Get()
```

<a id="sym-909905"></a>

## UMovieSceneAnimationTrackRecorder::GetSkeletalMesh

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 73 · function

```
USkeletalMesh * UMovieSceneAnimationTrackRecorder::GetSkeletalMesh() const
```

Возвращает результат SkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает SkeletalMesh.Get()
```

<a id="sym-909906"></a>

## UMovieSceneAnimationTrackRecorder::GetSkeletalMeshComponent

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 74 · function

```
USkeletalMeshComponent * UMovieSceneAnimationTrackRecorder::GetSkeletalMeshComponent() const
```

Возвращает результат SkeletalMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает SkeletalMeshComponent.Get()
```

<a id="sym-909907"></a>

## UMovieSceneAnimationTrackRecorder::GetComponentTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 75 · function

```
const FTransform & UMovieSceneAnimationTrackRecorder::GetComponentTransform() const
```

Границы Ctags · строки 75–75

```
75 Возвращает ComponentTransform
```

<a id="sym-909908"></a>

## UMovieSceneAnimationTrackRecorder::GetInitialRootTransform

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 76 · function

```
const FTransform & UMovieSceneAnimationTrackRecorder::GetInitialRootTransform() const
```

Границы Ctags · строки 76–76

```
76 Возвращает InitialRootTransform
```

<a id="sym-909909"></a>

## UMovieSceneAnimationTrackRecorder::ResolveTransformToRecord

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 79 · prototype

```
UE_API bool UMovieSceneAnimationTrackRecorder::ResolveTransformToRecord(FTransform & TransformToRecord)
```

Реализация для этой записи пока не установлена.

<a id="sym-909910"></a>

## UMovieSceneAnimationTrackRecorder::CreateAnimationAssetAndSequence

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorder.h, строка 80 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorder::CreateAnimationAssetAndSequence(const AActor * Actor,const FDirectoryPath & AnimationDirectory)
```

[Разбор связанной реализации](symbols-0910.md#sym-909647)

<a id="sym-909911"></a>

## UMovieSceneAnimationTrackRecorderEditorSettings::UMovieSceneAnimationTrackRecorderEditorSettings

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorderSettings.h, строка 20 · prototype

```
UE_API UMovieSceneAnimationTrackRecorderEditorSettings::UMovieSceneAnimationTrackRecorderEditorSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0910.md#sym-909660)

<a id="sym-909912"></a>

## UMovieSceneAnimationTrackRecorderEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorderSettings.h, строка 23 · prototype

```
UE_API void UMovieSceneAnimationTrackRecorderEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0910.md#sym-909661)

<a id="sym-909913"></a>

## UMovieSceneAnimationTrackRecorderSettings::UMovieSceneAnimationTrackRecorderSettings

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneAnimationTrackRecorderSettings.h, строка 86 · function

```
UMovieSceneAnimationTrackRecorderSettings::UMovieSceneAnimationTrackRecorderSettings(const FObjectInitializer & ObjInit)
```

AST · строки 86–89

```
87 Инициализирует — : Super(ObjInit)
88 Пустое тело функции.
```

<a id="sym-909914"></a>

## FMovieSceneParticleTrackRecorderFactory::~FMovieSceneParticleTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 22 · prototype

```
FMovieSceneParticleTrackRecorderFactory::~FMovieSceneParticleTrackRecorderFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909915"></a>

## FMovieSceneParticleTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 24 · prototype

```
UE_API bool FMovieSceneParticleTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909662)

<a id="sym-909916"></a>

## FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 25 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909663)

<a id="sym-909917"></a>

## FMovieSceneParticleTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 28 · function

```
bool FMovieSceneParticleTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-909918"></a>

## FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 29 · function

```
UMovieSceneTrackRecorder * FMovieSceneParticleTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-909919"></a>

## FMovieSceneParticleTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 31 · function

```
FText FMovieSceneParticleTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneParticleTrackRecorderFactory", "DisplayName", "Particle System Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NSLOCTEXT("MovieSceneParticleTrackRecorderFactory", "DisplayName", "Particle System Track")
```

<a id="sym-909920"></a>

## UMovieSceneParticleTrackRecorder::UMovieSceneParticleTrackRecorder

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 39 · function

```
UMovieSceneParticleTrackRecorder::UMovieSceneParticleTrackRecorder()
```

AST · строки 39–43

```
40 Инициализирует — : bWasTriggered(false) , PreviousState(EParticleKey::Activate)
42 Пустое тело функции.
```

<a id="sym-909921"></a>

## UMovieSceneParticleTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 47 · prototype

```
UE_API void UMovieSceneParticleTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909664)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909922"></a>

## UMovieSceneParticleTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 48 · prototype

```
UE_API void UMovieSceneParticleTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909665)

<a id="sym-909923"></a>

## UMovieSceneParticleTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 49 · function

```
UMovieSceneSection * UMovieSceneParticleTrackRecorder::GetMovieSceneSection() const
```

Возвращает результат MovieSceneSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает MovieSceneSection.Get()
```

<a id="sym-909924"></a>

## UMovieSceneParticleTrackRecorder::OnTriggered

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneParticleTrackRecorder.h, строка 54 · prototype

```
UE_API void UMovieSceneParticleTrackRecorder::OnTriggered(UParticleSystemComponent * Component,bool bActivating)
```

[Разбор связанной реализации](symbols-0910.md#sym-909666)

<a id="sym-909925"></a>

## FMovieScenePropertyTrackRecorderFactory::~FMovieScenePropertyTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 21 · prototype

```
FMovieScenePropertyTrackRecorderFactory::~FMovieScenePropertyTrackRecorderFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909926"></a>

## FMovieScenePropertyTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 24 · function

```
bool FMovieScenePropertyTrackRecorderFactory::CanRecordObject(UObject * InObjectToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-909927"></a>

## FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 25 · function

```
UMovieSceneTrackRecorder * FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–25

```
25 Возвращает nullptr
```

<a id="sym-909928"></a>

## FMovieScenePropertyTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 27 · prototype

```
UE_API bool FMovieScenePropertyTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909667)

<a id="sym-909929"></a>

## FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 28 · prototype

```
UE_API class UMovieSceneTrackRecorder * FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909668)

<a id="sym-909930"></a>

## FMovieScenePropertyTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 31 · function

```
FText FMovieScenePropertyTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieScenePropertyTrackTrackRecorderFactory", "DisplayName", "Property Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NSLOCTEXT("MovieScenePropertyTrackTrackRecorderFactory", "DisplayName", "Property Track")
```

<a id="sym-909931"></a>

## FMovieScenePropertyTrackRecorderFactory::IsSerializable

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 33 · function

```
bool FMovieScenePropertyTrackRecorderFactory::IsSerializable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-909932"></a>

## FMovieScenePropertyTrackRecorderFactory::GetSerializedType

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 34 · function

```
FName FMovieScenePropertyTrackRecorderFactory::GetSerializedType() const
```

Возвращает результат FName с аргументами "Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FName("Property")
```

<a id="sym-909933"></a>

## FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForPropertyEnum

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 36 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieScenePropertyTrackRecorderFactory::CreateTrackRecorderForPropertyEnum(ESerializedPropertyType ePropertyType,const FName & InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909669)

<a id="sym-909934"></a>

## UMovieScenePropertyTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 46 · prototype

```
UE_API void UMovieScenePropertyTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909670)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909935"></a>

## UMovieScenePropertyTrackRecorder::SetSectionStartTimecodeImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 47 · prototype

```
UE_API void UMovieScenePropertyTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0910.md#sym-909671)

<a id="sym-909936"></a>

## UMovieScenePropertyTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 48 · prototype

```
UE_API void UMovieScenePropertyTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909672)

<a id="sym-909937"></a>

## UMovieScenePropertyTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 49 · prototype

```
UE_API void UMovieScenePropertyTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909673)

<a id="sym-909938"></a>

## UMovieScenePropertyTrackRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 52 · function

```
void UMovieScenePropertyTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Выполняет присваивание Directory из InDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в Directory значение InDirectory
```

<a id="sym-909939"></a>

## UMovieScenePropertyTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieScenePropertyTrackRecorder.h, строка 56 · prototype

```
UE_API bool UMovieScenePropertyTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0910.md#sym-909674)

<a id="sym-909940"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SpawnSerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-909941"></a>

## FMovieSceneSpawnTrackRecorderFactory::~FMovieSceneSpawnTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 23 · prototype

```
FMovieSceneSpawnTrackRecorderFactory::~FMovieSceneSpawnTrackRecorderFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909942"></a>

## FMovieSceneSpawnTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 25 · prototype

```
UE_API bool FMovieSceneSpawnTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909677)

<a id="sym-909943"></a>

## FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 26 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0910.md#sym-909676)

<a id="sym-909944"></a>

## FMovieSceneSpawnTrackRecorderFactory::CanRecordProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 29 · function

```
bool FMovieSceneSpawnTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-909945"></a>

## FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 30 · function

```
UMovieSceneTrackRecorder * FMovieSceneSpawnTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-909946"></a>

## FMovieSceneSpawnTrackRecorderFactory::GetDisplayName

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 32 · function

```
FText FMovieSceneSpawnTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneSpawnTrackRecorderFactory", "DisplayName", "Spawn Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("MovieSceneSpawnTrackRecorderFactory", "DisplayName", "Spawn Track")
```

<a id="sym-909947"></a>

## FMovieSceneSpawnTrackRecorderFactory::IsSerializable

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 34 · function

```
bool FMovieSceneSpawnTrackRecorderFactory::IsSerializable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-909948"></a>

## FMovieSceneSpawnTrackRecorderFactory::GetSerializedType

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 35 · function

```
FName FMovieSceneSpawnTrackRecorderFactory::GetSerializedType() const
```

Возвращает результат FName с аргументами "Spawn". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FName("Spawn")
```

<a id="sym-909949"></a>

## UMovieSceneSpawnTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 44 · prototype

```
UE_API void UMovieSceneSpawnTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909678)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-909950"></a>

## UMovieSceneSpawnTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 45 · prototype

```
UE_API void UMovieSceneSpawnTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0910.md#sym-909679)

<a id="sym-909951"></a>

## UMovieSceneSpawnTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 46 · prototype

```
UE_API void UMovieSceneSpawnTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0910.md#sym-909680)

<a id="sym-909952"></a>

## UMovieSceneSpawnTrackRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 47 · function

```
void UMovieSceneSpawnTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Передаёт управление SpawnSerializer.SetLocalCaptureDir с аргументами InDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SpawnSerializer.SetLocalCaptureDir(InDirectory)
```

<a id="sym-909953"></a>

## UMovieSceneSpawnTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 51 · prototype

```
UE_API bool UMovieSceneSpawnTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0910.md#sym-909681)

<a id="sym-909954"></a>

## UMovieSceneSpawnTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneSpawnTrackRecorder.h, строка 52 · function

```
UMovieSceneSection * UMovieSceneSpawnTrackRecorder::GetMovieSceneSection() const
```

AST · строки 52–52

```
52 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-909955"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(PropertySerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-909956"></a>

## IMovieSceneTrackPropertyRecorder::~IMovieSceneTrackPropertyRecorder

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 24 · prototype

```
IMovieSceneTrackPropertyRecorder::~IMovieSceneTrackPropertyRecorder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909957"></a>

## IMovieSceneTrackPropertyRecorder::Create

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 25 · prototype

```
void IMovieSceneTrackPropertyRecorder::Create(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer=false)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909958"></a>

## IMovieSceneTrackPropertyRecorder::SetSectionStartTimecode

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 26 · prototype

```
void IMovieSceneTrackPropertyRecorder::SetSectionStartTimecode(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909959"></a>

## IMovieSceneTrackPropertyRecorder::Record

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 27 · prototype

```
void IMovieSceneTrackPropertyRecorder::Record(UObject * InObjectToRecord,const FQualifiedFrameTime & CurrentTime)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909960"></a>

## IMovieSceneTrackPropertyRecorder::Finalize

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 29 · prototype

```
void IMovieSceneTrackPropertyRecorder::Finalize(UObject * InObjectToRecord)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909961"></a>

## IMovieSceneTrackPropertyRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 31 · prototype

```
void IMovieSceneTrackPropertyRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-909962"></a>

## IMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 33 · function

```
bool IMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-909963"></a>

## FMovieSceneTrackPropertyRecorder::FMovieSceneTrackPropertyRecorder

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 54 · function

```
FMovieSceneTrackPropertyRecorder::FMovieSceneTrackPropertyRecorder(const FTrackInstancePropertyBindings & InBinding)
```

AST · строки 54–57

```
55 Инициализирует — : Binding(InBinding)
56 Пустое тело функции.
```

<a id="sym-909964"></a>

## FMovieSceneTrackPropertyRecorder::~FMovieSceneTrackPropertyRecorder

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 58 · prototype

```
FMovieSceneTrackPropertyRecorder::~FMovieSceneTrackPropertyRecorder()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-909965"></a>

## FMovieSceneTrackPropertyRecorder::Create

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 60 · function

```
void FMovieSceneTrackPropertyRecorder::Create(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer)
```

AST · строки 60–92

```
62 Записывает в OwningTakeRecorderSource значение InRecordingHost
63 Записывает в bSetFirstKey значение true
64 Если (InObjectToRecord)
66   Записывает в PreviousValue значение Binding.GetCurrentValue<PropertyType>(*InObjectToRecord)
69 Если (!InObjectToRecord)
71   Записывает в MovieSceneSection значение nullptr
73 Иначе
75   Ветка препроцессора — #if WITH_EDITOR
76     Объявляет — const FString TrackDisplayName = *Binding.GetProperty(*InObjectToRecord)->GetDisplayNameText().ToString();
77     Ветка препроцессора — #else // WITH_EDITOR
78       Объявляет — const FString TrackDisplayName = Binding.GetProperty(*InObjectToRecord)->GetName();
80   Записывает в MovieSceneSection значение AddSection(TrackDisplayName, InMovieScene, InGuid, bOpenSerializer)
83   Вызывает MovieSceneSection->SetIsActive(false)
85   Если (bOpenSerializer)
87     Вызывает OpenSerializer(InObjectToRecord->GetName(), Binding.GetPropertyName(), TrackDisplayName, InGuid)
90   Вызывает PostCreate(InRecordingHost, InObjectToRecord, InMovieScene, InGuid, bOpenSerializer)
```

<a id="sym-909966"></a>

## FMovieSceneTrackPropertyRecorder::SetSectionStartTimecode

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 94 · function

```
void FMovieSceneTrackPropertyRecorder::SetSectionStartTimecode(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 94–104

```
96 Если (!MovieSceneSection.IsValid())
98   Завершает вызов без значения
101 Записывает в MovieSceneSection->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
102 Вызывает MovieSceneSection->ExpandToFrame(InSectionFirstFrame + FFrameNumber(1))
103 Вызывает MovieSceneSection->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(InSectionFirstFrame))
```

<a id="sym-909967"></a>

## FMovieSceneTrackPropertyRecorder::Record

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 106 · function

```
void FMovieSceneTrackPropertyRecorder::Record(UObject * InObjectToRecord,const FQualifiedFrameTime & CurrentTime)
```

AST · строки 106–159

```
108 Если (!MovieSceneSection.IsValid())
110   Завершает вызов без значения
113 Если (InObjectToRecord != nullptr)
115   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
116   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
117   Вызывает MovieSceneSection->SetEndFrame(CurrentFrame)
119   Объявляет — PropertyType NewValue = Binding.GetCurrentValue<PropertyType>(*InObjectToRecord);
120   Если (ShouldAddNewKey(NewValue))
122     Если (PreviousFrame.IsSet())
124       Объявляет — FPropertyKey<PropertyType> Key;
125       Записывает в Key.Time значение PreviousFrame.GetValue()
126       Записывает в Key.Value значение PreviousValue
127       Вызывает Keys.Add(Key)
128       Объявляет — FSerializedProperty<PropertyType> Frame;
129       Записывает в Frame.Time значение Key.Time
130       Записывает в Frame.Value значение Key.Value
131       Вызывает Serializer.WriteFrameData(Serializer.FramesWritten, Frame)
134     Объявляет — FPropertyKey<PropertyType> Key;
135     Записывает в Key.Time значение CurrentFrame
136     Записывает в Key.Value значение NewValue
137     Вызывает Keys.Add(Key)
138     Объявляет — FSerializedProperty<PropertyType> Frame;
139     Записывает в Frame.Time значение Key.Time
140     Записывает в Frame.Value значение Key.Value
141     Вызывает Serializer.WriteFrameData(Serializer.FramesWritten, Frame)
143     Записывает в PreviousValue значение NewValue
144     Вызывает PreviousFrame.Reset()
146   Иначе
148     Если (bSetFirstKey)
150       Записывает в bSetFirstKey значение false
151       Объявляет — FSerializedProperty<PropertyType> Frame;
152       Записывает в Frame.Time значение CurrentFrame
153       Записывает в Frame.Value значение PreviousValue
154       Вызывает Serializer.WriteFrameData(Serializer.FramesWritten, Frame)
156     Записывает в PreviousFrame значение CurrentFrame
```

<a id="sym-909968"></a>

## FMovieSceneTrackPropertyRecorder::Finalize

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 161 · function

```
void FMovieSceneTrackPropertyRecorder::Finalize(UObject * InObjectToRecord)
```

AST · строки 161–186

```
163 Если (!MovieSceneSection.IsValid())
165   Завершает вызов без значения
169 Вызывает MovieSceneSection->SetIsActive(true)
171 Вызывает AddKeysToSection(MovieSceneSection.Get(), Keys)
173 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
175 Если (TrackRecorderSettings.bReduceKeys)
177   Вызывает ReduceKeys(MovieSceneSection.Get(), TrackRecorderSettings.ReduceKeysTolerance)
180 Если (TrackRecorderSettings.bRemoveRedundantTracks)
182   Вызывает RemoveRedundantTracks(MovieSceneSection.Get(), InObjectToRecord)
185 Вызывает Serializer.Close()
```

<a id="sym-909969"></a>

## FMovieSceneTrackPropertyRecorder::RemoveRedundantTracks

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 188 · function

```
void FMovieSceneTrackPropertyRecorder::RemoveRedundantTracks(UMovieSceneSection * InSection,UObject * InObjectToRecord)
```

AST · строки 188–262

```
190 Если (!InObjectToRecord || !InSection)
192   Завершает вызов без значения
195 Объявляет — FTrackRecorderSettings TrackRecorderSettings = OwningTakeRecorderSource->GetTrackRecorderSettings();
198 Объявляет — bool bRemoveSection = true;
200 Объявляет — bool bExclude = FTrackRecorderSettings::IsExcludePropertyTrack(InObjectToRecord, Binding.GetPropertyPath(), TrackRecorderSettings.DefaultTracks);
201 Если (!bExclude)
204   Объявляет — FMovieSceneChannelProxy& ChannelProxy = InSection->GetChannelProxy();
205   Перебор — for (const FMovieSceneChannelEntry& Entry : InSection->GetChannelProxy().GetAllEntries())
207     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
209     Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
211       Если (Channels[Index]->GetNumKeys() > 1)
213         Завершает вызов без значения
219   Объявляет — PropertyType DefaultValue = GetDefaultValue(InSection);
222   Перебор — for (const FMovieSceneChannelEntry& Entry : InSection->GetChannelProxy().GetAllEntries())
224     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
226     Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
228       Вызывает Channels[Index]->Reset()
232   Вызывает SetDefaultValue(InSection, DefaultValue)
235   Если (TrackRecorderSettings.bRecordToPossessable)
237     Записывает в bRemoveSection значение false
239     Объявляет — UObject* DefaultObject = InObjectToRecord->GetClass()->GetDefaultObject();
240     Если (DefaultObject && Binding.GetCurrentValue<PropertyType>(*DefaultObject) == DefaultValue)
242       Записывает в bRemoveSection значение true
245     Если (bRemoveSection && FTrackRecorderSettings::IsDefaultPropertyTrack(InObjectToRecord, Binding.GetPropertyPath(), TrackRecorderSettings.DefaultTracks))
247       Записывает в bRemoveSection значение false
252 Если (bRemoveSection || bExclude)
254   Объявляет — UMovieSceneTrack* MovieSceneTrack = CastChecked<UMovieSceneTrack>(InSection->GetOuter());
255   Объявляет — UMovieScene* MovieScene = CastChecked<UMovieScene>(MovieSceneTrack->GetOuter());
257   Вызывает UE_LOGF(LogTakesCore, Log, "Removed unused track (%ls) for (%ls)", *MovieSceneTrack->GetTrackName().ToString(), *InObjectToRecord->GetName())
259   Вызывает MovieSceneTrack->RemoveSection(*InSection)
260   Вызывает MovieScene->RemoveTrack(*MovieSceneTrack)
```

<a id="sym-909970"></a>

## FMovieSceneTrackPropertyRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 265 · function

```
void FMovieSceneTrackPropertyRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Передаёт управление Serializer.SetLocalCaptureDir с аргументами InDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает Serializer.SetLocalCaptureDir(InDirectory)
```

<a id="sym-909971"></a>

## FMovieSceneTrackPropertyRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 269 · prototype

```
bool FMovieSceneTrackPropertyRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0910.md#sym-909693) · [вариант 2](symbols-0910.md#sym-909704) · [вариант 3](symbols-0910.md#sym-909715) · [вариант 4](symbols-0910.md#sym-909726) · [вариант 5](symbols-0910.md#sym-909737) · [вариант 6](symbols-0910.md#sym-909748) · [вариант 7](symbols-0910.md#sym-909757) · [вариант 8](symbols-0910.md#sym-909768) · [вариант 9](symbols-0910.md#sym-909779) · [вариант 10](symbols-0910.md#sym-909790)

<a id="sym-909972"></a>

## FMovieSceneTrackPropertyRecorder::ShouldAddNewKey

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 276 · prototype

```
bool FMovieSceneTrackPropertyRecorder::ShouldAddNewKey(const PropertyType & InNewValue) const
```

Комментарий исходника

```
Helper function, specialized by type, used to check if we do capture-time filtering of keys based
on previous values
```

<a id="sym-909973"></a>

## FMovieSceneTrackPropertyRecorder::AddSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 279 · prototype

```
class:UMovieSceneSection * FMovieSceneTrackPropertyRecorder::AddSection(const FString & TrackDisplayName,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bSetDefault=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0910.md#sym-909686) · [вариант 2](symbols-0910.md#sym-909697) · [вариант 3](symbols-0910.md#sym-909708) · [вариант 4](symbols-0910.md#sym-909719) · [вариант 5](symbols-0910.md#sym-909730) · [вариант 6](symbols-0910.md#sym-909741) · [вариант 7](symbols-0910.md#sym-909750) · [вариант 8](symbols-0910.md#sym-909761) · [вариант 9](symbols-0910.md#sym-909772) · [вариант 10](symbols-0910.md#sym-909783)

Комментарий исходника

```
Helper function, specialized by type, used to add an appropriate section to the movie scene
```

<a id="sym-909974"></a>

## FMovieSceneTrackPropertyRecorder::PostCreate

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 282 · prototype

```
void FMovieSceneTrackPropertyRecorder::PostCreate(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,class UMovieScene * InMovieScene,const FGuid & InGuid,bool bOpenSerializer=false)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0910.md#sym-909687) · [вариант 2](symbols-0910.md#sym-909698) · [вариант 3](symbols-0910.md#sym-909709) · [вариант 4](symbols-0910.md#sym-909720) · [вариант 5](symbols-0910.md#sym-909731) · [вариант 6](symbols-0910.md#sym-909742) · [вариант 7](symbols-0910.md#sym-909751) · [вариант 8](symbols-0910.md#sym-909762) · [вариант 9](symbols-0910.md#sym-909773) · [вариант 10](symbols-0910.md#sym-909784)

Комментарий исходника

```
Helper function, specialized by type, after create
```

<a id="sym-909975"></a>

## FMovieSceneTrackPropertyRecorder::AddKeysToSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 285 · prototype

```
void FMovieSceneTrackPropertyRecorder::AddKeysToSection(UMovieSceneSection * InSection,const TArray<FPropertyKey<PropertyType>> & InKeys)
```

Комментарий исходника

```
Helper function, specialized by type, used to add keys to the movie scene section at Finalize() time
```

<a id="sym-909976"></a>

## FMovieSceneTrackPropertyRecorder::ReduceKeys

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 288 · prototype

```
void FMovieSceneTrackPropertyRecorder::ReduceKeys(UMovieSceneSection * InSection,float ReduceKeysTolerance)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0910.md#sym-909689) · [вариант 2](symbols-0910.md#sym-909700) · [вариант 3](symbols-0910.md#sym-909711) · [вариант 4](symbols-0910.md#sym-909722) · [вариант 5](symbols-0910.md#sym-909733) · [вариант 6](symbols-0910.md#sym-909744) · [вариант 7](symbols-0910.md#sym-909753) · [вариант 8](symbols-0910.md#sym-909764) · [вариант 9](symbols-0910.md#sym-909775) · [вариант 10](symbols-0910.md#sym-909786)

Комментарий исходника

```
Helper function, specialized by type, used to reduce keys
```

<a id="sym-909977"></a>

## FMovieSceneTrackPropertyRecorder::GetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 291 · prototype

```
PropertyType FMovieSceneTrackPropertyRecorder::GetDefaultValue(UMovieSceneSection * InSection)
```

Комментарий исходника

```
Get the default value of the track - if there's one key, the value of that key. Otherwise, the default value of the track.
```

<a id="sym-909978"></a>

## FMovieSceneTrackPropertyRecorder::SetDefaultValue

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 294 · prototype

```
void FMovieSceneTrackPropertyRecorder::SetDefaultValue(UMovieSceneSection * InSection,const PropertyType & InNewValue)
```

Комментарий исходника

```
Set the default value of the track
```

<a id="sym-909979"></a>

## FMovieSceneTrackPropertyRecorder::OpenSerializer

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackPropertyRecorder.h, строка 297 · prototype

```
bool FMovieSceneTrackPropertyRecorder::OpenSerializer(const FString & InObjectName,const FName & InPropertyName,const FString & InTrackDisplayName,const FGuid & InGuid)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0910.md#sym-909692) · [вариант 2](symbols-0910.md#sym-909703) · [вариант 3](symbols-0910.md#sym-909714) · [вариант 4](symbols-0910.md#sym-909725) · [вариант 5](symbols-0910.md#sym-909736) · [вариант 6](symbols-0910.md#sym-909747) · [вариант 7](symbols-0910.md#sym-909756) · [вариант 8](symbols-0910.md#sym-909767) · [вариант 9](symbols-0910.md#sym-909778) · [вариант 10](symbols-0910.md#sym-909789)

Комментарий исходника

```
Open the Serializer of the right PropertyType
```

<a id="sym-909980"></a>

## UMovieSceneTrackRecorder::CreateTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 27 · function

```
void UMovieSceneTrackRecorder::CreateTrack(IMovieSceneTrackRecorderHost * InRecordingHost,UObject * InObjectToRecord,UMovieScene * InMovieScene,UMovieSceneTrackRecorderSettings * InSettingsObject,const FGuid & InObjectGuid)
```

AST · строки 27–45

```
29 Записывает в OwningTakeRecorderSource значение InRecordingHost
30 Записывает в ObjectToRecord значение InObjectToRecord
31 Записывает в MovieScene значение InMovieScene
32 Записывает в Settings значение InSettingsObject
33 Записывает в ObjectGuid значение InObjectGuid
35 Вызывает CreateTrackImpl()
41 Если (UMovieSceneSection* Section = GetMovieSceneSection())
43   Вызывает Section->SetIsActive(false)
```

<a id="sym-909981"></a>

## UMovieSceneTrackRecorder::SetSectionStartTimecode

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 56 · function

```
void UMovieSceneTrackRecorder::SetSectionStartTimecode(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 56–74

```
59 Записывает в StartTimecode значение FMovieSceneTimecodeSource(InSectionStartTimecode)
63 Если (UMovieSceneSection* Section = GetMovieSceneSection())
65   Записывает в Section->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
69   Вызывает Section->ExpandToFrame(InSectionFirstFrame + FFrameNumber(1))
70   Вызывает Section->SetStartFrame(TRangeBound<FFrameNumber>::Inclusive(InSectionFirstFrame))
73 Вызывает SetSectionStartTimecodeImpl(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-909982"></a>

## UMovieSceneTrackRecorder::FinalizeTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 80 · function

```
void UMovieSceneTrackRecorder::FinalizeTrack()
```

AST · строки 80–91

```
85 Если (UMovieSceneSection* Section = GetMovieSceneSection())
87   Вызывает Section->SetIsActive(true)
90 Вызывает FinalizeTrackImpl()
```

<a id="sym-909983"></a>

## UMovieSceneTrackRecorder::CancelTrack

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 97 · function

```
void UMovieSceneTrackRecorder::CancelTrack()
```

AST · строки 97–108

```
99 Вызывает CancelTrackImpl()
101 Если (UMovieSceneSection* Section = GetMovieSceneSection())
103   Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(Section->GetOuter()))
105     Вызывает Track->RemoveSection(*Section)
```

<a id="sym-909984"></a>

## UMovieSceneTrackRecorder::RecordSample

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 115 · function

```
void UMovieSceneTrackRecorder::RecordSample(const FQualifiedFrameTime & CurrentTime)
```

Передаёт управление RecordSampleImpl с аргументами CurrentTime. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает RecordSampleImpl(CurrentTime)
```

<a id="sym-909985"></a>

## UMovieSceneTrackRecorder::StopRecording

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 125 · function

```
void UMovieSceneTrackRecorder::StopRecording()
```

Передаёт управление StopRecordingImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает StopRecordingImpl()
```

<a id="sym-909986"></a>

## UMovieSceneTrackRecorder::ShouldContinueRecording

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 133 · function

```
bool UMovieSceneTrackRecorder::ShouldContinueRecording(const FQualifiedFrameTime & FrameTime) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–136

```
135 Возвращает true
```

<a id="sym-909987"></a>

## UMovieSceneTrackRecorder::InvalidateObjectToRecord

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 138 · function

```
void UMovieSceneTrackRecorder::InvalidateObjectToRecord()
```

Выполняет присваивание ObjectToRecord из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в ObjectToRecord значение nullptr
```

<a id="sym-909988"></a>

## UMovieSceneTrackRecorder::GetSourceObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 143 · function

```
UObject * UMovieSceneTrackRecorder::GetSourceObject() const
```

Возвращает результат ObjectToRecord.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает ObjectToRecord.Get()
```

<a id="sym-909989"></a>

## UMovieSceneTrackRecorder::GetTrackRecorderSettings

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 148 · function

```
UMovieSceneTrackRecorderSettings * UMovieSceneTrackRecorder::GetTrackRecorderSettings()
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Settings.Get()
```

<a id="sym-909990"></a>

## UMovieSceneTrackRecorder::SetSavedRecordingDirectory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 158 · function

```
void UMovieSceneTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Границы Ctags · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-909991"></a>

## UMovieSceneTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 166 · function

```
bool UMovieSceneTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-909992"></a>

## UMovieSceneTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 169 · function

```
void UMovieSceneTrackRecorder::CreateTrackImpl()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-909993"></a>

## UMovieSceneTrackRecorder::SetSectionStartTimecodeImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 170 · function

```
void UMovieSceneTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-909994"></a>

## UMovieSceneTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 171 · function

```
void UMovieSceneTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-909995"></a>

## UMovieSceneTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 172 · function

```
void UMovieSceneTrackRecorder::StopRecordingImpl()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-909996"></a>

## UMovieSceneTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 173 · function

```
void UMovieSceneTrackRecorder::FinalizeTrackImpl()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-909997"></a>

## UMovieSceneTrackRecorder::CancelTrackImpl

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 174 · function

```
void UMovieSceneTrackRecorder::CancelTrackImpl()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-909998"></a>

## UMovieSceneTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneTrackRecorder.h, строка 175 · function

```
UMovieSceneSection * UMovieSceneTrackRecorder::GetMovieSceneSection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 175–175

```
175 Возвращает nullptr
```

<a id="sym-909999"></a>

## FMovieSceneVisibilityTrackRecorderFactory::~FMovieSceneVisibilityTrackRecorderFactory

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 20 · prototype

```
FMovieSceneVisibilityTrackRecorderFactory::~FMovieSceneVisibilityTrackRecorderFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-910000"></a>

## FMovieSceneVisibilityTrackRecorderFactory::CanRecordObject

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/Public/TrackRecorders/MovieSceneVisibilityTrackRecorder.h, строка 22 · prototype

```
UE_API bool FMovieSceneVisibilityTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

[Разбор связанной реализации](symbols-0910.md#sym-909793)

