# Записи 696001–697000

[По модулям](README.md) · [Предыдущий том](symbols-0696.md) · [Следующий том](symbols-0698.md)

<a id="sym-696001"></a>

## UE::MVVM::SSelectionBase::BuildHeaderRowImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 83 · prototype

```
TSharedRef<SHeaderRow> UE::MVVM::SSelectionBase::BuildHeaderRowImpl() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-696002"></a>

## UE::MVVM::SSelectionBase::UpdateSourceImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 84 · prototype

```
TArray<ItemType> UE::MVVM::SSelectionBase::UpdateSourceImpl(TSharedPtr<TTextFilter<ItemType>> TextFilter)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-696003"></a>

## UE::MVVM::SSelectionBase::FilterTextChangedImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 86 · function

```
FText UE::MVVM::SSelectionBase::FilterTextChangedImpl(const FText & InFilterText)
```

AST · строки 86–90

```
88 Вызывает SearchFilter->SetRawFilterText(InFilterText)
89 Возвращает SearchFilter->GetFilterErrorText()
```

<a id="sym-696004"></a>

## UE::MVVM::SSelectionBase::UpdateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 93 · function

```
void UE::MVVM::SSelectionBase::UpdateSource()
```

AST · строки 93–98

```
95 Записывает в FilteredSource значение UpdateSourceImpl(SearchFilter)
97 Вызывает ListView->RequestListRefresh()
```

<a id="sym-696005"></a>

## UE::MVVM::SSelectionBase::BuildListImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 100 · function

```
TSharedRef<STableViewBase> UE::MVVM::SSelectionBase::BuildListImpl()
```

AST · строки 100–110

```
102 Возвращает SAssignNew(ListView, SListView<ItemType>) .ListItemsSource(&FilteredSource) //.SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SSelectionBase::HandleGenerateWidgetForItem) .OnSelectionChanged(this, &SSelectionBase::HandleListSelectionChanged) //.OnMouseButtonDoubleClick(this, &SSceneOutliner::OnOutlinerTreeDoubleClick) //.OnContextMenuOpening(this, &SLiveLinkClientPanel::OnOpenVirtualSubjectContextMenu) .HeaderRow(BuildHeaderRowImpl())
```

<a id="sym-696006"></a>

## UE::MVVM::SSelectionBase::HandleGetFilterStrings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 112 · function

```
void UE::MVVM::SSelectionBase::HandleGetFilterStrings(ItemType Item,TArray<FString> & OutStrings)
```

Передаёт управление GatherFilterStringsImpl с аргументами Item, OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает GatherFilterStringsImpl(Item, OutStrings)
```

<a id="sym-696007"></a>

## UE::MVVM::SSelectionBase::HandleListSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 117 · function

```
void UE::MVVM::SSelectionBase::HandleListSelectionChanged(ItemType TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 117–129

```
119 Если (SelectInfo == ESelectInfo::Direct)
121   Завершает вызов без значения
124 Если (!bIsSelectionReentrant)
126   Объявляет — TGuardValue<bool> ReentrantGuard(bIsSelectionReentrant, true);
127   Вызывает OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-696008"></a>

## UE::MVVM::SSelectionBase::HandleGenerateWidgetForItem

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 131 · function

```
TSharedRef<ITableRow> UE::MVVM::SSelectionBase::HandleGenerateWidgetForItem(ItemType Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 131–135

```
133 Возвращает SNew(ItemWidgetType, OwnerTable) .Entry(Entry)
```

<a id="sym-696009"></a>

## UE::MVVM::Private::SViewModelBindingDetailItem::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 33 · function

```
UE::MVVM::Private::SViewModelBindingDetailItem::SLATE_BEGIN_ARGS(SViewModelBindingDetailItem)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-696010"></a>

## UE::MVVM::Private::SViewModelBindingDetailItem::SLATE_ARGUMENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 34 · function

```
UE::MVVM::Private::SViewModelBindingDetailItem::SLATE_ARGUMENT(SViewModelBindingDetail::FViewModelBindingId,BindingId)
```

Границы Ctags · строки 34–46

```
39 Записывает в BindingId значение Args._BindingId
41 Вызывает SMultiColumnTableRow<SViewModelBindingDetail::FViewModelBindingId>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-696011"></a>

## UE::MVVM::Private::SViewModelBindingDetailItem::GenerateWidgetForColumn

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 48 · function

```
TSharedRef<SWidget> UE::MVVM::Private::SViewModelBindingDetailItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–77

```
50 Если (BindingId.ViewModel && BindingId.ViewModel->FieldBound.IsValidIndex(BindingId.Index))
52   Объявляет — const FMVVMViewModelFieldBoundDebugEntry& Entry = BindingId.ViewModel->FieldBound[BindingId.Index];
53   Если (ColumnName == ViewColumnName::KeyObjectName)
55     Возвращает SNew(STextBlock) .Text(FText::FromName(Entry.KeyObjectName))
58   Если (ColumnName == ViewColumnName::KeyFieldId)
60     Возвращает SNew(STextBlock) .Text(FText::FromName(Entry.KeyFieldId.GetFieldName()))
63   Если (ColumnName == ViewColumnName::BindingObjectName)
65     Возвращает SNew(STextBlock) .Text(FText::FromString(Entry.BindingObjectPathName))
68   Если (ColumnName == ViewColumnName::BindingFunctionName)
70     Возвращает SNew(STextBlock) .Text(FText::FromName(Entry.BindingFunctionName))
75 Вызывает check(false)
76 Возвращает SNew(STextBlock)
```

<a id="sym-696012"></a>

## UE::MVVM::SViewModelBindingDetail::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 85 · function

```
void UE::MVVM::SViewModelBindingDetail::Construct(const FArguments & InArgs)
```

AST · строки 85–114

```
87 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(Private::ViewColumnName::KeyObjectName) .FillWidth(0.25f) .DefaultLabel(LOCTEXT("KeyObjectdColumnHeaderName", "Key Object")) + SHeaderRow::Column(Private::ViewColumnName::KeyFieldId) .FillWidth(0.25f) .DefaultLabel(LOCTEXT("FieldIdColumnHeaderName", "Field")) + SHeaderRow::Column(Private::ViewColumnName::BindingObjectName) .FillWidth(0.50f) .DefaultLabel(LOCTEXT("BindingObjectColumnHeaderName", "Delegate Object")) +SHeaderRow::Column(Private::ViewColumnName::BindingFunctionName) .FillWidth(0.50f) .DefaultLabel(LOCTEXT("BindingFunctionColumnHeaderName", "Delegate Function"));
101 Вызывает SAssignNew(ListView, SListView<FViewModelBindingId>) .ListItemsSource(&Entries) //.SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SViewModelBindingDetail::HandleGenerateWidgetForItem) .OnSelectionChanged(this, &SViewModelBindingDetail::HandleListSelectionChanged) //.OnMouseButtonDoubleClick(this, &SViewModelBindingDetail::OnOutlinerTreeDoubleClick) //.OnContextMenuOpening(this, &SViewModelBindingDetail::OnOpenVirtualSubjectContextMenu) .HeaderRow(HeaderRow)
110 Операция — ChildSlot [ ListView.ToSharedRef() ]
```

<a id="sym-696013"></a>

## UE::MVVM::SViewModelBindingDetail::SetViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 117 · function

```
void UE::MVVM::SViewModelBindingDetail::SetViewModels(TArray<TSharedPtr<FMVVMViewModelDebugEntry>> InViewModel)
```

AST · строки 117–137

```
119 Если (ViewModels != InViewModel)
121   Записывает в ViewModels значение InViewModel
122   Вызывает Entries.Reset()
124   Объявляет — FViewModelBindingId NewItem;
125   Перебор — for (TSharedPtr<FMVVMViewModelDebugEntry> Entry : ViewModels)
127     Записывает в NewItem.ViewModel значение Entry
128     Цикл — for (int32 Index = 0; Index < Entry->FieldBound.Num(); ++Index)
130       Записывает в NewItem.Index значение Index
131       Вызывает Entries.Add(NewItem)
135   Вызывает ListView->RebuildList()
```

<a id="sym-696014"></a>

## UE::MVVM::SViewModelBindingDetail::HandleGenerateWidgetForItem

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 140 · function

```
TSharedRef<ITableRow> UE::MVVM::SViewModelBindingDetail::HandleGenerateWidgetForItem(FViewModelBindingId Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 140–144

```
142 Возвращает SNew(Private::SViewModelBindingDetailItem, OwnerTable) .BindingId(Entry)
```

<a id="sym-696015"></a>

## UE::MVVM::SViewModelBindingDetail::HandleListSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.cpp, строка 147 · function

```
void UE::MVVM::SViewModelBindingDetail::HandleListSelectionChanged(FViewModelBindingId TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 147–148

```
148 Пустое тело функции.
```

<a id="sym-696016"></a>

## UE::MVVM::SViewModelBindingDetail::FViewModelBindingId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 28 · function

```
bool UE::MVVM::SViewModelBindingDetail::FViewModelBindingId::operator ==(const FViewModelBindingId & Other) const
```

AST · строки 28–31

```
30 Возвращает Index == Other.Index && ViewModel == Other.ViewModel
```

<a id="sym-696017"></a>

## UE::MVVM::SViewModelBindingDetail::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 33 · function

```
uint32 UE::MVVM::SViewModelBindingDetail::GetTypeHash(const FViewModelBindingId & Value)
```

AST · строки 33–36

```
35 Возвращает HashCombine(GetTypeHash(Value.ViewModel), GetTypeHash(Value.Index))
```

<a id="sym-696018"></a>

## UE::MVVM::SViewModelBindingDetail::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 40 · function

```
UE::MVVM::SViewModelBindingDetail::SLATE_BEGIN_ARGS(SViewModelBindingDetail)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-696019"></a>

## UE::MVVM::SViewModelBindingDetail::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 44 · prototype

```
void UE::MVVM::SViewModelBindingDetail::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0697.md#sym-696012)

<a id="sym-696020"></a>

## UE::MVVM::SViewModelBindingDetail::SetViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 46 · prototype

```
void UE::MVVM::SViewModelBindingDetail::SetViewModels(TArray<TSharedPtr<FMVVMViewModelDebugEntry>> ViewModel)
```

[Разбор связанной реализации](symbols-0697.md#sym-696013)

<a id="sym-696021"></a>

## UE::MVVM::SViewModelBindingDetail::HandleGenerateWidgetForItem

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 49 · prototype

```
TSharedRef<ITableRow> UE::MVVM::SViewModelBindingDetail::HandleGenerateWidgetForItem(FViewModelBindingId Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0697.md#sym-696014)

<a id="sym-696022"></a>

## UE::MVVM::SViewModelBindingDetail::HandleListSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 50 · prototype

```
void UE::MVVM::SViewModelBindingDetail::HandleListSelectionChanged(FViewModelBindingId TreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0697.md#sym-696015)

<a id="sym-696023"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 72 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector & Collector,TArray<UE::MVVM::SViewModelBindingDetail::FViewModelBindingId> & ItemsWithGeneratedWidgets,TSet<UE::MVVM::SViewModelBindingDetail::FViewModelBindingId> & SelectedItems,TMap<const U *,UE::MVVM::SViewModelBindingDetail::FViewModelBindingId> & WidgetToItemMap)
```

AST · строки 72–77

```
76 Пустое тело функции.
```

<a id="sym-696024"></a>

## TListTypeTraits::IsPtrValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 79 · function

```
bool TListTypeTraits::IsPtrValid(const UE::MVVM::SViewModelBindingDetail::FViewModelBindingId & InValue)
```

AST · строки 79–82

```
81 Возвращает InValue.ViewModel.IsValid() && InValue.Index != INDEX_NONE
```

<a id="sym-696025"></a>

## TListTypeTraits::ResetPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 84 · function

```
void TListTypeTraits::ResetPtr(UE::MVVM::SViewModelBindingDetail::FViewModelBindingId & InValue)
```

AST · строки 84–88

```
86 Вызывает InValue.ViewModel.Reset()
87 Записывает в InValue.Index значение INDEX_NONE
```

<a id="sym-696026"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 90 · function

```
UE::MVVM::SViewModelBindingDetail::FViewModelBindingId TListTypeTraits::MakeNullPtr()
```

Возвращает результат UE::MVVM::SViewModelBindingDetail::FViewModelBindingId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает UE::MVVM::SViewModelBindingDetail::FViewModelBindingId()
```

<a id="sym-696027"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 95 · function

```
UE::MVVM::SViewModelBindingDetail::FViewModelBindingId TListTypeTraits::NullableItemTypeConvertToItemType(const UE::MVVM::SViewModelBindingDetail::FViewModelBindingId & InValue)
```

AST · строки 95–98

```
97 Возвращает InValue
```

<a id="sym-696028"></a>

## TListTypeTraits::DebugDump

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelBindingDetail.h, строка 100 · function

```
FString TListTypeTraits::DebugDump(UE::MVVM::SViewModelBindingDetail::FViewModelBindingId InValue)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FString()
```

<a id="sym-696029"></a>

## UE::MVVM::Private::SViewModelSelectionItem::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 28 · function

```
void UE::MVVM::Private::SViewModelSelectionItem::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 28–37

```
30 Записывает в Entry значение Args._Entry
32 Вызывает SMultiColumnTableRow<TSharedPtr<FMVVMViewModelDebugEntry>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-696030"></a>

## UE::MVVM::Private::SViewModelSelectionItem::GenerateWidgetForColumn

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 39 · function

```
TSharedRef<SWidget> UE::MVVM::Private::SViewModelSelectionItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 39–54

```
41 Если (ColumnName == ViewModelColumnName::Name)
43   Возвращает SNew(STextBlock) .Text(FText::FromName(Entry->Name))
46 Если (ColumnName == ViewModelColumnName::Class)
48   Возвращает SNew(STextBlock) .Text(FText::FromString(Entry->ViewModelAsset.GetObjectPathString()))
52 Вызывает check(false)
53 Возвращает SNew(STextBlock)
```

<a id="sym-696031"></a>

## UE::MVVM::SViewModelSelection::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 59 · function

```
void UE::MVVM::SViewModelSelection::Construct(const FArguments & InArgs)
```

AST · строки 59–64

```
61 Вызывает Super::Construct(Super::FArguments() .OnSelectionChanged(InArgs._OnSelectionChanged) )
```

<a id="sym-696032"></a>

## UE::MVVM::SViewModelSelection::SetSelection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 67 · function

```
void UE::MVVM::SViewModelSelection::SetSelection(FGuid Id)
```

AST · строки 67–82

```
69 Объявляет — bool bClear = true;
70 Если (GetSnapshot())
72   Если (TSharedPtr<FMVVMViewModelDebugEntry> Found = GetSnapshot()->FindViewModel(Id))
74     Вызывает ListView->SetSelection(Found)
75     Записывает в bClear значение false
78 Если (bClear)
80   Вызывает ListView->ClearSelection()
```

<a id="sym-696033"></a>

## UE::MVVM::SViewModelSelection::UpdateSourceImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 85 · function

```
TArray<TSharedPtr<FMVVMViewModelDebugEntry>> UE::MVVM::SViewModelSelection::UpdateSourceImpl(TSharedPtr<TTextFilter<TSharedPtr<FMVVMViewModelDebugEntry>>> InTextFilter)
```

AST · строки 85–107

```
87 Объявляет — TArray<TSharedPtr<FMVVMViewModelDebugEntry>> Result;
88 Если (GetSnapshot())
90   Если (!InTextFilter->GetRawFilterText().IsEmpty())
92     Вызывает Result.Reserve(Snapshot->GetViewModels().Num())
93     Перебор — for (const TSharedPtr<FMVVMViewModelDebugEntry>& Item : GetSnapshot()->GetViewModels())
95       Если (InTextFilter->PassesFilter(Item))
97         Вызывает Result.Add(Item)
101   Иначе
103     Записывает в Result значение Snapshot->GetViewModels()
106 Возвращает Result
```

<a id="sym-696034"></a>

## UE::MVVM::SViewModelSelection::BuildHeaderRowImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 110 · function

```
TSharedRef<SHeaderRow> UE::MVVM::SViewModelSelection::BuildHeaderRowImpl() const
```

AST · строки 110–119

```
112 Возвращает SNew(SHeaderRow) + SHeaderRow::Column(Private::ViewModelColumnName::Name) .FillWidth(0.75f) .DefaultLabel(LOCTEXT("ViewmodelColumnHeaderName", "Name")) + SHeaderRow::Column(Private::ViewModelColumnName::Class) .FillWidth(0.25f) .DefaultLabel(LOCTEXT("ClassColumnHeaderName", "Class"))
```

<a id="sym-696035"></a>

## UE::MVVM::SViewModelSelection::GatherFilterStringsImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.cpp, строка 122 · function

```
void UE::MVVM::SViewModelSelection::GatherFilterStringsImpl(TSharedPtr<FMVVMViewModelDebugEntry> Item,TArray<FString> & OutStrings) const
```

AST · строки 122–126

```
124 Вызывает OutStrings.Add(Item->PathName)
125 Вызывает OutStrings.Add(Item->ViewModelAsset.GetObjectPathString())
```

<a id="sym-696036"></a>

## UE::MVVM::Private::SViewModelSelectionItem::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 18 · function

```
UE::MVVM::Private::SViewModelSelectionItem::SLATE_BEGIN_ARGS(SViewModelSelectionItem)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-696037"></a>

## UE::MVVM::Private::SViewModelSelectionItem::SLATE_ARGUMENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 19 · prototype

```
UE::MVVM::Private::SViewModelSelectionItem::SLATE_ARGUMENT(TSharedPtr<FMVVMViewModelDebugEntry>,Entry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-696038"></a>

## UE::MVVM::Private::SViewModelSelectionItem::GenerateWidgetForColumn

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::MVVM::Private::SViewModelSelectionItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696030)

<a id="sym-696039"></a>

## UE::MVVM::SViewModelSelection::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 36 · function

```
UE::MVVM::SViewModelSelection::SLATE_BEGIN_ARGS(SViewModelSelection)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-696040"></a>

## UE::MVVM::SViewModelSelection::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 41 · prototype

```
void UE::MVVM::SViewModelSelection::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0697.md#sym-696031)

<a id="sym-696041"></a>

## UE::MVVM::SViewModelSelection::SetSelection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 42 · prototype

```
void UE::MVVM::SViewModelSelection::SetSelection(FGuid)
```

[Разбор связанной реализации](symbols-0697.md#sym-696032)

<a id="sym-696042"></a>

## UE::MVVM::SViewModelSelection::GatherFilterStringsImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 45 · prototype

```
void UE::MVVM::SViewModelSelection::GatherFilterStringsImpl(TSharedPtr<FMVVMViewModelDebugEntry> Item,TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696035)

<a id="sym-696043"></a>

## UE::MVVM::SViewModelSelection::BuildHeaderRowImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 46 · prototype

```
TSharedRef<SHeaderRow> UE::MVVM::SViewModelSelection::BuildHeaderRowImpl() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696034)

<a id="sym-696044"></a>

## UE::MVVM::SViewModelSelection::UpdateSourceImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewModelSelection.h, строка 47 · prototype

```
TArray<TSharedPtr<FMVVMViewModelDebugEntry>> UE::MVVM::SViewModelSelection::UpdateSourceImpl(TSharedPtr<TTextFilter<TSharedPtr<FMVVMViewModelDebugEntry>>> TextFilter)
```

[Разбор связанной реализации](symbols-0697.md#sym-696033)

<a id="sym-696045"></a>

## UE::MVVM::Private::SViewSelectionItem::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 30 · function

```
void UE::MVVM::Private::SViewSelectionItem::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 30–39

```
32 Записывает в Entry значение Args._Entry
34 Вызывает SMultiColumnTableRow<TSharedPtr<FMVVMViewDebugEntry>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-696046"></a>

## UE::MVVM::Private::SViewSelectionItem::GenerateWidgetForColumn

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::MVVM::Private::SViewSelectionItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 41–61

```
43 Если (ColumnName == ViewColumnName::UserWidget)
45   Возвращает SNew(STextBlock) .Text(FText::FromName(Entry->UserWidgetInstanceName))
48 Если (ColumnName == ViewColumnName::LocalPlayer)
50   Возвращает SNew(STextBlock) .Text(FText::FromName(Entry->LocalPlayerName))
53 Если (ColumnName == ViewColumnName::WorldName)
55   Возвращает SNew(STextBlock) .Text(FText::FromName(Entry->WorldName))
59 Вызывает check(false)
60 Возвращает SNew(STextBlock)
```

<a id="sym-696047"></a>

## UE::MVVM::SViewSelection::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 66 · function

```
void UE::MVVM::SViewSelection::Construct(const FArguments & InArgs)
```

AST · строки 66–71

```
68 Вызывает Super::Construct(Super::FArguments() .OnSelectionChanged(InArgs._OnSelectionChanged) )
```

<a id="sym-696048"></a>

## UE::MVVM::SViewSelection::SetSelection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 74 · function

```
void UE::MVVM::SViewSelection::SetSelection(FGuid Id)
```

AST · строки 74–89

```
76 Объявляет — bool bClear = true;
77 Если (GetSnapshot())
79   Если (TSharedPtr<FMVVMViewDebugEntry> Found = GetSnapshot()->FindView(Id))
81     Вызывает ListView->SetSelection(Found)
82     Записывает в bClear значение false
85 Если (bClear)
87   Вызывает ListView->ClearSelection()
```

<a id="sym-696049"></a>

## UE::MVVM::SViewSelection::UpdateSourceImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 92 · function

```
TArray<TSharedPtr<FMVVMViewDebugEntry>> UE::MVVM::SViewSelection::UpdateSourceImpl(TSharedPtr<TTextFilter<TSharedPtr<FMVVMViewDebugEntry>>> InTextFilter)
```

AST · строки 92–114

```
94 Объявляет — TArray<TSharedPtr<FMVVMViewDebugEntry>> Result;
95 Если (GetSnapshot())
97   Если (!InTextFilter->GetRawFilterText().IsEmpty())
99     Вызывает Result.Reserve(Snapshot->GetViews().Num())
100     Перебор — for (const TSharedPtr<FMVVMViewDebugEntry>& Item : GetSnapshot()->GetViews())
102       Если (InTextFilter->PassesFilter(Item))
104         Вызывает Result.Add(Item)
108   Иначе
110     Записывает в Result значение Snapshot->GetViews()
113 Возвращает Result
```

<a id="sym-696050"></a>

## UE::MVVM::SViewSelection::BuildHeaderRowImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 117 · function

```
TSharedRef<SHeaderRow> UE::MVVM::SViewSelection::BuildHeaderRowImpl() const
```

AST · строки 117–129

```
119 Возвращает SNew(SHeaderRow) + SHeaderRow::Column(Private::ViewColumnName::UserWidget) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("UserWidgetColumnHeaderName", "User Widget")) + SHeaderRow::Column(Private::ViewColumnName::LocalPlayer) .FillWidth(0.25f) .DefaultLabel(LOCTEXT("LocalPlayerColumnHeaderName", "Player")) + SHeaderRow::Column(Private::ViewColumnName::WorldName) .FillWidth(0.25f) .DefaultLabel(LOCTEXT("WorldColumnHeaderName", "World"))
```

<a id="sym-696051"></a>

## UE::MVVM::SViewSelection::GatherFilterStringsImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.cpp, строка 132 · function

```
void UE::MVVM::SViewSelection::GatherFilterStringsImpl(TSharedPtr<FMVVMViewDebugEntry> Item,TArray<FString> & OutStrings) const
```

AST · строки 132–139

```
134 Вызывает OutStrings.Add(Item->UserWidgetInstanceName.ToString())
135 Вызывает OutStrings.Add(Item->LocalPlayerName.ToString())
137 Вызывает OutStrings.Add(Item->UserWidgetAsset.AssetClassPath.ToString())
138 Вызывает OutStrings.Add(Item->ViewClassDebugId.ToString())
```

<a id="sym-696052"></a>

## UE::MVVM::Private::SViewSelectionItem::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 17 · function

```
UE::MVVM::Private::SViewSelectionItem::SLATE_BEGIN_ARGS(SViewSelectionItem)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-696053"></a>

## UE::MVVM::Private::SViewSelectionItem::SLATE_ARGUMENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 18 · prototype

```
UE::MVVM::Private::SViewSelectionItem::SLATE_ARGUMENT(TSharedPtr<FMVVMViewDebugEntry>,Entry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-696054"></a>

## UE::MVVM::Private::SViewSelectionItem::GenerateWidgetForColumn

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::MVVM::Private::SViewSelectionItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696046)

<a id="sym-696055"></a>

## UE::MVVM::SViewSelection::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 35 · function

```
UE::MVVM::SViewSelection::SLATE_BEGIN_ARGS(SViewSelection)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-696056"></a>

## UE::MVVM::SViewSelection::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 40 · prototype

```
void UE::MVVM::SViewSelection::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0697.md#sym-696047)

<a id="sym-696057"></a>

## UE::MVVM::SViewSelection::SetSelection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 41 · prototype

```
void UE::MVVM::SViewSelection::SetSelection(FGuid Id)
```

[Разбор связанной реализации](symbols-0697.md#sym-696048)

<a id="sym-696058"></a>

## UE::MVVM::SViewSelection::GatherFilterStringsImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 44 · prototype

```
void UE::MVVM::SViewSelection::GatherFilterStringsImpl(TSharedPtr<FMVVMViewDebugEntry> Item,TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696051)

<a id="sym-696059"></a>

## UE::MVVM::SViewSelection::BuildHeaderRowImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 45 · prototype

```
TSharedRef<SHeaderRow> UE::MVVM::SViewSelection::BuildHeaderRowImpl() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696050)

<a id="sym-696060"></a>

## UE::MVVM::SViewSelection::UpdateSourceImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SViewSelection.h, строка 46 · prototype

```
TArray<TSharedPtr<FMVVMViewDebugEntry>> UE::MVVM::SViewSelection::UpdateSourceImpl(TSharedPtr<TTextFilter<TSharedPtr<FMVVMViewDebugEntry>>> TextFilter)
```

[Разбор связанной реализации](symbols-0697.md#sym-696049)

<a id="sym-696061"></a>

## UE::MVVM::FBlueprintViewDesignerExtensionFactory::CreateDesignerExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewDesignerExtension.cpp, строка 11 · function

```
TSharedRef<FDesignerExtension> UE::MVVM::FBlueprintViewDesignerExtensionFactory::CreateDesignerExtension() const
```

AST · строки 11–14

```
13 Возвращает StaticCastSharedRef<FBlueprintViewDesignerExtension>(MakeShared<FBlueprintViewDesignerExtension>())
```

<a id="sym-696062"></a>

## UE::MVVM::FBlueprintViewDesignerExtension::PreviewContentChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewDesignerExtension.cpp, строка 16 · function

```
void UE::MVVM::FBlueprintViewDesignerExtension::PreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 16–30

```
18 Объявляет — const UWidgetBlueprint* WidgetBlueprint = Blueprint.Get();
20 Если (UMVVMWidgetBlueprintExtension_View* ExtensionView = WidgetBlueprint ? UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint) : nullptr)
22   Перебор — for (UMVVMBlueprintViewExtension* BlueprintViewExtension : ExtensionView->GetAllBlueprintExtensions())
24     Если (ensure(BlueprintViewExtension))
26       Вызывает BlueprintViewExtension->OnPreviewContentChanged(NewContent)
```

<a id="sym-696063"></a>

## UE::MVVM::Private::BindingWidgetForVM_GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 35 · function

```
FText UE::MVVM::Private::BindingWidgetForVM_GetName()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FText::GetEmpty()
```

<a id="sym-696064"></a>

## UE::MVVM::Private::BindingWidgetForVM_CanBindProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 40 · function

```
bool UE::MVVM::Private::BindingWidgetForVM_CanBindProperty(const FProperty * Property,const UClass * ClassToLookFor)
```

AST · строки 40–44

```
42 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property);
43 Возвращает (ObjectProperty != nullptr && ObjectProperty->PropertyClass->IsChildOf(ClassToLookFor))
```

<a id="sym-696065"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 50 · function

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindProperty(FProperty * Property) const
```

AST · строки 50–54

```
53 Возвращает ViewModelProperty != Property && (Private::BindingWidgetForVM_CanBindProperty(Property, ClassToLookFor.Get()) || Property == GeneratePureBindingsProperty)
```

<a id="sym-696066"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 56 · function

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindFunction(UFunction * Function) const
```

AST · строки 56–59

```
58 Возвращает Private::BindingWidgetForVM_CanBindProperty(BindingHelper::GetReturnProperty(Function), ClassToLookFor.Get())
```

<a id="sym-696067"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindToClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 61 · function

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindToClass(UClass * Class) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-696068"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 66 · function

```
void UE::MVVM::FViewModelPropertyAccessEditor::AddBinding(FName,const TArray<FBindingChainElement> & BindingChain)
```

AST · строки 66–79

```
68 Объявляет — TStringBuilder<256> Path;
69 Перебор — for (const FBindingChainElement& Binding : BindingChain)
71   Если (Path.Len() != 0)
73     Операция — Path << TEXT('.')
75   Операция — Path << Binding.Field.GetFName()
78 Вызывает AssignToProperty->SetValue(Path.ToString())
```

<a id="sym-696069"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::HasValidClassToLookFor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 81 · function

```
bool UE::MVVM::FViewModelPropertyAccessEditor::HasValidClassToLookFor() const
```

AST · строки 81–84

```
83 Возвращает ClassToLookFor.Get() != nullptr
```

<a id="sym-696070"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 86 · function

```
TSharedRef<SWidget> UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget(TSharedRef<FWidgetBlueprintEditor> WidgetBlueprintEditor,FProperty * PropertyToMatch,TSharedRef<IPropertyHandle> InAssignToProperty,FName ViewModelPropertyName)
```

AST · строки 86–124

```
88 Объявляет — UClass* SkeletonClass = WidgetBlueprintEditor->GetBlueprintObj()->SkeletonGeneratedClass.Get();
89 Если (!SkeletonClass)
91   Возвращает SNullWidget::NullWidget
93 Записывает в ViewModelProperty значение SkeletonClass->FindPropertyByName(ViewModelPropertyName)
94 Записывает в AssignToProperty значение InAssignToProperty
96 Если (!IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
98   Возвращает SNullWidget::NullWidget
101 Записывает в GeneratePureBindingsProperty значение PropertyToMatch
102 Объявляет — FPropertyBindingWidgetArgs Args;
103 Записывает в Args.Property значение GeneratePureBindingsProperty
104 Записывает в Args.bAllowArrayElementBindings значение false
105 Записывает в Args.bAllowStructMemberBindings значение true
106 Записывает в Args.bAllowUObjectFunctions значение true
107 Записывает в Args.bAllowStructFunctions значение true
108 Записывает в Args.bAllowNewBindings значение true
109 Записывает в Args.bGeneratePureBindings значение true
111 Вызывает Args.CurrentBindingText.BindStatic(&Private::BindingWidgetForVM_GetName)
112 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda([this](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { return CanBindProperty(InProperty); })
116 Вызывает Args.OnCanBindFunction.BindRaw(this, &FViewModelPropertyAccessEditor::CanBindFunction)
117 Вызывает Args.OnCanBindToClass.BindRaw(this, &FViewModelPropertyAccessEditor::CanBindToClass)
118 Вызывает Args.OnAddBinding.BindRaw(this, &FViewModelPropertyAccessEditor::AddBinding)
120 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
121 Объявляет — TSharedRef<SWidget> Result = PropertyAccessEditor.MakePropertyBindingWidget(WidgetBlueprintEditor->GetBlueprintObj(), Args);
122 Вызывает Result->SetEnabled(MakeAttributeRaw(this, &FViewModelPropertyAccessEditor::HasValidClassToLookFor))
123 Возвращает Result
```

<a id="sym-696071"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget::__anon217f98990102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 113 · function

```
UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget::__anon217f98990102(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Возвращает CanBindProperty(InProperty)
```

<a id="sym-696072"></a>

## UE::MVVM::Private::GetViewModelContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 131 · function

```
FMVVMBlueprintViewModelContext * UE::MVVM::Private::GetViewModelContext(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 131–140

```
133 Вызывает ensure(CastField<FStructProperty>(PropertyHandle->GetProperty()) && CastField<FStructProperty>(PropertyHandle->GetProperty())->Struct == FMVVMBlueprintViewModelContext::StaticStruct())
134 Объявляет — void* Buffer = nullptr;
135 Если (PropertyHandle->GetValueData(Buffer) == FPropertyAccess::Success)
137   Возвращает reinterpret_cast<FMVVMBlueprintViewModelContext*>(Buffer)
139 Возвращает nullptr
```

<a id="sym-696073"></a>

## UE::MVVM::Private::FResolverClassFilter::IsClassAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 147 · function

```
bool UE::MVVM::Private::FResolverClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 147–155

```
149 Если (ViewModelClass && InClass->IsChildOf(UMVVMViewModelContextResolver::StaticClass()))
151   Возвращает InClass->GetDefaultObject<UMVVMViewModelContextResolver>()->DoesSupportViewModelClass(ViewModelClass)
154 Возвращает false
```

<a id="sym-696074"></a>

## UE::MVVM::Private::FResolverClassFilter::IsUnloadedClassAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 157 · function

```
bool UE::MVVM::Private::FResolverClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 157–169

```
159 Если (ViewModelClass && InBlueprint->IsChildOf(UMVVMViewModelContextResolver::StaticClass()))
162   Объявляет — FSoftObjectPath BlueprintPath = FSoftObjectPath(InBlueprint->GetClassPathName());
163   Если (UClass* LoadedClass = Cast<UClass>(BlueprintPath.TryLoad()))
165     Возвращает LoadedClass->GetDefaultObject<UMVVMViewModelContextResolver>()->DoesSupportViewModelClass(ViewModelClass)
168 Возвращает false
```

<a id="sym-696075"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::FBlueprintViewModelContextDetailCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 174 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::FBlueprintViewModelContextDetailCustomization(TWeakPtr<FWidgetBlueprintEditor> InEditor)
```

AST · строки 174–176

```
175 Инициализирует — : WidgetBlueprintEditor(InEditor)
176 Пустое тело функции.
```

<a id="sym-696076"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 179 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 179–480

```
181 Объявляет — uint32 NumChildren = 0;
182 Вызывает PropertyHandle->GetNumChildren(NumChildren)
184 Записывает в ContextHandle значение PropertyHandle
185 Объявляет — FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(PropertyHandle);
186 Если (ContextPtr == nullptr)
188   Завершает вызов без значения
191 Объявляет — UClass* ViewModelClass = nullptr;
192 Объявляет — FName ViewModelPropertyName = ContextPtr->GetViewModelName();
193 Объявляет — bool bCanEdit = ContextPtr->bCanEdit;
196 Если (!ContextPtr->bOverrideForceExecuteBindingsOnSetSource)
198   Записывает в ContextPtr->bForceExecuteBindingsOnSetSource значение GetDefault<UMVVMDeveloperProjectSettings>()->bForceExecuteBindingsOnSetSource
201 Записывает в NotifyFieldValueClassHandle значение PropertyHandle->GetChildHandle(TEXT("NotifyFieldValueClass"), false)
202 Записывает в PropertyPathHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, ViewModelPropertyPath), false)
203 Записывает в CreationTypeHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, CreationType), false)
204 Записывает в ViewModelNameHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, ViewModelName), false)
205 Записывает в OptionalHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bOptional), false)
206 Записывает в UseAsInterfaceHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bUseAsInterface), false)
207 Записывает в CreateSetterFunctionHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bCreateSetterFunction), false)
208 Записывает в ForceExecuteBindingsOnSetSourceHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bForceExecuteBindingsOnSetSource), false)
209 Записывает в ResolverHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, Resolver), false)
211 Если (ensure(NotifyFieldValueClassHandle))
213   Объявляет — UObject* Object = nullptr;
214   Если (NotifyFieldValueClassHandle->GetValue(Object) == FPropertyAccess::Success)
216     Записывает в ViewModelClass значение Cast<UClass>(Object)
217     Если (ViewModelClass)
219       Записывает в AllowedCreationTypes значение GetAllowedContextCreationType(ViewModelClass)
221     Записывает в PropertyAccessEditor.ClassToLookFor значение ViewModelClass
223   Вызывает NotifyFieldValueClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlueprintViewModelContextDetailCustomization::HandleClassChanged))
226 Если (ensure(CreationTypeHandle))
228   Вызывает CreationTypeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlueprintViewModelContextDetailCustomization::HandleCreationTypeChanged))
231 Если (ensure(CreateSetterFunctionHandle))
233   Вызывает CreateSetterFunctionHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlueprintViewModelContextDetailCustomization::HandleCreateSetterFunctionChanged))
236 Если (ensure(ViewModelNameHandle))
238   Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(ViewModelNameHandle.ToSharedRef());
239   Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
240   Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget)
241   Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SEditableTextBox) .Text(this, &FBlueprintViewModelContextDetailCustomization::GetViewModelNameValueAsText) .Font(CustomizationUtils.GetRegularFont()) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted(this, &FBlueprintViewModelContextDetailCustomization::HandleNameTextCommitted) .OnVerifyTextChanged(this, &FBlueprintViewModelContextDetailCustomization::HandleNameVerifyTextChanged) .SelectAllTextOnCommit(true) .IsEnabled(this, &FBlueprintViewModelContextDetailCustomization::CanRenameViewModel) ] ]
265 Если (ensure(NotifyFieldValueClassHandle))
267   Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(NotifyFieldValueClassHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { return ContextPtr->InstancedViewModel != nullptr ? EVisibility::Collapsed : EVisibility::Visible; }));
271   Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
272   Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget)
273   Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(NotifyFieldValueClassComboButton, SComboButton) .IsEnabled(bCanEdit) .OnGetMenuContent(this, &FBlueprintViewModelContextDetailCustomization::HandleClassGetMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlueprintViewModelContextDetailCustomization::GetClassName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
292 Если (ContextPtr->InstancedViewModel == nullptr)
294   Если (ensure(CreationTypeHandle))
296     Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(CreationTypeHandle.ToSharedRef()) .IsEnabled(bCanEdit);
299     Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
300     Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget)
301     Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SComboButton) .ContentPadding(FMargin(4.f, 0.f)) .OnGetMenuContent(this, &FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlueprintViewModelContextDetailCustomization::GetCreationTypeValue) .ToolTipText(this, &FBlueprintViewModelContextDetailCustomization::GetExecutionTypeValueToolTip) ] ]
320   Объявляет — TSharedPtr<IPropertyHandle> GlobalViewModelIdentifierlHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, GlobalViewModelIdentifier), false);
321   Если (ensure(GlobalViewModelIdentifierlHandle))
323     Вызывает ChildBuilder.AddProperty(GlobalViewModelIdentifierlHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }))
332   Если (ensure(PropertyPathHandle))
334     Если (TSharedPtr<FWidgetBlueprintEditor> SharedWidgetBlueprintEditor = WidgetBlueprintEditor.Pin())
336       Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(PropertyPathHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }));
344       Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
345       Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget)
346       Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ PropertyAccessEditor.MakePropertyBindingWidget(SharedWidgetBlueprintEditor.ToSharedRef(), NotifyFieldValueClassHandle->GetProperty(), PropertyPathHandle.ToSharedRef(), ViewModelPropertyName) ] ]
368   Если (ensure(ResolverHandle))
370     Объявляет — TSharedRef<Private::FResolverClassFilter> ClassFilter = MakeShared<Private::FResolverClassFilter>();
371     Записывает в ClassFilter->ViewModelClass значение ViewModelClass
372     Объявляет — TSharedRef<FPropertyRestriction> Restriction = MakeShared<FPropertyRestriction>(LOCTEXT("ResolverPropertyRestriction", "Resolver Property Restriction"));
373     Вызывает Restriction->AddClassFilter(ClassFilter)
375     Вызывает ResolverHandle->AddRestriction(Restriction)
377     Вызывает ChildBuilder.AddProperty(ResolverHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }))
386   Если (GetDefault<UMVVMDeveloperProjectSettings>()->bAllowGeneratedViewModelSetter)
388     Если (ensure(CreateSetterFunctionHandle))
390       Вызывает ChildBuilder.AddProperty(CreateSetterFunctionHandle.ToSharedRef()) .IsEnabled(MakeAttributeLambda([bCanEdit, ContextPtr]() { bool bResult = ContextPtr->CreationType != EMVVMBlueprintViewModelContextCreationType::Manual && ContextPtr->CreationType != EMVVMBlueprintViewModelContextCreationType::Context; return bResult && bCanEdit; }))
399   Объявляет — TSharedPtr<IPropertyHandle> CreateGetterFunctionHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bCreateGetterFunction), false);
400   Если (ensure(CreateGetterFunctionHandle))
402     Вызывает ChildBuilder.AddProperty(CreateGetterFunctionHandle.ToSharedRef()) .IsEnabled(bCanEdit)
406   Объявляет — TSharedPtr<IPropertyHandle> ExposeInstanceInEditorHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bExposeInstanceInEditor), false);
407   Если (ensure(ExposeInstanceInEditorHandle))
409     Вызывает ChildBuilder.AddProperty(ExposeInstanceInEditorHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }))
418   Объявляет — TSharedPtr<IPropertyHandle> GlobalViewModelCollectionUpdateHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, bGlobalViewModelCollectionUpdate), false);
419   Если (ensure(GlobalViewModelCollectionUpdateHandle))
421     Вызывает ChildBuilder.AddProperty(GlobalViewModelCollectionUpdateHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }))
430   Если (ensure(OptionalHandle))
432     Вызывает ChildBuilder.AddProperty(OptionalHandle.ToSharedRef()) .IsEnabled(MakeAttributeLambda([bCanEdit, ContextPtr]() { bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection || ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath || ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver; return bResult && bCanEdit; }))
442   Если (ensure(UseAsInterfaceHandle))
444     Вызывает ChildBuilder.AddProperty(UseAsInterfaceHandle.ToSharedRef()) .IsEnabled(TAttribute<bool>(this, &FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable)) .ToolTip(LOCTEXT("UseAsInterfaceToolTip", "True to use as interface, False to use as property.\nIt can only be enabled if there is no other interface of the same type, and if the default name for the viewmodel is available.\nIt is not possible to rename the viewmodel if the option is enabled.")) .Visibility(MakeAttributeLambda([]() { IConsoleVariable* CVarSupportUseAsInterfaceSetting = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.SupportUseAsInterfaceSetting")); ensure(CVarSupportUseAsInterfaceSetting); if (CVarSupportUseAsInterfaceSetting) { return CVarSupportUseAsInterfaceSetting->GetBool() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }))
457     Вызывает UseAsInterfaceHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlueprintViewModelContextDetailCustomization::HandleUseAsInterfaceChanged))
460   Если (ensure(ForceExecuteBindingsOnSetSourceHandle))
462     Вызывает ChildBuilder.AddProperty(ForceExecuteBindingsOnSetSourceHandle.ToSharedRef()) .IsEnabled(bCanEdit) .Visibility(MakeAttributeLambda([ContextPtr]() { bool bResult = ContextPtr->bCreateSetterFunction; return bResult ? EVisibility::Visible : EVisibility::Collapsed; }))
471 Иначе
473   Объявляет — TSharedPtr<IPropertyHandle> InstancedViewModelHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewModelContext, InstancedViewModel), false);
474   Если (ensure(InstancedViewModelHandle))
476     Вызывает ChildBuilder.AddProperty(InstancedViewModelHandle.ToSharedRef()) .IsEnabled(bCanEdit)
```

<a id="sym-696077"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 269 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990202()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [ContextPtr]
269 Возвращает ContextPtr->InstancedViewModel != nullptr ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-696078"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 326 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990302()
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [ContextPtr]
327 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection;
328 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696079"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 339 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990402()
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [ContextPtr]
340 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath;
341 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696080"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 380 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990502()
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — [ContextPtr]
381 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver;
382 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696081"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 392 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990602()
```

Лямбда AST · строки 392–395

```
391 Захват лямбды — [bCanEdit, ContextPtr]
393 Объявляет — bool bResult = ContextPtr->CreationType != EMVVMBlueprintViewModelContextCreationType::Manual && ContextPtr->CreationType != EMVVMBlueprintViewModelContextCreationType::Context;
394 Возвращает bResult && bCanEdit
```

<a id="sym-696082"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 412 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990702()
```

Лямбда AST · строки 412–415

```
411 Захват лямбды — [ContextPtr]
413 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance;
414 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696083"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 424 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990802()
```

Лямбда AST · строки 424–427

```
423 Захват лямбды — [ContextPtr]
425 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection;
426 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696084"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 434 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990902()
```

Лямбда AST · строки 434–439

```
433 Захват лямбды — [bCanEdit, ContextPtr]
435 Объявляет — bool bResult = ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection || ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath || ContextPtr->CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver;
438 Возвращает bResult && bCanEdit
```

<a id="sym-696085"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 448 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990a02()
```

Лямбда AST · строки 448–455

```
447 Захват лямбды — []
449 Объявляет — IConsoleVariable* CVarSupportUseAsInterfaceSetting = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.SupportUseAsInterfaceSetting"));
449 Вызывает ensure(CVarSupportUseAsInterfaceSetting)
450 Если (CVarSupportUseAsInterfaceSetting)
452   Возвращает CVarSupportUseAsInterfaceSetting->GetBool() ? EVisibility::Visible : EVisibility::Collapsed
454 Возвращает EVisibility::Collapsed
```

<a id="sym-696086"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 465 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren::__anon217f98990b02()
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — [ContextPtr]
466 Объявляет — bool bResult = ContextPtr->bCreateSetterFunction;
467 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696087"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 482 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassChanged()
```

AST · строки 482–495

```
484 Объявляет — UObject* Object = nullptr;
485 Вызывает AllowedCreationTypes.Reset()
486 Вызывает PropertyAccessEditor.ClassToLookFor.Reset()
487 Если (NotifyFieldValueClassHandle->GetValue(Object) == FPropertyAccess::Success)
489   Если (UClass* ViewModelClass = Cast<UClass>(Object))
491     Записывает в PropertyAccessEditor.ClassToLookFor значение ViewModelClass
492     Записывает в AllowedCreationTypes значение GetAllowedContextCreationType(ViewModelClass)
```

<a id="sym-696088"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetClassName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 497 · function

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetClassName() const
```

AST · строки 497–518

```
499 Объявляет — UObject* Object = nullptr;
500 Объявляет — FPropertyAccess::Result ValueResult = NotifyFieldValueClassHandle->GetValue(Object);
501 Если (ValueResult == FPropertyAccess::Success)
503   Объявляет — UClass* ViewModelClass = Cast<UClass>(Object);
504   Если (ViewModelClass)
506     Возвращает ViewModelClass->GetDisplayNameText()
508   Если (Object)
510     Возвращает FText::FromName(Object->GetFName())
513 Иначе
513   Если (ValueResult == FPropertyAccess::MultipleValues)
515     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
517 Возвращает LOCTEXT("None", "None")
```

<a id="sym-696089"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreationTypeChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 520 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreationTypeChanged()
```

AST · строки 520–554

```
522 Объявляет — uint8 NewValue = 0;
523 Если (CreationTypeHandle->GetValue(NewValue) == FPropertyAccess::Success)
525   Если (FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(ContextHandle.ToSharedRef()))
527     Объявляет — const EMVVMBlueprintViewModelContextCreationType CreationType = (EMVVMBlueprintViewModelContextCreationType)NewValue;
528     Объявляет — const bool bIsManual = CreationType == EMVVMBlueprintViewModelContextCreationType::Manual;
529     Объявляет — const bool bIsAlwaysOptional = CreationType == EMVVMBlueprintViewModelContextCreationType::Manual || CreationType == EMVVMBlueprintViewModelContextCreationType::Context;
530     Если (ContextPtr->bOptional != bIsAlwaysOptional)
532       Вызывает OptionalHandle->SetValue(bIsAlwaysOptional)
534     Если (ContextPtr->bCreateSetterFunction != bIsManual)
536       Вызывает CreateSetterFunctionHandle->SetValue(bIsManual)
540     Если (CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver)
542       Объявляет — UObject* ExistingResolver = nullptr;
543       Если (ResolverHandle->GetValue(ExistingResolver) == FPropertyAccess::Fail || ExistingResolver == nullptr)
545         Объявляет — TObjectPtr<UMVVMViewModelContextResolver> NewResolver = ContextPtr->CreateDefaultResolver(GetTransientPackage());
548         Объявляет — FString PropertyText = NewResolver ? NewResolver->GetPathName() : TEXT("None");
549         Вызывает ResolverHandle->SetValueFromFormattedString(PropertyText)
```

<a id="sym-696090"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreateSetterFunctionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 556 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreateSetterFunctionChanged()
```

AST · строки 556–570

```
558 Объявляет — bool bNewCreateSetterFunctionHandle = false;
559 Если (CreateSetterFunctionHandle->GetValue(bNewCreateSetterFunctionHandle) == FPropertyAccess::Success)
561   Если (FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(ContextHandle.ToSharedRef()))
563     Если (ContextPtr->bOverrideForceExecuteBindingsOnSetSource && !bNewCreateSetterFunctionHandle)
565       Записывает в ContextPtr->bOverrideForceExecuteBindingsOnSetSource значение false
566       Вызывает ForceExecuteBindingsOnSetSourceHandle->SetValue(GetDefault<UMVVMDeveloperProjectSettings>()->bForceExecuteBindingsOnSetSource)
```

<a id="sym-696091"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 572 · function

```
TSharedRef<SWidget> UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent()
```

AST · строки 572–597

```
574 Объявляет — const bool bCloseAfterSelection = true;
575 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, nullptr, true);
577 Объявляет — const UEnum* EnumCreationType = StaticEnum<EMVVMBlueprintViewModelContextCreationType>();
578 Перебор — for (EMVVMBlueprintViewModelContextCreationType Type : AllowedCreationTypes)
580   Объявляет — int32 Index = EnumCreationType->GetIndexByValue((int64)Type);
581   Вызывает MenuBuilder.AddMenuEntry( EnumCreationType->GetDisplayNameTextByIndex(Index), EnumCreationType->GetToolTipTextByIndex(Index), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, Type]() { uint8 Value = static_cast<uint8>(Type); CreationTypeHandle->SetValue(Value); }) ) )
596 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-696092"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent::__anon217f98990c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 588 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent::__anon217f98990c02()
```

Лямбда AST · строки 588–591

```
587 Захват лямбды — [this, Type]
589 Объявляет — uint8 Value = static_cast<uint8>(Type);
590 Вызывает CreationTypeHandle->SetValue(Value)
```

<a id="sym-696093"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetCreationTypeValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 599 · function

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetCreationTypeValue() const
```

AST · строки 599–607

```
601 Объявляет — uint8 Value = 0;
602 Если (CreationTypeHandle->GetValue(Value) == FPropertyAccess::Result::Success)
604   Возвращает StaticEnum<EMVVMBlueprintViewModelContextCreationType>()->GetDisplayNameTextByValue((int64)Value)
606 Возвращает FText::GetEmpty()
```

<a id="sym-696094"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetExecutionTypeValueToolTip

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 609 · function

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetExecutionTypeValueToolTip() const
```

AST · строки 609–618

```
611 Объявляет — uint8 Value = 0;
612 Если (CreationTypeHandle->GetValue(Value) == FPropertyAccess::Result::Success)
614   Объявляет — UEnum* EnumCreationType = StaticEnum<EMVVMBlueprintViewModelContextCreationType>();
615   Возвращает EnumCreationType->GetToolTipTextByIndex(EnumCreationType->GetIndexByValue((int64)Value))
617 Возвращает FText::GetEmpty()
```

<a id="sym-696095"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 620 · function

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable() const
```

AST · строки 620–659

```
622 Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor.Pin()->GetWidgetBlueprintObj();
623 Объявляет — FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(ContextHandle.ToSharedRef());
624 Если (ContextPtr == nullptr)
626   Возвращает false
628 Объявляет — const UClass* ViewModelClass = ContextPtr->GetViewModelClass();
629 Если (ViewModelClass == nullptr)
631   Возвращает false
634 Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
635 Вызывает check(EditorSubsystem)
636 Объявляет — UMVVMBlueprintView* View = EditorSubsystem->GetView(WidgetBlueprint);
637 Если (View == nullptr)
639   Возвращает false
642 Объявляет — const FGuid ViewModelContextId = ContextPtr->GetViewModelId();
643 Объявляет — const TArrayView<const FMVVMBlueprintViewModelContext> ViewModels = View->GetViewModels();
645 Объявляет — bool bHasInterfaceOfSameType = false;
646 Если (ViewModels.FindByPredicate([&ViewModelClass, &ViewModelContextId](FMVVMBlueprintViewModelContext ViewModel) { return ViewModel.GetViewModelClass() == ViewModelClass && ViewModel.bUseAsInterface && ViewModel.GetViewModelId() != ViewModelContextId; }))
648   Записывает в bHasInterfaceOfSameType значение true
651 Объявляет — bool bHasAnotherViewModelUsingTheName = false;
652 Объявляет — const FString DefaultViewModelName = UMVVMEditorSubsystem::GetDefaultViewModelName(ViewModelClass);
653 Если (ViewModels.FindByPredicate([&DefaultViewModelName, &ViewModelContextId](FMVVMBlueprintViewModelContext ViewModel) { return ViewModel.GetViewModelName() == DefaultViewModelName && ViewModel.GetViewModelId() != ViewModelContextId; }))
655   Записывает в bHasAnotherViewModelUsingTheName значение true
658 Возвращает !bHasInterfaceOfSameType && !bHasAnotherViewModelUsingTheName
```

<a id="sym-696096"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable::__anon217f98990d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 646 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable::__anon217f98990d02(FMVVMBlueprintViewModelContext ViewModel)
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [&ViewModelClass, &ViewModelContextId]
646 Возвращает ViewModel.GetViewModelClass() == ViewModelClass && ViewModel.bUseAsInterface && ViewModel.GetViewModelId() != ViewModelContextId
```

<a id="sym-696097"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable::__anon217f98990e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 653 · function

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable::__anon217f98990e02(FMVVMBlueprintViewModelContext ViewModel)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [&DefaultViewModelName, &ViewModelContextId]
653 Возвращает ViewModel.GetViewModelName() == DefaultViewModelName && ViewModel.GetViewModelId() != ViewModelContextId
```

<a id="sym-696098"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetViewModelNameValueAsText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 661 · function

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetViewModelNameValueAsText() const
```

AST · строки 661–667

```
663 Вызывает check(ViewModelNameHandle.IsValid())
664 Объявляет — FText Result;
665 Вызывает ViewModelNameHandle->GetValueAsFormattedText(Result)
666 Возвращает Result
```

<a id="sym-696099"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CanRenameViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 669 · function

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::CanRenameViewModel() const
```

AST · строки 669–677

```
671 Если (FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(ContextHandle.ToSharedRef()))
673   Возвращает ContextPtr->CanRename() && ContextPtr->GetViewModelId().IsValid()
676 Возвращает false
```

<a id="sym-696100"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassGetMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 679 · function

```
TSharedRef<SWidget> UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassGetMenuContent()
```

AST · строки 679–690

```
681 Возвращает SNew(SBox) .WidthOverride(600) .HeightOverride(500) [ SNew(SMVVMSelectViewModel, WidgetBlueprintEditor.Pin()->GetWidgetBlueprintObj()) .OnCancel(this, &FBlueprintViewModelContextDetailCustomization::HandleClassCancelMenu) .OnViewModelCommitted(this, &FBlueprintViewModelContextDetailCustomization::HandleClassCommitted) .DisallowedClassFlags(CLASS_HideDropDown | CLASS_Hidden | CLASS_Deprecated | CLASS_NotPlaceable) ]
```

<a id="sym-696101"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCancelMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 692 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCancelMenu()
```

AST · строки 692–698

```
694 Если (NotifyFieldValueClassComboButton)
696   Вызывает NotifyFieldValueClassComboButton->SetIsOpen(false, false)
```

<a id="sym-696102"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCommitted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 700 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCommitted(const UClass * SelectedClass)
```

AST · строки 700–740

```
702 Если (NotifyFieldValueClassComboButton)
704   Вызывает NotifyFieldValueClassComboButton->SetIsOpen(false, false)
706 Объявляет — bool bReparent = false;
707 Объявляет — FName ViewModelName;
709 Объявляет — UObject* Object = nullptr;
710 Объявляет — FPropertyAccess::Result ClassValueResult = NotifyFieldValueClassHandle->GetValue(Object);
711 Объявляет — UClass* PreviousClass = Cast<UClass>(Object);
712 Объявляет — FPropertyAccess::Result NameValueResult = ViewModelNameHandle->GetValue(ViewModelName);
713 Если (ClassValueResult == FPropertyAccess::Success && SelectedClass && SelectedClass != PreviousClass && NameValueResult == FPropertyAccess::Success && !ViewModelName.IsNone())
716   Объявляет — const FText Title = LOCTEXT("ReparentTitle", "Reparent Viewmodel");
717   Объявляет — const FText Message = LOCTEXT("ReparentWarning", "Reparenting the viewmodel may cause data loss. Continue reparenting?");
720   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(Message, Title, "Warning_ReparentTitle");
721   Записывает в Info.ConfirmText значение LOCTEXT("ReparentYesButton", "Reparent")
722   Записывает в Info.CancelText значение LOCTEXT("ReparentNoButton", "Cancel")
723   Записывает в Info.CheckBoxText значение FText::GetEmpty()
725   Объявляет — FSuppressableWarningDialog ReparentBlueprintDlg(Info);
726   Если (ReparentBlueprintDlg.ShowModal() == FSuppressableWarningDialog::Confirm)
728     Записывает в bReparent значение true
733 Если (bReparent)
735   Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
736   Вызывает check(EditorSubsystem)
737   Объявляет — FText ErrorMessage;
738   Вызывает EditorSubsystem->ReparentViewModel(WidgetBlueprintEditor.Pin()->GetWidgetBlueprintObj(), ViewModelName, SelectedClass, ErrorMessage)
```

<a id="sym-696103"></a>

## UE::MVVM::Private::VerifyViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 744 · function

```
bool UE::MVVM::Private::VerifyViewModelName(TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor,TSharedPtr<IPropertyHandle> ViewModelNameHandle,const FText & RenameTo,bool bCommit,FText & OutErrorMessage)
```

AST · строки 744–793

```
746 Если (!WidgetBlueprintEditor || !ViewModelNameHandle)
748   Возвращает false
751 Если (RenameTo.IsEmptyOrWhitespace())
753   Записывает в OutErrorMessage значение LOCTEXT("EmptyViewModelName", "Empty viewmodel name.")
754   Возвращает false
757 Объявляет — const FString& NewNameString = RenameTo.ToString();
758 Если (NewNameString.Len() >= NAME_SIZE)
760   Записывает в OutErrorMessage значение LOCTEXT("ViewModelNameTooLong", "Viewmodel name is too long.")
761   Возвращает false
764 Объявляет — FString GeneratedName = SlugStringForValidName(NewNameString);
765 Если (NewNameString != GeneratedName)
767   Записывает в OutErrorMessage значение LOCTEXT("ViewModelHasInvalidChar", "ViewModel name has an invalid character.")
768   Возвращает false
771 Объявляет — FName CurrentViewModelName;
772 Если (ViewModelNameHandle->GetValue(CurrentViewModelName) != FPropertyAccess::Success)
774   Записывает в OutErrorMessage значение LOCTEXT("MultipleViewModel", "Can't edit multiple viewmodel name.")
775   Возвращает false
778 Объявляет — const FName GeneratedFName(*GeneratedName);
779 Вызывает check(GeneratedFName.IsValidXName(INVALID_OBJECTNAME_CHARACTERS))
781 Если (UWidgetBlueprint* WidgetBP = WidgetBlueprintEditor->GetWidgetBlueprintObj())
783   Если (bCommit)
785     Возвращает GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()->RenameViewModel(WidgetBP, CurrentViewModelName, *NewNameString, OutErrorMessage)
787   Иначе
789     Возвращает GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()->VerifyViewModelRename(WidgetBP, CurrentViewModelName, *NewNameString, OutErrorMessage)
792 Возвращает false
```

<a id="sym-696104"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameTextCommitted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 796 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 796–803

```
798 Если (CommitInfo == ETextCommit::OnEnter)
800   Объявляет — FText OutErrorMessage;
801   Вызывает Private::VerifyViewModelName(WidgetBlueprintEditor.Pin(), ViewModelNameHandle, NewText, true, OutErrorMessage)
```

<a id="sym-696105"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameVerifyTextChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 805 · function

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameVerifyTextChanged(const FText & NewText,FText & OutError) const
```

AST · строки 805–808

```
807 Возвращает Private::VerifyViewModelName(WidgetBlueprintEditor.Pin(), ViewModelNameHandle, NewText, false, OutError)
```

<a id="sym-696106"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleUseAsInterfaceChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.cpp, строка 810 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleUseAsInterfaceChanged()
```

AST · строки 810–830

```
812 Объявляет — bool bUseAsInterfaceHandle = false;
813 Если (UseAsInterfaceHandle->GetValue(bUseAsInterfaceHandle) == FPropertyAccess::Success)
815   Если (FMVVMBlueprintViewModelContext* ContextPtr = Private::GetViewModelContext(ContextHandle.ToSharedRef()))
817     Объявляет — const FString DefaultViewModelName = UMVVMEditorSubsystem::GetDefaultViewModelName(ContextPtr->GetViewModelClass());
818     Если (ContextPtr->GetViewModelName() != DefaultViewModelName && bUseAsInterfaceHandle)
820       Объявляет — FText OutErrorMessage;
821       Объявляет — FText NewName = FText::FromString(DefaultViewModelName);
822       Если (!Private::VerifyViewModelName(WidgetBlueprintEditor.Pin(), ViewModelNameHandle, NewName, true, OutErrorMessage))
825         Вызывает UseAsInterfaceHandle->SetValue(false)
```

<a id="sym-696107"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::MVVM::FViewModelPropertyAccessEditor::MakePropertyBindingWidget(TSharedRef<FWidgetBlueprintEditor> WidgetBlueprintEditor,FProperty * PropertyToMatch,TSharedRef<IPropertyHandle> AssignToProperty,FName ViewModelPropertyName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696070)

<a id="sym-696108"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 25 · prototype

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindProperty(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696065)

<a id="sym-696109"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 26 · prototype

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindFunction(UFunction * Function) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696066)

<a id="sym-696110"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::CanBindToClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 27 · prototype

```
bool UE::MVVM::FViewModelPropertyAccessEditor::CanBindToClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696067)

<a id="sym-696111"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::HasValidClassToLookFor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 28 · prototype

```
bool UE::MVVM::FViewModelPropertyAccessEditor::HasValidClassToLookFor() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696069)

<a id="sym-696112"></a>

## UE::MVVM::FViewModelPropertyAccessEditor::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 29 · prototype

```
void UE::MVVM::FViewModelPropertyAccessEditor::AddBinding(FName,const TArray<FBindingChainElement> & BindingChain)
```

[Разбор связанной реализации](symbols-0697.md#sym-696068)

<a id="sym-696113"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::FBlueprintViewModelContextDetailCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 39 · prototype

```
UE::MVVM::FBlueprintViewModelContextDetailCustomization::FBlueprintViewModelContextDetailCustomization(TWeakPtr<FWidgetBlueprintEditor> InEditor)
```

[Разбор связанной реализации](symbols-0697.md#sym-696075)

<a id="sym-696114"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeHeader

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 42 · function

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-696115"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 43 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0697.md#sym-696076)

<a id="sym-696116"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 45 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MVVM::FBlueprintViewModelContextDetailCustomization::MakeInstance(TWeakPtr<FWidgetBlueprintEditor> InEditor)
```

AST · строки 45–48

```
47 Возвращает MakeShared<FBlueprintViewModelContextDetailCustomization>(InEditor)
```

<a id="sym-696117"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::MVVM::FBlueprintViewModelContextDetailCustomization::CreateExecutionTypeMenuContent()
```

[Разбор связанной реализации](symbols-0697.md#sym-696091)

<a id="sym-696118"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetCreationTypeValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 52 · prototype

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetCreationTypeValue() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696093)

<a id="sym-696119"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetExecutionTypeValueToolTip

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 53 · prototype

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetExecutionTypeValueToolTip() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696094)

<a id="sym-696120"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetClassName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 54 · prototype

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetClassName() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696088)

<a id="sym-696121"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 55 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696087)

<a id="sym-696122"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreationTypeChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 56 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreationTypeChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696089)

<a id="sym-696123"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreateSetterFunctionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 57 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleCreateSetterFunctionChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696090)

<a id="sym-696124"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleUseAsInterfaceChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 58 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleUseAsInterfaceChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696106)

<a id="sym-696125"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassGetMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassGetMenuContent()
```

[Разбор связанной реализации](symbols-0697.md#sym-696100)

<a id="sym-696126"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCancelMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 60 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCancelMenu()
```

[Разбор связанной реализации](symbols-0697.md#sym-696101)

<a id="sym-696127"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCommitted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 61 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleClassCommitted(const UClass * SelectedClass)
```

[Разбор связанной реализации](symbols-0697.md#sym-696102)

<a id="sym-696128"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetViewModelNameValueAsText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 62 · prototype

```
FText UE::MVVM::FBlueprintViewModelContextDetailCustomization::GetViewModelNameValueAsText() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696098)

<a id="sym-696129"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::CanRenameViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 63 · prototype

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::CanRenameViewModel() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696099)

<a id="sym-696130"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameTextCommitted

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 64 · prototype

```
void UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameTextCommitted(const FText & NewText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0697.md#sym-696104)

<a id="sym-696131"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameVerifyTextChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 65 · prototype

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::HandleNameVerifyTextChanged(const FText & Text,FText & OutError) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696105)

<a id="sym-696132"></a>

## UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMBlueprintViewModelContextCustomization.h, строка 66 · prototype

```
bool UE::MVVM::FBlueprintViewModelContextDetailCustomization::IsUseAsInterfaceAvailable() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696095)

<a id="sym-696133"></a>

## UE::MVVM::FClipboardExtension::AppendToClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 17 · function

```
void UE::MVVM::FClipboardExtension::AppendToClipboard(const UWidget * Widget,const FExportArgs & ExportArgs)
```

AST · строки 17–31

```
19 Вызывает check(ExportArgs.Out)
21 Если (UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
23   Если (UMVVMWidgetBlueprintExtension_View* MVVMExtensionViewPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
25     Перебор — for (UMVVMBlueprintViewExtension* Extension : MVVMExtensionViewPtr->GetBlueprintExtensionsForWidget(Widget->GetFName()))
27       Вызывает UExporter::ExportToOutputDevice(ExportArgs.Context, Extension, ExportArgs.Exporter, *ExportArgs.Out, ExportArgs.FileType, ExportArgs.Indent, ExportArgs.PortFlags, ExportArgs.bSelectedOnly, ExportArgs.ExportRootScope)
```

<a id="sym-696134"></a>

## UE::MVVM::FClipboardExtension::CanAppendToClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 33 · function

```
bool UE::MVVM::FClipboardExtension::CanAppendToClipboard(const UWidget * Widget) const
```

AST · строки 33–41

```
35 Если (UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
37   Объявляет — UMVVMWidgetBlueprintExtension_View* MVVMExtensionViewPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
38   Возвращает MVVMExtensionViewPtr && MVVMExtensionViewPtr->GetBlueprintExtensionsForWidget(Widget->GetFName()).Num() > 0
40 Возвращает false
```

<a id="sym-696135"></a>

## UE::MVVM::FClipboardExtension::ProcessImportedText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 43 · function

```
void UE::MVVM::FClipboardExtension::ProcessImportedText(const UWidgetBlueprint * WidgetBlueprint,const FString & TextToImport,UPackage * & TempPackage)
```

AST · строки 43–50

```
45 Вызывает Factory.NewExtensions.Empty()
46 Если (UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
48   Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
```

<a id="sym-696136"></a>

## UE::MVVM::FClipboardExtension::CanImportFromClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 52 · function

```
bool UE::MVVM::FClipboardExtension::CanImportFromClipboard(const UWidget * Widget) const
```

AST · строки 52–55

```
54 Возвращает Factory.NewExtensions.Num() > 0
```

<a id="sym-696137"></a>

## UE::MVVM::FClipboardExtension::ImportDataToWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 57 · function

```
void UE::MVVM::FClipboardExtension::ImportDataToWidget(const UWidget * Widget,FName OldWidgetName)
```

AST · строки 57–82

```
59 Если (UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
61   Если (UMVVMWidgetBlueprintExtension_View* MVVMExtensionViewPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
63     Цикл — for (int32 Index = Factory.NewExtensions.Num() - 1; Index >= 0; Index--)
65       Если (UMVVMBlueprintViewExtension* NewExtension = Factory.NewExtensions[Index].Get())
67         Если (NewExtension->WidgetRenamed(OldWidgetName, Widget->GetFName()))
69           Вызывает NewExtension->Rename(nullptr, MVVMExtensionViewPtr, NewExtension->GetFlags())
70           Вызывает MVVMExtensionViewPtr->Modify()
71           Вызывает NewExtension->Modify()
72           Объявляет — FMVVMExtensionItem CopiedExtension;
73           Записывает в CopiedExtension.ExtensionObj значение NewExtension
74           Записывает в CopiedExtension.WidgetName значение Widget->GetFName()
75           Вызывает MVVMExtensionViewPtr->BlueprintExtensions.Add(CopiedExtension)
76           Вызывает Factory.NewExtensions.RemoveAtSwap(Index)
```

<a id="sym-696138"></a>

## UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 84 · function

```
bool UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste(const UWidget * Widget) const
```

AST · строки 84–101

```
86 Объявляет — bool bCanWidgetAcceptPaste = true;
88 Если (const UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Widget))
90   Если (const UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
92     Объявляет — const TArray<UMVVMBlueprintViewExtension*> BlueprintExtensions = ExtensionView->GetBlueprintExtensionsForWidget(Widget->GetFName());
93     Записывает в bCanWidgetAcceptPaste значение !BlueprintExtensions.ContainsByPredicate([](const UMVVMBlueprintViewExtension* BlueprintExtension) -> bool { return BlueprintExtension->IsA<UMVVMBlueprintViewExtension_PanelWidget>(); })
100 Возвращает bCanWidgetAcceptPaste
```

<a id="sym-696139"></a>

## UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste::__anone1d936e70102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 94 · function

```
bool UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste::__anone1d936e70102(const UMVVMBlueprintViewExtension* BlueprintExtension)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — []
95 Возвращает BlueprintExtension->IsA<UMVVMBlueprintViewExtension_PanelWidget>()
```

<a id="sym-696140"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::FExtensionTextFactory

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 103 · function

```
UE::MVVM::FClipboardExtension::FExtensionTextFactory::FExtensionTextFactory()
```

Границы Ctags · строки 103–106

```
105 Пустое тело функции.
```

<a id="sym-696141"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::CanCreateClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 108 · function

```
bool UE::MVVM::FClipboardExtension::FExtensionTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

Границы Ctags · строки 108–111

```
110 Возвращает ObjectClass && ObjectClass->IsChildOf(UMVVMBlueprintViewExtension::StaticClass())
```

<a id="sym-696142"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::ProcessConstructedObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.cpp, строка 113 · function

```
void UE::MVVM::FClipboardExtension::FExtensionTextFactory::ProcessConstructedObject(UObject * NewObject)
```

Границы Ctags · строки 113–121

```
115 Вызывает check(NewObject)
117 Если (UMVVMBlueprintViewExtension* Extension = Cast<UMVVMBlueprintViewExtension>(NewObject))
119   Вызывает NewExtensions.Add(Extension)
```

<a id="sym-696143"></a>

## UE::MVVM::FClipboardExtension::AppendToClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 19 · prototype

```
void UE::MVVM::FClipboardExtension::AppendToClipboard(const UWidget * Widget,const FExportArgs & ExportArgs)
```

[Разбор связанной реализации](symbols-0697.md#sym-696133)

Комментарий исходника

```
~ Begin IClipboardExtension overrides
```

<a id="sym-696144"></a>

## UE::MVVM::FClipboardExtension::CanAppendToClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 20 · prototype

```
bool UE::MVVM::FClipboardExtension::CanAppendToClipboard(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696134)

<a id="sym-696145"></a>

## UE::MVVM::FClipboardExtension::ProcessImportedText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 21 · prototype

```
void UE::MVVM::FClipboardExtension::ProcessImportedText(const UWidgetBlueprint * WidgetBlueprint,const FString & TextToImport,UPackage * & TempPackage)
```

[Разбор связанной реализации](symbols-0697.md#sym-696135)

<a id="sym-696146"></a>

## UE::MVVM::FClipboardExtension::CanImportFromClipboard

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 22 · prototype

```
bool UE::MVVM::FClipboardExtension::CanImportFromClipboard(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696136)

<a id="sym-696147"></a>

## UE::MVVM::FClipboardExtension::ImportDataToWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 23 · prototype

```
void UE::MVVM::FClipboardExtension::ImportDataToWidget(const UWidget * Widget,FName OldWidgetName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696137)

<a id="sym-696148"></a>

## UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 24 · prototype

```
bool UE::MVVM::FClipboardExtension::CanWidgetAcceptPaste(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696138)

<a id="sym-696149"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::FExtensionTextFactory

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 32 · prototype

```
UE::MVVM::FClipboardExtension::FExtensionTextFactory::FExtensionTextFactory()
```

[Разбор связанной реализации](symbols-0697.md#sym-696140)

<a id="sym-696150"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::CanCreateClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 35 · prototype

```
bool UE::MVVM::FClipboardExtension::FExtensionTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696141)

Комментарий исходника

```
~ Begin FCustomizableTextObjectFactory overrides
```

<a id="sym-696151"></a>

## UE::MVVM::FClipboardExtension::FExtensionTextFactory::ProcessConstructedObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMClipboardExtension.h, строка 36 · prototype

```
void UE::MVVM::FClipboardExtension::FExtensionTextFactory::ProcessConstructedObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-0697.md#sym-696142)

<a id="sym-696152"></a>

## UE::MVVM::FConversionPathCustomization::FConversionPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 19 · function

```
UE::MVVM::FConversionPathCustomization::FConversionPathCustomization(UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 19–23

```
21 Вызывает check(InWidgetBlueprint)
22 Записывает в WidgetBlueprint значение InWidgetBlueprint
```

<a id="sym-696153"></a>

## UE::MVVM::FConversionPathCustomization::CustomizeHeader

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 25 · function

```
void UE::MVVM::FConversionPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–39

```
27 Записывает в ParentHandle значение InPropertyHandle->GetParentHandle()
28 Записывает в BindingModeHandle значение ParentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, BindingType))
29 Операция — HeaderRow .ShouldAutoExpand() .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-696154"></a>

## UE::MVVM::FConversionPathCustomization::CustomizeChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 41 · function

```
void UE::MVVM::FConversionPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 41–45

```
43 Вызывает AddRowForProperty(ChildBuilder, InPropertyHandle, true)
44 Вызывает AddRowForProperty(ChildBuilder, InPropertyHandle, false)
```

<a id="sym-696155"></a>

## UE::MVVM::FConversionPathCustomization::GetFunctionPathText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 47 · function

```
FText UE::MVVM::FConversionPathCustomization::GetFunctionPathText(UMVVMBlueprintViewConversionFunction * BlueprintViewConversionFunction) const
```

AST · строки 47–63

```
49 Объявляет — const FText& NoneText = LOCTEXT("None", "None");
50 Если (!BlueprintViewConversionFunction)
52   Возвращает NoneText
55 Если (UWidgetBlueprint* WidgetBP = WidgetBlueprint.Get())
57   Если (const UFunction* Function = BlueprintViewConversionFunction->GetConversionFunction().GetFunction(WidgetBP))
59     Возвращает FText::FromString(Function->GetPathName())
62 Возвращает NoneText
```

<a id="sym-696156"></a>

## UE::MVVM::FConversionPathCustomization::AddRowForProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 65 · function

```
void UE::MVVM::FConversionPathCustomization::AddRowForProperty(IDetailChildrenBuilder & ChildBuilder,const TSharedPtr<IPropertyHandle> & InPropertyHandle,bool bSourceToDestination)
```

AST · строки 65–137

```
67 Вызывает check(InPropertyHandle->GetProperty()->GetOwnerStruct() == FMVVMBlueprintViewBinding::StaticStruct())
69 Объявляет — TArray<FMVVMBlueprintViewBinding*> ViewBindings;
70 Объявляет — TArray<void*> RawData;
71 Вызывает ParentHandle->AccessRawData(RawData)
72 Перебор — for (void* Data : RawData)
74   Объявляет — FMVVMBlueprintViewBinding* Binding = reinterpret_cast<FMVVMBlueprintViewBinding*>(Data);
75   Если (Binding)
77     Вызывает ViewBindings.Add(Binding)
82 Если (RawData.Num() != 1)
84   Завершает вызов без значения
87 Объявляет — const FName FunctionPropertyName = bSourceToDestination ? GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewConversionPath, SourceToDestinationConversion) : GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewConversionPath, DestinationToSourceConversion);
88 Объявляет — TSharedRef<IPropertyHandle> FunctionProperty = InPropertyHandle->GetChildHandle(FunctionPropertyName).ToSharedRef();
89 Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = ViewBindings[0]->Conversion.GetConversionFunction(bSourceToDestination);
91 Операция — ChildBuilder.AddCustomRow(FText::FromName(FunctionPropertyName)) .NameContent() [ FunctionProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(this, &FConversionPathCustomization::GetFunctionPathText, ConversionFunction) ] ]
106 Объявляет — const EMVVMBindingMode BindingMode = GetBindingMode();
108 Если (ConversionFunction == nullptr || !IsForwardBinding(GetBindingMode()))
110   Завершает вызов без значения
113 Объявляет — const TArrayView<const FMVVMBlueprintPin>& Pins = ConversionFunction->GetPins();
114 Перебор — for (const FMVVMBlueprintPin& Pin : Pins)
116   Объявляет — const FText& ArgumentName = FText::FromString(Pin.GetId().ToString());
117   Операция — ChildBuilder.AddCustomRow(ArgumentName) .NameContent() [ SNew(SBox) .Padding(FMargin(16, 0, 0, 0)) [ SNew(STextBlock) .Text(ArgumentName) ] ] .ValueContent() [ SNew(UE::MVVM::SFunctionParameter, WidgetBlueprint.Get()) .BindingId(ViewBindings[0]->BindingId) .ParameterId(Pin.GetId()) .SourceToDestination(bSourceToDestination) .AllowDefault(true) .IsEnabled(false) ]
```

<a id="sym-696157"></a>

## UE::MVVM::FConversionPathCustomization::GetBindingMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.cpp, строка 139 · function

```
EMVVMBindingMode UE::MVVM::FConversionPathCustomization::GetBindingMode() const
```

AST · строки 139–147

```
141 Объявляет — uint8 EnumValue = 0;
142 Если (BindingModeHandle->GetValue(EnumValue) == FPropertyAccess::Success)
144   Возвращает static_cast<EMVVMBindingMode>(EnumValue)
146 Возвращает EMVVMBindingMode::OneWayToDestination
```

<a id="sym-696158"></a>

## UE::MVVM::FConversionPathCustomization::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MVVM::FConversionPathCustomization::MakeInstance(UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 16–19

```
18 Возвращает MakeShared<FConversionPathCustomization>(InWidgetBlueprint)
```

<a id="sym-696159"></a>

## UE::MVVM::FConversionPathCustomization::FConversionPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 20 · prototype

```
UE::MVVM::FConversionPathCustomization::FConversionPathCustomization(UWidgetBlueprint * InWidgetBlueprint)
```

[Разбор связанной реализации](symbols-0697.md#sym-696152)

<a id="sym-696160"></a>

## UE::MVVM::FConversionPathCustomization::CustomizeHeader

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 21 · prototype

```
void UE::MVVM::FConversionPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0697.md#sym-696153)

<a id="sym-696161"></a>

## UE::MVVM::FConversionPathCustomization::CustomizeChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 22 · prototype

```
void UE::MVVM::FConversionPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0697.md#sym-696154)

<a id="sym-696162"></a>

## UE::MVVM::FConversionPathCustomization::GetFunctionPathText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 25 · prototype

```
FText UE::MVVM::FConversionPathCustomization::GetFunctionPathText(UMVVMBlueprintViewConversionFunction * BlueprintViewConversionFunction) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696155)

<a id="sym-696163"></a>

## UE::MVVM::FConversionPathCustomization::AddRowForProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 26 · prototype

```
void UE::MVVM::FConversionPathCustomization::AddRowForProperty(IDetailChildrenBuilder & ChildBuilder,const TSharedPtr<IPropertyHandle> & Property,bool bSourceToDestination)
```

[Разбор связанной реализации](symbols-0697.md#sym-696156)

<a id="sym-696164"></a>

## UE::MVVM::FConversionPathCustomization::GetBindingMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMConversionPathCustomization.h, строка 27 · prototype

```
EMVVMBindingMode UE::MVVM::FConversionPathCustomization::GetBindingMode() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696157)

<a id="sym-696165"></a>

## UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMDragDropExtension.cpp, строка 14 · function

```
bool UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

AST · строки 14–34

```
16 Объявляет — bool bShouldPreventDropWidgetOnTarget = false;
18 Если (Target && Target->IsA<UPanelWidget>())
20   Если (const UWidgetBlueprint* WidgetBlueprint = FWidgetBlueprintEditorUtils::GetWidgetBlueprintFromWidget(Target))
22     Если (const UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
24       Объявляет — const TArray<UMVVMBlueprintViewExtension*> BlueprintExtensions = ExtensionView->GetBlueprintExtensionsForWidget(Target->GetFName());
25       Записывает в bShouldPreventDropWidgetOnTarget значение BlueprintExtensions.ContainsByPredicate([](const UMVVMBlueprintViewExtension* BlueprintExtension) -> bool { return BlueprintExtension->IsA<UMVVMBlueprintViewExtension_PanelWidget>(); })
33 Возвращает bShouldPreventDropWidgetOnTarget
```

<a id="sym-696166"></a>

## UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget::__anond83277ca0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMDragDropExtension.cpp, строка 26 · function

```
bool UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget::__anond83277ca0102(const UMVVMBlueprintViewExtension* BlueprintExtension)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Возвращает BlueprintExtension->IsA<UMVVMBlueprintViewExtension_PanelWidget>()
```

<a id="sym-696167"></a>

## UE::MVVM::FWidgetDragDropExtension::GetDropFailureText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMDragDropExtension.cpp, строка 36 · function

```
FText UE::MVVM::FWidgetDragDropExtension::GetDropFailureText(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

Возвращает результат NSLOCTEXT с аргументами "MVVMDragDropExtension", "UnableToAddChildWidget", "Cannot add children to a panel widget with an MVVM extension.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает NSLOCTEXT("MVVMDragDropExtension", "UnableToAddChildWidget", "Cannot add children to a panel widget with an MVVM extension.")
```

<a id="sym-696168"></a>

## UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMDragDropExtension.h, строка 12 · prototype

```
bool UE::MVVM::FWidgetDragDropExtension::ShouldPreventDropOnTarget(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696165)

Комментарий исходника

```
~ Begin IWidgetDragDropExtension overrides
```

<a id="sym-696169"></a>

## UE::MVVM::FWidgetDragDropExtension::GetDropFailureText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMDragDropExtension.h, строка 13 · prototype

```
FText UE::MVVM::FWidgetDragDropExtension::GetDropFailureText(const UWidget * Target,const TSharedPtr<FDragDropOperation> & DragDropOp) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696167)

<a id="sym-696170"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 29 · function

```
TSharedPtr<FMVVMListViewBaseExtensionCustomizationExtender> UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FMVVMListViewBaseExtensionCustomizationExtender>()
```

<a id="sym-696171"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 34 · function

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

AST · строки 34–150

```
37 Если (InWidgets.Num() == 1)
39   Если (UListViewBase* ListView = Cast<UListViewBase>(InWidgets[0]))
41     Если (GetDefault<UMVVMDeveloperProjectSettings>()->IsExtensionSupportedForListViewBaseClass(ListView->GetClass()))
43       Записывает в Widget значение ListView
44       Записывает в WidgetBlueprintEditor значение InWidgetBlueprintEditor
47       Если (GetExtensionViewForSelectedWidgetBlueprint())
49         Объявляет — IDetailCategoryBuilder& MVVMCategory = InDetailLayout.EditCategory("ListEntries");
50         Объявляет — FName NAME_ViewmodelExtension = "ViewmodelExtension";
53         Объявляет — TArray<TSharedRef<IPropertyHandle>> ListEntryProperties;
54         Вызывает MVVMCategory.GetDefaultProperties(ListEntryProperties)
55         Объявляет — TSharedRef<IPropertyHandle>* EntryClassPtr = ListEntryProperties.FindByPredicate( [](const TSharedRef<IPropertyHandle> Property) { if (Property->GetProperty()) { return Property->GetProperty()->GetName() == TEXT("EntryWidgetClass"); } return false; });
64         Вызывает check(EntryClassPtr)
65         Записывает в EntryClassHandle значение *EntryClassPtr
66         Вызывает EntryClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMVVMListViewBaseExtensionCustomizationExtender::HandleEntryClassChanged, false))
67         Записывает в bIsExtensionAdded значение GetListBaseViewExtension() != nullptr
68         Вызывает HandleEntryClassChanged(true)
71         Операция — MVVMCategory.AddCustomRow(FText::FromString(TEXT("Viewmodel"))) .RowTag(NAME_ViewmodelExtension) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("VMSupport", "Viewmodel Extension")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("VMExtensionToolTip", "Add or remove a Viewmodel Extension. This extension adds a widget to this list view for each entry that is provided to the Set List Items function via a binding.")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &FMVVMListViewBaseExtensionCustomizationExtender::ModifyExtension) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonIcon) ] + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(this, &FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonText) ] ] ] ]
113         Операция — MVVMCategory.AddCustomRow(FText::FromString(TEXT("Viewmodel"))) .RowTag(NAME_ViewmodelExtension) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMVVMListViewBaseExtensionCustomizationExtender::GetEntryViewModelVisibility))) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("EntryVM", "Entry Viewmodel")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("EntryVMToolTip", "Each entry created by this Viewmodel Extension will be bound to this Viewmodel on the entry widget")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &FMVVMListViewBaseExtensionCustomizationExtender::OnGetViewModelsMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel) .ToolTipText(this, &FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel) ] ] + SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP(this, &FMVVMListViewBaseExtensionCustomizationExtender::ClearEntryViewModel)) ] ]
```

<a id="sym-696172"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails::__anon2678b6810102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 56 · function

```
UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails::__anon2678b6810102(const TSharedRef<IPropertyHandle> Property)
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — []
57 Если (Property->GetProperty())
59   Возвращает Property->GetProperty()->GetName() == TEXT("EntryWidgetClass")
61 Возвращает false
```

<a id="sym-696173"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ModifyExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 152 · function

```
FReply UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ModifyExtension()
```

AST · строки 152–168

```
154 Если (UMVVMBlueprintViewExtension_ListViewBase* ListBaseViewExtension = GetListBaseViewExtension())
156   Если (UListViewBase* WidgetPtr = Widget.Get())
158     Вызывает GetExtensionViewForSelectedWidgetBlueprint()->RemoveBlueprintWidgetExtension(ListBaseViewExtension, WidgetPtr->GetFName())
159     Записывает в bIsExtensionAdded значение false
162 Иначе
164   Вызывает CreateListBaseViewExtensionIfNotExisting()
165   Записывает в bIsExtensionAdded значение true
167 Возвращает FReply::Handled()
```

<a id="sym-696174"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 170 · function

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting()
```

AST · строки 170–186

```
172 Если (UMVVMWidgetBlueprintExtension_View* Extension = GetExtensionViewForSelectedWidgetBlueprint())
174   Если (UListViewBase* WidgetPtr = Widget.Get())
176     Объявляет — TArray<UMVVMBlueprintViewExtension*> Extensions = Extension->GetBlueprintExtensionsForWidget(WidgetPtr->GetFName());
177     Объявляет — bool bExists = Extensions.ContainsByPredicate([](UMVVMBlueprintViewExtension* Extension) { return Cast<UMVVMBlueprintViewExtension_ListViewBase>(Extension) != nullptr; });
178     Если (!bExists)
180       Объявляет — UMVVMBlueprintViewExtension* NewExtension = Extension->CreateBlueprintWidgetExtension(UMVVMBlueprintViewExtension_ListViewBase::StaticClass(), WidgetPtr->GetFName());
181       Объявляет — UMVVMBlueprintViewExtension_ListViewBase* NewListViewExtension = CastChecked<UMVVMBlueprintViewExtension_ListViewBase>(NewExtension);
182       Записывает в NewListViewExtension->WidgetName значение WidgetPtr->GetFName()
```

<a id="sym-696175"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting::__anon2678b6810202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 177 · function

```
UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting::__anon2678b6810202(UMVVMBlueprintViewExtension* Extension)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает Cast<UMVVMBlueprintViewExtension_ListViewBase>(Extension) != nullptr
```

<a id="sym-696176"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetListBaseViewExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 188 · function

```
UMVVMBlueprintViewExtension_ListViewBase * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetListBaseViewExtension() const
```

AST · строки 188–206

```
190 Если (UMVVMWidgetBlueprintExtension_View* ViewClass = GetExtensionViewForSelectedWidgetBlueprint())
192   Если (UListViewBase* WidgetPtr = Widget.Get())
194     Перебор — for (UMVVMBlueprintViewExtension* Extension : ViewClass->GetBlueprintExtensionsForWidget(WidgetPtr->GetFName()))
196       Если (UMVVMBlueprintViewExtension_ListViewBase* ListViewBaseExtension = Cast<UMVVMBlueprintViewExtension_ListViewBase>(Extension))
198         Возвращает ListViewBaseExtension
205 Возвращает nullptr
```

<a id="sym-696177"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 208 · function

```
UMVVMWidgetBlueprintExtension_View * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint() const
```

AST · строки 208–219

```
210 Если (const TSharedPtr<FWidgetBlueprintEditor> BPEditor = WidgetBlueprintEditor.Pin())
212   Если (const UWidgetBlueprint* Blueprint = BPEditor->GetWidgetBlueprintObj())
214     Возвращает UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(Blueprint)
218 Возвращает nullptr
```

<a id="sym-696178"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ClearEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 221 · function

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ClearEntryViewModel()
```

AST · строки 221–224

```
223 Вызывает SetEntryViewModel(FGuid())
```

<a id="sym-696179"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::HandleEntryClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 226 · function

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::HandleEntryClassChanged(bool bIsInit)
```

AST · строки 226–258

```
229 Объявляет — void* EntryClassPtr = nullptr;
230 Объявляет — TSubclassOf<UUserWidget>* EntryClassValue = nullptr;
231 Объявляет — bool bEntryClassChanged = false;
233 Если (EntryClassHandle->IsValidHandle() && EntryClassHandle->GetValueData(EntryClassPtr) == FPropertyAccess::Success)
235   Записывает в EntryClassValue значение static_cast<TSubclassOf<UUserWidget>*>(EntryClassPtr)
238 Если (!EntryClassValue || !EntryClass.Get() || EntryClass.Get() != *EntryClassValue)
240   Записывает в bEntryClassChanged значение true
242 Записывает в EntryClass значение EntryClassValue ? *EntryClassValue : nullptr
245 Если (bEntryClassChanged && EntryClass)
247   Если (const UUserWidget* EntryCDO = Cast<UUserWidget>(EntryClass->GetDefaultObject(false)))
249     Записывает в EntryWidgetBlueprint значение Cast<UWidgetBlueprint>(EntryCDO->GetClass()->ClassGeneratedBy)
253   Если (!bIsInit)
255     Вызывает SetEntryViewModel(FGuid(), false)
```

<a id="sym-696180"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 260 · function

```
FText UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel() const
```

AST · строки 260–289

```
262 Если (const UListViewBase* WidgetPtr = Widget.Get())
264   Если (EntryClass)
266     Если (UMVVMBlueprintViewExtension_ListViewBase* ListBaseViewExtension = GetListBaseViewExtension())
268       Если (const UUserWidget* EntryUserWidget = Cast<UUserWidget>(EntryClass->GetDefaultObject(false)))
270         Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryUserWidget->GetClass()->ClassGeneratedBy))
272           Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryBlueprint))
274             Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
276               Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryWidgetView->FindViewModel(ListBaseViewExtension->GetEntryViewModelId()))
278                 Возвращает FText::FromName(ViewModelContext->GetViewModelName())
288 Возвращает LOCTEXT("NoViewmodel", "No Viewmodel")
```

<a id="sym-696181"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 291 · function

```
FText UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonText() const
```

AST · строки 291–294

```
293 Возвращает bIsExtensionAdded ? LOCTEXT("RemoveVMExt", "Remove Viewmodel Extension") : LOCTEXT("AddVMExt", "Add Viewmodel Extension")
```

<a id="sym-696182"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 296 · function

```
const FSlateBrush * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonIcon() const
```

AST · строки 296–299

```
298 Возвращает bIsExtensionAdded ? FAppStyle::Get().GetBrush("Icons.X") : FAppStyle::Get().GetBrush("Icons.Plus")
```

<a id="sym-696183"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetViewModelsMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 301 · function

```
TSharedRef<SWidget> UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetViewModelsMenuContent()
```

AST · строки 301–326

```
303 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
305 Если (EntryClass)
308   Если (const UWidgetBlueprint* EntryWidgetBlueprintPtr = EntryWidgetBlueprint.Get())
310     Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryWidgetBlueprintPtr))
312       Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
314         Объявляет — const TArrayView<const FMVVMBlueprintViewModelContext> ViewModels = EntryWidgetView->GetViewModels();
315         Перебор — for (const FMVVMBlueprintViewModelContext& EntryViewModel : ViewModels)
318           Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FMVVMListViewBaseExtensionCustomizationExtender::SetEntryViewModel, EntryViewModel.GetViewModelId(), true));
319           Вызывает MenuBuilder.AddMenuEntry(FText::FromName(EntryViewModel.GetViewModelName()), TAttribute<FText>(), FSlateIcon(), ItemAction)
325 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-696184"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::SetEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.cpp, строка 328 · function

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::SetEntryViewModel(FGuid InEntryViewModelId,bool bMarkModified)
```

AST · строки 328–355

```
330 Если (UMVVMWidgetBlueprintExtension_View* Extension = GetExtensionViewForSelectedWidgetBlueprint())
332   Если (const UListViewBase* WidgetPtr = Widget.Get())
334     Если (UMVVMBlueprintViewExtension_ListViewBase* ListBaseViewExtension = GetListBaseViewExtension())
336       Если (ListBaseViewExtension->EntryViewModelId != InEntryViewModelId)
338         Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetEntryViewModel", "Set Entry ViewModel"));
339         Вызывает ListBaseViewExtension->Modify()
340         Записывает в ListBaseViewExtension->EntryViewModelId значение InEntryViewModelId
341         Если (bMarkModified)
343           Если (const TSharedPtr<FWidgetBlueprintEditor> BPEditor = WidgetBlueprintEditor.Pin())
345             Если (UWidgetBlueprint* Blueprint = BPEditor->GetWidgetBlueprintObj())
347               Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-696185"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 24 · prototype

```
TSharedPtr<FMVVMListViewBaseExtensionCustomizationExtender> UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::MakeInstance()
```

[Разбор связанной реализации](symbols-0697.md#sym-696170)

<a id="sym-696186"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 25 · prototype

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

[Разбор связанной реализации](symbols-0697.md#sym-696171)

<a id="sym-696187"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::SetEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 29 · prototype

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::SetEntryViewModel(FGuid InEntryViewModelId,bool bMarkModified=true)
```

[Разбор связанной реализации](symbols-0697.md#sym-696184)

Комментарий исходника

```
Set the entry viewmodel on the MVVMViewBlueprintListViewBaseExtension for this widget.
```

<a id="sym-696188"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetViewModelsMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetViewModelsMenuContent()
```

[Разбор связанной реализации](symbols-0697.md#sym-696183)

Комментарий исходника

```
Get a list of all viewmodels in the entry class.
```

<a id="sym-696189"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 35 · prototype

```
FText UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::OnGetSelectedViewModel() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696180)

Комментарий исходника

```
Get the name of the currently-selected entry viewmodel from the extension.
```

<a id="sym-696190"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ClearEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 38 · prototype

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ClearEntryViewModel()
```

[Разбор связанной реализации](symbols-0697.md#sym-696178)

Комментарий исходника

```
Clear the entry viewmodel on the MVVMViewBlueprintListViewBaseExtension for this widget.
```

<a id="sym-696191"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::HandleEntryClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 41 · prototype

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::HandleEntryClassChanged(bool bIsInit)
```

[Разбор связанной реализации](symbols-0697.md#sym-696179)

Комментарий исходника

```
Update the cached variables when the entry class property changes.
```

<a id="sym-696192"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetEntryViewModelVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 44 · function

```
EVisibility UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetEntryViewModelVisibility() const
```

Выбирает возвращаемое выражение по условию bIsExtensionAdded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 44–47

```
46 Возвращает bIsExtensionAdded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-696193"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 50 · prototype

```
void UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::CreateListBaseViewExtensionIfNotExisting()
```

[Разбор связанной реализации](symbols-0697.md#sym-696174)

Комментарий исходника

```
Create a new MVVMViewBlueprintListViewBaseExtension for this widget in the blueprint view class.
```

<a id="sym-696194"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetListBaseViewExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 53 · prototype

```
UMVVMBlueprintViewExtension_ListViewBase * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetListBaseViewExtension() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696176)

Комментарий исходника

```
Get the MVVMViewBlueprintListViewBaseExtension for this widget in the blueprint view class.
```

<a id="sym-696195"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 56 · prototype

```
UMVVMWidgetBlueprintExtension_View * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696177)

Комментарий исходника

```
Get the MVVM blueprint view class of this widget blueprint.
```

<a id="sym-696196"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ModifyExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 59 · prototype

```
FReply UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::ModifyExtension()
```

[Разбор связанной реализации](symbols-0697.md#sym-696173)

Комментарий исходника

```
Add/Remove the MVVMViewBlueprintListViewBaseExtension for this widget on button click.
```

<a id="sym-696197"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 62 · prototype

```
const FSlateBrush * UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonIcon() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696182)

Комментарий исходника

```
Get + or X icon for the MVVM extension button.
```

<a id="sym-696198"></a>

## UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMListViewBaseExtensionCustomizationExtender.h, строка 65 · prototype

```
FText UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::GetExtensionButtonText() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696181)

Комментарий исходника

```
Get display text for the MVVM extension button.
```

<a id="sym-696199"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 31 · function

```
TSharedPtr<FMVVMPanelWidgetExtensionCustomizationExtender> UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShared<FMVVMPanelWidgetExtensionCustomizationExtender>()
```

<a id="sym-696200"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 36 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

AST · строки 36–198

```
39 Если (InWidgets.Num() == 1)
41   Если (UPanelWidget* Panel = Cast<UPanelWidget>(InWidgets[0]))
43     Если (Panel->CanHaveMultipleChildren())
45       Если (GetDefault<UMVVMDeveloperProjectSettings>()->IsExtensionSupportedForPanelClass(Panel->GetClass()))
47         Объявляет — FName NAME_ViewmodelExtension = "ViewmodelExtension";
48         Объявляет — FName NAME_ViewmodelExtensionSlot = "ViewmodelExtensionSlot";
49         Записывает в Widget значение Panel
50         Записывает в WidgetBlueprintEditor значение InWidgetBlueprintEditor
53         Если (GetExtensionViewForSelectedWidgetBlueprint())
55           Объявляет — IDetailCategoryBuilder& MVVMCategory = InDetailLayout.EditCategory("Viewmodel");
57           Записывает в bIsExtensionAdded значение GetPanelWidgetExtension() != nullptr
60           Операция — MVVMCategory.AddCustomRow(FText::FromString(TEXT("Viewmodel"))) .RowTag(NAME_ViewmodelExtension) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("VMExtension", "Viewmodel Extension")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("VMExtensionToolTip", "Add or remove a Viewmodel Extension. This extension adds a widget to this Panel Widget for each entry that is provided to the Set Items function of the Viewmodel Extension via a binding.")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &FMVVMPanelWidgetExtensionCustomizationExtender::ModifyExtension) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonIcon) ] + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(this, &FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonText) ] ] ] ]
101           Если (UMVVMBlueprintViewExtension_PanelWidget* PanelExtension = GetPanelWidgetExtension())
103             Объявляет — IDetailPropertyRow* PanelExtensionPropertyRow = MVVMCategory.AddExternalObjects({ PanelExtension});
104             Объявляет — TSharedPtr<IPropertyHandle> PanelExtensionObjectHandle = PanelExtensionPropertyRow->GetPropertyHandle();
105             Вызывает PanelExtensionPropertyRow->Visibility(EVisibility::Collapsed)
108             Записывает в EntryClassHandle значение PanelExtensionObjectHandle->GetChildHandle("EntryWidgetClass")
109             Вызывает EntryClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMVVMPanelWidgetExtensionCustomizationExtender::HandleEntryClassChanged, false))
110             Вызывает HandleEntryClassChanged(true)
111             Объявляет — IDetailPropertyRow& EntryClassRow = MVVMCategory.AddProperty(EntryClassHandle);
112             Вызывает EntryClassHandle->SetToolTipText(LOCTEXT("EntryWidgetClassToolTip", "A custom widget that will be added to this Panel Widget for each entry provided to this Viewmodel Extension."))
115             Операция — MVVMCategory.AddCustomRow(FText::FromString(TEXT("Viewmodel"))) .RowTag(NAME_ViewmodelExtension) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("EntryVM", "Entry Viewmodel")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("EntryVMToolTip", "Each entry created by this Viewmodel Extension will be bound to this Viewmodel on the entry widget")) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &FMVVMPanelWidgetExtensionCustomizationExtender::OnGetViewModelsMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel) .ToolTipText(this, &FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel) ] ] + SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP(this, &FMVVMPanelWidgetExtensionCustomizationExtender::ClearEntryViewModel)) ] ]
149             Объявляет — IDetailPropertyRow* SlotDetailRow = MVVMCategory.AddExternalObjects({ PanelExtension->SlotObj }, EPropertyLocation::Default, FAddPropertyParams() .CreateCategoryNodes(false) .AllowChildren(true) .HideRootObjectNode(false) .UniqueId(NAME_ViewmodelExtensionSlot) );
157             Объявляет — TSharedPtr<IPropertyHandle> SlotPropertyHandle = SlotDetailRow->GetPropertyHandle();
158             Вызывает SlotPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMVVMPanelWidgetExtensionCustomizationExtender::HandleSlotChildPropertyChanged))
160             Операция — SlotDetailRow->CustomWidget(true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SlotTemplate", "Slot Template")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("SlotTemplateToolTip", "Customize the slot properties used to insert widgets into this Panel Widget.")) ] .ValueContent() [ SlotPropertyHandle->CreatePropertyValueWidget() ]
174             Вызывает SlotDetailRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([SlotPropertyHandle](TSharedPtr<IPropertyHandle> Handle) { return SlotPropertyHandle->CanResetToDefault(); }), FResetToDefaultHandler::CreateLambda([SlotPropertyHandle](TSharedPtr<IPropertyHandle> Handle) { return SlotPropertyHandle->ResetToDefault(); }) ) )
188             Объявляет — TSharedPtr<IPropertyHandle> NumDesignerPreviewEntriesHandle = PanelExtensionObjectHandle->GetChildHandle("NumDesignerPreviewEntries");
189             Вызывает NumDesignerPreviewEntriesHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumDesignerPreviewEntriesChanged))
190             Вызывает MVVMCategory.AddProperty(NumDesignerPreviewEntriesHandle)
191             Вызывает NumDesignerPreviewEntriesHandle->SetToolTipText(LOCTEXT("NumDesignerPreviewEntriesToolTip", "Set the number of dummy widgets to show in the editor preview of the Panel Widget, to check your layout settings."))
```

<a id="sym-696201"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails::__anonf9e313a30102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 177 · function

```
UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails::__anonf9e313a30102(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [SlotPropertyHandle]
178 Возвращает SlotPropertyHandle->CanResetToDefault()
```

<a id="sym-696202"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails::__anonf9e313a30202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 181 · function

```
UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails::__anonf9e313a30202(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [SlotPropertyHandle]
182 Возвращает SlotPropertyHandle->ResetToDefault()
```

<a id="sym-696203"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ModifyExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 200 · function

```
FReply UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ModifyExtension()
```

AST · строки 200–267

```
202 Объявляет — UPanelWidget* WidgetPtr = Widget.Get();
204 Если (UMVVMBlueprintViewExtension_PanelWidget* PanelExtension = GetPanelWidgetExtension())
206   Если (WidgetPtr)
208     Вызывает GetExtensionViewForSelectedWidgetBlueprint()->RemoveBlueprintWidgetExtension(PanelExtension, WidgetPtr->GetFName())
209     Записывает в bIsExtensionAdded значение false
210     Вызывает WidgetPtr->ClearChildren()
213 Иначе
216   Если (WidgetPtr && WidgetPtr->GetChildrenCount() > 0)
218     Объявляет — FString ChildNames;
220     Перебор — for (UWidget* ChildWidget : WidgetPtr->GetAllChildren())
222       Если (ensure(ChildWidget))
224         Обновляет ChildNames операцией += с FString::Printf(TEXT("%s"), *ChildWidget->GetFName().ToString())
225         Обновляет ChildNames операцией += с ChildWidget == WidgetPtr->GetAllChildren().Last() ? TEXT(".") : TEXT(", ")
229     Объявляет — FFormatNamedArguments Args;
230     Вызывает Args.Add(TEXT("WidgetName"), FText::FromName(WidgetPtr->GetFName()))
231     Вызывает Args.Add(TEXT("NumChildren"), FText::AsNumber(WidgetPtr->GetChildrenCount()))
232     Вызывает Args.Add(TEXT("ChildNames"), FText::FromString(ChildNames))
233     Объявляет — const FText ConfirmDelete = FText::Format(LOCTEXT("ConfirmReplaceWidgetWithVariableInUse", "Adding a viewmodel extension to {WidgetName} will erase its {NumChildren}|plural(one=child, other=children):\n\n{ChildNames}\n\nDo you wish to continue?"), Args);
235     Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("DeletePanelWidgetChildren", "Delete children"), "DeletePanelWidgetChildren_Warning");
236     Записывает в Info.ConfirmText значение LOCTEXT("DeleteChildren_Continue", "Continue")
237     Записывает в Info.CancelText значение LOCTEXT("DeleteChildren_Cancel", "Cancel")
239     Объявляет — const FSuppressableWarningDialog DeletePanelWidgetChildren(Info);
241     Если (DeletePanelWidgetChildren.ShowModal() == FSuppressableWarningDialog::Cancel)
243       Возвращает FReply::Handled()
246     Если (const TSharedPtr<FWidgetBlueprintEditor> BPEditor = WidgetBlueprintEditor.Pin())
248       Если (UWidgetBlueprint* Blueprint = BPEditor->GetWidgetBlueprintObj())
250         Объявляет — TSet<UWidget*> ChildWidgets;
252         Перебор — for (UWidget* Child : WidgetPtr->GetAllChildren())
254           Вызывает ChildWidgets.Add(BPEditor->GetReferenceFromPreview(Child).GetTemplate())
257         Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(Blueprint, ChildWidgets, FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::WarnAndAskUser)
262   Вызывает CreatePanelWidgetViewExtensionIfNotExisting()
263   Записывает в bIsExtensionAdded значение true
266 Возвращает FReply::Handled()
```

<a id="sym-696204"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 269 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting()
```

AST · строки 269–288

```
271 Если (UMVVMWidgetBlueprintExtension_View* Extension = GetExtensionViewForSelectedWidgetBlueprint())
273   Если (UPanelWidget* WidgetPtr = Widget.Get())
275     Объявляет — TArray<UMVVMBlueprintViewExtension*> Extensions = Extension->GetBlueprintExtensionsForWidget(WidgetPtr->GetFName());
276     Объявляет — bool bExists = Extensions.ContainsByPredicate([](UMVVMBlueprintViewExtension* Extension){ return Cast<UMVVMBlueprintViewExtension_PanelWidget>(Extension) != nullptr; });
277     Если (!bExists)
279       Объявляет — UMVVMBlueprintViewExtension* NewExtension = Extension->CreateBlueprintWidgetExtension(UMVVMBlueprintViewExtension_PanelWidget::StaticClass(), WidgetPtr->GetFName());
280       Объявляет — UMVVMBlueprintViewExtension_PanelWidget* NewPanelWidgetExtension = CastChecked<UMVVMBlueprintViewExtension_PanelWidget>(NewExtension);
281       Записывает в NewPanelWidgetExtension->WidgetName значение WidgetPtr->GetFName()
283       Объявляет — UPanelSlot* SlotObj = NewObject<UPanelSlot>(NewPanelWidgetExtension, WidgetPtr->GetSlotClass(), NAME_None, RF_Transactional);
284       Записывает в NewPanelWidgetExtension->SlotObj значение SlotObj
```

<a id="sym-696205"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting::__anonf9e313a30302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 276 · function

```
UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting::__anonf9e313a30302(UMVVMBlueprintViewExtension* Extension)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — []
276 Возвращает Cast<UMVVMBlueprintViewExtension_PanelWidget>(Extension) != nullptr
```

<a id="sym-696206"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::RefreshDesignerPreviewEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 290 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::RefreshDesignerPreviewEntries(bool bFullRebuild)
```

AST · строки 290–299

```
292 Если (UPanelWidget* PanelWidget = Widget.Get())
294   Объявляет — UMVVMBlueprintViewExtension_PanelWidget* PanelWidgetExtension = GetPanelWidgetExtension();
295   Объявляет — UPanelSlot* SlotTemplate = PanelWidgetExtension ? PanelWidgetExtension->SlotObj.Get() : nullptr;
296   Объявляет — const int32 NumDesignerPreviewEntries = PanelWidgetExtension ? PanelWidgetExtension->NumDesignerPreviewEntries : 0;
297   Вызывает UMVVMBlueprintViewExtension_PanelWidget::RefreshDesignerPreviewEntries(PanelWidget, EntryClass, SlotTemplate, NumDesignerPreviewEntries, bFullRebuild)
```

<a id="sym-696207"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetPanelWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 301 · function

```
UMVVMBlueprintViewExtension_PanelWidget * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetPanelWidgetExtension() const
```

AST · строки 301–318

```
303 Если (UMVVMWidgetBlueprintExtension_View* ViewClass = GetExtensionViewForSelectedWidgetBlueprint())
305   Если (UPanelWidget* WidgetPtr = Widget.Get())
307     Перебор — for (UMVVMBlueprintViewExtension* Extension : ViewClass->GetBlueprintExtensionsForWidget(WidgetPtr->GetFName()))
309       Если (UMVVMBlueprintViewExtension_PanelWidget* PanelWidgetExtension = Cast<UMVVMBlueprintViewExtension_PanelWidget>(Extension))
311         Возвращает PanelWidgetExtension
317 Возвращает nullptr
```

<a id="sym-696208"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 320 · function

```
UMVVMWidgetBlueprintExtension_View * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint() const
```

AST · строки 320–331

```
322 Если (const TSharedPtr<FWidgetBlueprintEditor> BPEditor = WidgetBlueprintEditor.Pin())
324   Если (const UWidgetBlueprint* Blueprint = BPEditor->GetWidgetBlueprintObj())
326     Возвращает UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(Blueprint)
330 Возвращает nullptr
```

<a id="sym-696209"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ClearEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 333 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ClearEntryViewModel()
```

AST · строки 333–336

```
335 Вызывает SetEntryViewModel(FGuid())
```

<a id="sym-696210"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleEntryClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 338 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleEntryClassChanged(bool bIsInit)
```

AST · строки 338–372

```
341 Объявляет — void* EntryClassPtr = nullptr;
342 Объявляет — TSubclassOf<UUserWidget>* EntryClassValue = nullptr;
343 Объявляет — bool bEntryClassChanged = false;
345 Если (EntryClassHandle->IsValidHandle() && EntryClassHandle->GetValueData(EntryClassPtr) == FPropertyAccess::Success)
347   Записывает в EntryClassValue значение reinterpret_cast<TSubclassOf<UUserWidget>*>(EntryClassPtr)
350 Если (!EntryClassValue || !EntryClass.Get() || EntryClass.Get() != *EntryClassValue)
352   Записывает в bEntryClassChanged значение true
354 Записывает в EntryClass значение EntryClassValue ? *EntryClassValue : nullptr
357 Если (bEntryClassChanged)
359   Если (const UUserWidget* EntryCDO = EntryClass ? Cast<UUserWidget>(EntryClass->GetDefaultObject(false)) : nullptr)
361     Записывает в EntryWidgetBlueprint значение Cast<UWidgetBlueprint>(EntryCDO->GetClass()->ClassGeneratedBy)
365   Если (!bIsInit)
367     Вызывает SetEntryViewModel(FGuid(), false)
368     Объявляет — constexpr bool bFullRebuild = true;
369     Вызывает RefreshDesignerPreviewEntries(bFullRebuild)
```

<a id="sym-696211"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleSlotChildPropertyChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 374 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleSlotChildPropertyChanged()
```

AST · строки 374–378

```
376 Объявляет — constexpr bool bFullRebuild = true;
377 Вызывает RefreshDesignerPreviewEntries(bFullRebuild)
```

<a id="sym-696212"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumDesignerPreviewEntriesChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 380 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumDesignerPreviewEntriesChanged()
```

AST · строки 380–384

```
382 Объявляет — constexpr bool bFullRebuild = false;
383 Вызывает RefreshDesignerPreviewEntries(bFullRebuild)
```

<a id="sym-696213"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 386 · function

```
FText UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel() const
```

AST · строки 386–415

```
388 Если (const UPanelWidget* WidgetPtr = Widget.Get())
390   Если (EntryClass)
392     Если (UMVVMBlueprintViewExtension_PanelWidget* PanelWidgetExtension = GetPanelWidgetExtension())
394       Если (const UUserWidget* EntryUserWidget = Cast<UUserWidget>(EntryClass->GetDefaultObject(false)))
396         Если (const UWidgetBlueprint* EntryBlueprint = Cast<UWidgetBlueprint>(EntryUserWidget->GetClass()->ClassGeneratedBy))
398           Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryBlueprint))
400             Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
402               Если (const FMVVMBlueprintViewModelContext* ViewModelContext = EntryWidgetView->FindViewModel(PanelWidgetExtension->GetEntryViewModelId()))
404                 Возвращает FText::FromName(ViewModelContext->GetViewModelName())
414 Возвращает LOCTEXT("NoViewmodel", "No Viewmodel")
```

<a id="sym-696214"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 417 · function

```
FText UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonText() const
```

AST · строки 417–420

```
419 Возвращает bIsExtensionAdded ? LOCTEXT("RemoveVMExt", "Remove Viewmodel Extension") : LOCTEXT("AddVMExt", "Add Viewmodel Extension")
```

<a id="sym-696215"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 422 · function

```
const FSlateBrush * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonIcon() const
```

AST · строки 422–425

```
424 Возвращает bIsExtensionAdded ? FAppStyle::Get().GetBrush("Icons.X") : FAppStyle::Get().GetBrush("Icons.Plus")
```

<a id="sym-696216"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetViewModelsMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 427 · function

```
TSharedRef<SWidget> UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetViewModelsMenuContent()
```

AST · строки 427–452

```
429 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
431 Если (EntryClass)
434   Если (const UWidgetBlueprint* EntryWidgetBlueprintPtr = EntryWidgetBlueprint.Get())
436     Если (const UMVVMWidgetBlueprintExtension_View* EntryWidgetExtension = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(EntryWidgetBlueprintPtr))
438       Если (const UMVVMBlueprintView* EntryWidgetView = EntryWidgetExtension->GetBlueprintView())
440         Объявляет — const TArrayView<const FMVVMBlueprintViewModelContext> ViewModels = EntryWidgetView->GetViewModels();
441         Перебор — for (const FMVVMBlueprintViewModelContext& EntryViewModel : ViewModels)
444           Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FMVVMPanelWidgetExtensionCustomizationExtender::SetEntryViewModel, EntryViewModel.GetViewModelId(), true));
445           Вызывает MenuBuilder.AddMenuEntry(FText::FromName(EntryViewModel.GetViewModelName()), TAttribute<FText>(), FSlateIcon(), ItemAction)
451 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-696217"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::SetEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.cpp, строка 454 · function

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::SetEntryViewModel(FGuid InEntryViewModelId,bool bMarkModified)
```

AST · строки 454–481

```
456 Если (UMVVMWidgetBlueprintExtension_View* Extension = GetExtensionViewForSelectedWidgetBlueprint())
458   Если (const UPanelWidget* WidgetPtr = Widget.Get())
460     Если (UMVVMBlueprintViewExtension_PanelWidget* PanelWidgetExtension = GetPanelWidgetExtension())
462       Если (PanelWidgetExtension->EntryViewModelId != InEntryViewModelId)
464         Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetEntryViewModel", "Set Entry ViewModel"));
465         Вызывает PanelWidgetExtension->Modify()
466         Записывает в PanelWidgetExtension->EntryViewModelId значение InEntryViewModelId
467         Если (bMarkModified)
469           Если (const TSharedPtr<FWidgetBlueprintEditor> BPEditor = WidgetBlueprintEditor.Pin())
471             Если (UWidgetBlueprint* Blueprint = BPEditor->GetWidgetBlueprintObj())
473               Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-696218"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 24 · prototype

```
TSharedPtr<FMVVMPanelWidgetExtensionCustomizationExtender> UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::MakeInstance()
```

[Разбор связанной реализации](symbols-0697.md#sym-696199)

<a id="sym-696219"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 25 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

[Разбор связанной реализации](symbols-0697.md#sym-696200)

<a id="sym-696220"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::SetEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 29 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::SetEntryViewModel(FGuid InEntryViewModelId,bool bMarkModified=true)
```

[Разбор связанной реализации](symbols-0697.md#sym-696217)

Комментарий исходника

```
Set the entry viewmodel on the MVVMViewBlueprintPanelWidgetExtension for this widget.
```

<a id="sym-696221"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetViewModelsMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetViewModelsMenuContent()
```

[Разбор связанной реализации](symbols-0697.md#sym-696216)

Комментарий исходника

```
Get a list of all viewmodels in the entry class.
```

<a id="sym-696222"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 35 · prototype

```
FText UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::OnGetSelectedViewModel() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696213)

Комментарий исходника

```
Get the name of the currently-selected entry viewmodel from the extension.
```

<a id="sym-696223"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ClearEntryViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 38 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ClearEntryViewModel()
```

[Разбор связанной реализации](symbols-0697.md#sym-696209)

Комментарий исходника

```
Clear the entry viewmodel on the MVVMViewBlueprintPanelWidgetExtension for this widget.
```

<a id="sym-696224"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleEntryClassChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 41 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleEntryClassChanged(bool bIsInit)
```

[Разбор связанной реализации](symbols-0697.md#sym-696210)

Комментарий исходника

```
Update the cached variables when the entry class property changes.
```

<a id="sym-696225"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleSlotChildPropertyChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 44 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleSlotChildPropertyChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696211)

Комментарий исходника

```
Called when a child property on the slot property changes.
```

<a id="sym-696226"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumDesignerPreviewEntriesChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 47 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumDesignerPreviewEntriesChanged()
```

[Разбор связанной реализации](symbols-0697.md#sym-696212)

Комментарий исходника

```
Called when the "Num Designer Preview Entries" property changes.
```

<a id="sym-696227"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumGridColumns

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 50 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::HandleNumGridColumns()
```

Комментарий исходника

```
Update the cached variables when the number of grid columns changes.
```

<a id="sym-696228"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 53 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::CreatePanelWidgetViewExtensionIfNotExisting()
```

[Разбор связанной реализации](symbols-0697.md#sym-696204)

Комментарий исходника

```
Create a new MVVMViewBlueprintPanelWidgetExtension for this widget in the blueprint view class.
```

<a id="sym-696229"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::RefreshDesignerPreviewEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 56 · prototype

```
void UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::RefreshDesignerPreviewEntries(bool bFullRebuild)
```

[Разбор связанной реализации](symbols-0697.md#sym-696206)

Комментарий исходника

```
Create preview entries for the selected panel widget.
```

<a id="sym-696230"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetPanelWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 59 · prototype

```
UMVVMBlueprintViewExtension_PanelWidget * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetPanelWidgetExtension() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696207)

Комментарий исходника

```
Get the MVVMViewBlueprintPanelWidgetExtension for this widget in the blueprint view class.
```

<a id="sym-696231"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 62 · prototype

```
UMVVMWidgetBlueprintExtension_View * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionViewForSelectedWidgetBlueprint() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696208)

Комментарий исходника

```
Get the MVVM blueprint view class of this widget blueprint.
```

<a id="sym-696232"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ModifyExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 65 · prototype

```
FReply UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::ModifyExtension()
```

[Разбор связанной реализации](symbols-0697.md#sym-696203)

Комментарий исходника

```
Add/Remove the MVVMViewBlueprintPanelWidgetExtension for this widget on button click.
```

<a id="sym-696233"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 68 · prototype

```
const FSlateBrush * UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonIcon() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696215)

Комментарий исходника

```
Get + or X icon for the MVVM extension button.
```

<a id="sym-696234"></a>

## UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPanelWidgetExtensionCustomizationExtender.h, строка 71 · prototype

```
FText UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::GetExtensionButtonText() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696214)

Комментарий исходника

```
Get display text for the MVVM extension button.
```

<a id="sym-696235"></a>

## UE::MVVM::Private::CreateBindingFromProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 47 · function

```
void UE::MVVM::Private::CreateBindingFromProperty(const FCreatePropertyBindingParams & Params,FMVVMLinkedPinValue LinkedValue,const FMVVMFieldConversion & Conversion)
```

AST · строки 47–109

```
49 Объявляет — UWidgetBlueprint* WidgetBlueprint = const_cast<UWidgetBlueprint*>(Params.WidgetBlueprint.Get());
50 Объявляет — UMVVMBlueprintView* MVVMBlueprintView = Params.MVVMBlueprintView.Get();
51 Объявляет — UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
52 Объявляет — UWidget* Widget = Params.Widget.Get();
53 Если (WidgetBlueprint == nullptr || MVVMBlueprintView == nullptr || Widget == nullptr || Subsystem == nullptr)
55   Завершает вызов без значения
60 Объявляет — FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView->FindBinding(Widget, Params.PropertyHandle.Get()->GetProperty());
61 Если (Binding == nullptr)
63   Записывает в Binding значение &MVVMBlueprintView->AddDefaultBinding()
66 Если (LinkedValue.IsValid() && LinkedValue.IsPropertyPath())
68   Объявляет — const FMVVMBlueprintPropertyPath& SourcePath = LinkedValue.GetPropertyPath();
69   Записывает в Binding->SourcePath значение SourcePath
72   Объявляет — FCachedPropertyPath CachedPropertyPath(Params.PropertyHandle->GeneratePathToProperty());
73   Вызывает CachedPropertyPath.Resolve(Widget)
76   Объявляет — FMVVMBlueprintPropertyPath DestinationPropertyPath;
77   Вызывает DestinationPropertyPath.ResetPropertyPath()
79   Цикл — for (int32 SegNum = 0; SegNum < CachedPropertyPath.GetNumSegments(); SegNum++)
81     Объявляет — FFieldVariant Field = CachedPropertyPath.GetSegment(SegNum).GetField();
82     Вызывает DestinationPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Field))
85   Если (Widget->GetFName() == WidgetBlueprint->GetFName())
87     Вызывает DestinationPropertyPath.SetSelfContext()
89   Иначе
91     Вызывает DestinationPropertyPath.SetWidgetName(Widget->GetFName())
93   Записывает в Binding->DestinationPath значение DestinationPropertyPath
94   Записывает в Binding->BindingType значение EMVVMBindingMode::OneWayToDestination
96   Если (Conversion.IsValid())
98     Вызывает Subsystem->SetSourceToDestinationConversionFunction(WidgetBlueprint, *Binding, Conversion.ToBlueprintFunctionReference(WidgetBlueprint))
99     Вызывает Subsystem->SetPathForConversionFunctionArgument(WidgetBlueprint, *Binding, Conversion.ParameterId, SourcePath, true)
102 Иначе
104   Вызывает MVVMBlueprintView->RemoveBinding(Binding)
108 Вызывает MVVMBlueprintView->OnBindingsUpdated.Broadcast()
```

<a id="sym-696236"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 112 · function

```
void UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu(FMenuBuilder & MenuBuilder,TSharedRef<FMVVMPropertyBindingExtension> MVVMPropertyBindingExtension,const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> WidgetPropertyHandle)
```

AST · строки 112–315

```
114 Объявляет — const UUMGEditorProjectSettings* UMGEditorProjectSettings = GetMutableDefault<UUMGEditorProjectSettings>();
115 Если (UMGEditorProjectSettings->bUseNewBindingFromDetailsView)
117   Завершает вызов без значения
120 Объявляет — UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
121 Если (MVVMExtensionPtr == nullptr)
123   Завершает вызов без значения
125 Объявляет — UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
126 Если (MVVMBlueprintView == nullptr)
128   Завершает вызов без значения
131 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
133 Объявляет — auto CreatePropertyWidget = [Schema, WidgetPropertyHandle, WidgetBlueprint, Widget, MVVMPropertyBindingExtension](const FProperty* Property, FGuid OwningViewModelId ,bool bRequiresConversion) -> TSharedRef<SWidget> { FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(Property, PinType); const FSlateBrush* SlateBrush = FBlueprintEditorUtils::GetIconFromPin(PinType, true); TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .ToolTipText(Property->GetDisplayNameText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Check")) .Visibility(MVVMPropertyBindingExtension, &UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility, WidgetBlueprint, Widget, Property, OwningViewModelId, WidgetPropertyHandle) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(SlateBrush) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 5.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Property->GetDisplayNameText()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]; if (bRequiresConversion) { HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.CreateEventBinding")) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGreen)) ]; } return HorizontalBox; };
185 Объявляет — auto CreateBinding = [WidgetBlueprint, MVVMBlueprintView](UWidget* Widget, TSharedPtr<IPropertyHandle> WidgetPropertyHandle, FGuid ViewModelId, const FProperty* ViewModelProperty) { FMVVMBlueprintViewBinding& NewBinding = MVVMBlueprintView->AddDefaultBinding(); NewBinding.SourcePath.SetViewModelId(ViewModelId); NewBinding.SourcePath.SetPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(ViewModelProperty)); // Generate the destination path from the widget property that we are dropping on. FCachedPropertyPath CachedPropertyPath(WidgetPropertyHandle->GeneratePathToProperty()); CachedPropertyPath.Resolve(Widget); // Set the destination path. FMVVMBlueprintPropertyPath DestinationPropertyPath; DestinationPropertyPath.ResetPropertyPath(); for (int32 SegNum = 0; SegNum < CachedPropertyPath.GetNumSegments(); SegNum++) { FFieldVariant Field = CachedPropertyPath.GetSegment(SegNum).GetField(); DestinationPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Field)); } if (Widget->GetFName() == WidgetBlueprint->GetFName()) { DestinationPropertyPath.SetSelfContext(); } else { DestinationPropertyPath.SetWidgetName(Widget->GetFName()); } NewBinding.DestinationPath = DestinationPropertyPath; NewBinding.BindingType = EMVVMBindingMode::OneWayToDestination; MVVMBlueprintView->OnBindingsUpdated.Broadcast(); };
221 Объявляет — bool bHasValidViewModel = false;
223 Перебор — for (const FMVVMBlueprintViewModelContext& ViewModel : MVVMBlueprintView->GetViewModels())
225   Если (ViewModel.GetViewModelClass() == nullptr)
228     Переходит к следующей итерации — continue;
231   Если (!bHasValidViewModel)
233     Вызывает MenuBuilder.BeginSection("ViewModels", LOCTEXT("ViewModels", "View Models"))
234     Записывает в bHasValidViewModel значение true
236   Вызывает MenuBuilder.AddSubMenu(ViewModel.GetDisplayName(), ViewModel.GetDisplayName(), FNewMenuDelegate::CreateLambda([ViewModel, Widget, WidgetPropertyHandle, Schema, CreatePropertyWidget, CreateBinding](FMenuBuilder& MenuBuilder) { const UClass* ViewModelClass = ViewModel.GetViewModelClass(); const FProperty* Property = WidgetPropertyHandle->GetProperty(); auto IsPropertyVisible = [](const FProperty* VMProperty) -> bool { static FName NAME_BlueprintPrivate = "BlueprintPrivate"; if (VMProperty->HasMetaData(NAME_BlueprintPrivate)) { return false; } static FName NAME_BlueprintProtected = "BlueprintProtected"; if (VMProperty->HasMetaData(NAME_BlueprintProtected)) { return false; } if (!VMProperty->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable)) { return false; } return true; }; MenuBuilder.BeginSection("ValidDataTypes", LOCTEXT("ValidDataTypes", "Valid Data Types")); for (TFieldIterator<FProperty> It(ViewModelClass); It; ++It) { const FProperty* VMProperty = *It; if (!IsPropertyVisible(VMProperty)) { continue; } if (VMProperty->GetClass() != Property->GetClass()) { continue; } FUIAction UIAction; UIAction.ExecuteAction = FExecuteAction::CreateLambda(CreateBinding, Widget, WidgetPropertyHandle, ViewModel.GetViewModelId(), VMProperty); MenuBuilder.AddMenuEntry( UIAction, CreatePropertyWidget(VMProperty, ViewModel.GetViewModelId(), false) ); } MenuBuilder.EndSection(); MenuBuilder.BeginSection("InvalidDataTypes", LOCTEXT("InvalidDataTypes", "Invalid Data Types")); for (TFieldIterator<FProperty> It(ViewModelClass); It; ++It) { const FProperty* VMProperty = *It; if (!IsPropertyVisible(VMProperty)) { continue; } if (VMProperty->GetClass() == Property->GetClass()) { continue; } FUIAction UIAction; UIAction.ExecuteAction = FExecuteAction::CreateLambda(CreateBinding, Widget, WidgetPropertyHandle, ViewModel.GetViewModelId(), VMProperty); MenuBuilder.AddMenuEntry( UIAction, CreatePropertyWidget(VMProperty, ViewModel.GetViewModelId(), true) ); } }))
311 Если (bHasValidViewModel)
313   Вызывает MenuBuilder.EndSection()
```

<a id="sym-696237"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 135 · function

```
TSharedRef<SWidget> UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970102(const FProperty* Property, FGuid OwningViewModelId ,bool bRequiresConversion)
```

Лямбда AST · строки 135–183

```
133 Захват лямбды — [Schema, WidgetPropertyHandle, WidgetBlueprint, Widget, MVVMPropertyBindingExtension]
136 Объявляет — FEdGraphPinType PinType;
137 Вызывает Schema->ConvertPropertyToPinType(Property, PinType)
138 Объявляет — const FSlateBrush* SlateBrush = FBlueprintEditorUtils::GetIconFromPin(PinType, true);
140 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .ToolTipText(Property->GetDisplayNameText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Check")) .Visibility(MVVMPropertyBindingExtension, &UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility, WidgetBlueprint, Widget, Property, OwningViewModelId, WidgetPropertyHandle) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(SlateBrush) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 5.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Property->GetDisplayNameText()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ];
170 Если (bRequiresConversion)
172   Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.CreateEventBinding")) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGreen)) ]
182 Возвращает HorizontalBox
```

<a id="sym-696238"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 186 · function

```
UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970202(UWidget* Widget, TSharedPtr<IPropertyHandle> WidgetPropertyHandle, FGuid ViewModelId, const FProperty* ViewModelProperty)
```

Лямбда AST · строки 186–219

```
185 Захват лямбды — [WidgetBlueprint, MVVMBlueprintView]
187 Объявляет — FMVVMBlueprintViewBinding& NewBinding = MVVMBlueprintView->AddDefaultBinding();
189 Вызывает NewBinding.SourcePath.SetViewModelId(ViewModelId)
190 Вызывает NewBinding.SourcePath.SetPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(ViewModelProperty))
193 Объявляет — FCachedPropertyPath CachedPropertyPath(WidgetPropertyHandle->GeneratePathToProperty());
194 Вызывает CachedPropertyPath.Resolve(Widget)
197 Объявляет — FMVVMBlueprintPropertyPath DestinationPropertyPath;
198 Вызывает DestinationPropertyPath.ResetPropertyPath()
200 Цикл — for (int32 SegNum = 0; SegNum < CachedPropertyPath.GetNumSegments(); SegNum++)
202   Объявляет — FFieldVariant Field = CachedPropertyPath.GetSegment(SegNum).GetField();
203   Вызывает DestinationPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Field))
206 Если (Widget->GetFName() == WidgetBlueprint->GetFName())
208   Вызывает DestinationPropertyPath.SetSelfContext()
210 Иначе
212   Вызывает DestinationPropertyPath.SetWidgetName(Widget->GetFName())
214 Записывает в NewBinding.DestinationPath значение DestinationPropertyPath
216 Записывает в NewBinding.BindingType значение EMVVMBindingMode::OneWayToDestination
218 Вызывает MVVMBlueprintView->OnBindingsUpdated.Broadcast()
```

<a id="sym-696239"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 238 · function

```
UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 238–308

```
237 Захват лямбды — [ViewModel, Widget, WidgetPropertyHandle, Schema, CreatePropertyWidget, CreateBinding]
239 Объявляет — const UClass* ViewModelClass = ViewModel.GetViewModelClass();
240 Объявляет — const FProperty* Property = WidgetPropertyHandle->GetProperty();
241 Объявляет — auto IsPropertyVisible = [](const FProperty* VMProperty) -> bool { static FName NAME_BlueprintPrivate = "BlueprintPrivate"; if (VMProperty->HasMetaData(NAME_BlueprintPrivate)) { return false; } static FName NAME_BlueprintProtected = "BlueprintProtected"; if (VMProperty->HasMetaData(NAME_BlueprintProtected)) { return false; } if (!VMProperty->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable)) { return false; } return true; };
261 Вызывает MenuBuilder.BeginSection("ValidDataTypes", LOCTEXT("ValidDataTypes", "Valid Data Types"))
263 Цикл — for (TFieldIterator<FProperty> It(ViewModelClass); It; ++It)
265   Объявляет — const FProperty* VMProperty = *It;
266   Если (!IsPropertyVisible(VMProperty))
268     Переходит к следующей итерации — continue;
271   Если (VMProperty->GetClass() != Property->GetClass())
273     Переходит к следующей итерации — continue;
276   Объявляет — FUIAction UIAction;
277   Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateLambda(CreateBinding, Widget, WidgetPropertyHandle, ViewModel.GetViewModelId(), VMProperty)
278   Вызывает MenuBuilder.AddMenuEntry( UIAction, CreatePropertyWidget(VMProperty, ViewModel.GetViewModelId(), false) )
284 Вызывает MenuBuilder.EndSection()
286 Вызывает MenuBuilder.BeginSection("InvalidDataTypes", LOCTEXT("InvalidDataTypes", "Invalid Data Types"))
288 Цикл — for (TFieldIterator<FProperty> It(ViewModelClass); It; ++It)
290   Объявляет — const FProperty* VMProperty = *It;
291   Если (!IsPropertyVisible(VMProperty))
293     Переходит к следующей итерации — continue;
296   Если (VMProperty->GetClass() == Property->GetClass())
298     Переходит к следующей итерации — continue;
301   Объявляет — FUIAction UIAction;
302   Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateLambda(CreateBinding, Widget, WidgetPropertyHandle, ViewModel.GetViewModelId(), VMProperty)
303   Вызывает MenuBuilder.AddMenuEntry( UIAction, CreatePropertyWidget(VMProperty, ViewModel.GetViewModelId(), true) )
```

<a id="sym-696240"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970302::__anon04daac970402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 242 · function

```
bool UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu::__anon04daac970302::__anon04daac970402(const FProperty* VMProperty)
```

Лямбда AST · строки 242–259

```
241 Захват лямбды — []
243 Объявляет — static FName NAME_BlueprintPrivate = "BlueprintPrivate";
244 Если (VMProperty->HasMetaData(NAME_BlueprintPrivate))
246   Возвращает false
248 Объявляет — static FName NAME_BlueprintProtected = "BlueprintProtected";
249 Если (VMProperty->HasMetaData(NAME_BlueprintProtected))
251   Возвращает false
253 Если (!VMProperty->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable))
255   Возвращает false
258 Возвращает true
```

<a id="sym-696241"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 317 · function

```
EVisibility UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FProperty * Property,FGuid OwningViewModelId,TSharedPtr<IPropertyHandle> WidgetPropertyHandle) const
```

AST · строки 317–341

```
319 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
320 Если (MVVMExtensionPtr == nullptr)
322   Возвращает EVisibility::Hidden
325 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
326 Объявляет — const FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView ? MVVMBlueprintView->FindBinding(Widget, WidgetPropertyHandle->GetProperty()) : nullptr;
327 Если (Binding == nullptr)
329   Возвращает EVisibility::Hidden
332 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = Binding->SourcePath.GetFields(WidgetBlueprint->GeneratedClass);
336 Если (Fields.Num() > 0 && Fields[0].IsProperty() && Property == Fields[0].GetProperty() && Binding->SourcePath.GetViewModelId() == OwningViewModelId)
338   Возвращает EVisibility::Visible
340 Возвращает EVisibility::Hidden
```

<a id="sym-696242"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 343 · function

```
TOptional<FName> UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 343–387

```
345 Если (!PropertyHandle.IsValid())
347   Возвращает TOptional<FName>()
350 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
351 Если (MVVMExtensionPtr == nullptr)
353   Возвращает TOptional<FName>()
355 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
357 Объявляет — const FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView ? MVVMBlueprintView->FindBinding(Widget, PropertyHandle->GetProperty()) : nullptr;
358 Если (Binding == nullptr)
360   Возвращает TOptional<FName>()
363 Объявляет — TArray<FName> Names = Binding->SourcePath.GetFieldNames(WidgetBlueprint->SkeletonGeneratedClass);
364 Если (Names.Num() > 0)
366   Возвращает Names.Last()
368 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding->Conversion.GetConversionFunction(true))
370   Объявляет — FMVVMBlueprintFunctionReference FunctionRef = ConversionFunction->GetConversionFunction();
371   Если (FunctionRef.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
373     Объявляет — const UFunction* FoundFunction = FunctionRef.GetFunction(WidgetBlueprint);
374     Возвращает FoundFunction ? FName(FoundFunction->GetDisplayNameText().ToString()) : TOptional<FName>()
376   Иначе
376     Если (FunctionRef.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
378       Объявляет — TSubclassOf<UK2Node> FoundFunction = FunctionRef.GetNode();
379       Если (FoundFunction && FoundFunction->GetDefaultObject<UK2Node>())
381         Возвращает FName(FoundFunction->GetDefaultObject<UK2Node>()->GetNodeTitle(ENodeTitleType::ListView).ToString())
383       Возвращает FoundFunction.Get() ? FName(FoundFunction->GetDisplayNameText().ToString()) : TOptional<FName>()
386 Возвращает TOptional<FName>()
```

<a id="sym-696243"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 389 · function

```
const FSlateBrush * UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIcon(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 389–428

```
391 Если (!PropertyHandle.IsValid())
393   Возвращает nullptr
396 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
397 Если (MVVMExtensionPtr == nullptr)
399   Возвращает nullptr
401 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
403 Объявляет — const FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView ? MVVMBlueprintView->FindBinding(Widget, PropertyHandle->GetProperty()) : nullptr;
404 Если (Binding == nullptr)
406   Возвращает nullptr
409 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = Binding->SourcePath.GetFields(WidgetBlueprint->SkeletonGeneratedClass);
410 Если (Fields.IsEmpty())
412   Возвращает nullptr
415 Объявляет — UE::MVVM::FMVVMConstFieldVariant Field = Fields.Last();
416 Если (Field.IsFunction() && Field.GetFunction() != nullptr)
418   Возвращает FAppStyle::Get().GetBrush("GraphEditor.Function_16x")
420 Иначе
420   Если (Field.IsProperty() && Field.GetProperty() != nullptr)
422     Объявляет — FSlateColor PrimaryColor, SecondaryColor;
423     Объявляет — const FSlateBrush* SecondaryBrush = nullptr;
424     Возвращает FBlueprintEditor::GetVarIconAndColorFromProperty(Field.GetProperty(), PrimaryColor, SecondaryBrush, SecondaryColor)
427 Возвращает nullptr
```

<a id="sym-696244"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIconColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 430 · function

```
TOptional<FLinearColor> UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIconColor(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 430–485

```
432 Если (!PropertyHandle.IsValid())
434   Возвращает TOptional<FLinearColor>()
437 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
438 Если (MVVMExtensionPtr == nullptr)
440   Возвращает TOptional<FLinearColor>()
442 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
444 Объявляет — const FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView ? MVVMBlueprintView->FindBinding(Widget, PropertyHandle->GetProperty()) : nullptr;
445 Если (Binding == nullptr)
447   Возвращает TOptional<FLinearColor>()
450 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = Binding->SourcePath.GetFields(WidgetBlueprint->GeneratedClass);
451 Если (Fields.IsEmpty())
453   Возвращает TOptional<FLinearColor>()
456 Объявляет — UE::MVVM::FMVVMConstFieldVariant Field = Fields.Last();
457 Объявляет — const FProperty* IconProperty = nullptr;
459 Если (Field.IsProperty())
461   Записывает в IconProperty значение Field.GetProperty()
463 Иначе
463   Если (Field.IsFunction())
465     Объявляет — const UFunction* Function = Field.GetFunction();
466     Объявляет — const FProperty* ReturnProperty = BindingHelper::GetReturnProperty(Function);
467     Если (ReturnProperty != nullptr)
469       Записывает в IconProperty значение ReturnProperty
471     Иначе
473       Записывает в IconProperty значение BindingHelper::GetFirstArgumentProperty(Function)
476 Если (IconProperty != nullptr)
478   Объявляет — FSlateColor PrimaryColor, SecondaryColor;
479   Объявляет — const FSlateBrush* SecondaryBrush = nullptr;
480   Объявляет — const FSlateBrush* PrimaryBrush = FBlueprintEditor::GetVarIconAndColorFromProperty(IconProperty, PrimaryColor, SecondaryBrush, SecondaryColor);
481   Возвращает PrimaryColor.GetSpecifiedColor()
484 Возвращает TOptional<FLinearColor>()
```

<a id="sym-696245"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ShouldAllowEditingValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 487 · function

```
bool UE::MVVM::FMVVMPropertyBindingExtension::ShouldAllowEditingValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 487–508

```
489 Если (!PropertyHandle.IsValid())
491   Возвращает false
494 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
495 Если (MVVMExtensionPtr == nullptr)
497   Возвращает false
499 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
501 Объявляет — const FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView ? MVVMBlueprintView->FindBinding(Widget, PropertyHandle->GetProperty()) : nullptr;
502 Если (Binding == nullptr)
504   Возвращает false
507 Возвращает Binding->bCompile
```

<a id="sym-696246"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ClearCurrentValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 510 · function

```
void UE::MVVM::FMVVMPropertyBindingExtension::ClearCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 510–527

```
512 Если (PropertyHandle.IsValid())
514   Если (UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
516     Если (UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView())
518       Если (FMVVMBlueprintViewBinding* Binding = MVVMBlueprintView->FindBinding(Widget, PropertyHandle->GetProperty()))
520         Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteBindingsTransaction", "Delete Binding"));
521         Вызывает MVVMBlueprintView->Modify()
522         Вызывает MVVMBlueprintView->RemoveBinding(Binding)
```

<a id="sym-696247"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::CreateMenuExtender

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 529 · function

```
TSharedPtr<FExtender> UE::MVVM::FMVVMPropertyBindingExtension::CreateMenuExtender(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> WidgetPropertyHandle)
```

AST · строки 529–534

```
531 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
532 Вызывает Extender->AddMenuExtension("BindingActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&ExtendBindingsMenu, MakeShared<FMVVMPropertyBindingExtension>(*this), WidgetBlueprint, Widget, WidgetPropertyHandle))
533 Возвращает Extender
```

<a id="sym-696248"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::CanExtend

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 536 · function

```
bool UE::MVVM::FMVVMPropertyBindingExtension::CanExtend(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<const IPropertyHandle> PropertyHandle) const
```

AST · строки 536–566

```
538 Объявляет — const UMVVMDeveloperProjectSettings* MVVMSettings = GetDefault<UMVVMDeveloperProjectSettings>();
539 Если (!MVVMSettings->bAllowBindingFromDetailView)
541   Возвращает false
544 Объявляет — const UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
545 Если (MVVMExtensionPtr == nullptr)
547   Возвращает false
550 Объявляет — const bool NeedToRequestView = MVVMSettings->bAllowBindingEditingWithoutViewModel;
551 Если (NeedToRequestView)
553   Вызывает GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()->RequestView(const_cast<UWidgetBlueprint*>(WidgetBlueprint))
556 Объявляет — const UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
557 Если (MVVMBlueprintView != nullptr)
559   Если (MVVMBlueprintView->GetViewModels().Num() > 0 || MVVMBlueprintView->GetNumBindings() > 0 || MVVMSettings->bAllowBindingEditingWithoutViewModel)
561     Возвращает true
565 Возвращает false
```

<a id="sym-696249"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnDrop

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 568 · function

```
IPropertyBindingExtension::EDropResult UE::MVVM::FMVVMPropertyBindingExtension::OnDrop(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> WidgetPropertyHandle)
```

AST · строки 568–630

```
570 Объявляет — UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
571 Если (MVVMExtensionPtr == nullptr)
573   Возвращает EDropResult::Unhandled
575 Объявляет — UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
576 Если (MVVMBlueprintView == nullptr)
578   Возвращает EDropResult::Unhandled
581 Если (TSharedPtr<UE::MVVM::FViewModelFieldDragDropOp> ViewModelFieldDragDropOp = DragDropEvent.GetOperationAs<UE::MVVM::FViewModelFieldDragDropOp>())
583   Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
584   Объявляет — FMVVMBlueprintViewBinding& NewBinding = EditorSubsystem->AddBinding(WidgetBlueprint);
586   Объявляет — TArray<FFieldVariant> SourceFieldPath = ViewModelFieldDragDropOp->DraggedField;
589   Объявляет — FMVVMBlueprintPropertyPath SourcePropertyPath;
590   Вызывает SourcePropertyPath.ResetPropertyPath()
591   Перебор — for (const FFieldVariant& Field : SourceFieldPath)
593     Вызывает SourcePropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Field))
595   Если (ViewModelFieldDragDropOp->ViewModelId.IsValid())
597     Вызывает SourcePropertyPath.SetViewModelId(ViewModelFieldDragDropOp->ViewModelId)
600   Записывает в NewBinding.SourcePath значение SourcePropertyPath
601   Вызывает EditorSubsystem->SetSourcePathForBinding(WidgetBlueprint, NewBinding, SourcePropertyPath)
604   Объявляет — FCachedPropertyPath CachedPropertyPath(WidgetPropertyHandle->GeneratePathToProperty());
605   Вызывает CachedPropertyPath.Resolve(Widget)
608   Объявляет — FMVVMBlueprintPropertyPath DestinationPropertyPath;
609   Вызывает DestinationPropertyPath.ResetPropertyPath()
611   Цикл — for (int32 SegNum = 0; SegNum < CachedPropertyPath.GetNumSegments(); SegNum++)
613     Объявляет — FFieldVariant Field = CachedPropertyPath.GetSegment(SegNum).GetField();
614     Вызывает DestinationPropertyPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Field))
617   Если (Widget->GetFName() == WidgetBlueprint->GetFName())
619     Вызывает DestinationPropertyPath.SetSelfContext()
621   Иначе
623     Вызывает DestinationPropertyPath.SetWidgetName(Widget->GetFName())
625   Вызывает EditorSubsystem->SetDestinationPathForBinding(WidgetBlueprint, NewBinding, DestinationPropertyPath, false)
627   Возвращает EDropResult::HandledContinue
629 Возвращает EDropResult::Unhandled
```

<a id="sym-696250"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 632 · function

```
TSharedRef<SWidget> UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle,TWeakPtr<IDetailsView> DetailsView)
```

AST · строки 632–709

```
634 Объявляет — UMVVMWidgetBlueprintExtension_View* MVVMExtensionPtr = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
635 Если (MVVMExtensionPtr == nullptr)
637   Возвращает SNullWidget::NullWidget
640 Объявляет — UMVVMBlueprintView* MVVMBlueprintView = MVVMExtensionPtr->GetBlueprintView();
641 Если (MVVMBlueprintView == nullptr)
643   Возвращает SNullWidget::NullWidget
646 Объявляет — Private::FCreatePropertyBindingParams CreateBindingParams;
647 Записывает в CreateBindingParams.WidgetBlueprint значение TWeakObjectPtr<const UWidgetBlueprint>(WidgetBlueprint)
648 Записывает в CreateBindingParams.MVVMBlueprintView значение TWeakObjectPtr<UMVVMBlueprintView>(MVVMBlueprintView)
649 Записывает в CreateBindingParams.Widget значение TWeakObjectPtr<UWidget>(Widget)
650 Записывает в CreateBindingParams.PropertyHandle значение PropertyHandle
652 Объявляет — SFieldSelectorMenu::FOnLinkedValueConversionSelected HandleFieldConversionSelectionChanged = SFieldSelectorMenu::FOnLinkedValueConversionSelected::CreateLambda( [CreateBindingParams, DetailsView] (FMVVMLinkedPinValue LinkedValue, const FMVVMFieldConversion& Conversion, SFieldSelectorMenu::ESelectionType SelectionType) { FSlateApplication::Get().DismissAllMenus(); Private::CreateBindingFromProperty(CreateBindingParams, LinkedValue, Conversion); IDetailsView* DetailsViewPtr = DetailsView.Pin().Get(); if (DetailsViewPtr != nullptr) { DetailsViewPtr->ForceRefresh(); } });
667 Объявляет — SFieldSelectorMenu::FOnLinkedValueSelected HandleFieldSelectionChanged = SFieldSelectorMenu::FOnLinkedValueSelected::CreateLambda( [HandleFieldConversionSelectionChanged] (FMVVMLinkedPinValue LinkedValue, const SFieldSelectorMenu::ESelectionType SelectionType) { HandleFieldConversionSelectionChanged.ExecuteIfBound(LinkedValue, FMVVMFieldConversion(), SelectionType); });
674 Объявляет — FSimpleDelegate HandleMenuClosed = FSimpleDelegate::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); });
679 Объявляет — TOptional<FMVVMLinkedPinValue> CurrentSelected;
680 Объявляет — FMVVMBlueprintPropertyPath PropertyPath;
681 Вызывает PropertyPath.SetWidgetName(WidgetBlueprint->GetFName())
682 Записывает в CurrentSelected значение FMVVMLinkedPinValue(PropertyPath)
684 Объявляет — FFieldSelectionContext SelectionContext;
685 Записывает в SelectionContext.BindingMode значение EMVVMBindingMode::OneWayToDestination
686 Записывает в SelectionContext.AssignableTo значение PropertyHandle.Get()->GetProperty()
689 Объявляет — FMVVMViewBindingFilterSettings FilterSettings = MVVMExtensionPtr->GetFilterSettings();
690 Записывает в FilterSettings.FilterFlags значение EFilterFlag::All
691 Вызывает MVVMExtensionPtr->SetFilterSettings(FilterSettings)
693 Объявляет — const bool bHasBinding = MVVMBlueprintView->FindBinding(Widget, PropertyHandle.Get()->GetProperty()) != nullptr;
695 Объявляет — TSharedRef<SFieldSelectorMenu> Menu = SNew(SFieldSelectorMenu, WidgetBlueprint) .CurrentSelected(CurrentSelected) .OnSelected(HandleFieldSelectionChanged) .OnSelectedConversion(HandleFieldConversionSelectionChanged) .OnMenuCloseRequested(HandleMenuClosed) .SelectionContext(SelectionContext) .IsBindingToEvent(false) .CanCreateEvent(false) .IsEnableContextToggleAvailable(false) .IsClearEnableable(bHasBinding) .CanConvertField(true) .ShowTooltipText(true);
708 Возвращает Menu
```

<a id="sym-696251"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 655 · function

```
UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970502(FMVVMLinkedPinValue LinkedValue, const FMVVMFieldConversion& Conversion, SFieldSelectorMenu::ESelectionType SelectionType)
```

Лямбда AST · строки 655–665

```
653 Захват лямбды — [CreateBindingParams, DetailsView]
656 Вызывает FSlateApplication::Get().DismissAllMenus()
658 Вызывает Private::CreateBindingFromProperty(CreateBindingParams, LinkedValue, Conversion)
660 Объявляет — IDetailsView* DetailsViewPtr = DetailsView.Pin().Get();
661 Если (DetailsViewPtr != nullptr)
663   Вызывает DetailsViewPtr->ForceRefresh()
```

<a id="sym-696252"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 670 · function

```
UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970602(FMVVMLinkedPinValue LinkedValue, const SFieldSelectorMenu::ESelectionType SelectionType)
```

Лямбда AST · строки 670–672

```
668 Захват лямбды — [HandleFieldConversionSelectionChanged]
671 Вызывает HandleFieldConversionSelectionChanged.ExecuteIfBound(LinkedValue, FMVVMFieldConversion(), SelectionType)
```

<a id="sym-696253"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.cpp, строка 675 · function

```
UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu::__anon04daac970702()
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — []
676 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-696254"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 17 · prototype

```
void UE::MVVM::FMVVMPropertyBindingExtension::ExtendBindingsMenu(FMenuBuilder & MenuBuilder,TSharedRef<FMVVMPropertyBindingExtension> MVVMPropertyBindingExtension,const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> WidgetPropertyHandle)
```

[Разбор связанной реализации](symbols-0697.md#sym-696236)

<a id="sym-696255"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 19 · prototype

```
TOptional<FName> UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696242)

<a id="sym-696256"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIcon

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 20 · prototype

```
const FSlateBrush * UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIcon(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696243)

<a id="sym-696257"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIconColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 21 · prototype

```
TOptional<FLinearColor> UE::MVVM::FMVVMPropertyBindingExtension::GetCurrentIconColor(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696244)

<a id="sym-696258"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ClearCurrentValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 23 · prototype

```
void UE::MVVM::FMVVMPropertyBindingExtension::ClearCurrentValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0697.md#sym-696246)

<a id="sym-696259"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::CreateMenuExtender

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 24 · prototype

```
TSharedPtr<FExtender> UE::MVVM::FMVVMPropertyBindingExtension::CreateMenuExtender(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0697.md#sym-696247)

<a id="sym-696260"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::CanExtend

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 25 · prototype

```
bool UE::MVVM::FMVVMPropertyBindingExtension::CanExtend(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<const IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696248)

<a id="sym-696261"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnDrop

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 26 · prototype

```
EDropResult UE::MVVM::FMVVMPropertyBindingExtension::OnDrop(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent,UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0697.md#sym-696249)

<a id="sym-696262"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::MVVM::FMVVMPropertyBindingExtension::OnGenerateMenu(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle,TWeakPtr<IDetailsView> DetailsView)
```

[Разбор связанной реализации](symbols-0697.md#sym-696250)

<a id="sym-696263"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::ShouldAllowEditingValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 28 · prototype

```
bool UE::MVVM::FMVVMPropertyBindingExtension::ShouldAllowEditingValue(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696245)

<a id="sym-696264"></a>

## UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyBindingExtension.h, строка 30 · prototype

```
EVisibility UE::MVVM::FMVVMPropertyBindingExtension::GetCheckmarkVisibility(const UWidgetBlueprint * WidgetBlueprint,UWidget * Widget,const FProperty * Property,FGuid OwningViewModelId,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696241)

<a id="sym-696265"></a>

## UE::MVVM::FPropertyPathCustomization::FPropertyPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 16 · function

```
UE::MVVM::FPropertyPathCustomization::FPropertyPathCustomization(UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 16–20

```
16 Инициализирует — : WidgetBlueprint(InWidgetBlueprint)
19 Вызывает check(WidgetBlueprint.IsValid())
```

<a id="sym-696266"></a>

## UE::MVVM::FPropertyPathCustomization::~FPropertyPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 22 · function

```
UE::MVVM::FPropertyPathCustomization::~FPropertyPathCustomization()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-696267"></a>

## UE::MVVM::FPropertyPathCustomization::CustomizeHeader

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 26 · function

```
void UE::MVVM::FPropertyPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–64

```
28 Записывает в PropertyHandle значение InPropertyHandle
30 Объявляет — const FName PropertyName = PropertyHandle->GetProperty()->GetFName();
31 Объявляет — FText PropertyDisplayName;
32 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, DestinationPath))
34   Записывает в bIsSource значение false
35   Записывает в PropertyDisplayName значение LOCTEXT("PropertyDisplay_Widget", "Destination")
37 Иначе
37   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, SourcePath))
39     Записывает в bIsSource значение true
40     Записывает в PropertyDisplayName значение LOCTEXT("PropertyDisplay_Source", "Source")
42   Иначе
44     Вызывает ensureMsgf(false, TEXT("MVVMPropertyPathCustomization used in unknown context."))
47 Объявляет — FMVVMBlueprintViewBinding* OwningBinding = GetOwningBinding();
48 Записывает в OwningBindingId значение OwningBinding ? OwningBinding->BindingId : FGuid()
50 Операция — HeaderRow .NameWidget .VAlign(VAlign_Center) [ PropertyHandle->CreatePropertyNameWidget(PropertyDisplayName) ] .ValueWidget .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SFieldDisplay, WidgetBlueprint.Get()) .OnGetLinkedValue(this, &FPropertyPathCustomization::GetFieldValue) .TextStyle(FAppStyle::Get(), "SmallText") ]
```

<a id="sym-696268"></a>

## UE::MVVM::FPropertyPathCustomization::GetPropertyPathValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 66 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::FPropertyPathCustomization::GetPropertyPathValue() const
```

AST · строки 66–89

```
68 Вызывает check(PropertyHandle->GetProperty()->GetOwnerStruct() == FMVVMBlueprintViewBinding::StaticStruct())
69 Объявляет — TArray<void*> RawData;
70 Вызывает PropertyHandle->AccessRawData(RawData)
71 Если (RawData.Num() > 1)
73   Возвращает FMVVMBlueprintPropertyPath()
76 Перебор — for (void* RawPtr : RawData)
78   Если (RawPtr == nullptr)
80     Переходит к следующей итерации — continue;
82   Объявляет — FMVVMBlueprintPropertyPath* PropertyPath = reinterpret_cast<FMVVMBlueprintPropertyPath*>(RawPtr);
83   Если (PropertyPath)
85     Возвращает *PropertyPath
88 Возвращает FMVVMBlueprintPropertyPath()
```

<a id="sym-696269"></a>

## UE::MVVM::FPropertyPathCustomization::GetOwningBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 91 · function

```
FMVVMBlueprintViewBinding * UE::MVVM::FPropertyPathCustomization::GetOwningBinding() const
```

AST · строки 91–107

```
93 Если (TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle())
95   Объявляет — TArray<void*> RawData;
96   Вызывает ParentHandle->AccessRawData(RawData)
97   Перебор — for (void* Data : RawData)
99     Объявляет — FMVVMBlueprintViewBinding* Binding = reinterpret_cast<FMVVMBlueprintViewBinding*>(Data);
100     Если (Binding)
102       Возвращает Binding
106 Возвращает nullptr
```

<a id="sym-696270"></a>

## UE::MVVM::FPropertyPathCustomization::GetFieldValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.cpp, строка 109 · function

```
FMVVMLinkedPinValue UE::MVVM::FPropertyPathCustomization::GetFieldValue() const
```

AST · строки 109–133

```
111 Если (OwningBindingId.IsValid())
113   Если (UWidgetBlueprint* WidgetBP = WidgetBlueprint.Get())
115     Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
116     Если (const UMVVMBlueprintView* View = EditorSubsystem->GetView(WidgetBlueprint.Get()))
118       Если (const FMVVMBlueprintViewBinding* OwningBinding = View->GetBinding(OwningBindingId))
120         Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = OwningBinding->Conversion.GetConversionFunction(bIsSource))
122           Возвращает FMVVMLinkedPinValue(WidgetBP, ConversionFunction->GetConversionFunction())
124         Иначе
126           Возвращает FMVVMLinkedPinValue(GetPropertyPathValue())
132 Возвращает FMVVMLinkedPinValue(FMVVMBlueprintPropertyPath())
```

<a id="sym-696271"></a>

## UE::MVVM::FPropertyPathCustomization::FPropertyPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 14 · prototype

```
UE::MVVM::FPropertyPathCustomization::FPropertyPathCustomization(UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0697.md#sym-696265)

<a id="sym-696272"></a>

## UE::MVVM::FPropertyPathCustomization::~FPropertyPathCustomization

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 15 · prototype

```
UE::MVVM::FPropertyPathCustomization::~FPropertyPathCustomization()
```

[Разбор связанной реализации](symbols-0697.md#sym-696266)

<a id="sym-696273"></a>

## UE::MVVM::FPropertyPathCustomization::CustomizeHeader

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 16 · prototype

```
void UE::MVVM::FPropertyPathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0697.md#sym-696267)

<a id="sym-696274"></a>

## UE::MVVM::FPropertyPathCustomization::CustomizeChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 17 · function

```
void UE::MVVM::FPropertyPathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-696275"></a>

## UE::MVVM::FPropertyPathCustomization::MakeInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MVVM::FPropertyPathCustomization::MakeInstance(UWidgetBlueprint * InWidgetBlueprint)
```

AST · строки 18–22

```
20 Вызывает check(InWidgetBlueprint != nullptr)
21 Возвращает MakeShared<FPropertyPathCustomization>(InWidgetBlueprint)
```

<a id="sym-696276"></a>

## UE::MVVM::FPropertyPathCustomization::GetFieldValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 24 · prototype

```
FMVVMLinkedPinValue UE::MVVM::FPropertyPathCustomization::GetFieldValue() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696270)

<a id="sym-696277"></a>

## UE::MVVM::FPropertyPathCustomization::GetOwningBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 25 · prototype

```
FMVVMBlueprintViewBinding * UE::MVVM::FPropertyPathCustomization::GetOwningBinding() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696269)

<a id="sym-696278"></a>

## UE::MVVM::FPropertyPathCustomization::GetPropertyPathValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMPropertyPathCustomization.h, строка 28 · prototype

```
FMVVMBlueprintPropertyPath UE::MVVM::FPropertyPathCustomization::GetPropertyPathValue() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696268)

<a id="sym-696279"></a>

## FMVVMDiffCustomObject_View::FMVVMDiffCustomObject_View

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 19 · function

```
FMVVMDiffCustomObject_View::FMVVMDiffCustomObject_View(const UWidgetBlueprint * NewBlueprint,const UWidgetBlueprint * OldBlueprint)
```

AST · строки 19–36

```
21 Если (OldBlueprint != nullptr)
23   Если (UMVVMWidgetBlueprintExtension_View* OldExtension = UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(OldBlueprint))
25     Записывает в OldList значение SNew(UE::MVVM::SBindingsList, nullptr, nullptr, OldExtension)
29 Если (NewBlueprint != nullptr)
31   Если (UMVVMWidgetBlueprintExtension_View* NewExtension = UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(NewBlueprint))
33     Записывает в NewList значение SNew(UE::MVVM::SBindingsList, nullptr, nullptr, NewExtension)
```

<a id="sym-696280"></a>

## FMVVMDiffCustomObject_View::GetOldWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 38 · function

```
TSharedPtr<SWidget> FMVVMDiffCustomObject_View::GetOldWidget()
```

AST · строки 38–38

```
38 Возвращает OldList
```

<a id="sym-696281"></a>

## FMVVMDiffCustomObject_View::GetNewWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 39 · function

```
TSharedPtr<SWidget> FMVVMDiffCustomObject_View::GetNewWidget()
```

AST · строки 39–39

```
39 Возвращает NewList
```

<a id="sym-696282"></a>

## FMVVMDiffCustomProperty_Binding::FMVVMDiffCustomProperty_Binding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 48 · function

```
FMVVMDiffCustomProperty_Binding::FMVVMDiffCustomProperty_Binding(const FGuid NewBinding,const FGuid OldBinding)
```

AST · строки 48–52

```
49 Инициализирует — : NewBinding(NewBinding) , OldBinding(OldBinding)
51 Пустое тело функции.
```

<a id="sym-696283"></a>

## FMVVMDiffCustomProperty_Binding::HighlightProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 54 · function

```
void FMVVMDiffCustomProperty_Binding::HighlightProperty(const TSharedPtr<IDiffCustomObject> Widget)
```

AST · строки 54–67

```
56 Если (FMVVMDiffCustomObject_View* DiffWidget = StaticCast<FMVVMDiffCustomObject_View*>(Widget.Get()))
58   Если (DiffWidget->NewList.IsValid())
60     Вызывает DiffWidget->NewList->SelectBinding(NewBinding, true)
62   Если (DiffWidget->OldList.IsValid())
64     Вызывает DiffWidget->OldList->SelectBinding(OldBinding, true)
```

<a id="sym-696284"></a>

## FMVVMDiffCustomProperty_Event::FMVVMDiffCustomProperty_Event

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 76 · function

```
FMVVMDiffCustomProperty_Event::FMVVMDiffCustomProperty_Event(const UMVVMBlueprintViewEvent * NewEvent,const UMVVMBlueprintViewEvent * OldEvent)
```

AST · строки 76–80

```
77 Инициализирует — : NewEvent(NewEvent) , OldEvent(OldEvent)
79 Пустое тело функции.
```

<a id="sym-696285"></a>

## FMVVMDiffCustomProperty_Event::HighlightProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 82 · function

```
void FMVVMDiffCustomProperty_Event::HighlightProperty(const TSharedPtr<IDiffCustomObject> Widget)
```

AST · строки 82–95

```
84 Если (FMVVMDiffCustomObject_View* DiffWidget = StaticCast<FMVVMDiffCustomObject_View*>(Widget.Get()))
86   Если (DiffWidget->NewList.IsValid())
88     Вызывает DiffWidget->NewList->SelectEvent(NewEvent, true)
90   Если (DiffWidget->OldList.IsValid())
92     Вызывает DiffWidget->OldList->SelectEvent(OldEvent, true)
```

<a id="sym-696286"></a>

## FMVVMDiffCustomProperty_Condition::FMVVMDiffCustomProperty_Condition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 104 · function

```
FMVVMDiffCustomProperty_Condition::FMVVMDiffCustomProperty_Condition(const UMVVMBlueprintViewCondition * NewCondition,const UMVVMBlueprintViewCondition * OldCondition)
```

AST · строки 104–108

```
105 Инициализирует — : NewCondition(NewCondition) , OldCondition(OldCondition)
107 Пустое тело функции.
```

<a id="sym-696287"></a>

## FMVVMDiffCustomProperty_Condition::HighlightProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 110 · function

```
void FMVVMDiffCustomProperty_Condition::HighlightProperty(const TSharedPtr<IDiffCustomObject> Widget)
```

AST · строки 110–123

```
112 Если (FMVVMDiffCustomObject_View* DiffWidget = StaticCast<FMVVMDiffCustomObject_View*>(Widget.Get()))
114   Если (DiffWidget->NewList.IsValid())
116     Вызывает DiffWidget->NewList->SelectCondition(NewCondition, true)
118   Если (DiffWidget->OldList.IsValid())
120     Вызывает DiffWidget->OldList->SelectCondition(OldCondition, true)
```

<a id="sym-696288"></a>

## FMVVMDiffCustomProperty_Parameter::FMVVMDiffCustomProperty_Parameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 132 · function

```
FMVVMDiffCustomProperty_Parameter::FMVVMDiffCustomProperty_Parameter(FMVVMBlueprintPinId NewParameter,FMVVMBlueprintPinId OldParameter)
```

AST · строки 132–136

```
133 Инициализирует — : NewParameter(NewParameter) , OldParameter(OldParameter)
135 Пустое тело функции.
```

<a id="sym-696289"></a>

## FMVVMDiffCustomProperty_Parameter::HighlightProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 138 · function

```
void FMVVMDiffCustomProperty_Parameter::HighlightProperty(const TSharedPtr<IDiffCustomObject> Widget)
```

AST · строки 138–145

```
140 Если (FMVVMDiffCustomObject_View* DiffWidget = StaticCast<FMVVMDiffCustomObject_View*>(Widget.Get()))
142   Вызывает DiffWidget->NewList->SelectParameter(NewParameter, true)
143   Вызывает DiffWidget->OldList->SelectParameter(OldParameter, true)
```

<a id="sym-696290"></a>

## FMVVMWidgetBlueprintDiffProvider::CreateObjectDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 150 · function

```
TSharedPtr<IDiffCustomObject> FMVVMWidgetBlueprintDiffProvider::CreateObjectDiff(const UWidgetBlueprint * NewBlueprint,const UWidgetBlueprint * OldBlueprint)
```

AST · строки 150–153

```
152 Возвращает MakeShared<FMVVMDiffCustomObject_View>(NewBlueprint, OldBlueprint)
```

<a id="sym-696291"></a>

## FMVVMWidgetBlueprintDiffProvider::CreatePropertyBindingDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 155 · function

```
TSharedPtr<IDiffCustomProperty> FMVVMWidgetBlueprintDiffProvider::CreatePropertyBindingDiff(FGuid NewBinding,FGuid OldBinding)
```

AST · строки 155–158

```
157 Возвращает MakeShared<FMVVMDiffCustomProperty_Binding>(NewBinding, OldBinding)
```

<a id="sym-696292"></a>

## FMVVMWidgetBlueprintDiffProvider::CreatePropertyConditionDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 160 · function

```
TSharedPtr<IDiffCustomProperty> FMVVMWidgetBlueprintDiffProvider::CreatePropertyConditionDiff(const UMVVMBlueprintViewCondition * NewCondition,const UMVVMBlueprintViewCondition * OldCondition)
```

AST · строки 160–163

```
162 Возвращает MakeShared<FMVVMDiffCustomProperty_Condition>(NewCondition, OldCondition)
```

<a id="sym-696293"></a>

## FMVVMWidgetBlueprintDiffProvider::CreatePropertyConditionDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 165 · function

```
TSharedPtr<IDiffCustomProperty> FMVVMWidgetBlueprintDiffProvider::CreatePropertyConditionDiff(const UMVVMBlueprintViewEvent * NewEvent,const UMVVMBlueprintViewEvent * OldEvent)
```

AST · строки 165–168

```
167 Возвращает MakeShared<FMVVMDiffCustomProperty_Event>(NewEvent, OldEvent)
```

<a id="sym-696294"></a>

## FMVVMWidgetBlueprintDiffProvider::CreatePropertyParameterDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetBlueprintDiffProvider.h, строка 170 · function

```
TSharedPtr<IDiffCustomProperty> FMVVMWidgetBlueprintDiffProvider::CreatePropertyParameterDiff(const FMVVMBlueprintPinId & NewParameter,const FMVVMBlueprintPinId & OldParameter)
```

AST · строки 170–173

```
172 Возвращает MakeShared<FMVVMDiffCustomProperty_Parameter>(NewParameter, OldParameter)
```

<a id="sym-696295"></a>

## UE::MVVM::Private::ExecuteCreateWidgetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetContextMenuExtension.cpp, строка 16 · function

```
void UE::MVVM::Private::ExecuteCreateWidgetBindings(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor)
```

AST · строки 16–23

```
18 Объявляет — TSet<FWidgetReference> Widgets = BlueprintEditor->GetSelectedWidgets();
19 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor->GetWidgetBlueprintObj();
21 Объявляет — TArray<FGuid> BindingIds;
22 Вызывает UE::MVVM::FMVVMBindingEditorHelper::CreateWidgetBindings(Blueprint, Widgets, BindingIds)
```

<a id="sym-696296"></a>

## UE::MVVM::Private::CanCreateWidgetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetContextMenuExtension.cpp, строка 25 · function

```
bool UE::MVVM::Private::CanCreateWidgetBindings(TSharedRef<FWidgetBlueprintEditor> BlueprintEditor)
```

AST · строки 25–46

```
27 Объявляет — TSet<FWidgetReference> Widgets = BlueprintEditor->GetSelectedWidgets();
28 Если (Widgets.IsEmpty())
30   Возвращает false
33 Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor->GetWidgetBlueprintObj();
34 Если (Blueprint == nullptr)
36   Возвращает false
39 Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
40 Если (EditorSubsystem == nullptr)
42   Возвращает false
45 Возвращает true
```

<a id="sym-696297"></a>

## UE::MVVM::FWidgetContextMenuExtension::ExtendContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetContextMenuExtension.cpp, строка 50 · function

```
void UE::MVVM::FWidgetContextMenuExtension::ExtendContextMenu(FMenuBuilder & MenuBuilder,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,FVector2D TargetLocation) const
```

AST · строки 50–63

```
52 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MVVM_CreateBinding", "Create Widget Binding"), LOCTEXT("MVVM_CreateBindingTooltip", "Creates View Binding(s) for the currently selected widgets"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&Private::ExecuteCreateWidgetBindings, BlueprintEditor), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&Private::CanCreateWidgetBindings, BlueprintEditor) ) )
```

<a id="sym-696298"></a>

## UE::MVVM::FWidgetContextMenuExtension::ExtendContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Customizations/MVVMWidgetContextMenuExtension.h, строка 15 · prototype

```
void UE::MVVM::FWidgetContextMenuExtension::ExtendContextMenu(FMenuBuilder & MenuBuilder,TSharedRef<FWidgetBlueprintEditor> BlueprintEditor,FVector2D TargetLocation) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696297)

Комментарий исходника

```
~ Begin IWidgetContextMenuExtension overrides
```

<a id="sym-696299"></a>

## UE::MVVM::FMVVMBindingEditorHelper::CreateWidgetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMBindingEditorHelper.cpp, строка 14 · function

```
bool UE::MVVM::FMVVMBindingEditorHelper::CreateWidgetBindings(UWidgetBlueprint * Blueprint,TSet<FWidgetReference> Widgets,TArray<FGuid> & OutBindingIds)
```

AST · строки 14–49

```
16 Если (Blueprint == nullptr)
18   Возвращает false
21 Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
22 Если (EditorSubsystem == nullptr)
24   Возвращает false
27 Перебор — for (const FWidgetReference& WidgetReference : Widgets)
29   Если (WidgetReference.IsValid() && WidgetReference.GetTemplate())
31     Объявляет — FMVVMBlueprintViewBinding& Binding = EditorSubsystem->AddBinding(Blueprint);
33     Объявляет — FMVVMBlueprintPropertyPath Path;
34     Если (WidgetReference.GetTemplate()->GetFName() == Blueprint->GetFName())
36       Вызывает Path.SetSelfContext()
38     Иначе
40       Вызывает Path.SetWidgetName(WidgetReference.GetTemplate()->GetFName())
43     Вызывает EditorSubsystem->SetDestinationPathForBinding(Blueprint, Binding, Path, false)
44     Вызывает OutBindingIds.Add(Binding.BindingId)
48 Возвращает !OutBindingIds.IsEmpty()
```

<a id="sym-696300"></a>

## UE::MVVM::FMVVMBindingEditorHelper::CreateWidgetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMBindingEditorHelper.h, строка 17 · prototype

```
bool UE::MVVM::FMVVMBindingEditorHelper::CreateWidgetBindings(UWidgetBlueprint * Blueprint,TSet<FWidgetReference> Widgets,TArray<FGuid> & OutBindingIds)
```

[Разбор связанной реализации](symbols-0697.md#sym-696299)

<a id="sym-696301"></a>

## UE::MVVM::ConversionFunctionLibrary::Private::FFunctionEntry_UFunction::Create

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 41 · function

```
TSharedPtr<FFunctionEntry_UFunction> UE::MVVM::ConversionFunctionLibrary::Private::FFunctionEntry_UFunction::Create(const UFunction * InFunction,const FProperty * InReturnValue,TArray<const FProperty * > && InArguments)
```

AST · строки 41–53

```
43 Если (InFunction == nullptr)
45   Возвращает TSharedPtr<FFunctionEntry_UFunction>()
48 Объявляет — TSharedRef<FFunctionEntry_UFunction> Item = MakeShared<FFunctionEntry_UFunction>(FConversionFunctionValue(InFunction));
49 Записывает в Item->ReturnValue значение InReturnValue
50 Записывает в Item->Arguments значение InArguments
52 Возвращает Item
```

<a id="sym-696302"></a>

## UE::MVVM::ConversionFunctionLibrary::Private::FFunctionEntry_Node::Create

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 67 · function

```
TSharedPtr<FFunctionEntry_Node> UE::MVVM::ConversionFunctionLibrary::Private::FFunctionEntry_Node::Create(const TSubclassOf<UK2Node> InFunction,const UEdGraphPin * InReturnValue,TArray<UEdGraphPin * > && InArguments)
```

AST · строки 67–79

```
69 Если (InFunction == nullptr)
71   Возвращает TSharedPtr<FFunctionEntry_Node>()
74 Объявляет — TSharedRef<FFunctionEntry_Node> Item = MakeShared<FFunctionEntry_Node>(FConversionFunctionValue(InFunction));
75 Записывает в Item->ReturnValue значение InReturnValue
76 Записывает в Item->Arguments значение InArguments
78 Возвращает Item
```

<a id="sym-696303"></a>

## UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 88 · function

```
UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry(FConversionFunctionValue Function)
```

AST · строки 88–91

```
89 Инициализирует — : ConversionFunctionValue(Function)
90 Пустое тело функции.
```

<a id="sym-696304"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::FCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 93 · function

```
UE::MVVM::ConversionFunctionLibrary::FCollection::FCollection()
```

AST · строки 93–109

```
95 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FCollection::HandleObjectLoaded)
97 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
98 Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FCollection::HandleAssetAdded)
99 Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FCollection::HandleAssetRemoved)
100 Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FCollection::HandleAssetRenamed)
102 Вызывает FEditorDelegates::OnAssetsPreDelete.AddRaw(this, &FCollection::HandleObjectPendingDelete)
103 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddRaw(this, &FCollection::HandleBlueprintUnloaded)
105 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FCollection::HandleModulesChanged)
106 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FCollection::HandleReloadComplete)
108 Вызывает GetMutableDefault<UMVVMDeveloperProjectSettings>()->OnLibrarySettingChanged.AddRaw(this, &FCollection::Rebuild)
```

<a id="sym-696305"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::~FCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 111 · function

```
UE::MVVM::ConversionFunctionLibrary::FCollection::~FCollection()
```

AST · строки 111–143

```
113 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
115 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
117   Если (IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet())
119     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
120     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
121     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
125 Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
126 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
128 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
129 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
131 Если (UObjectInitialized() && !IsEngineExitRequested())
133   Вызывает GetMutableDefault<UMVVMDeveloperProjectSettings>()->OnLibrarySettingChanged.RemoveAll(this)
135   Перебор — for (TPair<FObjectKey, FFunctionContainer> PairClass : ClassOrBlueprintToFunctions)
137     Если (PairClass.Value.bIsUserWidget)
139       Вызывает UnegisterBlueprintCallback(PairClass.Key.ResolveObjectPtr())
```

<a id="sym-696306"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 145 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ConversionFunctionNodes. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Collector.AddReferencedObjects(ConversionFunctionNodes)
```

<a id="sym-696307"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetReferencerName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 150 · function

```
FString UE::MVVM::ConversionFunctionLibrary::FCollection::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "MVVMConversionFunctionLibrary::FCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает TEXT("MVVMConversionFunctionLibrary::FCollection")
```

<a id="sym-696308"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::RefreshIfNeeded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 155 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::RefreshIfNeeded()
```

AST · строки 155–220

```
157 Если (bRefreshAll)
159   Перебор — for (TPair<FObjectKey, FFunctionContainer> PairClass : ClassOrBlueprintToFunctions)
161     Если (PairClass.Value.bIsUserWidget)
163       Вызывает UnegisterBlueprintCallback(PairClass.Key.ResolveObjectPtr())
167   Вызывает ClassOrBlueprintToFunctions.Empty()
168   Вызывает ObjectToRefresh.Empty()
169   Вызывает ModuleToRefresh.Empty()
171   Записывает в NumberOfFunctions значение 0
172   Записывает в bRefreshAll значение false
173   Вызывает Build()
176 Если (ModuleToRefresh.Num() > 0 || ObjectToRefresh.Num() > 0)
178   Объявляет — TArray<const UClass*> AllowedClasses = GetDefault<UMVVMDeveloperProjectSettings>()->GetAllowedConversionFunctionClasses();
179   Объявляет — TArray<const UClass*> DeniedClasses = GetDefault<UMVVMDeveloperProjectSettings>()->GetDeniedConversionFunctionClasses();
180   Перебор — for (FName ModuleName : ModuleToRefresh)
182     Объявляет — const FName ModuleScriptPackageName = FPackageName::GetModuleScriptPackageName(ModuleName);
183     Если (GetDefault<UMVVMDeveloperProjectSettings>()->DeniedModuleForConversionFunctions.Contains(ModuleScriptPackageName))
185       Переходит к следующей итерации — continue;
188     Если (const UPackage* ModuleScriptPackage = FindPackage(nullptr, *ModuleScriptPackageName.ToString()))
190       Объявляет — TArray<UObject*> ObjectsToProcess;
191       Вызывает GetObjectsWithPackage(ModuleScriptPackage, ObjectsToProcess, EGetObjectsFlags::None, RF_ClassDefaultObject)
192       Перебор — for (UObject* Object : ObjectsToProcess)
194         Вызывает Build_Class(AllowedClasses, DeniedClasses, Object)
198   Вызывает ModuleToRefresh.Empty()
200   Перебор — for (FObjectKey ObjectKey : ObjectToRefresh)
203     Объявляет — FFunctionContainer FunctionEntriesToRemove;
204     Вызывает ClassOrBlueprintToFunctions.RemoveAndCopyValue(ObjectKey, FunctionEntriesToRemove)
205     Обновляет NumberOfFunctions операцией -= с FunctionEntriesToRemove.Functions.Num()
208     Если (UObject* Object = ObjectKey.ResolveObjectPtr())
210       Если (FunctionEntriesToRemove.bIsUserWidget)
212         Вызывает UnegisterBlueprintCallback(Object)
215       Вызывает Build_Class(AllowedClasses, DeniedClasses, Object)
218   Вызывает ObjectToRefresh.Empty()
```

<a id="sym-696309"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 222 · function

```
bool UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported(const TArray<const UClass * > & AllowClasses,const TArray<const UClass * > & DenyClasses,const UClass * Class) const
```

AST · строки 222–269

```
224 Объявляет — auto InDenyList = [&DenyClasses, Class]() { for (const UClass* DenyClass : DenyClasses) { if (Class->IsChildOf(DenyClass)) { return true; } } return false; };
236 Объявляет — FName ModuleName = Class->GetClassPathName().GetPackageName();
237 Объявляет — bool bIsModuleDenied = GetDefault<UMVVMDeveloperProjectSettings>()->DeniedModuleForConversionFunctions.Contains(ModuleName);
238 Если (bIsModuleDenied)
240   Возвращает false
244 Если (FKismetEditorUtilities::IsClassABlueprintSkeleton(Class))
246   Возвращает false
249 Если (!Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_Hidden | CLASS_NewerVersionExists) && Class->GetPackage() != GetTransientPackage())
251   Если (Class->IsChildOf(UUserWidget::StaticClass()))
253     Возвращает !InDenyList()
255   Иначе
258     Перебор — for (const UClass* AllowClass : AllowClasses)
260       Если (Class->IsChildOf(AllowClass))
263         Возвращает !InDenyList()
268 Возвращает false
```

<a id="sym-696310"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported::__anon0fc3ff7d0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 225 · function

```
UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported::__anon0fc3ff7d0102()
```

Лямбда AST · строки 225–234

```
224 Захват лямбды — [&DenyClasses, Class]
226 Перебор — for (const UClass* DenyClass : DenyClasses)
228   Если (Class->IsChildOf(DenyClass))
230     Возвращает true
233 Возвращает false
```

<a id="sym-696311"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Build

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 271 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Build()
```

AST · строки 271–315

```
273 Объявляет — FScopedSlowTask SlowTask = FScopedSlowTask(0, LOCTEXT("BuildingConversionFunctionLibrary", "Loading Conversion function library"));
275 Вызывает ConversionFunctionNodes.Reset()
277 Объявляет — TArray<const UClass*> AllSupportedClass;
278 Вызывает AllSupportedClass.Reserve(128)
281 Объявляет — TArray<const UClass*> AllowClasses;
282 Объявляет — TArray<const UClass*> DenyClasses = GetDefault<UMVVMDeveloperProjectSettings>()->GetDeniedConversionFunctionClasses();
285 Вызывает AllowClasses.Reserve(GetDefault<UMVVMDeveloperProjectSettings>()->AllowedClassForConversionFunctions.Num())
286 Перебор — for (const FSoftClassPath& SoftClass : GetDefault<UMVVMDeveloperProjectSettings>()->AllowedClassForConversionFunctions)
288   Если (UClass* Class = SoftClass.TryLoadClass<UObject>())
290     Вызывает AllowClasses.Add(Class)
295 Цикл — for (TObjectIterator<UClass> It; It; ++It)
297   Объявляет — const UClass* Class = *It;
298   Если (IsClassSupported(AllowClasses, DenyClasses, Class))
300     Вызывает AllSupportedClass.Add(Class)
304 Перебор — for (const UClass* Class : AllSupportedClass)
306   Если (Class->IsChildOf(UK2Node::StaticClass()))
308     Вызывает AddNode(TSubclassOf<UK2Node>(const_cast<UClass*>(Class)))
310   Иначе
312     Вызывает AddClassFunctions(Class)
```

<a id="sym-696312"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Build_Class

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 317 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Build_Class(const TArray<const UClass * > & AllowClasses,const TArray<const UClass * > & DenyClasses,const UObject * Object)
```

AST · строки 317–340

```
319 Объявляет — const UClass* Class = Cast<const UClass>(Object);
320 Если (const UBlueprint* Blueprint = Cast<const UBlueprint>(Object))
322   Записывает в Class значение Blueprint->GeneratedClass ? Blueprint->GeneratedClass : Blueprint->SkeletonGeneratedClass
325 Если (Class)
327   Объявляет — bool bIsAllowed = IsClassSupported(AllowClasses, DenyClasses, Class);
328   Если (bIsAllowed)
330     Если (Class->IsChildOf(UK2Node::StaticClass()))
332       Вызывает AddNode(TSubclassOf<UK2Node>(const_cast<UClass*>(Class)))
334     Иначе
336       Вызывает AddClassFunctions(Class)
```

<a id="sym-696313"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 342 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions(const UClass * Class)
```

AST · строки 342–426

```
344 Вызывает RegisterBlueprintCallback(Class)
346 Объявляет — UBlueprint* BpOwner = Cast<UBlueprint>(Class->ClassGeneratedBy);
347 Объявляет — auto IsInheritedBlueprintFunction = [BpOwner](const UFunction* Function) { if (BpOwner) { if (UClass* ParentClass = BpOwner->ParentClass) { FName FuncName = Function->GetFName(); return ParentClass->FindFunctionByName(FuncName, EIncludeSuperFlag::IncludeSuper) != nullptr; } } return false; };
360 Объявляет — const UMVVMDeveloperProjectSettings* MVVMDeveloperProjectSettings = GetDefault<UMVVMDeveloperProjectSettings>();
361 Вызывает check(MVVMDeveloperProjectSettings)
363 Объявляет — const bool bIsUserWidget = Class->IsChildOf<UUserWidget>();
364 Объявляет — FFunctionContainer* FunctionContainer = nullptr;
365 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::ExcludeSuper); FunctionIt; ++FunctionIt)
367   Объявляет — const UFunction* Function = *FunctionIt;
369   Объявляет — bool bIsFromWidgetBlueprint = bIsUserWidget && Function->HasAllFunctionFlags(FUNC_BlueprintPure | FUNC_Const);
370   Объявляет — bool bFromBlueprintFunctionLibrary = !bIsUserWidget && Function->HasAllFunctionFlags(FUNC_Static | FUNC_BlueprintPure);
371   Если (!bIsFromWidgetBlueprint && !bFromBlueprintFunctionLibrary)
373     Переходит к следующей итерации — continue;
377   Объявляет — const FProperty* ReturnProperty = UE::MVVM::BindingHelper::GetReturnProperty(Function);
378   Если (ReturnProperty == nullptr)
380     Переходит к следующей итерации — continue;
384   Объявляет — bool bValidProperty = false;
385   Объявляет — TArray<const FProperty*> ArgumentsResult = UE::MVVM::BindingHelper::GetAllArgumentProperties(Function);
386   Если (ArgumentsResult.Num() == 0)
388     Переходит к следующей итерации — continue;
392   Если (IsInheritedBlueprintFunction(Function))
394     Переходит к следующей итерации — continue;
398   Если (!UEdGraphSchema_K2::CanUserKismetCallFunction(Function))
400     Переходит к следующей итерации — continue;
404   Объявляет — const bool bIsValidConversionFunction = bFromBlueprintFunctionLibrary && MVVMDeveloperProjectSettings->IsConversionFunctionAllowed(BpOwner, Function);
405   Объявляет — const bool bIsValidBlueprintFunction = FBlueprintActionDatabase::IsFunctionAllowed(Function, FBlueprintActionDatabase::EPermissionsContext::Node);
407   Если (!bIsValidConversionFunction && !bIsValidBlueprintFunction)
409     Переходит к следующей итерации — continue;
413   Объявляет — TSharedPtr<Private::FFunctionEntry_UFunction> FunctionItem = Private::FFunctionEntry_UFunction::Create(Function, ReturnProperty, MoveTemp(ArgumentsResult));
414   Если (FunctionItem)
416     Если (FunctionContainer == nullptr)
418       Записывает в FunctionContainer значение &(ClassOrBlueprintToFunctions.FindOrAdd(FObjectKey(Class->ClassGeneratedBy ? Class->ClassGeneratedBy.Get() : Class)))
419       Записывает в FunctionContainer->bIsUserWidget значение bIsUserWidget
420       Вызывает check(FunctionContainer->bIsNode == false)
422     Вызывает FunctionContainer->Functions.Add(FunctionItem.ToSharedRef())
423     Операция — ++NumberOfFunctions
```

<a id="sym-696314"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions::__anon0fc3ff7d0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 348 · function

```
UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions::__anon0fc3ff7d0202(const UFunction* Function)
```

Лямбда AST · строки 348–358

```
347 Захват лямбды — [BpOwner]
349 Если (BpOwner)
351   Если (UClass* ParentClass = BpOwner->ParentClass)
353     Объявляет — FName FuncName = Function->GetFName();
354     Возвращает ParentClass->FindFunctionByName(FuncName, EIncludeSuperFlag::IncludeSuper) != nullptr
357 Возвращает false
```

<a id="sym-696315"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 428 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddNode(TSubclassOf<UK2Node> Function)
```

AST · строки 428–456

```
430 Объявляет — UK2Node* NewNode = NewObject<UK2Node>(GetTransientPackage(), Function.Get());
431 Вызывает NewNode->AllocateDefaultPins()
432 Вызывает NewNode->PostPlacedNewNode()
433 Вызывает ConversionFunctionNodes.Add(NewNode)
435 Объявляет — TArray<UEdGraphPin*> InputPins = UE::MVVM::ConversionFunctionHelper::FindInputPins(NewNode);
436 Если (InputPins.Num() == 0)
438   Завершает вызов без значения
441 Объявляет — UEdGraphPin* OutputPin = UE::MVVM::ConversionFunctionHelper::FindOutputPin(NewNode);
442 Если (OutputPin == nullptr)
444   Завершает вызов без значения
447 Объявляет — TSharedPtr<Private::FFunctionEntry_Node> FunctionItem = Private::FFunctionEntry_Node::Create(Function, OutputPin, MoveTemp(InputPins));
448 Если (FunctionItem)
450   Объявляет — FFunctionContainer& FunctionContainer = ClassOrBlueprintToFunctions.FindOrAdd(FObjectKey(Function.Get()));
451   Вызывает FunctionContainer.Functions.Add(FunctionItem.ToSharedRef())
452   Записывает в FunctionContainer.bIsUserWidget значение false
453   Записывает в FunctionContainer.bIsNode значение true
454   Вызывает check(FunctionContainer.Functions.Num() == 1)
```

<a id="sym-696316"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::RegisterBlueprintCallback

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 458 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::RegisterBlueprintCallback(const UClass * Class)
```

AST · строки 458–473

```
460 Если (UBlueprint* BlueprintAsset = Cast<UBlueprint>(Class->ClassGeneratedBy))
462   Объявляет — UBlueprint::FChangedEvent& OnBPChanged = BlueprintAsset->OnChanged();
463   Объявляет — UBlueprint::FCompiledEvent& OnBPCompiled = BlueprintAsset->OnCompiled();
464   Если (!OnBPChanged.IsBoundToObject(this))
466     Вызывает OnBPChanged.AddRaw(this, &FCollection::HandleBlueprintChanged)
468   Если (!OnBPCompiled.IsBoundToObject(this))
470     Вызывает OnBPCompiled.AddRaw(this, &FCollection::HandleBlueprintChanged)
```

<a id="sym-696317"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::UnegisterBlueprintCallback

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 475 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::UnegisterBlueprintCallback(UObject * ObjectKey)
```

AST · строки 475–482

```
477 Если (UBlueprint* Blueprint = Cast<UBlueprint>(ObjectKey))
479   Вызывает Blueprint->OnChanged().RemoveAll(this)
480   Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-696318"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Rebuild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 484 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Rebuild()
```

Выполняет присваивание bRefreshAll из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 484–487

```
486 Записывает в bRefreshAll значение true
```

<a id="sym-696319"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 489 · function

```
TArray<::UE::MVVM::FConversionFunctionValue> UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions(const UWidgetBlueprint * WidgetBlueprint) const
```

Возвращает результат GetFunctions с аргументами WidgetBlueprint, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает GetFunctions(WidgetBlueprint, nullptr, nullptr)
```

<a id="sym-696320"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 494 · function

```
TArray<::UE::MVVM::FConversionFunctionValue> UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions(const UWidgetBlueprint * WidgetBlueprint,const FProperty * ArgumentType,const FProperty * ReturnType) const
```

AST · строки 494–624

```
496 Вызывает const_cast<FCollection*>(this)->RefreshIfNeeded()
498 Объявляет — const bool bHasArgumentsTest = ArgumentType != nullptr;
499 Объявляет — const bool bHasResultTest = ReturnType != nullptr;
501 Объявляет — TArray<::UE::MVVM::FConversionFunctionValue> Result;
502 Вызывает Result.Reserve(NumberOfFunctions)
504 Вызывает check(WidgetBlueprint)
505 Объявляет — const UClass* WidgetBlueprintClass = WidgetBlueprint->GeneratedClass ? WidgetBlueprint->GeneratedClass : WidgetBlueprint->SkeletonGeneratedClass;
506 Вызывает check(WidgetBlueprintClass)
508 Перебор — for (const auto& FunctionKeyValue : ClassOrBlueprintToFunctions)
510   Если (FunctionKeyValue.Value.bIsUserWidget)
513     Объявляет — const UObject* Object = FunctionKeyValue.Key.ResolveObjectPtr();
514     Если (ensure(Object))
517       Если (const UWidgetBlueprint* WidgetBlueprintKey = Cast<const UWidgetBlueprint>(Object))
519         Объявляет — const UClass* WidgetBlueprintKeyClass = WidgetBlueprintKey->GeneratedClass ? WidgetBlueprintKey->GeneratedClass : WidgetBlueprintKey->SkeletonGeneratedClass;
520         Если (!WidgetBlueprintClass->IsChildOf(WidgetBlueprintKeyClass))
522           Переходит к следующей итерации — continue;
525       Иначе
525         Если (const UClass* ClassKey = Cast<const UClass>(Object))
527           Если (!WidgetBlueprintClass->IsChildOf(ClassKey))
529             Переходит к следующей итерации — continue;
532         Иначе
534           Вызывает ensure(false)
535           Переходит к следующей итерации — continue;
540   Если (!bHasArgumentsTest && !bHasResultTest)
542     Перебор — for (const TSharedRef<FFunctionEntry>& FunctionEntry : FunctionKeyValue.Value.Functions)
544       Вызывает Result.Add(FunctionEntry->ConversionFunctionValue)
547   Иначе
549     Объявляет — FEdGraphPinType ReturnPinType;
550     Если (ReturnType)
552       Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(ReturnType, ReturnPinType)
554     Объявляет — FEdGraphPinType ArgumentPinType;
555     Если (ArgumentType)
557       Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(ArgumentType, ArgumentPinType)
560     Если (!FunctionKeyValue.Value.bIsNode)
562       Перебор — for (const TSharedRef<FFunctionEntry>& FunctionEntryIt : FunctionKeyValue.Value.Functions)
564         Объявляет — const TSharedRef<Private::FFunctionEntry_UFunction>& FunctionEntry = StaticCastSharedRef<Private::FFunctionEntry_UFunction>(FunctionEntryIt);
565         Если (ReturnType && !UE::MVVM::BindingHelper::ArePropertiesCompatible(FunctionEntry->ReturnValue, ReturnType))
567           Переходит к следующей итерации — continue;
570         Если (bHasArgumentsTest)
572           Объявляет — bool bFound = false;
573           Перебор — for (const FProperty* Property : FunctionEntry->Arguments)
575             Если (UE::MVVM::BindingHelper::ArePropertiesCompatible(Property, ArgumentType))
577               Записывает в bFound значение true
578               Выходит из ближайшего цикла или switch — break;
581           Если (!bFound)
583             Переходит к следующей итерации — continue;
587         Вызывает Result.Add(FunctionEntry->ConversionFunctionValue)
590     Иначе
592       Вызывает check(FunctionKeyValue.Value.Functions.Num() == 1)
593       Объявляет — const TSharedRef<Private::FFunctionEntry_Node>& FunctionEntry = StaticCastSharedRef<Private::FFunctionEntry_Node>(FunctionKeyValue.Value.Functions[0]);
594       Объявляет — bool bIgnoreArray = true;
596       Если (ReturnType && !GetDefault<UEdGraphSchema_K2>()->ArePinTypesCompatible(ReturnPinType, FunctionEntry->ReturnValue->PinType, WidgetBlueprintClass, bIgnoreArray))
598         Переходит к следующей итерации — continue;
601       Если (bHasArgumentsTest)
603         Объявляет — bool bFound = false;
604         Перебор — for (const UEdGraphPin* PropertyPinType : FunctionEntry->Arguments)
606           Если (!GetDefault<UEdGraphSchema_K2>()->ArePinTypesCompatible(ArgumentPinType, PropertyPinType->PinType, WidgetBlueprintClass, bIgnoreArray))
608             Записывает в bFound значение true
609             Выходит из ближайшего цикла или switch — break;
612         Если (!bFound)
614           Переходит к следующей итерации — continue;
618       Вызывает Result.Add(FunctionEntry->ConversionFunctionValue)
623 Возвращает Result
```

<a id="sym-696321"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::FindFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 626 · function

```
const TSharedPtr<FFunctionEntry> UE::MVVM::ConversionFunctionLibrary::FCollection::FindFunction(::UE::MVVM::FConversionFunctionValue FunctionValue) const
```

AST · строки 626–666

```
628 Вызывает const_cast<FCollection*>(this)->RefreshIfNeeded()
630 Если (FunctionValue.IsFunction())
632   Объявляет — const UFunction* Function = FunctionValue.GetFunction();
635   Объявляет — const FFunctionContainer* FoundCountainer = nullptr;
636   Если (Function->GetClass()->ClassGeneratedBy)
638     Записывает в FoundCountainer значение ClassOrBlueprintToFunctions.Find(FObjectKey(Function->GetOuterUClass()->ClassGeneratedBy))
640   Иначе
642     Записывает в FoundCountainer значение ClassOrBlueprintToFunctions.Find(FObjectKey(Function->GetOuterUClass()))
644   Если (FoundCountainer == nullptr)
646     Возвращает TSharedPtr<FFunctionEntry>()
649   Перебор — for (const TSharedRef<FFunctionEntry>& Entry : FoundCountainer->Functions)
651     Если (Entry->GetFunction() == Function)
653       Возвращает Entry
657 Иначе
657   Если (FunctionValue.IsNode())
659     Объявляет — TSubclassOf<UK2Node> Function = FunctionValue.GetNode();
661     Объявляет — const FFunctionContainer* FoundCountainer = ClassOrBlueprintToFunctions.Find(FObjectKey(Function.Get()));
662     Возвращает FoundCountainer && FoundCountainer->Functions.Num() == 1 ? FoundCountainer->Functions[0] : TSharedPtr<FFunctionEntry>()
665 Возвращает TSharedPtr<FFunctionEntry>()
```

<a id="sym-696322"></a>

## UE::MVVM::ConversionFunctionLibrary::Private::IsObjectValidForCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 670 · function

```
bool UE::MVVM::ConversionFunctionLibrary::Private::IsObjectValidForCollection(UObject * Object)
```

AST · строки 670–676

```
672 Возвращает Object && !Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor | PKG_ForDiffing) && (Cast<UBlueprint>(Object) || Cast<UClass>(Object)) && Object->IsAsset()
```

<a id="sym-696323"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddObjectToRefresh

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 679 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddObjectToRefresh(UObject * Object)
```

AST · строки 679–685

```
681 Если (Private::IsObjectValidForCollection(Object))
683   Вызывает ObjectToRefresh.Add(FObjectKey(Object))
```

<a id="sym-696324"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 687 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintChanged(UBlueprint * Blueprint)
```

Передаёт управление AddObjectToRefresh с аргументами Blueprint. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает AddObjectToRefresh(Blueprint)
```

<a id="sym-696325"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintUnloaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 692 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintUnloaded(UBlueprint * Blueprint)
```

Передаёт управление AddObjectToRefresh с аргументами Blueprint. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает AddObjectToRefresh(Blueprint)
```

<a id="sym-696326"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectLoaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 697 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectLoaded(UObject * Object)
```

Передаёт управление AddObjectToRefresh с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает AddObjectToRefresh(Object)
```

<a id="sym-696327"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectPendingDelete

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 702 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

AST · строки 702–709

```
704 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
705 Перебор — for (UObject* DeletingObject : ObjectsForDelete)
707   Вызывает AddObjectToRefresh(DeletingObject)
```

<a id="sym-696328"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetAdded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 711 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetAdded(FAssetData const & NewAssetInfo)
```

AST · строки 711–718

```
713 Если (NewAssetInfo.IsAssetLoaded())
715   Объявляет — UObject* AssetObject = NewAssetInfo.GetAsset();
716   Вызывает AddObjectToRefresh(AssetObject)
```

<a id="sym-696329"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRemoved

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 720 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRemoved(FAssetData const & NewAssetInfo)
```

AST · строки 720–727

```
722 Если (NewAssetInfo.IsAssetLoaded())
724   Объявляет — UObject* AssetObject = NewAssetInfo.GetAsset();
725   Вызывает AddObjectToRefresh(AssetObject)
```

<a id="sym-696330"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 729 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRenamed(FAssetData const & NewAssetInfo,const FString & OldName)
```

AST · строки 729–736

```
731 Если (NewAssetInfo.IsAssetLoaded())
733   Объявляет — UObject* AssetObject = NewAssetInfo.GetAsset();
734   Вызывает AddObjectToRefresh(AssetObject)
```

<a id="sym-696331"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleModulesChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 738 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleModulesChanged(FName ModuleName,EModuleChangeReason ModuleChangeReason)
```

AST · строки 738–753

```
740 Выбор ветви — switch (ModuleChangeReason)
742   Ветка EModuleChangeReason::ModuleLoaded
743     Вызывает ModuleToRefresh.Add(ModuleName)
744     Выходит из ближайшего цикла или switch — break;
746   Ветка EModuleChangeReason::ModuleUnloaded
747     Записывает в bRefreshAll значение true
748     Выходит из ближайшего цикла или switch — break;
750   Ветка default
751     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-696332"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleReloadComplete

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.cpp, строка 755 · function

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleReloadComplete(EReloadCompleteReason Reason)
```

Выполняет присваивание bRefreshAll из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 755–758

```
757 Записывает в bRefreshAll значение true
```

<a id="sym-696333"></a>

## UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 31 · prototype

```
UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-696334"></a>

## UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 32 · prototype

```
UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::FFunctionEntry(FConversionFunctionValue Function)
```

[Разбор связанной реализации](symbols-0697.md#sym-696303)

<a id="sym-696335"></a>

## UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 34 · function

```
const::UE::MVVM::FConversionFunctionValue & UE::MVVM::ConversionFunctionLibrary::FFunctionEntry::GetFunction() const
```

Границы Ctags · строки 34–37

```
36 Возвращает ConversionFunctionValue
```

<a id="sym-696336"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::FCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 51 · prototype

```
UE::MVVM::ConversionFunctionLibrary::FCollection::FCollection()
```

[Разбор связанной реализации](symbols-0697.md#sym-696304)

<a id="sym-696337"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::~FCollection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 52 · prototype

```
UE::MVVM::ConversionFunctionLibrary::FCollection::~FCollection()
```

[Разбор связанной реализации](symbols-0697.md#sym-696305)

<a id="sym-696338"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 55 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0697.md#sym-696306)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-696339"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetReferencerName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 56 · prototype

```
FString UE::MVVM::ConversionFunctionLibrary::FCollection::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696307)

<a id="sym-696340"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 60 · prototype

```
TArray<::UE::MVVM::FConversionFunctionValue> UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions(const UWidgetBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696319)

<a id="sym-696341"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 61 · prototype

```
TArray<::UE::MVVM::FConversionFunctionValue> UE::MVVM::ConversionFunctionLibrary::FCollection::GetFunctions(const UWidgetBlueprint * Blueprint,const FProperty * ArgumentType,const FProperty * ReturnType) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696320)

<a id="sym-696342"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::FindFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 63 · prototype

```
const TSharedPtr<FFunctionEntry> UE::MVVM::ConversionFunctionLibrary::FCollection::FindFunction(::UE::MVVM::FConversionFunctionValue) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696321)

<a id="sym-696343"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Rebuild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 66 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Rebuild()
```

[Разбор связанной реализации](symbols-0697.md#sym-696318)

Комментарий исходника

```
Rebuild the library when a setting outside of MVVM changed.
```

<a id="sym-696344"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::RefreshIfNeeded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 69 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::RefreshIfNeeded()
```

[Разбор связанной реализации](symbols-0697.md#sym-696308)

<a id="sym-696345"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Build

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 70 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Build()
```

[Разбор связанной реализации](symbols-0697.md#sym-696311)

<a id="sym-696346"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::Build_Class

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 71 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::Build_Class(const TArray<const UClass * > & AllowClasses,const TArray<const UClass * > & DenyClasses,const UObject * Class)
```

[Разбор связанной реализации](symbols-0697.md#sym-696312)

<a id="sym-696347"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 72 · prototype

```
bool UE::MVVM::ConversionFunctionLibrary::FCollection::IsClassSupported(const TArray<const UClass * > & AllowClasses,const TArray<const UClass * > & DenyClasses,const UClass * Class) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696309)

<a id="sym-696348"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 73 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddClassFunctions(const UClass * Class)
```

[Разбор связанной реализации](symbols-0697.md#sym-696313)

<a id="sym-696349"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 74 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddNode(TSubclassOf<UK2Node> Function)
```

[Разбор связанной реализации](symbols-0697.md#sym-696315)

<a id="sym-696350"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::RegisterBlueprintCallback

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 75 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::RegisterBlueprintCallback(const UClass * Class)
```

[Разбор связанной реализации](symbols-0697.md#sym-696316)

<a id="sym-696351"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::UnegisterBlueprintCallback

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 76 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::UnegisterBlueprintCallback(UObject * Class)
```

[Разбор связанной реализации](symbols-0697.md#sym-696317)

<a id="sym-696352"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::AddObjectToRefresh

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 79 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::AddObjectToRefresh(UObject * Object)
```

[Разбор связанной реализации](symbols-0697.md#sym-696323)

<a id="sym-696353"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 81 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintChanged(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0697.md#sym-696324)

<a id="sym-696354"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintUnloaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 82 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleBlueprintUnloaded(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0697.md#sym-696325)

<a id="sym-696355"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectLoaded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 83 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectLoaded(UObject * NewObject)
```

[Разбор связанной реализации](symbols-0697.md#sym-696326)

<a id="sym-696356"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectPendingDelete

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 84 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleObjectPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

[Разбор связанной реализации](symbols-0697.md#sym-696327)

<a id="sym-696357"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetAdded

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 85 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetAdded(FAssetData const & AssetInfo)
```

[Разбор связанной реализации](symbols-0697.md#sym-696328)

<a id="sym-696358"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRemoved

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 86 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRemoved(FAssetData const & AssetInfo)
```

[Разбор связанной реализации](symbols-0697.md#sym-696329)

<a id="sym-696359"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 87 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleAssetRenamed(FAssetData const & AssetInfo,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696330)

<a id="sym-696360"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleModulesChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 88 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-0697.md#sym-696331)

<a id="sym-696361"></a>

## UE::MVVM::ConversionFunctionLibrary::FCollection::HandleReloadComplete

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionFunctionLibrary.h, строка 89 · prototype

```
void UE::MVVM::ConversionFunctionLibrary::FCollection::HandleReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-0697.md#sym-696332)

<a id="sym-696362"></a>

## UE::MVVM::FConversionHelper::GetBindToDestinationStringFromConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionHelper.cpp, строка 13 · function

```
FString UE::MVVM::FConversionHelper::GetBindToDestinationStringFromConversionFunction(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewConversionFunction * ConversionFunction)
```

AST · строки 13–29

```
15 Объявляет — static const FName NAME_MVVMBindToDestination(TEXT("MVVMBindToDestination"));
16 Объявляет — FString MVVMBindToDestinationString;
17 Если (const UFunction* Function = ConversionFunction->GetConversionFunction().GetFunction(WidgetBlueprint))
19   Записывает в MVVMBindToDestinationString значение Function->GetMetaData(NAME_MVVMBindToDestination)
21 Иначе
21   Если (ConversionFunction->GetConversionFunction().GetType() == EMVVMBlueprintFunctionReferenceType::Node)
23     Если (TSubclassOf<UK2Node> Node = ConversionFunction->GetConversionFunction().GetNode())
25       Записывает в MVVMBindToDestinationString значение Node->GetMetaData(NAME_MVVMBindToDestination)
28 Возвращает MVVMBindToDestinationString
```

<a id="sym-696363"></a>

## UE::MVVM::FConversionHelper::GetBindToDestinationStringFromConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMConversionHelper.h, строка 16 · prototype

```
FString UE::MVVM::FConversionHelper::GetBindToDestinationStringFromConversionFunction(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewConversionFunction * ConversionFunction)
```

[Разбор связанной реализации](symbols-0697.md#sym-696362)

<a id="sym-696364"></a>

## UE::MVVM::BindingEntry::Private::ExportClipboardData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 70 · function

```
bool UE::MVVM::BindingEntry::Private::ExportClipboardData(UMVVMBlueprintView * BlueprintView,const TArray<TSharedPtr<FBindingEntry>> & Entries,FMVVMBindingClipboardData & OutClipboardData)
```

AST · строки 70–137

```
72 Объявляет — TArray<TSharedPtr<FBindingEntry>> EntriesToExport;
73 Вызывает EntriesToExport.Append(Entries)
75 Цикл с условием — while (!EntriesToExport.IsEmpty())
77   Объявляет — TSharedPtr<FBindingEntry> Entry = EntriesToExport.Pop();
79   Выбор ветви — switch (Entry->GetRowType())
81     Ветка FBindingEntry::ERowType::Binding
83       Если (FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(BlueprintView))
85         Объявляет — FMVVMBindingClipboardData::Type Item;
86         Вызывает Item.Set<FMVVMBlueprintViewBinding>(*Binding)
87         Вызывает OutClipboardData.Items.Add(Item)
89       Выходит из ближайшего цикла или switch — break;
91     Ветка FBindingEntry::ERowType::Event
93       Объявляет — FMVVMBindingClipboardData::Type Item;
94       Вызывает Item.Set<UMVVMBlueprintViewEvent*>(Entry->GetEvent())
95       Вызывает OutClipboardData.Items.Add(Item)
96       Выходит из ближайшего цикла или switch — break;
98     Ветка FBindingEntry::ERowType::Condition
100       Объявляет — FMVVMBindingClipboardData::Type Item;
101       Вызывает Item.Set<UMVVMBlueprintViewCondition*>(Entry->GetCondition())
102       Вызывает OutClipboardData.Items.Add(Item)
103       Выходит из ближайшего цикла или switch — break;
105     Ветка FBindingEntry::ERowType::Group
107       Вызывает EntriesToExport.Append(Entry->GetFilteredChildren())
108       Выходит из ближайшего цикла или switch — break;
110     Ветка FBindingEntry::ERowType::BindingParameter
112       Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to copy %s. Parameter Copy/Paste not supported."), *Entry->GetBindingParameterId().ToString())
113       Выходит из ближайшего цикла или switch — break;
115     Ветка FBindingEntry::ERowType::EventParameter
117       Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to copy %s. Parameter Copy/Paste not supported."), *Entry->GetEventParameterId().ToString())
118       Выходит из ближайшего цикла или switch — break;
120     Ветка FBindingEntry::ERowType::ConditionParameter
122       Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to copy %s. Parameter Copy/Paste not supported."), *Entry->GetConditionParameterId().ToString())
123       Выходит из ближайшего цикла или switch — break;
125     Ветка default
127       Выходит из ближайшего цикла или switch — break;
132 Если (const UMVVMWidgetBlueprintExtension_View* Extension = BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View())
134   Записывает в OutClipboardData.Blueprint значение Extension->GetWidgetBlueprint()
136 Возвращает !OutClipboardData.Items.IsEmpty()
```

<a id="sym-696365"></a>

## UE::MVVM::BindingEntry::Private::ImportClipboardData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 139 · function

```
bool UE::MVVM::BindingEntry::Private::ImportClipboardData(UMVVMBlueprintView * BlueprintView,FMVVMBindingClipboardData & OutClipboardData)
```

AST · строки 139–219

```
141 Операция — class FClipboardObjectFactory : public FCustomizableTextObjectFactory { public: FClipboardObjectFactory(FMVVMBindingClipboardData& ClipboardData) : FCustomizableTextObjectFactory(GWarn) , ClipboardData(ClipboardData) {} virtual bool CanCreateClass(UClass* ObjectClass, bool& bOmitSubObjs) const override final { return ObjectClass == UMVVMBlueprintViewEvent::StaticClass() || ObjectClass == UMVVMBlueprintViewCondition::StaticClass() || ObjectClass == UWidgetBlueprint::StaticClass(); } virtual void ProcessConstructedObject(UObject* NewObject) override final { if (NewObject->GetClass() == UWidgetBlueprint::StaticClass()) { ClipboardData.Blueprint = StaticCast<UWidgetBlueprint*>(NewObject); } else if (NewObject->GetClass() == UMVVMBlueprintViewCondition::StaticClass()) { FMVVMBindingClipboardData::Type Item; Item.Set<UMVVMBlueprintViewCondition*>(StaticCast<UMVVMBlueprintViewCondition*>(NewObject)); ClipboardData.Items.Add(Item); } else if (NewObject->GetClass() == UMVVMBlueprintViewEvent::StaticClass()) { FMVVMBindingClipboardData::Type Item; Item.Set<UMVVMBlueprintViewEvent*>(StaticCast<UMVVMBlueprintViewEvent*>(NewObject)); ClipboardData.Items.Add(Item); } else { UE_LOG(LogMVVM, Warning, TEXT("Failed to import binding %s from clipboard"), *(NewObject->GetFName().ToString())); } } private: FMVVMBindingClipboardData& ClipboardData; }
183 Объявляет — FString TextToImport;
184 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
186 Объявляет — FString TextToParse;
187 Вызывает FBase64::Decode(TextToImport, TextToParse)
189 Объявляет — TArray<FString> Items;
190 Вызывает TextToParse.ParseIntoArray(Items, BindingClipboardDelimiter.GetData())
192 Записывает в OutClipboardData.ImportBlueprint значение NewObject<UWidgetBlueprint>()
193 Записывает в OutClipboardData.ImportExtensionView значение NewObject<UMVVMWidgetBlueprintExtension_View>(OutClipboardData.ImportBlueprint)
194 Записывает в OutClipboardData.ImportView значение NewObject<UMVVMBlueprintView>(OutClipboardData.ImportExtensionView )
195 Перебор — for (const FString& ItemText : Items)
197   Объявляет — const FString StructId = TBaseStructure<FMVVMBlueprintViewBinding>::Get()->GetFName().ToString();
198   Если (ItemText.StartsWith(StructId))
200     Вызывает check(ItemText.Len() > StructId.Len())
201     Объявляет — const TCHAR* ItemTextData = &ItemText[StructId.Len()];
203     Объявляет — FMVVMBlueprintViewBinding BindingCopied;
204     Объявляет — FStringOutputDevice ErrorOutput;
205     Вызывает FMVVMBlueprintViewBinding::StaticStruct()->ImportText(ItemTextData, &BindingCopied, BlueprintView, PPF_None, &ErrorOutput, StructId)
207     Объявляет — FMVVMBindingClipboardData::Type Item;
208     Вызывает Item.Set<FMVVMBlueprintViewBinding>(BindingCopied)
209     Вызывает OutClipboardData.Items.Add(Item)
211   Иначе
213     Объявляет — FClipboardObjectFactory Factory(OutClipboardData);
214     Вызывает Factory.ProcessBuffer(OutClipboardData.ImportView, RF_NoFlags, ItemText)
218 Возвращает !OutClipboardData.Items.IsEmpty()
```

<a id="sym-696366"></a>

## UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::FClipboardObjectFactory

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 144 · function

```
UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::FClipboardObjectFactory(FMVVMBindingClipboardData & ClipboardData)
```

AST · строки 144–147

```
145 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , ClipboardData(ClipboardData)
147 Пустое тело функции.
```

<a id="sym-696367"></a>

## UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::CanCreateClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 149 · function

```
bool UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 149–154

```
151 Возвращает ObjectClass == UMVVMBlueprintViewEvent::StaticClass() || ObjectClass == UMVVMBlueprintViewCondition::StaticClass() || ObjectClass == UWidgetBlueprint::StaticClass()
```

<a id="sym-696368"></a>

## UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::ProcessConstructedObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 156 · function

```
void UE::MVVM::BindingEntry::Private::ImportClipboardData::FClipboardObjectFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 156–178

```
158 Если (NewObject->GetClass() == UWidgetBlueprint::StaticClass())
160   Записывает в ClipboardData.Blueprint значение StaticCast<UWidgetBlueprint*>(NewObject)
162 Иначе
162   Если (NewObject->GetClass() == UMVVMBlueprintViewCondition::StaticClass())
164     Объявляет — FMVVMBindingClipboardData::Type Item;
165     Вызывает Item.Set<UMVVMBlueprintViewCondition*>(StaticCast<UMVVMBlueprintViewCondition*>(NewObject))
166     Вызывает ClipboardData.Items.Add(Item)
168   Иначе
168     Если (NewObject->GetClass() == UMVVMBlueprintViewEvent::StaticClass())
170       Объявляет — FMVVMBindingClipboardData::Type Item;
171       Вызывает Item.Set<UMVVMBlueprintViewEvent*>(StaticCast<UMVVMBlueprintViewEvent*>(NewObject))
172       Вызывает ClipboardData.Items.Add(Item)
174     Иначе
176       Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to import binding %s from clipboard"), *(NewObject->GetFName().ToString()))
```

<a id="sym-696369"></a>

## UE::MVVM::BindingEntry::Private::GatherPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 221 · function

```
bool UE::MVVM::BindingEntry::Private::GatherPropertyPath(UWidgetBlueprint * WidgetBlueprint,UStruct * Struct,const FMVVMBlueprintPropertyPath & PathToFind,UClass * ContextClass,FMVVMBlueprintPropertyPath & OutputPath)
```

AST · строки 221–261

```
223 Перебор — for (const FMVVMBlueprintFieldPath& Path : PathToFind.GetFieldPaths())
225   Объявляет — bool bFound = false;
227   Если (Struct != nullptr)
229     Объявляет — const FName PropertyName = Path.GetFieldName(ContextClass);
230     Если (const FProperty* Property = Struct->FindPropertyByName(PropertyName))
232       Записывает в bFound значение true
233       Вызывает OutputPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Property))
235       Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
237         Записывает в Struct значение ObjectProperty->PropertyClass.Get()
239       Иначе
239         Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
241           Записывает в Struct значение StructProperty->Struct.Get()
244     Иначе
244       Если (const UClass* Class = dynamic_cast<UClass*>(Struct))
246         Если (const UFunction* Function = Class->FindFunctionByName(PropertyName))
248           Записывает в bFound значение true
249           Вызывает OutputPath.AppendPropertyPath(WidgetBlueprint, UE::MVVM::FMVVMConstFieldVariant(Function))
254   Если (!bFound)
256     Возвращает false
260 Возвращает true
```

<a id="sym-696370"></a>

## UE::MVVM::BindingEntry::Private::TryGetCommonPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 266 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::BindingEntry::Private::TryGetCommonPropertyPath(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,const FMVVMBlueprintPropertyPath & TargetPath,const FMVVMBlueprintPropertyPath & DesiredPath)
```

AST · строки 266–321

```
268 Объявляет — FMVVMBlueprintPropertyPath NewPath = TargetPath;
269 Вызывает NewPath.ResetPropertyPath()
271 Объявляет — UClass* ContextClass = WidgetBlueprint->SkeletonGeneratedClass ? WidgetBlueprint->SkeletonGeneratedClass : WidgetBlueprint->GeneratedClass;
273 Выбор ветви — switch (TargetPath.GetSource(WidgetBlueprint))
275   Ветка EMVVMBlueprintFieldPathSource::SelfContext
278     Если (TargetPath.GetSource(WidgetBlueprint) == DesiredPath.GetSource(WidgetBlueprint))
280       Перебор — for (const FMVVMBlueprintFieldPath& Path : DesiredPath.GetFieldPaths())
282         Вызывает NewPath.AppendPropertyPath(WidgetBlueprint, Path.GetField(ContextClass))
284       Выходит из ближайшего цикла или switch — break;
286     Иначе
288       Объявляет — UClass* TargetClass = WidgetBlueprint->GeneratedClass.Get();
289       Если (!GatherPropertyPath(WidgetBlueprint, TargetClass, DesiredPath, ContextClass, NewPath))
291         Записывает в NewPath значение TargetPath
294     Выходит из ближайшего цикла или switch — break;
296   Ветка EMVVMBlueprintFieldPathSource::Widget
298     Если (UWidget* Widget = WidgetBlueprint->WidgetTree->FindWidget(TargetPath.GetWidgetName()))
300       Объявляет — UClass* TargetClass = Widget->GetClass();
301       Если (!GatherPropertyPath(WidgetBlueprint, TargetClass, DesiredPath, ContextClass, NewPath))
303         Записывает в NewPath значение TargetPath
306     Выходит из ближайшего цикла или switch — break;
308   Ветка EMVVMBlueprintFieldPathSource::ViewModel
310     Вызывает UE_LOG(LogMVVM, Error, TEXT("MVVM: View Bindings does not support ViewModel properties as destination bindings"))
311     Выходит из ближайшего цикла или switch — break;
313   Ветка default
316     Выходит из ближайшего цикла или switch — break;
320 Возвращает NewPath
```

<a id="sym-696371"></a>

## UE::MVVM::BindingEntry::Private::MigratePropertyPathSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 323 · function

```
FMVVMBlueprintPropertyPath UE::MVVM::BindingEntry::Private::MigratePropertyPathSource(const UMVVMBlueprintView * TargetBlueprintView,const UMVVMBlueprintView * SourceBlueprintView,const FMVVMBlueprintPropertyPath & SourcePropertyPath)
```

AST · строки 323–375

```
325 Если (!ensure(SourceBlueprintView) || !ensure(TargetBlueprintView))
327   Возвращает SourcePropertyPath
331 Если (SourceBlueprintView->GetFullName() == TargetBlueprintView->GetFullName())
333   Возвращает SourcePropertyPath
337 Объявляет — UWidgetBlueprint* SourceWidgetBlueprint = SourceBlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View() ? SourceBlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint() : nullptr;
338 Если (!ensureMsgf(SourceWidgetBlueprint != nullptr, TEXT("MVVM: Failed to migrate source property path")))
340   Возвращает SourcePropertyPath
343 Объявляет — FMVVMBlueprintPropertyPath TargetPath = SourcePropertyPath;
345 Выбор ветви — switch(SourcePropertyPath.GetSource(SourceWidgetBlueprint))
347   Ветка EMVVMBlueprintFieldPathSource::ViewModel
350     Вызывает TargetPath.ResetSource()
352     Объявляет — const FMVVMBlueprintViewModelContext* SourceViewModel = SourceBlueprintView->FindViewModel(SourcePropertyPath.GetViewModelId());
353     Если (SourceViewModel == nullptr)
355       Вызывает UE_LOG(LogMVVM, Warning, TEXT("MVVM: Failed to find source viewmodel for source property path %s"), *(SourcePropertyPath.ToString(SourceWidgetBlueprint, true, false)))
356       Возвращает TargetPath
359     Если (const FMVVMBlueprintViewModelContext* TargetViewModel = TargetBlueprintView->FindViewModel(SourceViewModel->GetViewModelName()))
361       Вызывает TargetPath.SetViewModelId(TargetViewModel->GetViewModelId())
363     Выходит из ближайшего цикла или switch — break;
365   Ветка EMVVMBlueprintFieldPathSource::SelfContext
366   Ветка EMVVMBlueprintFieldPathSource::Widget
367   Ветка EMVVMBlueprintFieldPathSource::None
371     Выходит из ближайшего цикла или switch — break;
374 Возвращает TargetPath
```

<a id="sym-696372"></a>

## UE::MVVM::BindingEntry::Private::FindMVVMBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 377 · function

```
const UMVVMBlueprintView * UE::MVVM::BindingEntry::Private::FindMVVMBlueprintView(const UBlueprint * Blueprint)
```

AST · строки 377–388

```
379 Перебор — for (const UBlueprintExtension* Extension : Blueprint->GetExtensions())
381   Если (Extension && Extension->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass())
383     Объявляет — const UMVVMWidgetBlueprintExtension_View* ExtensionView = StaticCast<const UMVVMWidgetBlueprintExtension_View*>(Extension);
384     Возвращает ExtensionView->GetBlueprintView()
387 Возвращает nullptr
```

<a id="sym-696373"></a>

## UE::MVVM::BindingEntry::FRowHelper::GatherAllChildBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 391 · function

```
void UE::MVVM::BindingEntry::FRowHelper::GatherAllChildBindings(UMVVMBlueprintView * BlueprintView,const TConstArrayView<TSharedPtr<FBindingEntry>> Entries,TArray<FGuid> & OutBindingIds,TArray<UMVVMBlueprintViewEvent * > & OutEvents,TArray<UMVVMBlueprintViewCondition * > & OutConditions,bool bRecurse)
```

AST · строки 391–427

```
393 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : Entries)
395   Если (Entry->GetRowType() == FBindingEntry::ERowType::Binding)
397     Объявляет — const FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(BlueprintView);
398     Если (Binding != nullptr)
400       Вызывает OutBindingIds.AddUnique(Binding->BindingId)
404   Если (Entry->GetRowType() == FBindingEntry::ERowType::Event)
406     Объявляет — UMVVMBlueprintViewEvent* Event = Entry->GetEvent();
407     Если (Event)
409       Вызывает OutEvents.AddUnique(Event)
413   Если (Entry->GetRowType() == FBindingEntry::ERowType::Condition)
415     Объявляет — UMVVMBlueprintViewCondition* Condition = Entry->GetCondition();
416     Если (Condition)
418       Вызывает OutConditions.AddUnique(Condition)
422   Если (bRecurse)
424     Вызывает GatherAllChildBindings(BlueprintView, Entry->GetAllChildren(), OutBindingIds, OutEvents, OutConditions, bRecurse)
```

<a id="sym-696374"></a>

## UE::MVVM::BindingEntry::FRowHelper::DeleteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 429 · function

```
void UE::MVVM::BindingEntry::FRowHelper::DeleteEntries(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Selection)
```

AST · строки 429–489

```
431 Если (WidgetBlueprint && BlueprintView)
433   Объявляет — TArray<FGuid> BindingIdsToRemove;
434   Объявляет — TArray<UMVVMBlueprintViewEvent*> EventsToRemove;
435   Объявляет — TArray<UMVVMBlueprintViewCondition*> ConditionsToRemove;
436   Вызывает GatherAllChildBindings(BlueprintView, Selection, BindingIdsToRemove, EventsToRemove, ConditionsToRemove)
438   Если (BindingIdsToRemove.Num() == 0 && EventsToRemove.Num() == 0 && ConditionsToRemove.Num() == 0)
440     Завершает вызов без значения
443   Объявляет — TArray<FText> BindingDisplayNames;
444   Перебор — for (const FGuid& BindingId : BindingIdsToRemove)
446     Если (FMVVMBlueprintViewBinding* Binding = BlueprintView->GetBinding(BindingId))
448       Вызывает BindingDisplayNames.Add(FText::FromString(Binding->GetDisplayNameString(WidgetBlueprint)))
451   Перебор — for (const UMVVMBlueprintViewEvent* Event : EventsToRemove)
453     Вызывает BindingDisplayNames.Add(Event->GetDisplayName(true))
455   Перебор — for (const UMVVMBlueprintViewCondition* Condition : ConditionsToRemove)
457     Вызывает BindingDisplayNames.Add(Condition->GetDisplayName(true))
460   Объявляет — const FText Message = FText::Format(BindingDisplayNames.Num() == 1 ? LOCTEXT("ConfirmDeleteSingle", "Are you sure that you want to delete this binding/event?\n\n{1}") : LOCTEXT("ConfirmDeleteMultiple", "Are you sure that you want to delete these {0} bindings/events?\n\n{1}"), BindingDisplayNames.Num(), FText::Join(FText::FromString("\n"), BindingDisplayNames));
466   Объявляет — const FText Title = LOCTEXT("DeleteBindings", "Delete Bindings?");
467   Если (FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, Message, Title) == EAppReturnType::Yes)
469     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteBindingsTransaction", "Delete Bindings"));
470     Вызывает BlueprintView->Modify()
472     Перебор — for (const FGuid& BindingId : BindingIdsToRemove)
474       Если (FMVVMBlueprintViewBinding* Binding = BlueprintView->GetBinding(BindingId))
476         Вызывает BlueprintView->RemoveBinding(Binding)
479     Перебор — for (UMVVMBlueprintViewEvent* Event : EventsToRemove)
481       Вызывает BlueprintView->RemoveEvent(Event)
483     Перебор — for (UMVVMBlueprintViewCondition* Condition : ConditionsToRemove)
485       Вызывает BlueprintView->RemoveCondition(Condition)
```

<a id="sym-696375"></a>

## UE::MVVM::BindingEntry::FRowHelper::DuplicateEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 491 · function

```
void UE::MVVM::BindingEntry::FRowHelper::DuplicateEntries(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Selection,TArray<const TSharedPtr<FBindingEntry>> & OutSelection)
```

AST · строки 491–543

```
493 Если (WidgetBlueprint && BlueprintView)
495   Объявляет — TArray<FGuid> BindingIdsToDuplicate;
496   Объявляет — TArray<UMVVMBlueprintViewEvent*> EventsToDuplicate;
497   Объявляет — TArray<UMVVMBlueprintViewCondition*> ConditionsToDuplicate;
498   Вызывает GatherAllChildBindings(BlueprintView, Selection, BindingIdsToDuplicate, EventsToDuplicate, ConditionsToDuplicate, false)
500   Если (BindingIdsToDuplicate.Num() == 0 && EventsToDuplicate.Num() == 0 && ConditionsToDuplicate.Num() == 0)
502     Завершает вызов без значения
505   Вызывает OutSelection.Reserve(Selection.Num())
507   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateBindingsTransaction", "Duplicate Bindings"));
508   Вызывает BlueprintView->Modify()
510   Перебор — for (const FGuid& BindingId : BindingIdsToDuplicate)
512     Если (FMVVMBlueprintViewBinding* Binding = BlueprintView->GetBinding(BindingId))
514       Объявляет — const FMVVMBlueprintViewBinding* NewBinding = BlueprintView->DuplicateBinding(Binding);
516       Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
517       Вызывает NewEntry->SetBindingId(NewBinding->BindingId)
519       Вызывает OutSelection.Add(NewEntry)
523   Перебор — for (UMVVMBlueprintViewEvent* Event : EventsToDuplicate)
525     Объявляет — UMVVMBlueprintViewEvent* NewEvent = BlueprintView->DuplicateEvent(Event);
527     Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
528     Вызывает NewEntry->SetEvent(NewEvent)
530     Вызывает OutSelection.Add(NewEntry)
533   Перебор — for (UMVVMBlueprintViewCondition* Condition : ConditionsToDuplicate)
535     Объявляет — UMVVMBlueprintViewCondition* NewCondition = BlueprintView->DuplicateCondition(Condition);
537     Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
538     Вызывает NewEntry->SetCondition(NewCondition)
540     Вызывает OutSelection.Add(NewEntry)
```

<a id="sym-696376"></a>

## UE::MVVM::BindingEntry::FRowHelper::CopyEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 545 · function

```
void UE::MVVM::BindingEntry::FRowHelper::CopyEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,const TArray<TSharedPtr<FBindingEntry>> & Entries)
```

AST · строки 545–675

```
547 Если (WidgetBlueprint == nullptr || BlueprintView == nullptr || Entries.IsEmpty())
549   Завершает вызов без значения
552 Объявляет — FMVVMBindingClipboardData ClipboardData;
553 Если (!Private::ExportClipboardData(BlueprintView, Entries, ClipboardData))
555   Завершает вызов без значения
558 Объявляет — FString CopyText;
560 Если (ClipboardData.Blueprint != nullptr)
562   Объявляет — FStringOutputDevice Output;
563   Объявляет — const FExportObjectInnerContext Context;
565   Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
566   Вызывает UExporter::ExportToOutputDevice(&Context, ClipboardData.Blueprint, nullptr, Output, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ClipboardData.Blueprint->GetOuter())
568   Если (Output.IsEmpty())
570     Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to export mvvm view for copy"))
572   Иначе
574     Вызывает CopyText.Append(*Output)
578 Перебор — for (FMVVMBindingClipboardData::Type Item : ClipboardData.Items)
580   Объявляет — bool bFailed = false;
581   Объявляет — UScriptStruct* Struct = nullptr;
582   Объявляет — const void* StructData = nullptr;
583   Объявляет — UObject* Object = nullptr;
585   Если (Item.IsType<FMVVMBlueprintViewBinding>())
587     Объявляет — FMVVMBlueprintViewBinding* Binding = &Item.Get<FMVVMBlueprintViewBinding>();
588     Вызывает Binding->Conversion.SavePinValues(WidgetBlueprint)
590     Записывает в StructData значение Binding
591     Записывает в Struct значение FMVVMBlueprintViewBinding::StaticStruct()
593   Иначе
593     Если (Item.IsType<UMVVMBlueprintViewCondition*>())
595       Объявляет — UMVVMBlueprintViewCondition* Condition = Item.Get<UMVVMBlueprintViewCondition*>();
596       Вызывает Condition->SavePinValues()
598       Записывает в Object значение Condition
600     Иначе
600       Если (Item.IsType<UMVVMBlueprintViewEvent*>())
602         Объявляет — UMVVMBlueprintViewEvent* Event = Item.Get<UMVVMBlueprintViewEvent*>();
603         Вызывает Event->SavePinValues()
605         Записывает в Object значение Event
608   Если (Struct != nullptr && StructData != nullptr)
610     Объявляет — FString Text;
611     Вызывает Struct->ExportText(Text, StructData, nullptr, BlueprintView, PPF_None, nullptr)
613     Если (Text.IsEmpty())
615       Записывает в bFailed значение true
616       Переходит к следующей итерации — continue;
619     Если (!CopyText.IsEmpty())
621       Вызывает CopyText.Append(Private::BindingClipboardDelimiter)
625     Вызывает CopyText.Append(Struct->GetFName().ToString())
626     Вызывает CopyText.Append(Text)
628   Иначе
628     Если (Object != nullptr)
630       Объявляет — FStringOutputDevice Output;
631       Объявляет — const FExportObjectInnerContext Context;
633       Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
634       Вызывает UExporter::ExportToOutputDevice(&Context, Object, nullptr, Output, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Object->GetOuter())
636       Если (Output.IsEmpty())
638         Записывает в bFailed значение true
639         Переходит к следующей итерации — continue;
642       Если (!CopyText.IsEmpty())
644         Вызывает CopyText.Append(Private::BindingClipboardDelimiter)
647       Вызывает CopyText.Append(*Output)
650   Если (bFailed)
652     Если (Item.IsType<FMVVMBlueprintViewBinding>())
654       Объявляет — const FMVVMBlueprintViewBinding& Binding = Item.Get<FMVVMBlueprintViewBinding>();
655       Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to export binding %s for copy"), *(Binding.GetDisplayNameString(WidgetBlueprint, true)))
657     Иначе
657       Если (Item.IsType<UMVVMBlueprintViewCondition*>())
659         Объявляет — UMVVMBlueprintViewCondition* Condition = Item.Get<UMVVMBlueprintViewCondition*>();
660         Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to export condition %s for copy"), *(Condition->GetDisplayName(true).ToString()))
662       Иначе
662         Если (Item.IsType<UMVVMBlueprintViewEvent*>())
664           Объявляет — UMVVMBlueprintViewEvent* Event = Item.Get<UMVVMBlueprintViewEvent*>();
665           Вызывает UE_LOG(LogMVVM, Warning, TEXT("Failed to export event %s for copy"), *(Event->GetDisplayName(true).ToString()))
670 Если (!CopyText.IsEmpty())
672   Объявляет — FString Encoded = FBase64::Encode(CopyText);
673   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Encoded)
```

<a id="sym-696377"></a>

## UE::MVVM::BindingEntry::FRowHelper::PasteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 677 · function

```
void UE::MVVM::BindingEntry::FRowHelper::PasteEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,const TArray<TSharedPtr<FBindingEntry>> & Entries)
```

AST · строки 677–828

```
683 Если (WidgetBlueprint == nullptr || BlueprintView == nullptr)
685   Завершает вызов без значения
688 Объявляет — FMVVMBindingClipboardData ClipboardData;
689 Вызывает Private::ImportClipboardData(BlueprintView, ClipboardData)
691 Если (Entries.IsEmpty())
694   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteBindingsTransaction", "Paste Bindings"));
695   Вызывает BlueprintView->Modify()
697   Перебор — for (const FMVVMBindingClipboardData::Type& Item : ClipboardData.Items)
699     Если (Item.IsType<FMVVMBlueprintViewBinding>())
701       Объявляет — const FMVVMBlueprintViewBinding& Binding = Item.Get<FMVVMBlueprintViewBinding>();
702       Объявляет — const FMVVMBlueprintViewBinding* NewBinding = BlueprintView->DuplicateBinding(&Binding);
704       Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
705       Вызывает NewEntry->SetBindingId(NewBinding->BindingId)
707     Иначе
707       Если (Item.IsType<UMVVMBlueprintViewCondition*>())
709         Объявляет — UMVVMBlueprintViewCondition* Condition = Item.Get<UMVVMBlueprintViewCondition*>();
710         Объявляет — UMVVMBlueprintViewCondition* NewCondition = BlueprintView->DuplicateCondition(Condition);
712         Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
713         Вызывает NewEntry->SetCondition(NewCondition)
715       Иначе
715         Если (Item.IsType<UMVVMBlueprintViewEvent*>())
717           Объявляет — UMVVMBlueprintViewEvent* Event = Item.Get<UMVVMBlueprintViewEvent*>();
718           Объявляет — UMVVMBlueprintViewEvent* NewEvent = BlueprintView->DuplicateEvent(Event);
720           Объявляет — TSharedPtr<FBindingEntry> NewEntry = MakeShared<FBindingEntry>();
721           Вызывает NewEntry->SetEvent(NewEvent)
724   Завершает вызов без значения
727 Если (Entries.Num() != 1 || ClipboardData.Items.Num() != 1)
729   Вызывает UE_LOG(LogMVVM, Warning, TEXT("Copy/Pasting into multiple entries is not supported."))
730   Завершает вызов без значения
733 Объявляет — const TSharedPtr<FBindingEntry> Entry = Entries.Last();
734 Объявляет — const FMVVMBindingClipboardData::Type& ClipboardItem = ClipboardData.Items.Last();
735 Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
737 Объявляет — const UMVVMBlueprintView* ClipboardBlueprintView = Private::FindMVVMBlueprintView(ClipboardData.Blueprint);
739 Если (ClipboardItem.IsType<FMVVMBlueprintViewBinding>())
741   Если (Entry->GetRowType() != FBindingEntry::ERowType::Binding)
743     Вызывает UE_LOG(LogMVVM, Error, TEXT("Failed to paste into Property Binding, mismatched types."))
744     Завершает вызов без значения
747   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteBindingTransaction", "Paste Binding"));
748   Вызывает BlueprintView->Modify()
750   Объявляет — const FMVVMBlueprintViewBinding& BindingToPaste = ClipboardItem.Get<FMVVMBlueprintViewBinding>();
752   Объявляет — FMVVMBlueprintViewBinding* BindingSelected = Entry->GetBinding(BlueprintView);
753   Записывает в BindingSelected->BindingType значение BindingToPaste.BindingType
754   Записывает в BindingSelected->SourcePath значение Private::MigratePropertyPathSource(BlueprintView, ClipboardBlueprintView, BindingToPaste.SourcePath)
757   Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = BindingToPaste.Conversion.SourceToDestinationConversion)
759     Записывает в BindingSelected->Conversion.SourceToDestinationConversion значение DuplicateObject<UMVVMBlueprintViewConversionFunction>(ConversionFunction, WidgetBlueprint)
760     Вызывает BindingSelected->Conversion.SourceToDestinationConversion->RecreateWrapperGraph(WidgetBlueprint)
763   Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = BindingToPaste.Conversion.DestinationToSourceConversion)
765     Записывает в BindingSelected->Conversion.DestinationToSourceConversion значение DuplicateObject<UMVVMBlueprintViewConversionFunction>(ConversionFunction, WidgetBlueprint)
766     Вызывает BindingSelected->Conversion.DestinationToSourceConversion->RecreateWrapperGraph(WidgetBlueprint)
769   Объявляет — const FMVVMBlueprintPropertyPath& DesiredPath = BindingToPaste.DestinationPath;
770   Объявляет — const FMVVMBlueprintPropertyPath& TargetPath = BindingSelected->DestinationPath;
771   Объявляет — const FMVVMBlueprintPropertyPath NewPath = Private::TryGetCommonPropertyPath(WidgetBlueprint, BlueprintView, TargetPath, DesiredPath);
773   Вызывает EditorSubsystem->SetDestinationPathForBinding(WidgetBlueprint, *BindingSelected, NewPath, false)
775   Вызывает BlueprintView->OnBindingsUpdated.Broadcast()
777 Иначе
777   Если (ClipboardItem.IsType<UMVVMBlueprintViewCondition*>())
779     Если (Entry->GetRowType() != FBindingEntry::ERowType::Condition)
781       Вызывает UE_LOG(LogMVVM, Error, TEXT("Failed to paste into Condition, mismatched types."))
782       Завершает вызов без значения
785     Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteConditionTransaction", "Paste Condition"));
786     Вызывает BlueprintView->Modify()
789     Объявляет — UMVVMBlueprintViewCondition* ConditionSelected = Entry->GetCondition();
790     Объявляет — UMVVMBlueprintViewCondition* ConditionToPaste = ClipboardItem.Get<UMVVMBlueprintViewCondition*>();
791     Объявляет — UMVVMBlueprintViewCondition* NewCondition = DuplicateObject<UMVVMBlueprintViewCondition>(ConditionToPaste, BlueprintView);
793     Объявляет — FMVVMBlueprintPropertyPath ConditionPathMigrated = Private::MigratePropertyPathSource(BlueprintView, ClipboardBlueprintView, ConditionSelected->GetConditionPath());
796     Вызывает NewCondition->SetConditionPath(ConditionPathMigrated)
797     Вызывает NewCondition->SetOperation(ConditionSelected->GetOperation())
798     Вызывает NewCondition->SetOperationValue(ConditionSelected->GetOperationValue())
799     Вызывает NewCondition->SetOperationMaxValue(ConditionSelected->GetOperationMaxValue())
801     Вызывает BlueprintView->ReplaceCondition(ConditionSelected, NewCondition)
803   Иначе
803     Если (ClipboardItem.IsType<UMVVMBlueprintViewEvent*>())
805       Если (Entry->GetRowType() != FBindingEntry::ERowType::Event)
807         Вызывает UE_LOG(LogMVVM, Error, TEXT("Failed to paste into Event, mismatched types."))
808         Завершает вызов без значения
811       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteEventTransaction", "Paste Event"));
812       Вызывает BlueprintView->Modify()
815       Объявляет — UMVVMBlueprintViewEvent* EventSelected = Entry->GetEvent();
816       Объявляет — UMVVMBlueprintViewEvent* EventToPaste = ClipboardItem.Get<UMVVMBlueprintViewEvent*>();
817       Объявляет — UMVVMBlueprintViewEvent* NewEvent = DuplicateObject<UMVVMBlueprintViewEvent>(EventToPaste, BlueprintView);
819       Объявляет — const FMVVMBlueprintPropertyPath EventPathMigrated = Private::MigratePropertyPathSource(BlueprintView, ClipboardBlueprintView, EventSelected->GetEventPath());
822       Вызывает NewEvent->SetEventPath(EventPathMigrated)
823       Вызывает NewEvent->RecreateWrapperGraph()
824       Вызывает NewEvent->UpdatePinValues()
826       Вызывает BlueprintView->ReplaceEvent(EventSelected, NewEvent)
```

<a id="sym-696378"></a>

## UE::MVVM::BindingEntry::FRowHelper::HasBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 830 · function

```
bool UE::MVVM::BindingEntry::FRowHelper::HasBlueprintGraph(UMVVMBlueprintView * BlueprintView,const TSharedPtr<FBindingEntry> Entry)
```

AST · строки 830–861

```
832 Если (!Entry.IsValid())
834   Возвращает false
837 Если (Entry->GetRowType() == FBindingEntry::ERowType::Binding)
839   Если (FMVVMBlueprintViewBinding* ViewBinding = Entry->GetBinding(BlueprintView))
841     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunctionA = ViewBinding->Conversion.GetConversionFunction(true);
842     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunctionB = ViewBinding->Conversion.GetConversionFunction(false);
843     Возвращает ConversionFunctionA != nullptr || ConversionFunctionB != nullptr
846 Иначе
846   Если (Entry->GetRowType() == FBindingEntry::ERowType::Event)
848     Если (UMVVMBlueprintViewEvent* Event = Entry->GetEvent())
850       Возвращает Event->GetWrapperGraph() != nullptr
853   Иначе
853     Если (Entry->GetRowType() == FBindingEntry::ERowType::Condition)
855       Если (UMVVMBlueprintViewCondition* Condition = Entry->GetCondition())
857         Возвращает Condition->GetWrapperGraph() != nullptr
860 Возвращает false
```

<a id="sym-696379"></a>

## UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 863 · function

```
void UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph(FBlueprintEditor * BlueprintEditor,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Entries)
```

AST · строки 863–915

```
865 Объявляет — auto ShowGraph = [WidgetBlueprint, BlueprintEditor](UEdGraph* Graph) { if (Graph && BlueprintEditor) { if (Graph->HasAnyFlags(RF_Transient)) { BlueprintEditor->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode); BlueprintEditor->OpenDocument(Graph, FDocumentTracker::OpenNewDocument); } else { FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Graph); } } };
881 Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
882 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : Entries)
884   Если (Entry->GetRowType() == FBindingEntry::ERowType::Binding)
886     Если (FMVVMBlueprintViewBinding* ViewBinding = Entry->GetBinding(BlueprintView))
888       Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunctionA = ViewBinding->Conversion.GetConversionFunction(true);
889       Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunctionB = ViewBinding->Conversion.GetConversionFunction(false);
890       Если (ConversionFunctionA)
892         Вызывает ShowGraph(ConversionFunctionA->GetWrapperGraph())
894       Если (ConversionFunctionB)
896         Вызывает ShowGraph(ConversionFunctionB->GetWrapperGraph())
900   Иначе
900     Если (Entry->GetRowType() == FBindingEntry::ERowType::Event)
902       Если (UMVVMBlueprintViewEvent* Event = Entry->GetEvent())
904         Вызывает ShowGraph(Event->GetWrapperGraph())
907     Иначе
907       Если (Entry->GetRowType() == FBindingEntry::ERowType::Condition)
909         Если (UMVVMBlueprintViewCondition* Condition = Entry->GetCondition())
911           Вызывает ShowGraph(Condition->GetWrapperGraph())
```

<a id="sym-696380"></a>

## UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph::__anoncce1b4940102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 866 · function

```
UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph::__anoncce1b4940102(UEdGraph* Graph)
```

Лямбда AST · строки 866–879

```
865 Захват лямбды — [WidgetBlueprint, BlueprintEditor]
867 Если (Graph && BlueprintEditor)
869   Если (Graph->HasAnyFlags(RF_Transient))
871     Вызывает BlueprintEditor->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
872     Вызывает BlueprintEditor->OpenDocument(Graph, FDocumentTracker::OpenNewDocument)
874   Иначе
876     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Graph)
```

<a id="sym-696381"></a>

## UE::MVVM::BindingEntry::FRowHelper::DropFieldSelector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 917 · function

```
TOptional<FMVVMBlueprintPropertyPath> UE::MVVM::BindingEntry::FRowHelper::DropFieldSelector(const UWidgetBlueprint * WidgetBlueprint,const FDragDropEvent & DragDropEvent,bool bIsSource)
```

AST · строки 917–987

```
919 Если (WidgetBlueprint == nullptr)
921   Возвращает TOptional<FMVVMBlueprintPropertyPath>()
924 Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
925 Если (!DragDropOp.IsValid())
927   Возвращает TOptional<FMVVMBlueprintPropertyPath>()
930 Если (DragDropOp->IsOfType<FViewModelFieldDragDropOp>())
933   Объявляет — TSharedPtr<FViewModelFieldDragDropOp> ViewModelFieldDragDropOp = DragDropEvent.GetOperationAs<FViewModelFieldDragDropOp>();
934   Если (!bIsSource || !ViewModelFieldDragDropOp->ViewModelId.IsValid())
936     Возвращает TOptional<FMVVMBlueprintPropertyPath>()
939   Объявляет — UWidgetBlueprint* DragDropWidgetBP = ViewModelFieldDragDropOp->WidgetBP.Get();
940   Если (WidgetBlueprint != DragDropWidgetBP)
942     Возвращает TOptional<FMVVMBlueprintPropertyPath>()
945   Объявляет — TArray<FFieldVariant> FieldPath = ViewModelFieldDragDropOp->DraggedField;
946   Объявляет — FMVVMBlueprintPropertyPath PropertyPath;
947   Перебор — for (const FFieldVariant& Field : FieldPath)
949     Вызывает PropertyPath.AppendPropertyPath(WidgetBlueprint, FMVVMConstFieldVariant(Field))
952   Объявляет — UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
953   Вызывает PropertyPath.SetViewModelId(ViewModelFieldDragDropOp->ViewModelId)
954   Возвращает PropertyPath
956 Иначе
956   Если (DragDropOp->IsOfType<FWidgetPropertyDragDropOp>())
958     Объявляет — TSharedPtr<FWidgetPropertyDragDropOp> WidgetPropertyDragDropOp = DragDropEvent.GetOperationAs<FWidgetPropertyDragDropOp>();
960     Объявляет — UWidgetBlueprint* DragDropWidgetBP = WidgetPropertyDragDropOp->WidgetBP.Get();
961     Объявляет — UWidget* OwnerWidgetPtr = WidgetPropertyDragDropOp->OwnerWidget.Get();
962     Если (WidgetBlueprint != DragDropWidgetBP || OwnerWidgetPtr == nullptr)
964       Возвращает TOptional<FMVVMBlueprintPropertyPath>()
967     Объявляет — TArray<FFieldVariant> FieldPath = WidgetPropertyDragDropOp->DraggedPropertyPath;
968     Объявляет — FMVVMBlueprintPropertyPath PropertyPath;
969     Перебор — for (const FFieldVariant& Field : FieldPath)
971       Вызывает PropertyPath.AppendPropertyPath(WidgetBlueprint, FMVVMConstFieldVariant(Field))
974     Если (OwnerWidgetPtr->GetClass() == WidgetBlueprint->GeneratedClass)
976       Вызывает PropertyPath.SetSelfContext()
978     Иначе
980       Вызывает PropertyPath.SetWidgetName(OwnerWidgetPtr->GetFName())
983     Возвращает PropertyPath
986 Возвращает TOptional<FMVVMBlueprintPropertyPath>()
```

<a id="sym-696382"></a>

## UE::MVVM::BindingEntry::FRowHelper::DragOverFieldSelector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 989 · function

```
FReply UE::MVVM::BindingEntry::FRowHelper::DragOverFieldSelector(const UWidgetBlueprint * WidgetBlueprint,const FDragDropEvent & DragDropEvent,bool bIsSource)
```

AST · строки 989–1025

```
991 Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
992 Если (!DragDropOp.IsValid())
994   Возвращает FReply::Unhandled()
998 Если (DragDropOp->IsOfType<FViewModelFieldDragDropOp>() && bIsSource)
1000   Объявляет — TSharedPtr<FViewModelFieldDragDropOp> ViewModelFieldDragDropOp = DragDropEvent.GetOperationAs<FViewModelFieldDragDropOp>();
1002   Объявляет — UWidgetBlueprint* DragDropWidgetBP = ViewModelFieldDragDropOp->WidgetBP.Get();
1003   Если (DragDropWidgetBP == WidgetBlueprint)
1005     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
1008 Иначе
1008   Если (DragDropOp->IsOfType<FWidgetPropertyDragDropOp>())
1010     Объявляет — TSharedPtr<FWidgetPropertyDragDropOp> WidgetPropertyDragDropOp = DragDropEvent.GetOperationAs<FWidgetPropertyDragDropOp>();
1012     Объявляет — UWidgetBlueprint* DragDropWidgetBP = WidgetPropertyDragDropOp->WidgetBP.Get();
1013     Объявляет — UWidget* OwnerWidgetPtr = WidgetPropertyDragDropOp->OwnerWidget.Get();
1014     Если (WidgetBlueprint == DragDropWidgetBP && OwnerWidgetPtr != nullptr)
1016       Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
1019   Иначе
1021     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
1024 Возвращает FReply::Handled()
```

<a id="sym-696383"></a>

## UE::MVVM::BindingEntry::Private::WeakToSharedPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1030 · function

```
TArray<TSharedPtr<FBindingEntry>> UE::MVVM::BindingEntry::Private::WeakToSharedPtr(const TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> & CopiedEntries)
```

AST · строки 1030–1042

```
1032 Объявляет — TArray<TSharedPtr<FBindingEntry>> Result;
1033 Вызывает Result.Reserve(CopiedEntries->Num())
1034 Перебор — for (TWeakPtr<FBindingEntry> Entry : *CopiedEntries)
1036   Если (TSharedPtr<FBindingEntry> Pin = Entry.Pin())
1038     Вызывает Result.Add(Pin)
1041 Возвращает Result
```

<a id="sym-696384"></a>

## UE::MVVM::BindingEntry::Private::HandleDeleteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1044 · function

```
void UE::MVVM::BindingEntry::Private::HandleDeleteEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1044–1047

```
1046 Вызывает FRowHelper::DeleteEntries(WidgetBlueprint, View, WeakToSharedPtr(Entries))
```

<a id="sym-696385"></a>

## UE::MVVM::BindingEntry::Private::HandleDuplicateEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1049 · function

```
void UE::MVVM::BindingEntry::Private::HandleDuplicateEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries,FOnContextMenuEntryCallback OnSelectionChanged)
```

AST · строки 1049–1055

```
1051 Объявляет — TArray<const TSharedPtr<FBindingEntry>> NewSelection;
1052 Вызывает FRowHelper::DuplicateEntries(WidgetBlueprint, View, WeakToSharedPtr(Entries), NewSelection)
1054 Вызывает OnSelectionChanged.ExecuteIfBound(NewSelection)
```

<a id="sym-696386"></a>

## UE::MVVM::BindingEntry::Private::HandleCopyEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1057 · function

```
void UE::MVVM::BindingEntry::Private::HandleCopyEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1057–1060

```
1059 Вызывает FRowHelper::CopyEntries(WidgetBlueprint, View, WeakToSharedPtr(Entries))
```

<a id="sym-696387"></a>

## UE::MVVM::BindingEntry::Private::HandlePasteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1062 · function

```
void UE::MVVM::BindingEntry::Private::HandlePasteEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1062–1065

```
1064 Вызывает FRowHelper::PasteEntries(WidgetBlueprint, View, WeakToSharedPtr(Entries))
```

<a id="sym-696388"></a>

## UE::MVVM::BindingEntry::Private::HandleResetSelectedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1067 · function

```
void UE::MVVM::BindingEntry::Private::HandleResetSelectedPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1067–1085

```
1069 Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
1070 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : WeakToSharedPtr(Entries))
1072   Если (Entry->GetRowType() == FBindingEntry::ERowType::EventParameter)
1074     Вызывает EditorSubsystem->ResetPinToDefaultValue(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId())
1076   Иначе
1076     Если (Entry->GetRowType() == FBindingEntry::ERowType::BindingParameter)
1078       Если (FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(View))
1080         Объявляет — const bool bSourceToDestination = UE::MVVM::IsForwardBinding(Binding->BindingType);
1081         Вызывает EditorSubsystem->ResetPinToDefaultValue(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination)
```

<a id="sym-696389"></a>

## UE::MVVM::BindingEntry::Private::HandleBreakSelectedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1087 · function

```
void UE::MVVM::BindingEntry::Private::HandleBreakSelectedPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1087–1105

```
1089 Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
1090 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : WeakToSharedPtr(Entries))
1092   Если (Entry->GetRowType() == FBindingEntry::ERowType::EventParameter)
1094     Вызывает EditorSubsystem->SplitPin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId())
1096   Иначе
1096     Если (Entry->GetRowType() == FBindingEntry::ERowType::BindingParameter)
1098       Если (FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(View))
1100         Объявляет — const bool bSourceToDestination = UE::MVVM::IsForwardBinding(Binding->BindingType);
1101         Вызывает EditorSubsystem->SplitPin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination)
```

<a id="sym-696390"></a>

## UE::MVVM::BindingEntry::Private::HandleRecombineSelectedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1107 · function

```
void UE::MVVM::BindingEntry::Private::HandleRecombineSelectedPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1107–1125

```
1109 Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
1110 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : WeakToSharedPtr(Entries))
1112   Если (Entry->GetRowType() == FBindingEntry::ERowType::EventParameter)
1114     Вызывает EditorSubsystem->RecombinePin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId())
1116   Иначе
1116     Если (Entry->GetRowType() == FBindingEntry::ERowType::BindingParameter)
1118       Если (FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(View))
1120         Объявляет — const bool bSourceToDestination = UE::MVVM::IsForwardBinding(Binding->BindingType);
1121         Вызывает EditorSubsystem->RecombinePin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination)
```

<a id="sym-696391"></a>

## UE::MVVM::BindingEntry::Private::HandleResetOrphanedSelectedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1127 · function

```
void UE::MVVM::BindingEntry::Private::HandleResetOrphanedSelectedPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> Entries)
```

AST · строки 1127–1145

```
1129 Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
1130 Перебор — for (const TSharedPtr<FBindingEntry>& Entry : WeakToSharedPtr(Entries))
1132   Если (Entry->GetRowType() == FBindingEntry::ERowType::EventParameter)
1134     Вызывает EditorSubsystem->ResetOrphanedPin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId())
1136   Иначе
1136     Если (Entry->GetRowType() == FBindingEntry::ERowType::BindingParameter)
1138       Если (FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(View))
1140         Объявляет — const bool bSourceToDestination = UE::MVVM::IsForwardBinding(Binding->BindingType);
1141         Вызывает EditorSubsystem->ResetOrphanedPin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination)
```

<a id="sym-696392"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1149 · function

```
FMenuBuilder UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TConstArrayView<TSharedPtr<FBindingEntry>> Entries,FOnContextMenuEntryCallback OnSelectionChanged)
```

AST · строки 1149–1429

```
1151 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1152 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1154 Если (WidgetBlueprint && View && Entries.Num() > 0)
1156   Объявляет — TSharedPtr<TArray<TWeakPtr<FBindingEntry>>> CopiedEntries;
1157   Записывает в CopiedEntries значение MakeShared<TArray<TWeakPtr<FBindingEntry>>>()
1158   Вызывает CopiedEntries->Reserve(Entries.Num())
1159   Перебор — for (const TSharedPtr<FBindingEntry>& Entry : Entries)
1161     Вызывает CopiedEntries->Add(Entry)
1164   Объявляет — const UMVVMEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
1166   Объявляет — bool bCanRemoveEntry = true;
1167   Объявляет — bool bCanCopyEntry = true;
1168   Объявляет — bool bCanPasteEntry = Entries.Num() <= 1;
1169   Объявляет — bool bCanDuplicateEntry = true;
1170   Перебор — for (const TSharedPtr<FBindingEntry>& Entry : Entries)
1172     Выбор ветви — switch (Entry->GetRowType())
1174       Ветка FBindingEntry::ERowType::Group
1175         Записывает в bCanDuplicateEntry значение false
1176         Записывает в bCanPasteEntry значение false
1177         Выходит из ближайшего цикла или switch — break;
1178       Ветка FBindingEntry::ERowType::Binding
1179       Ветка FBindingEntry::ERowType::Event
1180       Ветка FBindingEntry::ERowType::Condition
1181         Выходит из ближайшего цикла или switch — break;
1182       Ветка default
1183         Записывает в bCanCopyEntry значение false
1184         Записывает в bCanPasteEntry значение false
1185         Записывает в bCanRemoveEntry значение false
1186         Записывает в bCanDuplicateEntry значение false
1187         Выходит из ближайшего цикла или switch — break;
1191   Если (bCanPasteEntry && Entries.Num() == 1)
1193     Записывает в bCanPasteEntry значение false
1196     Объявляет — FMVVMBindingClipboardData ClipboardData;
1197     Вызывает Private::ImportClipboardData(View, ClipboardData)
1198     Если (ClipboardData.Items.Num() == 1)
1200       Объявляет — const TSharedPtr<FBindingEntry> Entry = Entries.Last();
1201       Объявляет — const FMVVMBindingClipboardData::Type& Item = ClipboardData.Items.Last();
1203       Если (Item.IsType<FMVVMBlueprintViewBinding>())
1205         Записывает в bCanPasteEntry значение Entry->GetRowType() == FBindingEntry::ERowType::Binding
1207       Иначе
1207         Если (Item.IsType<UMVVMBlueprintViewCondition*>())
1209           Записывает в bCanPasteEntry значение Entry->GetRowType() == FBindingEntry::ERowType::Condition
1211         Иначе
1211           Если (Item.IsType<UMVVMBlueprintViewEvent*>())
1213             Записывает в bCanPasteEntry значение Entry->GetRowType() == FBindingEntry::ERowType::Event
1218   Объявляет — FUIAction RemoveAction;
1219   Записывает в RemoveAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleDeleteEntries, WidgetBlueprint, View, CopiedEntries)
1220   Записывает в RemoveAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanRemoveEntry]() { return bCanRemoveEntry; })
1221   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("RemoveBinding", "Remove"), LOCTEXT("RemoveBindingTooltip", "Remove bindings or events."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), RemoveAction, NAME_None, EUserInterfaceActionType::Button, NAME_None, LOCTEXT("DELETE", "DELETE"))
1230   Объявляет — FUIAction DuplicateAction;
1231   Записывает в DuplicateAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleDuplicateEntries, WidgetBlueprint, View, CopiedEntries, OnSelectionChanged)
1232   Записывает в DuplicateAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanDuplicateEntry]() { return bCanDuplicateEntry; })
1233   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DuplicateBinding", "Duplicate"), LOCTEXT("DuplicateBindingTooltip", "Duplicate bindings or events."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), DuplicateAction, NAME_None, EUserInterfaceActionType::Button, NAME_None, LOCTEXT("CRTL+D", "CRTL+D"))
1242   Объявляет — FUIAction CopyAction;
1243   Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleCopyEntries, WidgetBlueprint, View, CopiedEntries)
1244   Записывает в CopyAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanCopyEntry]() { return bCanCopyEntry; })
1245   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CopyBinding", "Copy"), LOCTEXT("CopyBindingTooltip", "Copy bindings or events."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Copy"), CopyAction, NAME_None, EUserInterfaceActionType::Button, NAME_None, LOCTEXT("CRTL+C", "CRTL+C"))
1254   Объявляет — FUIAction PasteAction;
1255   Записывает в PasteAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandlePasteEntries, WidgetBlueprint, View, CopiedEntries)
1256   Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanPasteEntry]() { return bCanPasteEntry; })
1257   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteBinding", "Paste"), LOCTEXT("PasteBindingTooltip", "Paste bindings or events."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Paste"), PasteAction, NAME_None, EUserInterfaceActionType::Button, NAME_None, LOCTEXT("CRTL+V", "CRTL+V"))
1270   Объявляет — bool bCanSplitPin = true;
1271   Объявляет — bool bCanRecombinePin = true;
1272   Объявляет — bool bCanRecombinePinVisible = true;
1273   Объявляет — bool bCanResetPin = true;
1274   Объявляет — bool bCanResetPinVisible = true;
1275   Объявляет — bool bCanResetOrphanedPin = true;
1276   Объявляет — auto SetAll = [&](bool Value) { bCanSplitPin = Value; bCanRecombinePin = Value; bCanRecombinePinVisible = Value; bCanResetPin = Value; bCanResetPinVisible = Value; bCanResetOrphanedPin = Value; };
1285   Объявляет — auto AllFalse = [&]() { return !bCanRecombinePin && !bCanSplitPin && !bCanRecombinePinVisible && bCanResetPin && !bCanResetPinVisible && !bCanResetOrphanedPin; };
1290   Перебор — for (const TSharedPtr<FBindingEntry>& Entry : Entries)
1292     Если (Entry->GetRowType() == FBindingEntry::ERowType::EventParameter)
1294       Если (!EditorSubsystem->CanSplitPin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId()))
1296         Записывает в bCanSplitPin значение false
1298       Если (!EditorSubsystem->CanRecombinePin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId()))
1300         Записывает в bCanRecombinePin значение false
1302       Если (!EditorSubsystem->CanResetPinToDefaultValue(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId()))
1304         Записывает в bCanResetPin значение false
1306       Если (!EditorSubsystem->CanResetOrphanedPin(WidgetBlueprint, Entry->GetEvent(), Entry->GetEventParameterId()))
1308         Записывает в bCanResetOrphanedPin значение false
1311       Объявляет — UMVVMBlueprintViewEvent* ViewEvent = Entry->GetEvent();
1312       Объявляет — UEdGraphPin* GraphPin = ViewEvent ? ViewEvent->GetOrCreateGraphPin(Entry->GetEventParameterId()) : nullptr;
1313       Если (GraphPin == nullptr)
1315         Записывает в bCanRecombinePinVisible значение false
1316         Записывает в bCanResetPinVisible значение false
1318       Иначе
1320         Если (GraphPin->ParentPin == nullptr)
1322           Записывает в bCanRecombinePinVisible значение false
1324         Если (!FMVVMBlueprintPin::IsInputPin(GraphPin) || GetDefault<UEdGraphSchema_K2>()->ShouldHidePinDefaultValue(GraphPin))
1326           Записывает в bCanResetPinVisible значение false
1330     Иначе
1330       Если (Entry->GetRowType() == FBindingEntry::ERowType::BindingParameter)
1332         Объявляет — const FMVVMBlueprintViewBinding* Binding = Entry->GetBinding(View);
1333         Если (Binding)
1335           Объявляет — const bool bSourceToDestination = UE::MVVM::IsForwardBinding(Binding->BindingType);
1336           Если (!EditorSubsystem->CanSplitPin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination))
1338             Записывает в bCanSplitPin значение false
1340           Если (!EditorSubsystem->CanRecombinePin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination))
1342             Записывает в bCanRecombinePin значение false
1344           Если (!EditorSubsystem->CanResetPinToDefaultValue(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination))
1346             Записывает в bCanResetPin значение false
1348           Если (!EditorSubsystem->CanResetOrphanedPin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination))
1350             Записывает в bCanResetOrphanedPin значение false
1353           Объявляет — UEdGraphPin* GraphPin = EditorSubsystem->GetConversionFunctionArgumentPin(WidgetBlueprint, *Binding, Entry->GetBindingParameterId(), bSourceToDestination);
1354           Если (GraphPin == nullptr)
1356             Записывает в bCanRecombinePinVisible значение false
1357             Записывает в bCanResetPinVisible значение false
1359           Иначе
1361             Если (GraphPin->ParentPin == nullptr)
1363               Записывает в bCanRecombinePinVisible значение false
1365             Если (!FMVVMBlueprintPin::IsInputPin(GraphPin) || GetDefault<UEdGraphSchema_K2>()->ShouldHidePinDefaultValue(GraphPin))
1367               Записывает в bCanResetPinVisible значение false
1371         Иначе
1373           Вызывает SetAll(false)
1376       Иначе
1378         Вызывает SetAll(false)
1381     Если (AllFalse())
1383       Выходит из ближайшего цикла или switch — break;
1387   Если (bCanResetPinVisible)
1389     Объявляет — FUIAction ResetPinAction;
1390     Записывает в ResetPinAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleResetSelectedPin, WidgetBlueprint, View, CopiedEntries)
1391     Записывает в ResetPinAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanResetPin]() { return bCanResetPin; })
1392     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ResetPin", "Reset to Default Value"), LOCTEXT("ResetPinTooltip", "Reset value of this pin to the default"), FSlateIcon(), ResetPinAction)
1397   Если (bCanSplitPin)
1399     Объявляет — FUIAction SplitPinAction;
1400     Записывает в SplitPinAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleBreakSelectedPin, WidgetBlueprint, View, CopiedEntries)
1401     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("BreakPin", "Split Struct Pin"), LOCTEXT("BreakPinTooltip", "Breaks a struct pin in to a separate pin per element."), FSlateIcon(), SplitPinAction)
1406   Если (bCanRecombinePinVisible)
1408     Объявляет — FUIAction RecombinePinAction;
1409     Записывает в RecombinePinAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleRecombineSelectedPin, WidgetBlueprint, View, CopiedEntries)
1410     Записывает в RecombinePinAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanRecombinePin]() { return bCanRecombinePin; })
1411     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("RecombinePin", "Recombine Struct Pin"), LOCTEXT("RecombinePinTooltip", "Takes struct pins that have been broken in to composite elements and combines them back to a single struct pin."), FSlateIcon(), RecombinePinAction)
1416   Если (bCanResetOrphanedPin)
1418     Объявляет — FUIAction ResetOrphanedPinAction;
1419     Записывает в ResetOrphanedPinAction.ExecuteAction значение FExecuteAction::CreateStatic(&Private::HandleResetOrphanedSelectedPin, WidgetBlueprint, View, CopiedEntries)
1420     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ResetOrphanedPin", "Remove the Orphaned Struct Pin"), LOCTEXT("ResetOrphanedPinTooltip", "Removes pins that used to exist but do not exist anymore."), FSlateIcon(), ResetOrphanedPinAction)
1428 Возвращает MenuBuilder
```

<a id="sym-696393"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1220 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940202()
```

Лямбда AST · строки 1220–1220

```
1220 Захват лямбды — [bCanRemoveEntry]
1220 Возвращает bCanRemoveEntry
```

<a id="sym-696394"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1232 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940302()
```

Лямбда AST · строки 1232–1232

```
1232 Захват лямбды — [bCanDuplicateEntry]
1232 Возвращает bCanDuplicateEntry
```

<a id="sym-696395"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1244 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940402()
```

Лямбда AST · строки 1244–1244

```
1244 Захват лямбды — [bCanCopyEntry]
1244 Возвращает bCanCopyEntry
```

<a id="sym-696396"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1256 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940502()
```

Лямбда AST · строки 1256–1256

```
1256 Захват лямбды — [bCanPasteEntry]
1256 Возвращает bCanPasteEntry
```

<a id="sym-696397"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1277 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940602(bool Value)
```

Лямбда AST · строки 1277–1284

```
1276 Захват лямбды — [&]
1278 Записывает в bCanSplitPin значение Value
1279 Записывает в bCanRecombinePin значение Value
1280 Записывает в bCanRecombinePinVisible значение Value
1281 Записывает в bCanResetPin значение Value
1282 Записывает в bCanResetPinVisible значение Value
1283 Записывает в bCanResetOrphanedPin значение Value
```

<a id="sym-696398"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1286 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940702()
```

Лямбда AST · строки 1286–1288

```
1285 Захват лямбды — [&]
1287 Возвращает !bCanRecombinePin && !bCanSplitPin && !bCanRecombinePinVisible && bCanResetPin && !bCanResetPinVisible && !bCanResetOrphanedPin
```

<a id="sym-696399"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1391 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940802()
```

Лямбда AST · строки 1391–1391

```
1391 Захват лямбды — [bCanResetPin]
1391 Возвращает bCanResetPin
```

<a id="sym-696400"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.cpp, строка 1410 · function

```
UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu::__anoncce1b4940902()
```

Лямбда AST · строки 1410–1410

```
1410 Захват лямбды — [bCanRecombinePin]
1410 Возвращает bCanRecombinePin
```

<a id="sym-696401"></a>

## UE::MVVM::BindingEntry::DECLARE_DELEGATE_OneParam

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 24 · prototype

```
UE::MVVM::BindingEntry::DECLARE_DELEGATE_OneParam(FOnContextMenuEntryCallback,TConstArrayView<const TSharedPtr<FBindingEntry>>)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContextMenuEntryCallback,TConstArrayView<const TSharedPtr<FBindingEntry>>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-696402"></a>

## UE::MVVM::BindingEntry::FRowHelper::GatherAllChildBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 28 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::GatherAllChildBindings(UMVVMBlueprintView * BlueprintView,const TConstArrayView<TSharedPtr<FBindingEntry>> Entries,TArray<FGuid> & OutBindingIds,TArray<UMVVMBlueprintViewEvent * > & OutEvents,TArray<UMVVMBlueprintViewCondition * > & OutConditions,bool bRecurse=true)
```

[Разбор связанной реализации](symbols-0697.md#sym-696373)

<a id="sym-696403"></a>

## UE::MVVM::BindingEntry::FRowHelper::DeleteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 30 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::DeleteEntries(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Selection)
```

[Разбор связанной реализации](symbols-0697.md#sym-696374)

<a id="sym-696404"></a>

## UE::MVVM::BindingEntry::FRowHelper::DuplicateEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 31 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::DuplicateEntries(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Selection,TArray<const TSharedPtr<FBindingEntry>> & OutSelection)
```

[Разбор связанной реализации](symbols-0697.md#sym-696375)

<a id="sym-696405"></a>

## UE::MVVM::BindingEntry::FRowHelper::CopyEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 33 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::CopyEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,const TArray<TSharedPtr<FBindingEntry>> & Entries)
```

[Разбор связанной реализации](symbols-0697.md#sym-696376)

<a id="sym-696406"></a>

## UE::MVVM::BindingEntry::FRowHelper::PasteEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 34 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::PasteEntries(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,const TArray<TSharedPtr<FBindingEntry>> & Entries)
```

[Разбор связанной реализации](symbols-0697.md#sym-696377)

<a id="sym-696407"></a>

## UE::MVVM::BindingEntry::FRowHelper::HasBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 36 · prototype

```
bool UE::MVVM::BindingEntry::FRowHelper::HasBlueprintGraph(UMVVMBlueprintView * BlueprintView,const TSharedPtr<FBindingEntry> Entry)
```

[Разбор связанной реализации](symbols-0697.md#sym-696378)

<a id="sym-696408"></a>

## UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 37 · prototype

```
void UE::MVVM::BindingEntry::FRowHelper::ShowBlueprintGraph(FBlueprintEditor * Editor,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * BlueprintView,TArrayView<const TSharedPtr<FBindingEntry>> Selection)
```

[Разбор связанной реализации](symbols-0697.md#sym-696379)

<a id="sym-696409"></a>

## UE::MVVM::BindingEntry::FRowHelper::DropFieldSelector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 39 · prototype

```
TOptional<FMVVMBlueprintPropertyPath> UE::MVVM::BindingEntry::FRowHelper::DropFieldSelector(const UWidgetBlueprint * WidgetBlueprint,const FDragDropEvent & DragDropEvent,bool bIsSource)
```

[Разбор связанной реализации](symbols-0697.md#sym-696381)

<a id="sym-696410"></a>

## UE::MVVM::BindingEntry::FRowHelper::DragOverFieldSelector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 40 · prototype

```
FReply UE::MVVM::BindingEntry::FRowHelper::DragOverFieldSelector(const UWidgetBlueprint * WidgetBlueprint,const FDragDropEvent & DragDropEvent,bool bIsSource)
```

[Разбор связанной реализации](symbols-0697.md#sym-696382)

<a id="sym-696411"></a>

## UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Framework/MVVMRowHelper.h, строка 42 · prototype

```
FMenuBuilder UE::MVVM::BindingEntry::FRowHelper::CreateContextMenu(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintView * View,TConstArrayView<TSharedPtr<FBindingEntry>> Entries,FOnContextMenuEntryCallback OnSelectionChanged=FOnContextMenuEntryCallback ())
```

[Разбор связанной реализации](symbols-0697.md#sym-696392)

<a id="sym-696412"></a>

## FMVVMEditorCommands::FMVVMEditorCommands

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorCommands.cpp, строка 8 · function

```
FMVVMEditorCommands::FMVVMEditorCommands()
```

AST · строки 8–14

```
9 Инициализирует — : TCommands<FMVVMEditorCommands>( TEXT("MVVMEditorCommands"), NSLOCTEXT("Contexts", "MVVM Editor", "MVVM Editor"), NAME_None, FAppStyle::Get().GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-696413"></a>

## FMVVMEditorCommands::RegisterCommands

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorCommands.cpp, строка 16 · function

```
void FMVVMEditorCommands::RegisterCommands()
```

AST · строки 16–26

```
18 Ветка препроцессора — #if PLATFORM_MAC
20   Вызывает UI_COMMAND(ToggleMVVMDrawer, "Toggle MVVM Drawer", "Toggle MVVM Drawer", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Command | EModifierKey::Shift, EKeys::B))
21   Ветка препроцессора — #else
22     Вызывает UI_COMMAND(ToggleMVVMDrawer, "Toggle MVVM Drawer", "Toggle MVVM Drawer", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::B))
25 Вызывает UI_COMMAND(PopoutEditor, "Popout Editor", "Popout a standalone Property Editor for this object.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-696414"></a>

## FMVVMEditorCommands::Get

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorCommands.cpp, строка 28 · function

```
const FMVVMEditorCommands & FMVVMEditorCommands::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает TCommands<FMVVMEditorCommands>::Get()
```

<a id="sym-696415"></a>

## UE::MVVM::Private::OnBindingPreEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 44 · function

```
void UE::MVVM::Private::OnBindingPreEditChange(UMVVMBlueprintView * BlueprintView,FName PropertyName)
```

AST · строки 44–55

```
46 Объявляет — FProperty* ChangedProperty = FMVVMBlueprintViewBinding::StaticStruct()->FindPropertyByName(PropertyName);
47 Вызывает check(ChangedProperty != nullptr)
49 Объявляет — FEditPropertyChain EditChain;
50 Вызывает EditChain.AddTail(UMVVMBlueprintView::StaticClass()->FindPropertyByName("Bindings"))
51 Вызывает EditChain.AddTail(ChangedProperty)
52 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
54 Вызывает BlueprintView->PreEditChange(EditChain)
```

<a id="sym-696416"></a>

## UE::MVVM::Private::OnBindingPostEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 57 · function

```
void UE::MVVM::Private::OnBindingPostEditChange(UMVVMBlueprintView * BlueprintView,FName PropertyName)
```

AST · строки 57–70

```
59 Объявляет — FProperty* ChangedProperty = FMVVMBlueprintViewBinding::StaticStruct()->FindPropertyByName(PropertyName);
60 Вызывает check(ChangedProperty != nullptr)
62 Объявляет — FEditPropertyChain EditChain;
63 Вызывает EditChain.AddTail(UMVVMBlueprintView::StaticClass()->FindPropertyByName("Bindings"))
64 Вызывает EditChain.AddTail(ChangedProperty)
65 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
67 Объявляет — FPropertyChangedEvent ChangeEvent(ChangedProperty, EPropertyChangeType::ValueSet);
68 Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
69 Вызывает BlueprintView->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-696417"></a>

## UE::MVVM::Private::OnEventPreEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 72 · function

```
void UE::MVVM::Private::OnEventPreEditChange(UMVVMBlueprintViewEvent * Event,FName PropertyName)
```

AST · строки 72–83

```
74 Объявляет — FProperty* ChangedProperty = UMVVMBlueprintViewEvent::StaticClass()->FindPropertyByName(PropertyName);
75 Вызывает check(ChangedProperty != nullptr)
77 Объявляет — FEditPropertyChain EditChain;
78 Вызывает EditChain.AddTail(ChangedProperty)
79 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
81 Вызывает Event->SetFlags(RF_Transactional)
82 Вызывает Event->PreEditChange(EditChain)
```

<a id="sym-696418"></a>

## UE::MVVM::Private::OnEventPostEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 85 · function

```
void UE::MVVM::Private::OnEventPostEditChange(UMVVMBlueprintViewEvent * Event,FName PropertyName)
```

AST · строки 85–97

```
87 Объявляет — FProperty* ChangedProperty = UMVVMBlueprintViewEvent::StaticClass()->FindPropertyByName(PropertyName);
88 Вызывает check(ChangedProperty != nullptr)
90 Объявляет — FEditPropertyChain EditChain;
91 Вызывает EditChain.AddTail(ChangedProperty)
92 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
94 Объявляет — FPropertyChangedEvent ChangeEvent(ChangedProperty, EPropertyChangeType::ValueSet);
95 Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
96 Вызывает Event->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-696419"></a>

## UE::MVVM::Private::OnConditionPreEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 99 · function

```
void UE::MVVM::Private::OnConditionPreEditChange(UMVVMBlueprintViewCondition * Condition,FName PropertyName)
```

AST · строки 99–110

```
101 Объявляет — FProperty* ChangedProperty = UMVVMBlueprintViewCondition::StaticClass()->FindPropertyByName(PropertyName);
102 Вызывает check(ChangedProperty != nullptr)
104 Объявляет — FEditPropertyChain EditChain;
105 Вызывает EditChain.AddTail(ChangedProperty)
106 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
108 Вызывает Condition->SetFlags(RF_Transactional)
109 Вызывает Condition->PreEditChange(EditChain)
```

<a id="sym-696420"></a>

## UE::MVVM::Private::OnConditionPostEditChange

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 112 · function

```
void UE::MVVM::Private::OnConditionPostEditChange(UMVVMBlueprintViewCondition * Condition,FName PropertyName)
```

AST · строки 112–124

```
114 Объявляет — FProperty* ChangedProperty = UMVVMBlueprintViewCondition::StaticClass()->FindPropertyByName(PropertyName);
115 Вызывает check(ChangedProperty != nullptr)
117 Объявляет — FEditPropertyChain EditChain;
118 Вызывает EditChain.AddTail(ChangedProperty)
119 Вызывает EditChain.SetActivePropertyNode(ChangedProperty)
121 Объявляет — FPropertyChangedEvent ChangeEvent(ChangedProperty, EPropertyChangeType::ValueSet);
122 Объявляет — FPropertyChangedChainEvent ChainEvent(EditChain, ChangeEvent);
123 Вызывает Condition->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-696421"></a>

## UE::MVVM::Private::FindFunctionResult

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 126 · function

```
UK2Node_FunctionResult * UE::MVVM::Private::FindFunctionResult(UEdGraph * Graph)
```

AST · строки 126–136

```
128 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
130   Если (UK2Node_FunctionResult* FunctionResult = Cast<UK2Node_FunctionResult>(Node))
132     Возвращает FunctionResult
135 Возвращает nullptr
```

<a id="sym-696422"></a>

## UE::MVVM::Private::FindConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 138 · function

```
UEdGraphNode * UE::MVVM::Private::FindConversionNode(UEdGraph * Graph)
```

AST · строки 138–165

```
140 Объявляет — UK2Node_FunctionResult* FunctionResult = UE::MVVM::Private::FindFunctionResult(Graph);
141 Если (!ensureMsgf(FunctionResult != nullptr, TEXT("Function result node not found in conversion function wrapper!")))
143   Возвращает nullptr
146 Если (!ensureMsgf(FunctionResult->UserDefinedPins.Num() == 1, TEXT("Function result should have exactly one return value.")))
148   Возвращает nullptr
151 Объявляет — UEdGraphPin* ResultPin = FunctionResult->FindPin(FunctionResult->UserDefinedPins[0]->PinName, EGPD_Input);
152 Если (!ensureMsgf(ResultPin != nullptr, TEXT("Function result pin not found.")))
154   Возвращает nullptr
157 Если (!ensureMsgf(ResultPin->LinkedTo.Num() != 0, TEXT("Result pin not linked to anything")))
159   Возвращает nullptr
163 Объявляет — UEdGraphNode* ConversionNode = ResultPin->LinkedTo[0]->GetOwningNode();
164 Возвращает ConversionNode
```

<a id="sym-696423"></a>

## UE::MVVM::Private::LoadBlueprintReferencersForViewModelRename

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 167 · function

```
bool UE::MVVM::Private::LoadBlueprintReferencersForViewModelRename(const UBlueprint * Blueprint)
```

AST · строки 167–221

```
169 Если (Blueprint)
171   Объявляет — FARFilter Filter;
172   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
173   Записывает в Filter.bRecursiveClasses значение true
174   Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
176   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
177   Вызывает AssetRegistry.GetReferencers(Blueprint->GetPackage()->GetFName(), Filter.PackageNames, UE::AssetRegistry::EDependencyCategory::Package)
179   Объявляет — TArray<FAssetData> BlueprintReferencers;
180   Если (Filter.PackageNames.IsEmpty())
183     Возвращает true
186   Вызывает AssetRegistry.GetAssets(Filter, BlueprintReferencers)
188   Записывает в BlueprintReferencers значение BlueprintReferencers.FilterByPredicate([](const FAssetData& Asset) { constexpr bool bLoad = false; return Asset.FastGetAsset(bLoad) == nullptr; })
194   Если (!BlueprintReferencers.IsEmpty())
196     Объявляет — static const FTextFormat LoadingWarningFormat = LOCTEXT("LoadingBlueprintReferencersWarningFormat", "There {0}|plural(one=is,other=are) {0} unloaded {0}|plural(one=asset,other=assets) that might reference this view model.\nDo you want to load the assets to automatically update them now?");
197     Объявляет — const EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format(LoadingWarningFormat, BlueprintReferencers.Num()));
198     Если (DialogResult == EAppReturnType::Cancel)
200       Возвращает false
203     Если (DialogResult == EAppReturnType::Yes)
205       Объявляет — FScopedSlowTask LoadReferencersSlowTask = FScopedSlowTask(BlueprintReferencers.Num(), LOCTEXT("LoadingRenamedViewModelBindings", "Loading Dependent Blueprints"));
207       Объявляет — constexpr float TimeBeforeDialog = 1.f;
208       Вызывает LoadReferencersSlowTask.MakeDialogDelayed(TimeBeforeDialog)
209       Перебор — for (const FAssetData& Asset : BlueprintReferencers)
211         Вызывает LoadReferencersSlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("LoadingBlueprintReferencerFormat", "Loading {0}"), FText::FromName(Asset.AssetName)))
213         Объявляет — constexpr bool bLoad = true;
214         Вызывает Asset.FastGetAsset(bLoad)
220 Возвращает true
```

<a id="sym-696424"></a>

## UE::MVVM::Private::LoadBlueprintReferencersForViewModelRename::__anon4be655f50102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 189 · function

```
UE::MVVM::Private::LoadBlueprintReferencersForViewModelRename::__anon4be655f50102(const FAssetData& Asset)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — []
190 Объявляет — constexpr bool bLoad = false;
191 Возвращает Asset.FastGetAsset(bLoad) == nullptr
```

<a id="sym-696425"></a>

## UMVVMEditorSubsystem::RequestView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 226 · function

```
UMVVMBlueprintView * UMVVMEditorSubsystem::RequestView(UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 226–236

```
228 Объявляет — UMVVMWidgetBlueprintExtension_View* Extension = UMVVMWidgetBlueprintExtension_View::RequestExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
229 Вызывает Extension->SetFlags(RF_Transactional)
231 Если (Extension->GetBlueprintView() == nullptr)
233   Вызывает Extension->CreateBlueprintViewInstance()
235 Возвращает Extension->GetBlueprintView()
```

<a id="sym-696426"></a>

## UMVVMEditorSubsystem::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 238 · function

```
UMVVMBlueprintView * UMVVMEditorSubsystem::GetView(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 238–248

```
240 Если (WidgetBlueprint)
242   Если (UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
244     Возвращает ExtensionView->GetBlueprintView()
247 Возвращает nullptr
```

<a id="sym-696427"></a>

## UMVVMEditorSubsystem::AddViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 250 · function

```
FGuid UMVVMEditorSubsystem::AddViewModel(UWidgetBlueprint * WidgetBlueprint,const UClass * ViewModelClass)
```

AST · строки 250–300

```
252 Объявляет — FGuid Result;
253 Если (ViewModelClass && ViewModelClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
255   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
257     Объявляет — FString DefaultViewModelName = GetDefaultViewModelName(ViewModelClass);
258     Объявляет — FString ViewModelName = DefaultViewModelName;
259     Объявляет — FKismetNameValidator NameValidator(WidgetBlueprint);
261     Объявляет — bool bHasInterfaceOfSameType = false;
262     Объявляет — const TArrayView<const FMVVMBlueprintViewModelContext> ViewModels = View->GetViewModels();
263     Если (const FMVVMBlueprintViewModelContext* ViewModel = ViewModels.FindByPredicate([&ViewModelClass](FMVVMBlueprintViewModelContext ViewModel) { return ViewModel.GetViewModelClass() == ViewModelClass && ViewModel.bUseAsInterface; }))
265       Записывает в bHasInterfaceOfSameType значение true
268     Объявляет — int32 Index = 1;
269     Цикл с условием — while (NameValidator.IsValid(ViewModelName) != EValidatorResult::Ok)
271       Записывает в ViewModelName значение DefaultViewModelName + "_"
272       Вызывает ViewModelName.AppendInt(Index)
274       Операция — ++Index
276     Объявляет — const bool bHasViewModelWithDefaultName = ViewModelName != DefaultViewModelName;
278     Объявляет — bool bSupportUseAsInterfaceSetting = false;
279     Объявляет — IConsoleVariable* CVarSupportUseAsInterfaceSetting = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.SupportUseAsInterfaceSetting"));
279     Вызывает ensure(CVarSupportUseAsInterfaceSetting)
280     Если (CVarSupportUseAsInterfaceSetting)
282       Записывает в bSupportUseAsInterfaceSetting значение CVarSupportUseAsInterfaceSetting->GetBool()
284     Объявляет — const bool bCanAddAsInterface = bSupportUseAsInterfaceSetting && !bHasInterfaceOfSameType && !bHasViewModelWithDefaultName;
286     Объявляет — FMVVMBlueprintViewModelContext Context = FMVVMBlueprintViewModelContext(ViewModelClass, *ViewModelName);
287     Если (Context.IsValid())
289       Записывает в Context.Resolver значение Context.CreateDefaultResolver(WidgetBlueprint)
290       Записывает в Context.bUseAsInterface значение bCanAddAsInterface
292       Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddViewModel", "Add viewmodel"));
293       Вызывает View->Modify()
294       Вызывает View->AddViewModel(Context)
295       Записывает в Result значение Context.GetViewModelId()
299 Возвращает Result
```

<a id="sym-696428"></a>

## UMVVMEditorSubsystem::AddViewModel::__anon4be655f50202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 263 · function

```
UMVVMEditorSubsystem::AddViewModel::__anon4be655f50202(FMVVMBlueprintViewModelContext ViewModel)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [&ViewModelClass]
263 Возвращает ViewModel.GetViewModelClass() == ViewModelClass && ViewModel.bUseAsInterface
```

<a id="sym-696429"></a>

## UMVVMEditorSubsystem::GetDefaultViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 302 · function

```
FString UMVVMEditorSubsystem::GetDefaultViewModelName(const UClass * ViewModelClass)
```

AST · строки 302–316

```
304 Если (ViewModelClass == nullptr)
306   Возвращает ""
309 Объявляет — FString ClassName = ViewModelClass->ClassGeneratedBy != nullptr ? ViewModelClass->ClassGeneratedBy->GetName() : ViewModelClass->GetAuthoredName();
310 Если (Cast<UBlueprintGeneratedClass>(ViewModelClass) && ClassName.EndsWith(TEXT("_C")))
312   Вызывает ClassName.RemoveAt(ClassName.Len() - 2, 2)
315 Возвращает ClassName
```

<a id="sym-696430"></a>

## UMVVMEditorSubsystem::AddInstancedViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 318 · function

```
FGuid UMVVMEditorSubsystem::AddInstancedViewModel(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 318–359

```
320 Объявляет — UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
321 Объявляет — UMVVMBlueprintView* View = ExtensionView ? ExtensionView->GetBlueprintView() : nullptr;
323 Если (!View)
325   Возвращает FGuid()
328 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddInstancedViewModel", "Add instanced viewmodel"));
330 Объявляет — FGuid Result;
332 Объявляет — FName UniqueName = MakeUniqueObjectName(View, UMVVMBlueprintInstancedViewModel_PropertyBag::StaticClass(), "InstancedViewmodel");
333 Объявляет — UMVVMBlueprintInstancedViewModel_PropertyBag* NewInstancedViewModel = NewObject<UMVVMBlueprintInstancedViewModel_PropertyBag>(View, UniqueName);
334 Вызывает NewInstancedViewModel->GenerateClass(true)
335 Объявляет — FMVVMBlueprintViewModelContext Context = FMVVMBlueprintViewModelContext(NewInstancedViewModel->GetGeneratedClass(), UniqueName);
336 Если (Context.IsValid())
338   Записывает в Context.InstancedViewModel значение NewInstancedViewModel
339   Записывает в Context.CreationType значение EMVVMBlueprintViewModelContextCreationType::CreateInstance
340   Вызывает View->Modify()
341   Вызывает View->AddViewModel(Context)
342   Записывает в Result значение Context.GetViewModelId()
344 Иначе
346   Объявляет — auto RenameToTransient = [](UObject* ObjectToRename) { FName TrashName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *ObjectToRename->GetName())); ObjectToRename->Rename(*TrashName.ToString(), GetTransientPackage()); };
351   Если (NewInstancedViewModel->GetGeneratedClass())
353     Вызывает RenameToTransient(NewInstancedViewModel->GetGeneratedClass())
355   Вызывает RenameToTransient(NewInstancedViewModel)
358 Возвращает Result
```

<a id="sym-696431"></a>

## UMVVMEditorSubsystem::AddInstancedViewModel::__anon4be655f50302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 347 · function

```
UMVVMEditorSubsystem::AddInstancedViewModel::__anon4be655f50302(UObject* ObjectToRename)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — []
348 Объявляет — FName TrashName = MakeUniqueObjectName(GetTransientPackage(), ObjectToRename->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *ObjectToRename->GetName()));
349 Вызывает ObjectToRename->Rename(*TrashName.ToString(), GetTransientPackage())
```

<a id="sym-696432"></a>

## UMVVMEditorSubsystem::RemoveViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 361 · function

```
void UMVVMEditorSubsystem::RemoveViewModel(UWidgetBlueprint * WidgetBlueprint,FName ViewModel)
```

AST · строки 361–373

```
363 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
365   Если (const FMVVMBlueprintViewModelContext* ViewModelContext = View->FindViewModel(ViewModel))
367     Если (ViewModelContext->bCanRemove)
369       Вызывает View->RemoveViewModel(ViewModelContext->GetViewModelId())
```

<a id="sym-696433"></a>

## UMVVMEditorSubsystem::VerifyViewModelRename

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 375 · function

```
bool UMVVMEditorSubsystem::VerifyViewModelRename(UWidgetBlueprint * WidgetBlueprint,FName ViewModel,FName NewViewModel,FText & OutError)
```

AST · строки 375–392

```
377 Объявляет — FKismetNameValidator Validator(WidgetBlueprint);
378 Объявляет — EValidatorResult ValidatorResult = Validator.IsValid(NewViewModel);
379 Если (ValidatorResult != EValidatorResult::Ok)
381   Если (ViewModel == NewViewModel && (ValidatorResult == EValidatorResult::AlreadyInUse || ValidatorResult == EValidatorResult::ExistingName))
385   Иначе
387     Записывает в OutError значение INameValidatorInterface::GetErrorText(NewViewModel.ToString(), ValidatorResult)
388     Возвращает false
391 Возвращает true
```

<a id="sym-696434"></a>

## UMVVMEditorSubsystem::RenameViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 394 · function

```
bool UMVVMEditorSubsystem::RenameViewModel(UWidgetBlueprint * WidgetBlueprint,FName ViewModel,FName NewViewModel,FText & OutError)
```

AST · строки 394–422

```
396 Если (!VerifyViewModelRename(WidgetBlueprint, ViewModel, NewViewModel, OutError))
398   Возвращает false
401 Объявляет — UMVVMBlueprintView* View = GetView(WidgetBlueprint);
402 Если (View == nullptr)
404   Возвращает false
407 Объявляет — const FMVVMBlueprintViewModelContext* ViewModelContext = View->FindViewModel(ViewModel);
408 Если (ViewModelContext && ViewModelContext->bCanRename)
413   Если (UE::MVVM::Private::LoadBlueprintReferencersForViewModelRename(WidgetBlueprint))
415     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameViewModel", "Rename Viewmodel"));
416     Вызывает View->Modify()
417     Возвращает View->RenameViewModel(ViewModel, NewViewModel)
421 Возвращает false
```

<a id="sym-696435"></a>

## UMVVMEditorSubsystem::ReparentViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 424 · function

```
bool UMVVMEditorSubsystem::ReparentViewModel(UWidgetBlueprint * WidgetBlueprint,FName ViewModel,const UClass * ViewModelClass,FText & OutError)
```

AST · строки 424–435

```
426 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
428   Если (const FMVVMBlueprintViewModelContext* ViewModelContext = View->FindViewModel(ViewModel))
430     Объявляет — FScopedTransaction Transaction(LOCTEXT("ReparentViewmodel", "Reparent Viewmodel"));
431     Возвращает View->ReparentViewModel(ViewModelContext->GetViewModelId(), ViewModelClass)
434 Возвращает false
```

<a id="sym-696436"></a>

## UMVVMEditorSubsystem::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 437 · function

```
FMVVMBlueprintViewBinding & UMVVMEditorSubsystem::AddBinding(UWidgetBlueprint * WidgetBlueprint)
```

Границы Ctags · строки 437–445

```
439 Объявляет — UMVVMBlueprintView* View = RequestView(WidgetBlueprint);
441 Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMAddBinding", "MVVM Add Binding"));
442 Вызывает View->Modify()
444 Возвращает View->AddDefaultBinding()
```

<a id="sym-696437"></a>

## UMVVMEditorSubsystem::RemoveBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 447 · function

```
void UMVVMEditorSubsystem::RemoveBinding(UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding)
```

AST · строки 447–456

```
449 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
451   Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMRemoveBinding", "MVVM Remove Binding"));
452   Вызывает View->Modify()
454   Вызывает View->RemoveBinding(&Binding)
```

<a id="sym-696438"></a>

## UMVVMEditorSubsystem::AddEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 458 · function

```
UMVVMBlueprintViewEvent * UMVVMEditorSubsystem::AddEvent(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 458–470

```
460 Если (GetDefault<UMVVMDeveloperProjectSettings>()->bAllowBindingEvent)
462   Объявляет — UMVVMBlueprintView* View = RequestView(WidgetBlueprint);
464   Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMAddEvent", "MVVM Add Event"));
465   Вызывает View->Modify()
467   Возвращает View->AddDefaultEvent()
469 Возвращает nullptr
```

<a id="sym-696439"></a>

## UMVVMEditorSubsystem::RemoveEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 472 · function

```
void UMVVMEditorSubsystem::RemoveEvent(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * Event)
```

AST · строки 472–481

```
474 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
476   Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMRemoveEvent", "MVVM Remove Event"));
477   Вызывает View->Modify()
479   Вызывает View->RemoveEvent(Event)
```

<a id="sym-696440"></a>

## UMVVMEditorSubsystem::AddCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 483 · function

```
UMVVMBlueprintViewCondition * UMVVMEditorSubsystem::AddCondition(UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 483–496

```
485 Если (!GetDefault<UMVVMDeveloperProjectSettings>()->bAllowConditionBinding)
487   Возвращает nullptr
490 Объявляет — UMVVMBlueprintView* View = RequestView(WidgetBlueprint);
492 Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMAddCondition", "MVVM Add Condition"));
493 Вызывает View->Modify()
495 Возвращает View->AddDefaultCondition()
```

<a id="sym-696441"></a>

## UMVVMEditorSubsystem::RemoveCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 498 · function

```
void UMVVMEditorSubsystem::RemoveCondition(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewCondition * Condition)
```

AST · строки 498–507

```
500 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
502   Объявляет — FScopedTransaction Transaction(LOCTEXT("MVVMRemoveCondition", "MVVM Remove Condition"));
503   Вызывает View->Modify()
505   Вызывает View->RemoveCondition(Condition)
```

<a id="sym-696442"></a>

## UMVVMEditorSubsystem::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 510 · function

```
UFunction * UMVVMEditorSubsystem::GetConversionFunction(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,bool bSourceToDestination) const
```

AST · строки 510–521

```
512 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(bSourceToDestination))
514   Объявляет — FMVVMBlueprintFunctionReference Result = ConversionFunction->GetConversionFunction();
515   Если (Result.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
517     Возвращает const_cast<UFunction*>(Result.GetFunction(WidgetBlueprint))
520 Возвращает nullptr
```

<a id="sym-696443"></a>

## UMVVMEditorSubsystem::GetConversionFunctionArgumentPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 523 · function

```
UEdGraphPin * UMVVMEditorSubsystem::GetConversionFunctionArgumentPin(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 523–530

```
525 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(bSourceToDestination))
527   Возвращает ConversionFunction->GetOrCreateGraphPin(const_cast<UWidgetBlueprint*>(WidgetBlueprint), ParameterId)
529 Возвращает nullptr
```

<a id="sym-696444"></a>

## UMVVMEditorSubsystem::SetSourceToDestinationConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 532 · function

```
void UMVVMEditorSubsystem::SetSourceToDestinationConversionFunction(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const UFunction * NewConversionFunction)
```

AST · строки 532–535

```
534 Вызывает SetSourceToDestinationConversionFunction(WidgetBlueprint, Binding, FMVVMBlueprintFunctionReference(WidgetBlueprint, NewConversionFunction))
```

<a id="sym-696445"></a>

## UMVVMEditorSubsystem::SetSourceToDestinationConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 537 · function

```
void UMVVMEditorSubsystem::SetSourceToDestinationConversionFunction(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,FMVVMBlueprintFunctionReference NewConversionFunction)
```

AST · строки 537–591

```
539 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
541   Если (NewConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
543     Объявляет — const UFunction* NewFunction = NewConversionFunction.GetFunction(WidgetBlueprint);
546     Если (!IsValidConversionFunction(WidgetBlueprint, NewFunction, FMVVMBlueprintPropertyPath(), Binding.DestinationPath))
548       Записывает в NewConversionFunction значение FMVVMBlueprintFunctionReference()
551   Иначе
551     Если (NewConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
553       Если (NewConversionFunction.GetNode().Get() == nullptr)
555         Записывает в NewConversionFunction значение FMVVMBlueprintFunctionReference()
559   Объявляет — const FMVVMBlueprintFunctionReference PreviousConversionFunction = Binding.Conversion.SourceToDestinationConversion != nullptr ? Binding.Conversion.SourceToDestinationConversion->GetConversionFunction() : FMVVMBlueprintFunctionReference();
560   Если (PreviousConversionFunction != NewConversionFunction)
562     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConversionFunction", "Set Conversion Function"));
564     Вызывает WidgetBlueprint->Modify()
566     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion))
568     Если (Binding.Conversion.SourceToDestinationConversion)
570       Вызывает Binding.Conversion.SourceToDestinationConversion->RemoveWrapperGraph(WidgetBlueprint)
571       Записывает в Binding.Conversion.SourceToDestinationConversion значение nullptr
573     Записывает в Binding.SourcePath значение FMVVMBlueprintPropertyPath()
575     Если (NewConversionFunction.GetType() != EMVVMBlueprintFunctionReferenceType::None)
577       Записывает в Binding.Conversion.SourceToDestinationConversion значение NewObject<UMVVMBlueprintViewConversionFunction>(WidgetBlueprint)
578       Объявляет — FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Binding, true);
581       Вызывает Binding.Conversion.SourceToDestinationConversion->SetDestinationPath(Binding.DestinationPath)
582       Вызывает Binding.Conversion.SourceToDestinationConversion->Initialize(WidgetBlueprint, GraphName, NewConversionFunction)
585     Вызывает GenerateBindToDestinationPathsForBinding(WidgetBlueprint, Binding)
587     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion))
588     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696446"></a>

## UMVVMEditorSubsystem::SetDestinationToSourceConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 593 · function

```
void UMVVMEditorSubsystem::SetDestinationToSourceConversionFunction(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const UFunction * NewConversionFunction)
```

AST · строки 593–596

```
595 Вызывает SetDestinationToSourceConversionFunction(WidgetBlueprint, Binding, FMVVMBlueprintFunctionReference(WidgetBlueprint, NewConversionFunction))
```

<a id="sym-696447"></a>

## UMVVMEditorSubsystem::SetDestinationToSourceConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 598 · function

```
void UMVVMEditorSubsystem::SetDestinationToSourceConversionFunction(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,FMVVMBlueprintFunctionReference NewConversionFunction)
```

AST · строки 598–649

```
600 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
602   Если (NewConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
604     Объявляет — const UFunction* NewFunction = NewConversionFunction.GetFunction(WidgetBlueprint);
606     Если (!IsValidConversionFunction(WidgetBlueprint, NewFunction, Binding.SourcePath, FMVVMBlueprintPropertyPath()))
608       Записывает в NewConversionFunction значение FMVVMBlueprintFunctionReference()
611   Иначе
611     Если (NewConversionFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
613       Если (NewConversionFunction.GetNode().Get() == nullptr)
615         Записывает в NewConversionFunction значение FMVVMBlueprintFunctionReference()
619   Объявляет — const FMVVMBlueprintFunctionReference PreviousConversionFunction = Binding.Conversion.DestinationToSourceConversion != nullptr ? Binding.Conversion.DestinationToSourceConversion->GetConversionFunction() : FMVVMBlueprintFunctionReference();
620   Если (PreviousConversionFunction != NewConversionFunction)
622     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConversionFunction", "Set Conversion Function"));
624     Вызывает WidgetBlueprint->Modify()
626     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion))
628     Если (Binding.Conversion.DestinationToSourceConversion)
630       Вызывает Binding.Conversion.DestinationToSourceConversion->RemoveWrapperGraph(WidgetBlueprint)
631       Записывает в Binding.Conversion.DestinationToSourceConversion значение nullptr
633     Записывает в Binding.DestinationPath значение FMVVMBlueprintPropertyPath()
635     Если (NewConversionFunction.GetType() != EMVVMBlueprintFunctionReferenceType::None)
637       Записывает в Binding.Conversion.DestinationToSourceConversion значение NewObject<UMVVMBlueprintViewConversionFunction>(WidgetBlueprint)
638       Объявляет — FName GraphName = UE::MVVM::ConversionFunctionHelper::CreateWrapperName(Binding, true);
641       Вызывает Binding.Conversion.DestinationToSourceConversion->SetDestinationPath(Binding.DestinationPath)
642       Вызывает Binding.Conversion.DestinationToSourceConversion->Initialize(WidgetBlueprint, GraphName, NewConversionFunction)
645     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion))
646     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696448"></a>

## UMVVMEditorSubsystem::SetDestinationPathForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 651 · function

```
void UMVVMEditorSubsystem::SetDestinationPathForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,FMVVMBlueprintPropertyPath PropertyPath,bool bAllowEventConversion)
```

AST · строки 651–691

```
653 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
655   Объявляет — bool bHasConversion = Binding.Conversion.DestinationToSourceConversion != nullptr;
656   Объявляет — bool bEventSupported = bAllowEventConversion && UMVVMBlueprintViewEvent::Supports(WidgetBlueprint, PropertyPath);
658   Если (bEventSupported || bHasConversion || Binding.DestinationPath != PropertyPath)
660     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingProperty", "Set Binding Property"));
662     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, DestinationPath))
664     Объявляет — UMVVMBlueprintViewEvent* Event = nullptr;
665     Если (bEventSupported)
667       Записывает в Event значение AddEvent(WidgetBlueprint)
670     Если (Event)
672       Вызывает Event->SetEventPath(PropertyPath)
673       Вызывает View->RemoveBinding(&Binding)
675     Иначе
677       Если (Binding.Conversion.DestinationToSourceConversion)
679         Вызывает Binding.Conversion.DestinationToSourceConversion->RemoveWrapperGraph(WidgetBlueprint)
680         Записывает в Binding.Conversion.DestinationToSourceConversion значение nullptr
682       Записывает в Binding.DestinationPath значение PropertyPath
685     Вызывает GenerateBindToDestinationPathsForBinding(WidgetBlueprint, Binding)
687     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, DestinationPath))
688     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696449"></a>

## UMVVMEditorSubsystem::SetSourcePathForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 693 · function

```
void UMVVMEditorSubsystem::SetSourcePathForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,FMVVMBlueprintPropertyPath PropertyPath)
```

AST · строки 693–715

```
695 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
697   Объявляет — bool bHasConversion = Binding.Conversion.SourceToDestinationConversion != nullptr;
698   Если (bHasConversion || Binding.SourcePath != PropertyPath)
700     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingProperty", "Set Binding Property"));
702     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, SourcePath))
704     Если (Binding.Conversion.SourceToDestinationConversion)
706       Вызывает Binding.Conversion.SourceToDestinationConversion->RemoveWrapperGraph(WidgetBlueprint)
707       Записывает в Binding.Conversion.SourceToDestinationConversion значение nullptr
709     Записывает в Binding.SourcePath значение PropertyPath
711     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, SourcePath))
712     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696450"></a>

## UMVVMEditorSubsystem::OverrideExecutionModeForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 717 · function

```
void UMVVMEditorSubsystem::OverrideExecutionModeForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,EMVVMExecutionMode Mode)
```

AST · строки 717–734

```
719 Если (!Binding.bOverrideExecutionMode || Binding.OverrideExecutionMode != Mode)
721   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
723     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetExecutionMode", "Set Execution Mode"));
725     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, OverrideExecutionMode))
727     Записывает в Binding.bOverrideExecutionMode значение true
728     Записывает в Binding.OverrideExecutionMode значение Mode
730     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, OverrideExecutionMode))
731     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696451"></a>

## UMVVMEditorSubsystem::ResetExecutionModeForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 736 · function

```
void UMVVMEditorSubsystem::ResetExecutionModeForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding)
```

AST · строки 736–752

```
738 Если (Binding.bOverrideExecutionMode)
740   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
742     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetExecutionMode", "Reset Execution Mode"));
744     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, OverrideExecutionMode))
746     Записывает в Binding.bOverrideExecutionMode значение false
748     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, OverrideExecutionMode))
749     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696452"></a>

## UMVVMEditorSubsystem::SetBindingTypeForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 754 · function

```
void UMVVMEditorSubsystem::SetBindingTypeForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,EMVVMBindingMode Type)
```

AST · строки 754–770

```
756 Если (Binding.BindingType != Type)
758   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
760     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingType", "Set Binding Type"));
762     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, BindingType))
764     Записывает в Binding.BindingType значение Type
766     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, BindingType))
767     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696453"></a>

## UMVVMEditorSubsystem::SetEnabledForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 772 · function

```
void UMVVMEditorSubsystem::SetEnabledForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,bool bEnabled)
```

AST · строки 772–788

```
774 Если (Binding.bEnabled != bEnabled)
776   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
778     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingEnabled", "Set Binding Enabled"));
780     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, bEnabled))
782     Записывает в Binding.bEnabled значение bEnabled
784     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, bEnabled))
785     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696454"></a>

## UMVVMEditorSubsystem::SetCompileForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 790 · function

```
void UMVVMEditorSubsystem::SetCompileForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,bool bCompile)
```

AST · строки 790–806

```
792 Если (Binding.bCompile != bCompile)
794   Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
796     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingCompiled", "Set Binding Compiled"));
798     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, bCompile))
800     Записывает в Binding.bCompile значение bCompile
802     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, bCompile))
803     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
```

<a id="sym-696455"></a>

## UMVVMEditorSubsystem::GenerateBindToDestinationPathsForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 808 · function

```
void UMVVMEditorSubsystem::GenerateBindToDestinationPathsForBinding(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding)
```

AST · строки 808–836

```
810 Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(UE::MVVM::IsForwardBinding(Binding.BindingType)))
812   Объявляет — FString MVVMBindToDestinationString = UE::MVVM::FConversionHelper::GetBindToDestinationStringFromConversionFunction(WidgetBlueprint,ConversionFunction);
813   Если (!MVVMBindToDestinationString.IsEmpty())
815     Объявляет — auto GetPinId = [&](const FString& InParamName) { for (const FMVVMBlueprintPin& Pin : Binding.Conversion.SourceToDestinationConversion->GetPins()) { if (Pin.GetId().GetNames().Contains(InParamName)) { return Pin.GetId(); } } return FMVVMBlueprintPinId(); };
828     Объявляет — FMVVMBlueprintPinId MVVMBindToDestinationPinId = GetPinId(MVVMBindToDestinationString);
829     Если (MVVMBindToDestinationPinId.IsValid())
831       Объявляет — const UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
832       Вызывает Subsystem->SetPathForConversionFunctionArgument(WidgetBlueprint, Binding, MVVMBindToDestinationPinId, Binding.DestinationPath, true)
```

<a id="sym-696456"></a>

## UMVVMEditorSubsystem::GenerateBindToDestinationPathsForBinding::__anon4be655f50402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 816 · function

```
UMVVMEditorSubsystem::GenerateBindToDestinationPathsForBinding::__anon4be655f50402(const FString& InParamName)
```

Лямбда AST · строки 816–826

```
815 Захват лямбды — [&]
817 Перебор — for (const FMVVMBlueprintPin& Pin : Binding.Conversion.SourceToDestinationConversion->GetPins())
819   Если (Pin.GetId().GetNames().Contains(InParamName))
821     Возвращает Pin.GetId()
825 Возвращает FMVVMBlueprintPinId()
```

<a id="sym-696457"></a>

## UMVVMEditorSubsystem::SetEventPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 838 · function

```
void UMVVMEditorSubsystem::SetEventPath(UMVVMBlueprintViewEvent * Event,FMVVMBlueprintPropertyPath PropertyPath,bool bRequestBindingConversion)
```

AST · строки 838–869

```
840 Объявляет — UMVVMBlueprintView* View = Event ? Event->GetOuterUMVVMBlueprintView() : nullptr;
841 Если (View)
843   Объявляет — UWidgetBlueprint* WidgetBlueprint = Event->GetOuterUMVVMBlueprintView()->GetOuterUMVVMWidgetBlueprintExtension_View()->GetWidgetBlueprint();
845   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEventPath", "Set Event Path"));
847   Объявляет — FName EventPath = "EventPath";
848   Вызывает UE::MVVM::Private::OnEventPreEditChange(Event, EventPath)
850   Объявляет — bool bSupports = UMVVMBlueprintViewEvent::Supports(WidgetBlueprint, PropertyPath);
852   Если (bRequestBindingConversion || !bSupports)
854     Объявляет — FMVVMBlueprintViewBinding& Binding = AddBinding(WidgetBlueprint);
855     Вызывает SetDestinationPathForBinding(WidgetBlueprint, Binding, PropertyPath, false)
856     Вызывает View->RemoveEvent(Event)
858   Если (bSupports)
860     Вызывает Event->SetEventPath(PropertyPath)
862   Иначе
864     Вызывает Event->SetEventPath(FMVVMBlueprintPropertyPath())
867   Вызывает UE::MVVM::Private::OnEventPostEditChange(Event, EventPath)
```

<a id="sym-696458"></a>

## UMVVMEditorSubsystem::SetEventDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 871 · function

```
void UMVVMEditorSubsystem::SetEventDestinationPath(UMVVMBlueprintViewEvent * Event,FMVVMBlueprintPropertyPath PropertyPath)
```

AST · строки 871–885

```
873 Объявляет — const UMVVMBlueprintView* View = Event ? Event->GetOuterUMVVMBlueprintView() : nullptr;
874 Если (View)
876   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEventDestinationPath", "Set Destination Path"));
878   Объявляет — FName DestinationPath = "DestinationPath";
879   Вызывает UE::MVVM::Private::OnEventPreEditChange(Event, DestinationPath)
881   Вызывает Event->SetDestinationPath(PropertyPath)
883   Вызывает UE::MVVM::Private::OnEventPostEditChange(Event, DestinationPath)
```

<a id="sym-696459"></a>

## UMVVMEditorSubsystem::SetEventArgumentPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 887 · function

```
void UMVVMEditorSubsystem::SetEventArgumentPath(UMVVMBlueprintViewEvent * Event,const FMVVMBlueprintPinId & ParameterId,const FMVVMBlueprintPropertyPath & Path) const
```

AST · строки 887–900

```
889 Объявляет — const UMVVMBlueprintView* View = Event ? Event->GetOuterUMVVMBlueprintView() : nullptr;
890 Если (View)
892   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetEventPath", "Set Event Path"));
894   Вызывает UE::MVVM::Private::OnEventPreEditChange(Event, "SavedPins")
896   Вызывает Event->SetPinPath(ParameterId, Path)
898   Вызывает UE::MVVM::Private::OnEventPostEditChange(Event, "SavedPins")
```

<a id="sym-696460"></a>

## UMVVMEditorSubsystem::SetEnabledForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 902 · function

```
void UMVVMEditorSubsystem::SetEnabledForEvent(UMVVMBlueprintViewEvent * Event,bool bEnabled)
```

AST · строки 902–918

```
904 Если (Event->bEnabled != bEnabled)
906   Объявляет — const UMVVMBlueprintView* View = Event ? Event->GetOuterUMVVMBlueprintView() : nullptr;
907   Если (View)
909     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingEnabled", "Set Binding Enabled"));
911     Вызывает UE::MVVM::Private::OnEventPreEditChange(Event, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewEvent, bEnabled))
913     Записывает в Event->bEnabled значение bEnabled
915     Вызывает UE::MVVM::Private::OnEventPostEditChange(Event, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewEvent, bEnabled))
```

<a id="sym-696461"></a>

## UMVVMEditorSubsystem::SetCompileForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 920 · function

```
void UMVVMEditorSubsystem::SetCompileForEvent(UMVVMBlueprintViewEvent * Event,bool bCompile)
```

AST · строки 920–936

```
922 Если (Event->bCompile != bCompile)
924   Объявляет — const UMVVMBlueprintView* View = Event ? Event->GetOuterUMVVMBlueprintView() : nullptr;
925   Если (View)
927     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingCompiled", "Set Binding Compiled"));
929     Вызывает UE::MVVM::Private::OnEventPreEditChange(Event, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewEvent, bCompile))
931     Записывает в Event->bCompile значение bCompile
933     Вызывает UE::MVVM::Private::OnEventPostEditChange(Event, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewEvent, bCompile))
```

<a id="sym-696462"></a>

## UMVVMEditorSubsystem::SetConditionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 938 · function

```
void UMVVMEditorSubsystem::SetConditionPath(UMVVMBlueprintViewCondition * Condition,FMVVMBlueprintPropertyPath PropertyPath,bool bRequestBindingConversion)
```

AST · строки 938–952

```
940 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
941 Если (View)
943   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionPath", "Set Condition Path"));
945   Объявляет — FName ConditionPath = "ConditionPath";
946   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, ConditionPath)
948   Вызывает Condition->SetConditionPath(PropertyPath)
950   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, ConditionPath)
```

<a id="sym-696463"></a>

## UMVVMEditorSubsystem::SetConditionDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 954 · function

```
void UMVVMEditorSubsystem::SetConditionDestinationPath(UMVVMBlueprintViewCondition * Condition,FMVVMBlueprintPropertyPath PropertyPath)
```

AST · строки 954–968

```
956 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
957 Если (View)
959   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionDestinationPath", "Set Condition Destination Path"));
961   Объявляет — FName DestinationPath = "DestinationPath";
962   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, DestinationPath)
964   Вызывает Condition->SetDestinationPath(PropertyPath)
966   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, DestinationPath)
```

<a id="sym-696464"></a>

## UMVVMEditorSubsystem::SetConditionArgumentPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 970 · function

```
void UMVVMEditorSubsystem::SetConditionArgumentPath(UMVVMBlueprintViewCondition * Condition,const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & PropertyPath) const
```

AST · строки 970–984

```
972 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
973 Если (View)
975   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionParameterPath", "Set Condition Parameter Path"));
977   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, "SavedPins")
979   Вызывает Condition->SetPinPath(PinId, PropertyPath)
981   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, "SavedPins")
```

<a id="sym-696465"></a>

## UMVVMEditorSubsystem::SetEnabledForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 986 · function

```
void UMVVMEditorSubsystem::SetEnabledForCondition(UMVVMBlueprintViewCondition * Condition,bool bEnabled)
```

AST · строки 986–1002

```
988 Если (Condition->bEnabled != bEnabled)
990   Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
991   Если (View)
993     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingEnabled", "Set Binding Enabled"));
995     Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewCondition, bEnabled))
997     Записывает в Condition->bEnabled значение bEnabled
999     Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewCondition, bEnabled))
```

<a id="sym-696466"></a>

## UMVVMEditorSubsystem::SetCompileForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1004 · function

```
void UMVVMEditorSubsystem::SetCompileForCondition(UMVVMBlueprintViewCondition * Condition,bool bCompile)
```

AST · строки 1004–1020

```
1006 Если (Condition->bCompile != bCompile)
1008   Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
1009   Если (View)
1011     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBindingCompiled", "Set Binding Compiled"));
1013     Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewCondition, bCompile))
1015     Записывает в Condition->bCompile значение bCompile
1017     Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, GET_MEMBER_NAME_CHECKED(UMVVMBlueprintViewCondition, bCompile))
```

<a id="sym-696467"></a>

## UMVVMEditorSubsystem::SetConditionOperation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1022 · function

```
void UMVVMEditorSubsystem::SetConditionOperation(UMVVMBlueprintViewCondition * Condition,EMVVMConditionOperation Operation)
```

AST · строки 1022–1037

```
1024 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
1025 Если (View)
1027   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionOperation", "Set Condition Operation"));
1029   Объявляет — FName ConditionOperation = "ConditionOperation";
1030   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, ConditionOperation)
1032   Вызывает Condition->SetOperation(Operation)
1034   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, ConditionOperation)
```

<a id="sym-696468"></a>

## UMVVMEditorSubsystem::SetConditionOperationValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1039 · function

```
void UMVVMEditorSubsystem::SetConditionOperationValue(UMVVMBlueprintViewCondition * Condition,float Value)
```

AST · строки 1039–1053

```
1041 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
1042 Если (View)
1044   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionOperationValue", "Set Condition Operation Value"));
1046   Объявляет — FName ValueName = "Value";
1047   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, ValueName)
1049   Вызывает Condition->SetOperationValue(Value)
1051   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, ValueName)
```

<a id="sym-696469"></a>

## UMVVMEditorSubsystem::SetConditionOperationMaxValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1055 · function

```
void UMVVMEditorSubsystem::SetConditionOperationMaxValue(UMVVMBlueprintViewCondition * Condition,float MaxValue)
```

AST · строки 1055–1069

```
1057 Объявляет — const UMVVMBlueprintView* View = Condition ? Condition->GetOuterUMVVMBlueprintView() : nullptr;
1058 Если (View)
1060   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConditionOperationMaxValue", "Set Condition Operation Maximum Value"));
1062   Объявляет — FName ValueName = "MaxValue";
1063   Вызывает UE::MVVM::Private::OnConditionPreEditChange(Condition, ValueName)
1065   Вызывает Condition->SetOperationMaxValue(MaxValue)
1067   Вызывает UE::MVVM::Private::OnConditionPostEditChange(Condition, ValueName)
```

<a id="sym-696470"></a>

## UE::MVVM::Private::GetCallingContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1074 · function

```
UClass * UE::MVVM::Private::GetCallingContext(const UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 1074–1078

```
1076 Возвращает WidgetBlueprint->GeneratedClass ? WidgetBlueprint->GeneratedClass : WidgetBlueprint->SkeletonGeneratedClass ? WidgetBlueprint->SkeletonGeneratedClass : WidgetBlueprint->ParentClass
```

<a id="sym-696471"></a>

## UMVVMEditorSubsystem::IsValidConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1081 · function

```
bool UMVVMEditorSubsystem::IsValidConversionFunction(const UWidgetBlueprint * WidgetBlueprint,const UFunction * Function,const FMVVMBlueprintPropertyPath & Source,const FMVVMBlueprintPropertyPath & Destination) const
```

AST · строки 1081–1108

```
1083 Если (WidgetBlueprint == nullptr || Function == nullptr)
1085   Возвращает false
1088 Объявляет — UClass* CallingContext = UE::MVVM::Private::GetCallingContext(WidgetBlueprint);
1090 Объявляет — const FProperty* SourceProperty = nullptr;
1091 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> SourceFields = Source.GetFields(CallingContext);
1092 Если (SourceFields.Num() > 0)
1094   Записывает в SourceProperty значение SourceFields.Last().IsProperty() ? SourceFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetReturnProperty(SourceFields.Last().GetFunction())
1097 Объявляет — const FProperty* DestinationProperty = nullptr;
1098 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> DestFields = Destination.GetFields(CallingContext);
1099 Если (DestFields.Num() > 0)
1101   Если (!DestFields.Last().IsEmpty())
1103     Записывает в DestinationProperty значение DestFields.Last().IsProperty() ? DestFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetFirstArgumentProperty(DestFields.Last().GetFunction())
1107 Возвращает IsValidConversionFunction(WidgetBlueprint, Function, SourceProperty, DestinationProperty)
```

<a id="sym-696472"></a>

## UMVVMEditorSubsystem::IsValidConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1110 · function

```
bool UMVVMEditorSubsystem::IsValidConversionFunction(const UWidgetBlueprint * WidgetBlueprint,const UFunction * Function,const FProperty * ExpectedArgumentType,const FProperty * ExptectedReturnType) const
```

AST · строки 1110–1159

```
1112 Если (WidgetBlueprint == nullptr || Function == nullptr)
1114   Возвращает false
1117 Если (!UMVVMBlueprintViewConversionFunction::IsValidConversionFunction(WidgetBlueprint, Function))
1119   Возвращает false
1124 Если (ExpectedArgumentType)
1126   Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(Function);
1127   Вызывает check(ArgumentsResult.HasValue())
1129   Объявляет — bool bAnyCompatible = false;
1131   Объявляет — const TArray<const FProperty*>& ConversionArgProperties = ArgumentsResult.GetValue();
1132   Перебор — for (const FProperty* ArgumentProperty : ConversionArgProperties)
1134     Если (UE::MVVM::BindingHelper::ArePropertiesCompatible(ExpectedArgumentType, ArgumentProperty))
1136       Записывает в bAnyCompatible значение true
1137       Выходит из ближайшего цикла или switch — break;
1140   Если (!bAnyCompatible)
1142     Возвращает false
1146 Если (ExptectedReturnType)
1148   Объявляет — TValueOrError<const FProperty*, FText> ReturnResult = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(Function);
1149   Вызывает check(ReturnResult.HasValue())
1152   Если (!UE::MVVM::BindingHelper::ArePropertiesCompatible(ReturnResult.GetValue(), ExptectedReturnType))
1154     Возвращает false
1158 Возвращает true
```

<a id="sym-696473"></a>

## UMVVMEditorSubsystem::IsValidConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1161 · function

```
bool UMVVMEditorSubsystem::IsValidConversionNode(const UWidgetBlueprint * WidgetBlueprint,const TSubclassOf<UK2Node> Function,const FMVVMBlueprintPropertyPath & Source,const FMVVMBlueprintPropertyPath & Destination) const
```

AST · строки 1161–1188

```
1163 Если (WidgetBlueprint == nullptr || Function.Get() == nullptr)
1165   Возвращает false
1168 Объявляет — UClass* CallingContext = UE::MVVM::Private::GetCallingContext(WidgetBlueprint);
1170 Объявляет — const FProperty* SourceProperty = nullptr;
1171 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> SourceFields = Source.GetFields(CallingContext);
1172 Если (SourceFields.Num() > 0)
1174   Записывает в SourceProperty значение SourceFields.Last().IsProperty() ? SourceFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetReturnProperty(SourceFields.Last().GetFunction())
1177 Объявляет — const FProperty* DestinationProperty = nullptr;
1178 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> DestFields = Destination.GetFields(CallingContext);
1179 Если (DestFields.Num() > 0)
1181   Если (!DestFields.Last().IsEmpty())
1183     Записывает в DestinationProperty значение DestFields.Last().IsProperty() ? DestFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetFirstArgumentProperty(DestFields.Last().GetFunction())
1187 Возвращает IsValidConversionNode(WidgetBlueprint, Function, SourceProperty, DestinationProperty)
```

<a id="sym-696474"></a>

## UMVVMEditorSubsystem::IsValidConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1190 · function

```
bool UMVVMEditorSubsystem::IsValidConversionNode(const UWidgetBlueprint * WidgetBlueprint,const TSubclassOf<UK2Node> Function,const FProperty * ExpectedArgumentType,const FProperty * ExptectedReturnType) const
```

AST · строки 1190–1260

```
1192 Если (WidgetBlueprint == nullptr || Function.Get() == nullptr)
1194   Возвращает false
1197 Если (!UMVVMBlueprintViewConversionFunction::IsValidConversionNode(WidgetBlueprint, Function))
1199   Возвращает false
1202 Объявляет — UClass* CallingContext = UE::MVVM::Private::GetCallingContext(WidgetBlueprint);
1205 Если (ExpectedArgumentType)
1207   Объявляет — FEdGraphPinType SourcePinType;
1208   Если (!GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(ExpectedArgumentType, SourcePinType))
1210     Возвращает false
1213   Объявляет — TArray<UEdGraphPin*> InputPins = UE::MVVM::ConversionFunctionHelper::FindInputPins(Function.GetDefaultObject());
1214   Если (InputPins.Num() == 0)
1216     Возвращает false
1219   Объявляет — bool bAnyCompatible = false;
1220   Перебор — for (const UEdGraphPin* ArgumentPin : InputPins)
1222     Объявляет — bool bIgnoreArray = true;
1223     Объявляет — const bool bTypesMatch = GetDefault<UEdGraphSchema_K2>()->ArePinTypesCompatible(SourcePinType, ArgumentPin->PinType, CallingContext, bIgnoreArray);
1224     Если (bTypesMatch)
1226       Записывает в bAnyCompatible значение true
1227       Выходит из ближайшего цикла или switch — break;
1230   Если (!bAnyCompatible)
1232     Возвращает false
1236 Если (ExptectedReturnType)
1238   Объявляет — FEdGraphPinType DestinationPinType;
1239   Если (!GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(ExptectedReturnType, DestinationPinType))
1241     Возвращает false
1244   Объявляет — UEdGraphPin* ReturnPin = UE::MVVM::ConversionFunctionHelper::FindOutputPin(Function.GetDefaultObject());
1245   Если (ReturnPin == nullptr)
1247     Возвращает false
1251   Объявляет — bool bIgnoreArray = true;
1252   Объявляет — const bool bTypesMatch = GetDefault<UEdGraphSchema_K2>()->ArePinTypesCompatible(ReturnPin->PinType, DestinationPinType, CallingContext, bIgnoreArray);
1253   Если (!bTypesMatch)
1255     Возвращает false
1259 Возвращает true
```

<a id="sym-696475"></a>

## UMVVMEditorSubsystem::IsValidConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1262 · function

```
bool UMVVMEditorSubsystem::IsValidConversionFunction(const UWidgetBlueprint * WidgetBlueprint,UE::MVVM::FConversionFunctionValue Function,const FProperty * ExpectedArgumentType,const FProperty * ExptectedReturnType) const
```

AST · строки 1262–1273

```
1264 Если (Function.IsFunction())
1266   Возвращает IsValidConversionFunction(WidgetBlueprint, Function.GetFunction(), ExpectedArgumentType, ExptectedReturnType)
1268 Иначе
1268   Если (Function.IsNode())
1270     Возвращает IsValidConversionNode(WidgetBlueprint, Function.GetNode(), ExpectedArgumentType, ExptectedReturnType)
1272 Возвращает false
```

<a id="sym-696476"></a>

## UMVVMEditorSubsystem::IsSimpleConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1275 · function

```
bool UMVVMEditorSubsystem::IsSimpleConversionFunction(const UFunction * Function) const
```

AST · строки 1275–1296

```
1277 Объявляет — TValueOrError<const FProperty*, FText> ReturnResult = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(Function);
1278 Если (ReturnResult.HasError())
1280   Возвращает false
1283 Объявляет — const FProperty* ReturnProperty = ReturnResult.GetValue();
1284 Если (ReturnProperty == nullptr)
1286   Возвращает false
1289 Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(Function);
1290 Если (ArgumentsResult.HasError())
1292   Возвращает false
1295 Возвращает ArgumentsResult.GetValue().Num() == 1
```

<a id="sym-696477"></a>

## UMVVMEditorSubsystem::GetConversionFunctionGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1298 · function

```
UEdGraph * UMVVMEditorSubsystem::GetConversionFunctionGraph(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,bool bSourceToDestination) const
```

AST · строки 1298–1305

```
1300 Если (const UMVVMBlueprintViewConversionFunction* Found = Binding.Conversion.GetConversionFunction(bSourceToDestination))
1302   Возвращает Found->GetWrapperGraph()
1304 Возвращает nullptr
```

<a id="sym-696478"></a>

## UMVVMEditorSubsystem::GetConversionFunctionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1307 · function

```
UK2Node_CallFunction * UMVVMEditorSubsystem::GetConversionFunctionNode(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,bool bSourceToDestination) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1307–1310

```
1309 Возвращает nullptr
```

<a id="sym-696479"></a>

## UMVVMEditorSubsystem::GetAvailableConversionFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1312 · function

```
TArray<UFunction * > UMVVMEditorSubsystem::GetAvailableConversionFunctions(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & Source,const FMVVMBlueprintPropertyPath & Destination) const
```

AST · строки 1312–1351

```
1314 Если (WidgetBlueprint == nullptr)
1316   Возвращает TArray<UFunction*>()
1319 Объявляет — UClass* CallingContext = UE::MVVM::Private::GetCallingContext(WidgetBlueprint);
1321 Объявляет — const FProperty* SourceProperty = nullptr;
1322 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> SourceFields = Source.GetFields(CallingContext);
1323 Если (SourceFields.Num() > 0)
1325   Записывает в SourceProperty значение SourceFields.Last().IsProperty() ? SourceFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetReturnProperty(SourceFields.Last().GetFunction())
1328 Объявляет — const FProperty* DestinationProperty = nullptr;
1329 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> DestFields = Destination.GetFields(CallingContext);
1330 Если (DestFields.Num() > 0)
1332   Если (!DestFields.Last().IsEmpty())
1334     Записывает в DestinationProperty значение DestFields.Last().IsProperty() ? DestFields.Last().GetProperty() : UE::MVVM::BindingHelper::GetFirstArgumentProperty(DestFields.Last().GetFunction())
1338 Объявляет — TArray<UE::MVVM::FConversionFunctionValue> NewResult = GetConversionFunctions(WidgetBlueprint, SourceProperty, DestinationProperty);
1339 Объявляет — TArray<UFunction*> ConversionFunctions;
1340 Вызывает ConversionFunctions.Reserve(NewResult.Num())
1342 Вызывает Algo::TransformIf(NewResult, ConversionFunctions , [](const UE::MVVM::FConversionFunctionValue& Other)->bool{ return Other.IsFunction(); } , [](const UE::MVVM::FConversionFunctionValue& Other)->UFunction*{ return const_cast<UFunction*>(Other.GetFunction()); })
1346 Вызывает ConversionFunctions.Sort([](const UFunction& A, const UFunction& B) -> bool { return A.GetFName().LexicalLess(B.GetFName()); })
1350 Возвращает ConversionFunctions
```

<a id="sym-696480"></a>

## UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1343 · function

```
bool UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50502(const UE::MVVM::FConversionFunctionValue& Other)
```

Лямбда AST · строки 1343–1343

```
1343 Захват лямбды — []
1343 Возвращает Other.IsFunction()
```

<a id="sym-696481"></a>

## UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1344 · function

```
UFunction * UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50602(const UE::MVVM::FConversionFunctionValue& Other)
```

Лямбда AST · строки 1344–1344

```
1344 Захват лямбды — []
1344 Возвращает const_cast<UFunction*>(Other.GetFunction())
```

<a id="sym-696482"></a>

## UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1347 · function

```
bool UMVVMEditorSubsystem::GetAvailableConversionFunctions::__anon4be655f50702(const UFunction& A, const UFunction& B)
```

Лямбда AST · строки 1347–1349

```
1346 Захват лямбды — []
1348 Возвращает A.GetFName().LexicalLess(B.GetFName())
```

<a id="sym-696483"></a>

## UMVVMEditorSubsystem::GetConversionFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1353 · function

```
TArray<UE::MVVM::FConversionFunctionValue> UMVVMEditorSubsystem::GetConversionFunctions(const UWidgetBlueprint * WidgetBlueprint,const FProperty * ExpectedArgumentType,const FProperty * ExptectedReturnType) const
```

AST · строки 1353–1396

```
1355 Объявляет — EMVVMDeveloperConversionFunctionFilterType FilterType = GetDefault<UMVVMDeveloperProjectSettings>()->GetConversionFunctionFilter();
1356 Если (FilterType == EMVVMDeveloperConversionFunctionFilterType::BlueprintActionRegistry)
1358   Объявляет — TArray<UE::MVVM::FConversionFunctionValue> ConversionFunctions;
1360   Объявляет — auto AddFunction = [this, &ExptectedReturnType, &ExpectedArgumentType, WidgetBlueprint, &ConversionFunctions](const UFunction* Function) { if (IsValidConversionFunction(WidgetBlueprint, UE::MVVM::FConversionFunctionValue(Function), ExpectedArgumentType, ExptectedReturnType)) { ConversionFunctions.Add(UE::MVVM::FConversionFunctionValue(Function)); } };
1368   Объявляет — const FBlueprintActionDatabase::FActionRegistry& ActionRegistry = FBlueprintActionDatabase::Get().GetAllActions();
1369   Цикл — for (auto It = ActionRegistry.CreateConstIterator(); It; ++It)
1371     Если (UObject* ActionObject = It->Key.ResolveObjectPtr())
1373       Перебор — for (const UBlueprintNodeSpawner* NodeSpawner : It->Value)
1375         Объявляет — FBlueprintActionInfo BlueprintAction(ActionObject, NodeSpawner);
1376         Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
1377         Если (Function != nullptr)
1379           Вызывает AddFunction(Function)
1384   Возвращает ConversionFunctions
1386 Иначе
1386   Если (FilterType == EMVVMDeveloperConversionFunctionFilterType::AllowedList)
1388     Если (!ConversionFunctionCollection.IsValid())
1390       Записывает в ConversionFunctionCollection значение MakeUnique<UE::MVVM::ConversionFunctionLibrary::FCollection>()
1392     Возвращает ConversionFunctionCollection->GetFunctions(WidgetBlueprint, ExpectedArgumentType, ExptectedReturnType)
1395 Возвращает TArray<UE::MVVM::FConversionFunctionValue>()
```

<a id="sym-696484"></a>

## UMVVMEditorSubsystem::GetConversionFunctions::__anon4be655f50802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1361 · function

```
UMVVMEditorSubsystem::GetConversionFunctions::__anon4be655f50802(const UFunction* Function)
```

Лямбда AST · строки 1361–1366

```
1360 Захват лямбды — [this, &ExptectedReturnType, &ExpectedArgumentType, WidgetBlueprint, &ConversionFunctions]
1362 Если (IsValidConversionFunction(WidgetBlueprint, UE::MVVM::FConversionFunctionValue(Function), ExpectedArgumentType, ExptectedReturnType))
1364   Вызывает ConversionFunctions.Add(UE::MVVM::FConversionFunctionValue(Function))
```

<a id="sym-696485"></a>

## UMVVMEditorSubsystem::GetConversionFunctionPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1398 · function

```
TArray<FMVVMBlueprintPinId> UMVVMEditorSubsystem::GetConversionFunctionPins(const UWidgetBlueprint * WidgetBlueprint,const UE::MVVM::FConversionFunctionValue & Function,const FProperty * ExpectedArgumentType) const
```

AST · строки 1398–1456

```
1400 Объявляет — TArray<FMVVMBlueprintPinId> OutPins;
1401 Если (Function.IsFunction())
1403   Объявляет — TValueOrError<TArray<const FProperty*>, FText> ArgumentsResult = UE::MVVM::BindingHelper::TryGetArgumentsForConversionFunction(Function.GetFunction());
1404   Если (ArgumentsResult.HasError())
1406     Возвращает OutPins
1408   Перебор — for (const FProperty* ArgumentProperty : ArgumentsResult.GetValue())
1410     Если (UE::MVVM::BindingHelper::ArePropertiesCompatible(ExpectedArgumentType, ArgumentProperty))
1412       Объявляет — TArray<FName> Names = { ArgumentProperty->GetFName() };
1413       Вызывает OutPins.Add(FMVVMBlueprintPinId(MoveTemp(Names)))
1417   Возвращает OutPins
1419 Иначе
1419   Если (Function.IsNode())
1421     Объявляет — FEdGraphPinType SourcePinType;
1422     Если (!GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(ExpectedArgumentType, SourcePinType))
1424       Возвращает OutPins
1427     Объявляет — UEdGraph* TempGraph = NewObject<UEdGraph>(GetTransientPackage(), UEdGraph::StaticClass());
1428     Записывает в TempGraph->Schema значение UEdGraphSchema_K2::StaticClass()
1431     Объявляет — UK2Node* Node = NewObject<UK2Node>(TempGraph, Function.GetNode());
1432     Вызывает Node->CreateNewGuid()
1433     Вызывает Node->PostPlacedNewNode()
1434     Вызывает Node->AllocateDefaultPins()
1436     Объявляет — TArray<UEdGraphPin*> InputPins = UE::MVVM::ConversionFunctionHelper::FindInputPins(Node);
1437     Если (InputPins.Num() == 0)
1439       Возвращает OutPins
1442     Объявляет — UClass* CallingContext = UE::MVVM::Private::GetCallingContext(WidgetBlueprint);
1444     Объявляет — bool bAnyCompatible = false;
1445     Перебор — for (const UEdGraphPin* ArgumentPin : InputPins)
1447       Объявляет — bool bIgnoreArray = true;
1448       Если (GetDefault<UEdGraphSchema_K2>()->ArePinTypesCompatible(SourcePinType, ArgumentPin->PinType, CallingContext, bIgnoreArray))
1450         Объявляет — TArray<FName> Names = { ArgumentPin->GetFName() };
1451         Вызывает OutPins.Add(FMVVMBlueprintPinId(Names))
1455 Возвращает OutPins
```

<a id="sym-696486"></a>

## UMVVMEditorSubsystem::GetPathForConversionFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1458 · function

```
FMVVMBlueprintPropertyPath UMVVMEditorSubsystem::GetPathForConversionFunctionArgument(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 1458–1473

```
1460 Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(bSourceToDestination);
1461 Если (ConversionFunction == nullptr)
1463   Возвращает FMVVMBlueprintPropertyPath()
1466 Объявляет — UEdGraphPin* GraphPin = ConversionFunction->GetOrCreateGraphPin(const_cast<UWidgetBlueprint*>(WidgetBlueprint), ParameterId);
1467 Если (GraphPin == nullptr)
1469   Возвращает FMVVMBlueprintPropertyPath()
1472 Возвращает UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(WidgetBlueprint, GraphPin, false)
```

<a id="sym-696487"></a>

## UMVVMEditorSubsystem::SetPathForConversionFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1475 · function

```
void UMVVMEditorSubsystem::SetPathForConversionFunctionArgument(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,const FMVVMBlueprintPropertyPath & Path,bool bSourceToDestination) const
```

AST · строки 1475–1494

```
1477 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
1479   Объявляет — const FText ParameterName = (!ParameterId.GetNames().IsEmpty()) ? FText::FromName(ParameterId.GetNames().Last()) : LOCTEXT("InvalidPin", "<Invalid Pin>");
1480   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("SetConversionFunctionParameter", "Changed conversion function parameter {0}"), ParameterName));
1482   Объявляет — FName NAME_Conversion = GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion);
1483   Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, NAME_Conversion)
1485   Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(bSourceToDestination);
1486   Если (ConversionFunction)
1488     Вызывает ConversionFunction->SetGraphPin(WidgetBlueprint, ParameterId, Path)
1490   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
1492   Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, NAME_Conversion)
```

<a id="sym-696488"></a>

## Private::GetGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1498 · function

```
UEdGraphPin * Private::GetGraphPin(const UMVVMEditorSubsystem * Subsystem,const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & ViewBinding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination)
```

AST · строки 1498–1505

```
1500 Если (WidgetBlueprint == nullptr)
1502   Возвращает nullptr
1504 Возвращает Subsystem->GetConversionFunctionArgumentPin(WidgetBlueprint, ViewBinding, ParameterId, bSourceToDestination)
```

<a id="sym-696489"></a>

## Private::GetGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1507 · function

```
UEdGraphPin * Private::GetGraphPin(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,const FMVVMBlueprintPinId & ParameterId)
```

AST · строки 1507–1515

```
1509 Если (WidgetBlueprint == nullptr || ViewEvent == nullptr)
1511   Возвращает nullptr
1514 Возвращает ViewEvent->GetOrCreateGraphPin(ParameterId)
```

<a id="sym-696490"></a>

## Private::DoAction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1517 · function

```
void Private::DoAction(const UMVVMEditorSubsystem * Subsystem,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,FMVVMBlueprintViewBinding * Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination,FText TransactionName,TFunctionRef<bool (const UEdGraphSchema_K2 *,UEdGraphPin *)> Test,TFunctionRef<void (const UEdGraphSchema_K2 *,UEdGraphPin *)> Action)
```

AST · строки 1517–1563

```
1521 Объявляет — UEdGraphPin* GraphPin;
1522 Если (ViewEvent)
1524   Записывает в GraphPin значение Private::GetGraphPin(WidgetBlueprint, ViewEvent, ParameterId)
1526 Иначе
1526   Если (Binding)
1528     Записывает в GraphPin значение Private::GetGraphPin(Subsystem, WidgetBlueprint, *Binding, ParameterId, bSourceToDestination)
1530   Иначе
1532     Завершает вызов без значения
1535 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1536 Если (!Test(K2Schema, GraphPin))
1538   Завершает вызов без значения
1541 Объявляет — FScopedTransaction Transaction(TransactionName);
1542 Если (ViewEvent)
1544   Объявляет — FName NAME_SavedPin = "SavedPins";
1545   Вызывает UE::MVVM::Private::OnEventPreEditChange(ViewEvent, NAME_SavedPin)
1546   Вызывает Action(K2Schema, GraphPin)
1547   Вызывает ViewEvent->SavePinValues()
1548   Вызывает UE::MVVM::Private::OnEventPostEditChange(ViewEvent, NAME_SavedPin)
1550 Иначе
1550   Если (Binding)
1552     Объявляет — FName NAME_Conversion = GET_MEMBER_NAME_CHECKED(FMVVMBlueprintViewBinding, Conversion);
1553     Объявляет — UMVVMBlueprintView* View = Subsystem->GetView(WidgetBlueprint);
1554     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding->Conversion.GetConversionFunction(bSourceToDestination);
1555     Вызывает check(View)
1556     Вызывает check(ConversionFunction)
1558     Вызывает UE::MVVM::Private::OnBindingPreEditChange(View, NAME_Conversion)
1559     Вызывает Action(K2Schema, GraphPin)
1560     Вызывает ConversionFunction->SavePinValues(WidgetBlueprint)
1561     Вызывает UE::MVVM::Private::OnBindingPostEditChange(View, NAME_Conversion)
```

<a id="sym-696491"></a>

## Private::SplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1565 · function

```
void Private::SplitPin(const UMVVMEditorSubsystem * Subsystem,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,FMVVMBlueprintViewBinding * Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination)
```

AST · строки 1565–1576

```
1567 Вызывает DoAction(Subsystem, WidgetBlueprint, ViewEvent, Binding, ParameterId, bSourceToDestination, LOCTEXT("BreakPin", "Split Struct Pin") , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)->bool { return GraphPin != nullptr && K2Schema->CanSplitStructPin(*GraphPin); } , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin) { K2Schema->SplitPin(GraphPin); })
```

<a id="sym-696492"></a>

## Private::SplitPin::__anon4be655f50902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1569 · function

```
bool Private::SplitPin::__anon4be655f50902(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1569–1571

```
1568 Захват лямбды — []
1570 Возвращает GraphPin != nullptr && K2Schema->CanSplitStructPin(*GraphPin)
```

<a id="sym-696493"></a>

## Private::SplitPin::__anon4be655f50a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1573 · function

```
Private::SplitPin::__anon4be655f50a02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1573–1575

```
1572 Захват лямбды — []
1574 Вызывает K2Schema->SplitPin(GraphPin)
```

<a id="sym-696494"></a>

## Private::CanSplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1578 · function

```
bool Private::CanSplitPin(UEdGraphPin * GraphPin)
```

AST · строки 1578–1582

```
1580 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1581 Возвращает GraphPin ? K2Schema->CanSplitStructPin(*GraphPin) && !GraphPin->bOrphanedPin : false
```

<a id="sym-696495"></a>

## Private::RecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1584 · function

```
void Private::RecombinePin(const UMVVMEditorSubsystem * Subsystem,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,FMVVMBlueprintViewBinding * Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination)
```

AST · строки 1584–1595

```
1586 Вызывает DoAction(Subsystem, WidgetBlueprint, ViewEvent, Binding, ParameterId, bSourceToDestination, LOCTEXT("BreakPin", "Split Struct Pin") , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)->bool { return GraphPin != nullptr && K2Schema->CanRecombineStructPin(*GraphPin); } , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin) { K2Schema->RecombinePin(GraphPin); })
```

<a id="sym-696496"></a>

## Private::RecombinePin::__anon4be655f50b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1588 · function

```
bool Private::RecombinePin::__anon4be655f50b02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1588–1590

```
1587 Захват лямбды — []
1589 Возвращает GraphPin != nullptr && K2Schema->CanRecombineStructPin(*GraphPin)
```

<a id="sym-696497"></a>

## Private::RecombinePin::__anon4be655f50c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1592 · function

```
Private::RecombinePin::__anon4be655f50c02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1592–1594

```
1591 Захват лямбды — []
1593 Вызывает K2Schema->RecombinePin(GraphPin)
```

<a id="sym-696498"></a>

## Private::CanRecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1597 · function

```
bool Private::CanRecombinePin(UEdGraphPin * GraphPin)
```

AST · строки 1597–1601

```
1599 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1600 Возвращает GraphPin ? K2Schema->CanRecombineStructPin(*GraphPin) && !GraphPin->bOrphanedPin : false
```

<a id="sym-696499"></a>

## Private::ResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1603 · function

```
void Private::ResetPinToDefaultValue(const UMVVMEditorSubsystem * Subsystem,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,FMVVMBlueprintViewBinding * Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination)
```

AST · строки 1603–1614

```
1605 Вызывает DoAction(Subsystem, WidgetBlueprint, ViewEvent, Binding, ParameterId, bSourceToDestination, LOCTEXT("BreakPin", "Split Struct Pin") , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)->bool { return GraphPin != nullptr && !K2Schema->DoesDefaultValueMatchAutogenerated(*GraphPin); } , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin) { K2Schema->ResetPinToAutogeneratedDefaultValue(GraphPin); })
```

<a id="sym-696500"></a>

## Private::ResetPinToDefaultValue::__anon4be655f50d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1607 · function

```
bool Private::ResetPinToDefaultValue::__anon4be655f50d02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1607–1609

```
1606 Захват лямбды — []
1608 Возвращает GraphPin != nullptr && !K2Schema->DoesDefaultValueMatchAutogenerated(*GraphPin)
```

<a id="sym-696501"></a>

## Private::ResetPinToDefaultValue::__anon4be655f50e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1611 · function

```
Private::ResetPinToDefaultValue::__anon4be655f50e02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1611–1613

```
1610 Захват лямбды — []
1612 Вызывает K2Schema->ResetPinToAutogeneratedDefaultValue(GraphPin)
```

<a id="sym-696502"></a>

## Private::CanResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1616 · function

```
bool Private::CanResetPinToDefaultValue(UEdGraphPin * GraphPin)
```

AST · строки 1616–1620

```
1618 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1619 Возвращает GraphPin ? !K2Schema->DoesDefaultValueMatchAutogenerated(*GraphPin) && !GraphPin->bOrphanedPin : false
```

<a id="sym-696503"></a>

## Private::ResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1622 · function

```
void Private::ResetOrphanedPin(const UMVVMEditorSubsystem * Subsystem,UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,FMVVMBlueprintViewBinding * Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination)
```

AST · строки 1622–1636

```
1624 Вызывает DoAction(Subsystem, WidgetBlueprint, ViewEvent, Binding, ParameterId, bSourceToDestination, LOCTEXT("BreakPin", "Split Struct Pin") , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)->bool { return GraphPin == nullptr || GraphPin->bOrphanedPin; } , [](const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin) { if (GraphPin) { K2Schema->ResetPinToAutogeneratedDefaultValue(GraphPin); } })
```

<a id="sym-696504"></a>

## Private::ResetOrphanedPin::__anon4be655f50f02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1626 · function

```
bool Private::ResetOrphanedPin::__anon4be655f50f02(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1626–1628

```
1625 Захват лямбды — []
1627 Возвращает GraphPin == nullptr || GraphPin->bOrphanedPin
```

<a id="sym-696505"></a>

## Private::ResetOrphanedPin::__anon4be655f51002

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1630 · function

```
Private::ResetOrphanedPin::__anon4be655f51002(const UEdGraphSchema_K2* K2Schema, UEdGraphPin* GraphPin)
```

Лямбда AST · строки 1630–1635

```
1629 Захват лямбды — []
1631 Если (GraphPin)
1633   Вызывает K2Schema->ResetPinToAutogeneratedDefaultValue(GraphPin)
```

<a id="sym-696506"></a>

## Private::CanResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1638 · function

```
bool Private::CanResetOrphanedPin(UEdGraphPin * GraphPin)
```

Выбирает возвращаемое выражение по условию GraphPin. При истинном условии вычисляется GraphPin->bOrphanedPin, при ложном — true.

AST · строки 1638–1641

```
1640 Возвращает GraphPin ? GraphPin->bOrphanedPin : true
```

<a id="sym-696507"></a>

## UMVVMEditorSubsystem::SplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1644 · function

```
void UMVVMEditorSubsystem::SplitPin(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

Передаёт управление Private::SplitPin с аргументами this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination. Сам вызов записан как отдельная инструкция.

AST · строки 1644–1647

```
1646 Вызывает Private::SplitPin(this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination)
```

<a id="sym-696508"></a>

## UMVVMEditorSubsystem::CanSplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1649 · function

```
bool UMVVMEditorSubsystem::CanSplitPin(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 1649–1653

```
1651 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(this, WidgetBlueprint, Binding, ParameterId, bSourceToDestination);
1652 Возвращает Private::CanSplitPin(GraphPin)
```

<a id="sym-696509"></a>

## UMVVMEditorSubsystem::SplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1655 · function

```
void UMVVMEditorSubsystem::SplitPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,const FMVVMBlueprintPinId & ParameterId) const
```

Передаёт управление Private::SplitPin с аргументами this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1655–1658

```
1657 Вызывает Private::SplitPin(this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true)
```

<a id="sym-696510"></a>

## UMVVMEditorSubsystem::CanSplitPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1660 · function

```
bool UMVVMEditorSubsystem::CanSplitPin(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * Event,const FMVVMBlueprintPinId & ParameterId) const
```

AST · строки 1660–1664

```
1662 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(WidgetBlueprint, Event, ParameterId);
1663 Возвращает Private::CanSplitPin(GraphPin)
```

<a id="sym-696511"></a>

## UMVVMEditorSubsystem::RecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1666 · function

```
void UMVVMEditorSubsystem::RecombinePin(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

Передаёт управление Private::RecombinePin с аргументами this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination. Сам вызов записан как отдельная инструкция.

AST · строки 1666–1669

```
1668 Вызывает Private::RecombinePin(this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination)
```

<a id="sym-696512"></a>

## UMVVMEditorSubsystem::CanRecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1671 · function

```
bool UMVVMEditorSubsystem::CanRecombinePin(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 1671–1675

```
1673 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(this, WidgetBlueprint, Binding, ParameterId, bSourceToDestination);
1674 Возвращает Private::CanRecombinePin(GraphPin)
```

<a id="sym-696513"></a>

## UMVVMEditorSubsystem::RecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1677 · function

```
void UMVVMEditorSubsystem::RecombinePin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,const FMVVMBlueprintPinId & ParameterId) const
```

Передаёт управление Private::RecombinePin с аргументами this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1677–1680

```
1679 Вызывает Private::RecombinePin(this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true)
```

<a id="sym-696514"></a>

## UMVVMEditorSubsystem::CanRecombinePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1682 · function

```
bool UMVVMEditorSubsystem::CanRecombinePin(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * Event,const FMVVMBlueprintPinId & ParameterId) const
```

AST · строки 1682–1686

```
1684 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(WidgetBlueprint, Event, ParameterId);
1685 Возвращает Private::CanRecombinePin(GraphPin)
```

<a id="sym-696515"></a>

## UMVVMEditorSubsystem::ResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1688 · function

```
void UMVVMEditorSubsystem::ResetPinToDefaultValue(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

Передаёт управление Private::ResetPinToDefaultValue с аргументами this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination. Сам вызов записан как отдельная инструкция.

AST · строки 1688–1691

```
1690 Вызывает Private::ResetPinToDefaultValue(this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination)
```

<a id="sym-696516"></a>

## UMVVMEditorSubsystem::CanResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1693 · function

```
bool UMVVMEditorSubsystem::CanResetPinToDefaultValue(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 1693–1697

```
1695 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(this, WidgetBlueprint, Binding, ParameterId, bSourceToDestination);
1696 Возвращает Private::CanResetPinToDefaultValue(GraphPin)
```

<a id="sym-696517"></a>

## UMVVMEditorSubsystem::ResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1699 · function

```
void UMVVMEditorSubsystem::ResetPinToDefaultValue(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,const FMVVMBlueprintPinId & ParameterId) const
```

Передаёт управление Private::ResetPinToDefaultValue с аргументами this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1699–1702

```
1701 Вызывает Private::ResetPinToDefaultValue(this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true)
```

<a id="sym-696518"></a>

## UMVVMEditorSubsystem::CanResetPinToDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1704 · function

```
bool UMVVMEditorSubsystem::CanResetPinToDefaultValue(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * Event,const FMVVMBlueprintPinId & ParameterId) const
```

AST · строки 1704–1708

```
1706 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(WidgetBlueprint, Event, ParameterId);
1707 Возвращает Private::CanResetPinToDefaultValue(GraphPin)
```

<a id="sym-696519"></a>

## UMVVMEditorSubsystem::ResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1710 · function

```
void UMVVMEditorSubsystem::ResetOrphanedPin(UWidgetBlueprint * WidgetBlueprint,FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

Передаёт управление Private::ResetOrphanedPin с аргументами this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination. Сам вызов записан как отдельная инструкция.

AST · строки 1710–1713

```
1712 Вызывает Private::ResetOrphanedPin(this, WidgetBlueprint, nullptr, &Binding, ParameterId, bSourceToDestination)
```

<a id="sym-696520"></a>

## UMVVMEditorSubsystem::CanResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1715 · function

```
bool UMVVMEditorSubsystem::CanResetOrphanedPin(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewBinding & Binding,const FMVVMBlueprintPinId & ParameterId,bool bSourceToDestination) const
```

AST · строки 1715–1719

```
1717 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(this, WidgetBlueprint, Binding, ParameterId, bSourceToDestination);
1718 Возвращает Private::CanResetOrphanedPin(GraphPin)
```

<a id="sym-696521"></a>

## UMVVMEditorSubsystem::ResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1721 · function

```
void UMVVMEditorSubsystem::ResetOrphanedPin(UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * ViewEvent,const FMVVMBlueprintPinId & ParameterId) const
```

Передаёт управление Private::ResetOrphanedPin с аргументами this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1721–1724

```
1723 Вызывает Private::ResetOrphanedPin(this, WidgetBlueprint, ViewEvent, nullptr, ParameterId, true)
```

<a id="sym-696522"></a>

## UMVVMEditorSubsystem::CanResetOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1726 · function

```
bool UMVVMEditorSubsystem::CanResetOrphanedPin(const UWidgetBlueprint * WidgetBlueprint,UMVVMBlueprintViewEvent * Event,const FMVVMBlueprintPinId & ParameterId) const
```

AST · строки 1726–1730

```
1728 Объявляет — UEdGraphPin* GraphPin = Private::GetGraphPin(WidgetBlueprint, Event, ParameterId);
1729 Возвращает Private::CanResetOrphanedPin(GraphPin)
```

<a id="sym-696523"></a>

## UMVVMEditorSubsystem::GetBindableWidgets

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1732 · function

```
TArray<UE::MVVM::FBindingSource> UMVVMEditorSubsystem::GetBindableWidgets(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 1732–1769

```
1734 Объявляет — TArray<UE::MVVM::FBindingSource> Sources;
1736 Объявляет — const UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree;
1737 Если (WidgetTree == nullptr)
1739   Возвращает Sources
1742 Объявляет — TArray<UWidget*> AllWidgets;
1743 Вызывает WidgetTree->GetAllWidgets(AllWidgets)
1745 Вызывает Sources.Reserve(AllWidgets.Num() + 1)
1748 Если (UClass* BPClass = WidgetBlueprint->GeneratedClass)
1750   Объявляет — TArray<FMVVMAvailableBinding> Bindings = UMVVMSubsystem::GetAvailableBindings(BPClass, WidgetBlueprint->GeneratedClass);
1751   Если (Bindings.Num() > 0)
1754     Вызывает Sources.Add(UE::MVVM::FBindingSource::CreateForBlueprint(WidgetBlueprint))
1758 Перебор — for (const UWidget* Widget : AllWidgets)
1760   Объявляет — TArray<FMVVMAvailableBinding> Bindings = UMVVMSubsystem::GetAvailableBindings(Widget->GetClass(), WidgetBlueprint->GeneratedClass);
1761   Если (Bindings.Num() > 0)
1764     Вызывает Sources.Add(UE::MVVM::FBindingSource::CreateForWidget(WidgetBlueprint, Widget))
1768 Возвращает Sources
```

<a id="sym-696524"></a>

## UMVVMEditorSubsystem::GetAllViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1771 · function

```
TArray<UE::MVVM::FBindingSource> UMVVMEditorSubsystem::GetAllViewModels(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 1771–1787

```
1773 Объявляет — TArray<UE::MVVM::FBindingSource> Sources;
1775 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
1777   Объявляет — const TArrayView<const FMVVMBlueprintViewModelContext> ViewModels = View->GetViewModels();
1778   Вызывает Sources.Reserve(ViewModels.Num())
1780   Перебор — for (const FMVVMBlueprintViewModelContext& ViewModelContext : ViewModels)
1782     Вызывает Sources.Add(UE::MVVM::FBindingSource::CreateForViewModel(WidgetBlueprint, ViewModelContext))
1786 Возвращает Sources
```

<a id="sym-696525"></a>

## UMVVMEditorSubsystem::GetChildViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1789 · function

```
TArray<FMVVMAvailableBinding> UMVVMEditorSubsystem::GetChildViewModels(TSubclassOf<UObject> Class,TSubclassOf<UObject> Accessor)
```

AST · строки 1789–1818

```
1791 Если (Class.Get() == nullptr)
1793   Возвращает TArray<FMVVMAvailableBinding>()
1796 Объявляет — TArray<FMVVMAvailableBinding> ViewModelAvailableBindingsList = UMVVMSubsystem::GetAvailableBindings(Class, Accessor);
1797 Вызывает ViewModelAvailableBindingsList.RemoveAllSwap([Class](const FMVVMAvailableBinding& Value) { UE::MVVM::FMVVMFieldVariant Variant = UE::MVVM::BindingHelper::FindFieldByName(Class.Get(), Value.GetBindingName()); const FProperty* Property = nullptr; if (Variant.IsProperty()) { Property = Variant.GetProperty(); } else if (Variant.IsFunction() && Variant.GetFunction()) { Property = UE::MVVM::BindingHelper::GetReturnProperty(Variant.GetFunction()); } if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property)) { return !ObjectProperty->PropertyClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()); } return true; })
1817 Возвращает ViewModelAvailableBindingsList
```

<a id="sym-696526"></a>

## UMVVMEditorSubsystem::GetChildViewModels::__anon4be655f51102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1798 · function

```
UMVVMEditorSubsystem::GetChildViewModels::__anon4be655f51102(const FMVVMAvailableBinding& Value)
```

Лямбда AST · строки 1798–1815

```
1797 Захват лямбды — [Class]
1799 Объявляет — UE::MVVM::FMVVMFieldVariant Variant = UE::MVVM::BindingHelper::FindFieldByName(Class.Get(), Value.GetBindingName());
1800 Объявляет — const FProperty* Property = nullptr;
1801 Если (Variant.IsProperty())
1803   Записывает в Property значение Variant.GetProperty()
1805 Иначе
1805   Если (Variant.IsFunction() && Variant.GetFunction())
1807     Записывает в Property значение UE::MVVM::BindingHelper::GetReturnProperty(Variant.GetFunction())
1810 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
1812   Возвращает !ObjectProperty->PropertyClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass())
1814 Возвращает true
```

<a id="sym-696527"></a>

## UMVVMEditorSubsystem::GetFirstBindingThatUsesViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1820 · function

```
FGuid UMVVMEditorSubsystem::GetFirstBindingThatUsesViewModel(const UWidgetBlueprint * WidgetBlueprint,FGuid ViewModelId) const
```

AST · строки 1820–1874

```
1822 Если (UMVVMBlueprintView* View = GetView(WidgetBlueprint))
1824   Перебор — for (const FMVVMBlueprintViewBinding& Binding : View->GetBindings())
1826     Если (Binding.SourcePath.GetViewModelId() == ViewModelId)
1828       Возвращает Binding.BindingId
1830     Если (Binding.DestinationPath.GetViewModelId() == ViewModelId)
1832       Возвращает Binding.BindingId
1835     Объявляет — auto TestConversionFunction = [&](bool bForward) { UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(true); if (ConversionFunction) { for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins()) { if (Pin.UsedPathAsValue() && Pin.GetPath().GetSource(WidgetBlueprint) == EMVVMBlueprintFieldPathSource::ViewModel) { if (Pin.GetPath().GetViewModelId() == ViewModelId) { return Binding.BindingId; } } } } return FGuid(); };
1854     Если (UE::MVVM::IsForwardBinding(Binding.BindingType))
1856       Объявляет — FGuid Forward = TestConversionFunction(true);
1857       Если (Forward.IsValid())
1859         Возвращает Forward
1863     Если (UE::MVVM::IsBackwardBinding(Binding.BindingType))
1865       Объявляет — FGuid Backward = TestConversionFunction(false);
1866       Если (Backward.IsValid())
1868         Возвращает Backward
1873 Возвращает FGuid()
```

<a id="sym-696528"></a>

## UMVVMEditorSubsystem::GetFirstBindingThatUsesViewModel::__anon4be655f51202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMEditorSubsystem.cpp, строка 1836 · function

```
UMVVMEditorSubsystem::GetFirstBindingThatUsesViewModel::__anon4be655f51202(bool bForward)
```

Лямбда AST · строки 1836–1852

```
1835 Захват лямбды — [&]
1837 Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(true);
1838 Если (ConversionFunction)
1840   Перебор — for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins())
1842     Если (Pin.UsedPathAsValue() && Pin.GetPath().GetSource(WidgetBlueprint) == EMVVMBlueprintFieldPathSource::ViewModel)
1844       Если (Pin.GetPath().GetViewModelId() == ViewModelId)
1846         Возвращает Binding.BindingId
1851 Возвращает FGuid()
```

<a id="sym-696529"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 27 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<UE::MVVM::FMVVMFieldVariant> &,TSet<UE::MVVM::FMVVMFieldVariant> &,TMap<const U *,UE::MVVM::FMVVMFieldVariant> &)
```

AST · строки 27–32

```
31 Пустое тело функции.
```

<a id="sym-696530"></a>

## TListTypeTraits::IsPtrValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 34 · function

```
bool TListTypeTraits::IsPtrValid(const UE::MVVM::FMVVMFieldVariant & InPtr)
```

AST · строки 34–37

```
36 Возвращает !InPtr.IsEmpty()
```

<a id="sym-696531"></a>

## TListTypeTraits::ResetPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 39 · function

```
void TListTypeTraits::ResetPtr(UE::MVVM::FMVVMFieldVariant & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает InPtr.Reset()
```

<a id="sym-696532"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 44 · function

```
UE::MVVM::FMVVMFieldVariant TListTypeTraits::MakeNullPtr()
```

Возвращает результат UE::MVVM::FMVVMFieldVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает UE::MVVM::FMVVMFieldVariant()
```

<a id="sym-696533"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 49 · function

```
UE::MVVM::FMVVMFieldVariant TListTypeTraits::NullableItemTypeConvertToItemType(const UE::MVVM::FMVVMFieldVariant & InPtr)
```

AST · строки 49–52

```
51 Возвращает InPtr
```

<a id="sym-696534"></a>

## TListTypeTraits::DebugDump

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 54 · function

```
FString TListTypeTraits::DebugDump(UE::MVVM::FMVVMFieldVariant InPtr)
```

AST · строки 54–57

```
56 Возвращает InPtr.GetName().ToString()
```

<a id="sym-696535"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 81 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<UE::MVVM::FMVVMConstFieldVariant> &,TSet<UE::MVVM::FMVVMConstFieldVariant> &,TMap<const U *,UE::MVVM::FMVVMConstFieldVariant> &)
```

AST · строки 81–86

```
85 Пустое тело функции.
```

<a id="sym-696536"></a>

## TListTypeTraits::IsPtrValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 88 · function

```
bool TListTypeTraits::IsPtrValid(const UE::MVVM::FMVVMConstFieldVariant & InPtr)
```

AST · строки 88–91

```
90 Возвращает !InPtr.IsEmpty()
```

<a id="sym-696537"></a>

## TListTypeTraits::ResetPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 93 · function

```
void TListTypeTraits::ResetPtr(UE::MVVM::FMVVMConstFieldVariant & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает InPtr.Reset()
```

<a id="sym-696538"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 98 · function

```
UE::MVVM::FMVVMConstFieldVariant TListTypeTraits::MakeNullPtr()
```

Возвращает результат UE::MVVM::FMVVMConstFieldVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает UE::MVVM::FMVVMConstFieldVariant()
```

<a id="sym-696539"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 103 · function

```
UE::MVVM::FMVVMConstFieldVariant TListTypeTraits::NullableItemTypeConvertToItemType(const UE::MVVM::FMVVMConstFieldVariant & InPtr)
```

AST · строки 103–106

```
105 Возвращает InPtr
```

<a id="sym-696540"></a>

## TListTypeTraits::DebugDump

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 108 · function

```
FString TListTypeTraits::DebugDump(UE::MVVM::FMVVMConstFieldVariant InPtr)
```

AST · строки 108–111

```
110 Возвращает InPtr.GetName().ToString()
```

<a id="sym-696541"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 135 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<FMVVMBlueprintPropertyPath> &,TSet<FMVVMBlueprintPropertyPath> &,TMap<const U *,FMVVMBlueprintPropertyPath> &)
```

AST · строки 135–140

```
139 Пустое тело функции.
```

<a id="sym-696542"></a>

## TListTypeTraits::IsPtrValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 142 · function

```
bool TListTypeTraits::IsPtrValid(const FMVVMBlueprintPropertyPath & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает InPtr.IsValid()
```

<a id="sym-696543"></a>

## TListTypeTraits::ResetPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 147 · function

```
void TListTypeTraits::ResetPtr(FMVVMBlueprintPropertyPath & InPtr)
```

AST · строки 147–150

```
149 Записывает в InPtr значение FMVVMBlueprintPropertyPath()
```

<a id="sym-696544"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 152 · function

```
FMVVMBlueprintPropertyPath TListTypeTraits::MakeNullPtr()
```

Возвращает результат FMVVMBlueprintPropertyPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FMVVMBlueprintPropertyPath()
```

<a id="sym-696545"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 157 · function

```
FMVVMBlueprintPropertyPath TListTypeTraits::NullableItemTypeConvertToItemType(const FMVVMBlueprintPropertyPath & InPtr)
```

AST · строки 157–160

```
159 Возвращает InPtr
```

<a id="sym-696546"></a>

## TListTypeTraits::DebugDump

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/MVVMFieldVariantListTraits.h, строка 162 · function

```
FString TListTypeTraits::DebugDump(FMVVMBlueprintPropertyPath InPtr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FString()
```

<a id="sym-696547"></a>

## FModelViewViewModelEditorModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 44 · function

```
void FModelViewViewModelEditorModule::StartupModule()
```

AST · строки 44–97

```
46 Вызывает FMVVMEditorStyle::CreateInstance()
48 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
49 Вызывает UMGEditorModule.OnRegisterTabsForEditor().AddRaw(this, &FModelViewViewModelEditorModule::HandleRegisterBlueprintEditorTab)
51 Записывает в PropertyBindingExtension значение MakeShared<UE::MVVM::FMVVMPropertyBindingExtension>()
52 Вызывает UMGEditorModule.GetPropertyBindingExtensibilityManager()->AddExtension(PropertyBindingExtension.ToSharedRef())
54 Записывает в ClipboardExtension значение MakeShared<UE::MVVM::FClipboardExtension>()
55 Вызывает UMGEditorModule.GetClipboardExtensibilityManager()->AddExtension(ClipboardExtension.ToSharedRef())
57 Записывает в DragDropExtension значение MakeShared<UE::MVVM::FWidgetDragDropExtension>()
58 Вызывает UMGEditorModule.GetWidgetDragDropExtensibilityManager()->AddExtension(DragDropExtension.ToSharedRef())
60 Записывает в WidgetContextMenuCustomization значение MakeShared<UE::MVVM::FWidgetContextMenuExtension>()
61 Вызывает UMGEditorModule.GetWidgetContextMenuExtensibilityManager()->AddExtension(WidgetContextMenuCustomization.ToSharedRef())
63 Записывает в ListViewBaseCustomizationExtender значение UE::MVVM::FMVVMListViewBaseExtensionCustomizationExtender::MakeInstance()
64 Вызывает UMGEditorModule.AddWidgetCustomizationExtender(ListViewBaseCustomizationExtender.ToSharedRef())
66 Записывает в PanelWidgetCustomizationExtender значение UE::MVVM::FMVVMPanelWidgetExtensionCustomizationExtender::MakeInstance()
67 Вызывает UMGEditorModule.AddWidgetCustomizationExtender(PanelWidgetCustomizationExtender.ToSharedRef())
69 Записывает в BlueprintViewDesignerExtensionFactory значение MakeShared<UE::MVVM::FBlueprintViewDesignerExtensionFactory>()
70 Вызывает UMGEditorModule.GetDesignerExtensibilityManager()->AddDesignerExtensionFactory(BlueprintViewDesignerExtensionFactory.ToSharedRef())
72 Вызывает UMGEditorModule.RegisterInstancedCustomPropertyTypeLayout( FMVVMBlueprintViewModelContext::StaticStruct()->GetStructPathName() , IUMGEditorModule::FOnGetInstancePropertyTypeCustomizationInstance::CreateStatic(UE::MVVM::FBlueprintViewModelContextDetailCustomization::MakeInstance) )
77 Вызывает FBlueprintEditorUtils::OnRenameVariableReferencesEvent.AddRaw(this, &FModelViewViewModelEditorModule::HandleRenameFieldReferences)
78 Вызывает FBlueprintEditorUtils::OnRenameFunctionReferencesEvent.AddRaw(this, &FModelViewViewModelEditorModule::HandleRenameFieldReferences)
81 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
82 Объявляет — FMessageLogInitializationOptions InitOptions;
83 Записывает в InitOptions.bShowFilters значение true
84 Записывает в InitOptions.bShowPages значение false
85 Записывает в InitOptions.bAllowClear значение true
86 Вызывает MessageLogModule.RegisterLogListing("Model View Viewmodel", LOCTEXT("MVVMLog", "Model View Viewmodel"), InitOptions)
89 Вызывает FMVVMEditorCommands::Register()
90 Вызывает FWidgetBlueprintDelegates::GetAssetTagsWithContext.AddRaw(this, &FModelViewViewModelEditorModule::HandleWidgetBlueprintAssetTags)
91 Вызывает FWidgetBlueprintGeneratedClassDelegates::GetAssetTagsWithContext.AddRaw(this, &FModelViewViewModelEditorModule::HandleClassBlueprintAssetTags)
92 Вызывает FWidgetBlueprintGeneratedClassDelegates::CollectSaveOverrides.AddRaw(this, &FModelViewViewModelEditorModule::HandleCollectSaveOverrides)
94 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FModelViewViewModelEditorModule::HandleRegisterMenus))
96 Вызывает UE::MVVM::FMVVMWidgetBlueprintDiff::RegisterCustomDiff(MakeShared<FMVVMWidgetBlueprintDiffProvider>())
```

<a id="sym-696548"></a>

## FModelViewViewModelEditorModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 99 · function

```
void FModelViewViewModelEditorModule::ShutdownModule()
```

AST · строки 99–135

```
101 Вызывает UE::MVVM::FMVVMWidgetBlueprintDiff::UnregisterCustomDiff()
103 Вызывает UnregisterMenus()
105 Вызывает FWidgetBlueprintGeneratedClassDelegates::CollectSaveOverrides.RemoveAll(this)
106 Вызывает FWidgetBlueprintGeneratedClassDelegates::GetAssetTagsWithContext.RemoveAll(this)
107 Вызывает FWidgetBlueprintDelegates::GetAssetTagsWithContext.RemoveAll(this)
108 Если (FMessageLogModule* MessageLogModule = FModuleManager::GetModulePtr<FMessageLogModule>("MessageLog"))
110   Вызывает MessageLogModule->UnregisterLogListing("Model View Viewmodel")
113 Вызывает FBlueprintEditorUtils::OnRenameVariableReferencesEvent.RemoveAll(this)
114 Вызывает FBlueprintEditorUtils::OnRenameFunctionReferencesEvent.RemoveAll(this)
116 Если (IUMGEditorModule* UMGEditorModule = FModuleManager::GetModulePtr<IUMGEditorModule>("UMGEditor"))
118   Вызывает UMGEditorModule->GetDesignerExtensibilityManager()->RemoveDesignerExtensionFactory(BlueprintViewDesignerExtensionFactory.ToSharedRef())
119   Вызывает UMGEditorModule->OnRegisterTabsForEditor().RemoveAll(this)
120   Вызывает UMGEditorModule->GetWidgetDragDropExtensibilityManager()->RemoveExtension(DragDropExtension.ToSharedRef())
121   Вызывает UMGEditorModule->GetWidgetContextMenuExtensibilityManager()->RemoveExtension(WidgetContextMenuCustomization.ToSharedRef())
122   Вызывает UMGEditorModule->GetClipboardExtensibilityManager()->RemoveExtension(ClipboardExtension.ToSharedRef())
123   Вызывает UMGEditorModule->GetPropertyBindingExtensibilityManager()->RemoveExtension(PropertyBindingExtension.ToSharedRef())
125   Если (UObjectInitialized())
127     Вызывает UMGEditorModule->UnregisterInstancedCustomPropertyTypeLayout(FMVVMBlueprintViewModelContext::StaticStruct()->GetStructPathName())
130 Вызывает PropertyBindingExtension.Reset()
132 Вызывает FMVVMEditorStyle::DestroyInstance()
134 Вызывает FMVVMEditorCommands::Unregister()
```

<a id="sym-696549"></a>

## FModelViewViewModelEditorModule::OpenPopoutEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 137 · function

```
void FModelViewViewModelEditorModule::OpenPopoutEditor(TNotNull<UObject * > InObject,bool bInReadyOnly)
```

Передаёт управление UE::MVVM::SMVVMPopoutEditor::OpenPopoutEditor с аргументами InObject, bInReadyOnly. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает UE::MVVM::SMVVMPopoutEditor::OpenPopoutEditor(InObject, bInReadyOnly)
```

<a id="sym-696550"></a>

## FModelViewViewModelEditorModule::HandleRegisterBlueprintEditorTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 143 · function

```
void FModelViewViewModelEditorModule::HandleRegisterBlueprintEditorTab(const FWidgetBlueprintApplicationMode & ApplicationMode,FWorkflowAllowedTabSet & TabFactories)
```

AST · строки 143–167

```
145 Если (ApplicationMode.GetModeName() == FWidgetBlueprintApplicationModes::DesignerMode)
147   Вызывает TabFactories.RegisterFactory(MakeShared<FMVVMBindingSummoner>(ApplicationMode.GetBlueprintEditor()))
148   Вызывает TabFactories.RegisterFactory(MakeShared<UE::MVVM::FViewModelSummoner>(ApplicationMode.GetBlueprintEditor()))
150   Если (ApplicationMode.LayoutExtender)
152     Объявляет — FTabManager::FTab NewTab(FTabId(FMVVMBindingSummoner::TabID, ETabIdFlags::SaveLayout), ETabState::ClosedTab);
153     Вызывает ApplicationMode.LayoutExtender->ExtendLayout(AnimationTabSummonerTabID, ELayoutExtensionPosition::After, NewTab)
155     Вызывает ApplicationMode.OnPostActivateMode.AddRaw(this, &FModelViewViewModelEditorModule::HandleActivateMode)
156     Вызывает ApplicationMode.OnPreDeactivateMode.AddRaw(this, &FModelViewViewModelEditorModule::HandleDeactiveMode)
159   Если (TSharedPtr<FWidgetBlueprintEditor> BP = ApplicationMode.GetBlueprintEditor())
161     Если (UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(BP->GetWidgetBlueprintObj()))
163       Вызывает ExtensionView->SetFilterSettings(GetDefault<UMVVMDeveloperProjectSettings>()->FilterSettings)
```

<a id="sym-696551"></a>

## FModelViewViewModelEditorModule::HandleRenameFieldReferences

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 170 · function

```
void FModelViewViewModelEditorModule::HandleRenameFieldReferences(UBlueprint * Blueprint,UClass * FieldOwnerClass,const FName & OldVarName,const FName & NewVarName)
```

AST · строки 170–184

```
172 Если (UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(Blueprint))
174   Если (UMVVMWidgetBlueprintExtension_View* ViewExtension = UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
176     Если (UMVVMBlueprintView* BlueprintView = ViewExtension->GetBlueprintView())
178       Вызывает BlueprintView->OnFieldRenamed(FieldOwnerClass, OldVarName, NewVarName)
181     Вызывает ViewExtension->OnFieldRenamed(FieldOwnerClass, OldVarName, NewVarName)
```

<a id="sym-696552"></a>

## FModelViewViewModelEditorModule::HandleDeactiveMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 186 · function

```
void FModelViewViewModelEditorModule::HandleDeactiveMode(FWidgetBlueprintApplicationMode & InDesignerMode)
```

AST · строки 186–194

```
188 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BP = InDesignerMode.GetBlueprintEditor();
189 Если (BP && BP->IsEditorClosing())
191   Вызывает InDesignerMode.OnPostActivateMode.RemoveAll(this)
192   Вызывает InDesignerMode.OnPreDeactivateMode.RemoveAll(this)
```

<a id="sym-696553"></a>

## FModelViewViewModelEditorModule::HandleActivateMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 196 · function

```
void FModelViewViewModelEditorModule::HandleActivateMode(FWidgetBlueprintApplicationMode & InDesignerMode)
```

AST · строки 196–249

```
198 Если (TSharedPtr<FWidgetBlueprintEditor> BP = InDesignerMode.GetBlueprintEditor())
200   Если (!BP->GetExternalEditorWidget(FMVVMBindingSummoner::DrawerID))
202     Объявляет — bool bIsDrawerTab = true;
203     Объявляет — FMVVMBindingSummoner MVVMDrawerSummoner(BP, bIsDrawerTab);
204     Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
205     Вызывает BP->AddExternalEditorWidget(FMVVMBindingSummoner::DrawerID, MVVMDrawerSummoner.CreateTabBody(SpawnInfo))
210   Объявляет — FWidgetDrawerConfig MVVMDrawer(FMVVMBindingSummoner::DrawerID);
211   Объявляет — TWeakPtr<FWidgetBlueprintEditor> WeakBP = BP;
212   Вызывает MVVMDrawer.GetDrawerContentDelegate.BindLambda([WeakBP]() { if (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin()) { TSharedPtr<SWidget> DrawerWidgetContent = BP->GetExternalEditorWidget(FMVVMBindingSummoner::DrawerID); if (DrawerWidgetContent) { return DrawerWidgetContent.ToSharedRef(); } } return SNullWidget::NullWidget; })
225   Вызывает MVVMDrawer.OnDrawerOpenedDelegate.BindLambda([WeakBP](FName StatusBarWithDrawerName) { if (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin()) { FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), BP->GetExternalEditorWidget(FMVVMBindingSummoner::DrawerID)); } })
232   Вызывает MVVMDrawer.OnDrawerDismissedDelegate.BindLambda([WeakBP](const TSharedPtr<SWidget>& NewlyFocusedWidget) { if (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin()) { BP->SetKeyboardFocus(); } })
239   Записывает в MVVMDrawer.ButtonText значение LOCTEXT("StatusBar_MVVM", "View Bindings")
240   Записывает в MVVMDrawer.ToolTipText значение LOCTEXT("StatusBar_MVVMToolTip", "Opens MVVM Bindings (Ctrl+Shift+B).")
241   Записывает в MVVMDrawer.Icon значение FMVVMEditorStyle::Get().GetBrush("BlueprintView.TabIcon")
242   Вызывает BP->RegisterDrawer(MoveTemp(MVVMDrawer), 1)
245   Вызывает BP->GetToolkitCommands()->MapAction(FMVVMEditorCommands::Get().ToggleMVVMDrawer, FExecuteAction::CreateStatic(&FMVVMBindingSummoner::ToggleMVVMDrawer) )
```

<a id="sym-696554"></a>

## FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 213 · function

```
FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0102()
```

Лямбда AST · строки 213–224

```
212 Захват лямбды — [WeakBP]
214 Если (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin())
216   Объявляет — TSharedPtr<SWidget> DrawerWidgetContent = BP->GetExternalEditorWidget(FMVVMBindingSummoner::DrawerID);
217   Если (DrawerWidgetContent)
219     Возвращает DrawerWidgetContent.ToSharedRef()
223 Возвращает SNullWidget::NullWidget
```

<a id="sym-696555"></a>

## FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 226 · function

```
FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0202(FName StatusBarWithDrawerName)
```

Лямбда AST · строки 226–231

```
225 Захват лямбды — [WeakBP]
227 Если (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin())
229   Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), BP->GetExternalEditorWidget(FMVVMBindingSummoner::DrawerID))
```

<a id="sym-696556"></a>

## FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 233 · function

```
FModelViewViewModelEditorModule::HandleActivateMode::__anon86085b5e0302(const TSharedPtr<SWidget>& NewlyFocusedWidget)
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — [WeakBP]
234 Если (TSharedPtr<FWidgetBlueprintEditor> BP = WeakBP.Pin())
236   Вызывает BP->SetKeyboardFocus()
```

<a id="sym-696557"></a>

## FModelViewViewModelEditorModule::HandleWidgetBlueprintAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 251 · function

```
void FModelViewViewModelEditorModule::HandleWidgetBlueprintAssetTags(const UWidgetBlueprint * WidgetBlueprint,FAssetRegistryTagsContext Context)
```

AST · строки 251–263

```
253 Если (WidgetBlueprint && GEditor)
255   Если (UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>())
257     Если (UMVVMBlueprintView* BlueprintView = Subsystem->GetView(WidgetBlueprint))
259       Вызывает BlueprintView->AddAssetTags(Context)
```

<a id="sym-696558"></a>

## FModelViewViewModelEditorModule::HandleClassBlueprintAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 265 · function

```
void FModelViewViewModelEditorModule::HandleClassBlueprintAssetTags(const UWidgetBlueprintGeneratedClass * GeneratedClass,FAssetRegistryTagsContext Context)
```

AST · строки 265–274

```
267 Если (GeneratedClass && GEditor && GeneratedClass->ClassGeneratedBy)
269   Если (UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(GeneratedClass->ClassGeneratedBy))
271     Вызывает HandleWidgetBlueprintAssetTags(WidgetBlueprint, Context)
```

<a id="sym-696559"></a>

## FModelViewViewModelEditorModule::HandleCollectSaveOverrides

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 287 · function

```
void FModelViewViewModelEditorModule::HandleCollectSaveOverrides(const UWidgetBlueprintGeneratedClass * GeneratedClass,FObjectCollectSaveOverridesContext SaveContext)
```

AST · строки 287–312

```
292 Если (UE::MVVM::Private::GAutogeneratedFunctionsAreForceEditorTransient && !SaveContext.IsCooking() && GeneratedClass && GeneratedClass->ClassGeneratedBy)
294   Если (UWidgetBlueprint* WidgetBlueprint = Cast<UWidgetBlueprint>(GeneratedClass->ClassGeneratedBy))
296     Если (UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint))
299       Объявляет — FObjectSaveOverride ObjectSaveOverride;
300       Записывает в ObjectSaveOverride.bForceTransient значение true
301       Перебор — for (FName FunctionName : ExtensionView->GetGeneratedFunctions())
303         Объявляет — UFunction* Function = GeneratedClass->FindFunctionByName(FunctionName);
304         Если (Function)
306           Вызывает SaveContext.AddSaveOverride(Function, ObjectSaveOverride)
```

<a id="sym-696560"></a>

## FModelViewViewModelEditorModule::HandleRegisterMenus

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 315 · function

```
void FModelViewViewModelEditorModule::HandleRegisterMenus()
```

AST · строки 315–322

```
318 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
320 Вызывает UE::MVVM::SMVVMViewModelPanel::RegisterMenu()
321 Вызывает UE::MVVM::SBindingsPanel::RegisterSettingsMenu()
```

<a id="sym-696561"></a>

## FModelViewViewModelEditorModule::UnregisterMenus

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 325 · function

```
void FModelViewViewModelEditorModule::UnregisterMenus()
```

AST · строки 325–329

```
327 Вызывает UToolMenus::UnRegisterStartupCallback(this)
328 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-696562"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.cpp, строка 332 · prototype

```
IMPLEMENT_MODULE(FModelViewViewModelEditorModule,ModelViewViewModelEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-696563"></a>

## FModelViewViewModelEditorModule::FModelViewViewModelEditorModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 33 · prototype

```
FModelViewViewModelEditorModule::FModelViewViewModelEditorModule()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-696564"></a>

## FModelViewViewModelEditorModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 36 · prototype

```
void FModelViewViewModelEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0697.md#sym-696547)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-696565"></a>

## FModelViewViewModelEditorModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 37 · prototype

```
void FModelViewViewModelEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0697.md#sym-696548)

<a id="sym-696566"></a>

## FModelViewViewModelEditorModule::OpenPopoutEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 41 · prototype

```
void FModelViewViewModelEditorModule::OpenPopoutEditor(TNotNull<UObject * > InObject,bool bInReadyOnly)
```

[Разбор связанной реализации](symbols-0697.md#sym-696549)

Комментарий исходника

```
~ Begin IModelViewViewModelEditorModule
```

<a id="sym-696567"></a>

## FModelViewViewModelEditorModule::HandleRegisterBlueprintEditorTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 45 · prototype

```
void FModelViewViewModelEditorModule::HandleRegisterBlueprintEditorTab(const FWidgetBlueprintApplicationMode & ApplicationMode,FWorkflowAllowedTabSet & TabFactories)
```

[Разбор связанной реализации](symbols-0697.md#sym-696550)

<a id="sym-696568"></a>

## FModelViewViewModelEditorModule::HandleRenameFieldReferences

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 46 · prototype

```
void FModelViewViewModelEditorModule::HandleRenameFieldReferences(UBlueprint * Blueprint,UClass * FieldOwnerClass,const FName & OldVarName,const FName & NewVarName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696551)

<a id="sym-696569"></a>

## FModelViewViewModelEditorModule::HandleDeactiveMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 47 · prototype

```
void FModelViewViewModelEditorModule::HandleDeactiveMode(FWidgetBlueprintApplicationMode & InDesignerMode)
```

[Разбор связанной реализации](symbols-0697.md#sym-696552)

<a id="sym-696570"></a>

## FModelViewViewModelEditorModule::HandleActivateMode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 48 · prototype

```
void FModelViewViewModelEditorModule::HandleActivateMode(FWidgetBlueprintApplicationMode & InDesignerMode)
```

[Разбор связанной реализации](symbols-0697.md#sym-696553)

<a id="sym-696571"></a>

## FModelViewViewModelEditorModule::HandleWidgetBlueprintAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 49 · prototype

```
void FModelViewViewModelEditorModule::HandleWidgetBlueprintAssetTags(const UWidgetBlueprint * Widget,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0697.md#sym-696557)

<a id="sym-696572"></a>

## FModelViewViewModelEditorModule::HandleClassBlueprintAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 50 · prototype

```
void FModelViewViewModelEditorModule::HandleClassBlueprintAssetTags(const UWidgetBlueprintGeneratedClass * GeneratedClass,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0697.md#sym-696558)

<a id="sym-696573"></a>

## FModelViewViewModelEditorModule::HandleCollectSaveOverrides

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 51 · prototype

```
void FModelViewViewModelEditorModule::HandleCollectSaveOverrides(const UWidgetBlueprintGeneratedClass * GeneratedClass,FObjectCollectSaveOverridesContext SaveContext)
```

[Разбор связанной реализации](symbols-0697.md#sym-696559)

<a id="sym-696574"></a>

## FModelViewViewModelEditorModule::HandleRegisterMenus

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 52 · prototype

```
void FModelViewViewModelEditorModule::HandleRegisterMenus()
```

[Разбор связанной реализации](symbols-0697.md#sym-696560)

<a id="sym-696575"></a>

## FModelViewViewModelEditorModule::UnregisterMenus

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/ModelViewViewModelEditorModule.h, строка 53 · prototype

```
void FModelViewViewModelEditorModule::UnregisterMenus()
```

[Разбор связанной реализации](symbols-0697.md#sym-696561)

<a id="sym-696576"></a>

## FMVVMEditorStyle::FMVVMEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.cpp, строка 18 · function

```
FMVVMEditorStyle::FMVVMEditorStyle()
```

AST · строки 18–112

```
19 Инициализирует — : FSlateStyleSet("MVVMEditorStyle")
21 Объявляет — using CoreStyleConstants::Icon16x16;
22 Объявляет — using CoreStyleConstants::Icon64x64;
24 Объявляет — TSharedPtr<IPlugin> MVVMPlugin = IPluginManager::Get().FindPlugin("ModelViewViewModel");
25 Если (ensure(MVVMPlugin))
27   Вызывает SetContentRoot(MVVMPlugin->GetContentDir() / TEXT("Editor"))
28   Вызывает SetCoreContentRoot(FPaths::EngineContentDir())
33 Вызывает Set("ClassIcon.MVVMBlueprintView", new IMAGE_BRUSH_SVG("Slate/ViewModel", Icon16x16))
34 Вызывает Set("ClassIcon.MVVMBlueprintViewModel", new IMAGE_BRUSH_SVG("Slate/ViewModel", Icon16x16))
35 Вызывает Set("ClassThumbnail.MVVMViewModelBase", new IMAGE_BRUSH_SVG("Slate/ViewModel", Icon64x64))
38 Вызывает Set("BlueprintView.TabIcon", new IMAGE_BRUSH_SVG("Slate/ViewModel", Icon16x16))
40 Вызывает Set("BindingView.AddBinding", new IMAGE_BRUSH_SVG("Slate/ViewModel_AddBinding", Icon16x16))
41 Вызывает Set("BindingView.Background", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 0.0f, FStyleColors::Panel, 4.0f))
42 Вызывает Set("BindingView.ViewModelWarning", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.0f, FStyleColors::Hover, 1.0f))
43 Вызывает Set("BindingView.WidgetRow", FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .SetEvenRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) .SetOddRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) .SetEvenRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Dropdown")) .SetOddRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Dropdown")) )
50 Вызывает Set("BindingView.BindingRow", FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .SetEvenRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Panel")) .SetOddRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Panel")) .SetEvenRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) .SetOddRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) )
57 Вызывает Set("BindingView.ParameterRow", FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .SetEvenRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Panel")) .SetOddRowBackgroundBrush(*FAppStyle::Get().GetBrush("Brushes.Panel")) .SetEvenRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) .SetOddRowBackgroundHoveredBrush(*FAppStyle::Get().GetBrush("Brushes.Header")) )
63 Вызывает Set("BindingView.VerseBinding", new IMAGE_BRUSH("Slate/VerseBinding_16", Icon16x16))
65 Объявляет — FButtonStyle NoStyleComboButtonButtonStyle = FButtonStyle() .SetNormal(FSlateBoxBrush(RootToCoreContentDir("Editor/Slate/Common/ButtonHoverHint.png"), FMargin(4.0f / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.15f))) .SetHovered(FSlateBoxBrush(RootToCoreContentDir("Editor/Slate/Common/ButtonHoverHint.png"), FMargin(4.0f / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.25f))) .SetPressed(FSlateBoxBrush(RootToCoreContentDir("Editor/Slate/Common/ButtonHoverHint.png"), FMargin(4.0f / 16.0f), FLinearColor(1.0f, 1.0f, 1.0f, 0.30f))) .SetNormalPadding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) .SetPressedPadding(FMargin(0.0f, 1.0f, 0.0f, 0.0f));
71 Вызывает Set("NoStyleComboButton", FComboButtonStyle() .SetButtonStyle(NoStyleComboButtonButtonStyle) .SetDownArrowImage(FSlateNoResource()) .SetMenuBorderBrush(FSlateNoResource()) .SetMenuBorderPadding(FMargin(0.0f)))
79 Вызывает Set("ViewModelSelection.AddIcon", new IMAGE_BRUSH("Slate/MVVMViewModelSelection_Add_16x", Icon16x16))
80 Вызывает Set("ViewModelSelection.RemoveIcon", new IMAGE_BRUSH("Slate/MVVMViewModelSelection_Remove_16x", Icon16x16))
81 Вызывает Set("ViewModelSelection.TagIcon", new IMAGE_BRUSH("Slate/MVVMViewModelSelection_Tag_16x", Icon16x16))
85 Вызывает Set("PropertyPath.ContextText", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(DEFAULT_FONT("Bold", 8)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.9f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.7f)))
92 Вызывает Set("BindingMode.OneWay", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneWay", Icon16x16))
93 Вызывает Set("BindingMode.OneWayToSource", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneWayToSource", Icon16x16))
94 Вызывает Set("BindingMode.TwoWay", new IMAGE_BRUSH_SVG("Slate/BindingMode_TwoWay", Icon16x16))
95 Вызывает Set("BindingMode.OneTime", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneTime", Icon16x16))
96 Вызывает Set("BindingMode.OneTimeOneWay", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneTimeOneWayToSource", Icon16x16))
97 Вызывает Set("BindingMode.OneTimeOneWayToSource", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneTimeOneWay", Icon16x16))
98 Вызывает Set("BindingMode.OneTimeTwoWay", new IMAGE_BRUSH_SVG("Slate/BindingMode_OneTimeTwoWay", Icon16x16))
100 Вызывает Set("ConversionFunction.DestToSource", new IMAGE_BRUSH_SVG("Slate/ConversionFunction_DestToSource", Icon16x16))
101 Вызывает Set("ConversionFunction.SourceToDest", new IMAGE_BRUSH_SVG("Slate/ConversionFunction_SourceToDest", Icon16x16))
103 Вызывает Set("Icon.Ellipsis", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/ellipsis-vertical-narrow", FVector2D(6.0, 24.0)))
105 Вызывает Set("FieldSelector.ComboButton", FComboButtonStyle(FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .SetDownArrowImage(*FCoreStyle::Get().GetBrush("Icons.Edit")))
109 Вызывает Set("FunctionParameter.Border", new FSlateColorBrush(FStyleColors::Input))
111 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-696577"></a>

## FMVVMEditorStyle::~FMVVMEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.cpp, строка 115 · function

```
FMVVMEditorStyle::~FMVVMEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-696578"></a>

## FMVVMEditorStyle::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.cpp, строка 120 · function

```
void FMVVMEditorStyle::CreateInstance()
```

Передаёт управление Instance.Reset с аргументами new FMVVMEditorStyle. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Instance.Reset(new FMVVMEditorStyle)
```

<a id="sym-696579"></a>

## FMVVMEditorStyle::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.cpp, строка 126 · function

```
void FMVVMEditorStyle::DestroyInstance()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Instance.Reset()
```

<a id="sym-696580"></a>

## FMVVMEditorStyle::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 14 · prototype

```
void FMVVMEditorStyle::CreateInstance()
```

[Разбор связанной реализации](symbols-0697.md#sym-696578)

<a id="sym-696581"></a>

## FMVVMEditorStyle::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 15 · prototype

```
void FMVVMEditorStyle::DestroyInstance()
```

[Разбор связанной реализации](symbols-0697.md#sym-696579)

<a id="sym-696582"></a>

## FMVVMEditorStyle::Get

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 17 · function

```
FMVVMEditorStyle & FMVVMEditorStyle::Get()
```

Границы Ctags · строки 17–21

```
19 Вызывает check(Instance)
20 Возвращает *Instance
```

<a id="sym-696583"></a>

## FMVVMEditorStyle::FMVVMEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 24 · prototype

```
FMVVMEditorStyle::FMVVMEditorStyle()
```

[Разбор связанной реализации](symbols-0697.md#sym-696576)

<a id="sym-696584"></a>

## FMVVMEditorStyle::FMVVMEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 25 · prototype

```
FMVVMEditorStyle::FMVVMEditorStyle(const FMVVMEditorStyle &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-696585"></a>

## FMVVMEditorStyle::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 26 · prototype

```
FMVVMEditorStyle & FMVVMEditorStyle::operator =(const FMVVMEditorStyle &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-696586"></a>

## FMVVMEditorStyle::~FMVVMEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 27 · prototype

```
FMVVMEditorStyle::~FMVVMEditorStyle()
```

[Разбор связанной реализации](symbols-0697.md#sym-696577)

<a id="sym-696587"></a>

## FMVVMEditorStyle::FCustomDeleter::operator ()

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Styling/MVVMEditorStyle.h, строка 30 · function

```
void FMVVMEditorStyle::FCustomDeleter::operator ()(FMVVMEditorStyle * Ptr) const
```

AST · строки 30–33

```
32 Операция — delete Ptr
```

<a id="sym-696588"></a>

## FMVVMBindingSummoner::FMVVMBindingSummoner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.cpp, строка 15 · function

```
FMVVMBindingSummoner::FMVVMBindingSummoner(TSharedPtr<FWidgetBlueprintEditor> BlueprintEditor,bool bInIsDrawerTab)
```

AST · строки 15–27

```
16 Инициализирует — : FWorkflowTabFactory(TabID, BlueprintEditor) , WeakWidgetBlueprintEditor(BlueprintEditor) , bIsDrawerTab(bInIsDrawerTab)
20 Записывает в TabLabel значение LOCTEXT("ViewBinding_ViewMenu_Label", "View Bindings")
21 Записывает в TabIcon значение FSlateIcon(FMVVMEditorStyle::Get().GetStyleSetName(), "BlueprintView.TabIcon")
23 Записывает в bIsSingleton значение true
25 Записывает в ViewMenuDescription значение LOCTEXT("ViewBinding_ViewMenu_Desc", "View Bindings")
26 Записывает в ViewMenuTooltip значение LOCTEXT("ViewBinding_ViewMenu_ToolTip", "Show the View Bindings tab")
```

<a id="sym-696589"></a>

## FMVVMBindingSummoner::CreateTabBody

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> FMVVMBindingSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–32

```
31 Возвращает SNew(UE::MVVM::SBindingsPanel, WeakWidgetBlueprintEditor.Pin(), bIsDrawerTab)
```

<a id="sym-696590"></a>

## FMVVMBindingSummoner::ToggleMVVMDrawer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.cpp, строка 34 · function

```
void FMVVMBindingSummoner::ToggleMVVMDrawer()
```

AST · строки 34–37

```
36 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->TryToggleDrawer(FMVVMBindingSummoner::DrawerID)
```

<a id="sym-696591"></a>

## FMVVMBindingSummoner::FMVVMBindingSummoner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.h, строка 15 · prototype

```
FMVVMBindingSummoner::FMVVMBindingSummoner(TSharedPtr<FWidgetBlueprintEditor> BlueprintEditor,bool bInIsDrawerTab=false)
```

[Разбор связанной реализации](symbols-0697.md#sym-696588)

<a id="sym-696592"></a>

## FMVVMBindingSummoner::CreateTabBody

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.h, строка 17 · prototype

```
TSharedRef<SWidget> FMVVMBindingSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696589)

<a id="sym-696593"></a>

## FMVVMBindingSummoner::ToggleMVVMDrawer

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMBindingSummoner.h, строка 19 · prototype

```
void FMVVMBindingSummoner::ToggleMVVMDrawer()
```

[Разбор связанной реализации](symbols-0697.md#sym-696590)

<a id="sym-696594"></a>

## UE::MVVM::FViewModelSummoner::FViewModelSummoner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMViewModelSummoner.cpp, строка 16 · function

```
UE::MVVM::FViewModelSummoner::FViewModelSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 16–27

```
17 Инициализирует — : FWorkflowTabFactory(TabID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
20 Записывает в TabLabel значение LOCTEXT("ViewmodelTabLabel", "Viewmodels")
21 Записывает в TabIcon значение FSlateIcon(FMVVMEditorStyle::Get().GetStyleSetName(), "BlueprintView.TabIcon")
23 Записывает в bIsSingleton значение true
25 Записывает в ViewMenuDescription значение LOCTEXT("Viewmodel_Desc", "Viewmodels")
26 Записывает в ViewMenuTooltip значение LOCTEXT("Viewmodel_ToolTip", "Show the viewmodels panel")
```

<a id="sym-696595"></a>

## UE::MVVM::FViewModelSummoner::CreateTabBody

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMViewModelSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> UE::MVVM::FViewModelSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–35

```
31 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FWidgetBlueprintEditor>(BlueprintEditor.Pin());
33 Возвращает SNew(SMVVMViewModelPanel, BlueprintEditorPtr) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewmodelPanel")))
```

<a id="sym-696596"></a>

## UE::MVVM::FViewModelSummoner::FViewModelSummoner

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMViewModelSummoner.h, строка 18 · prototype

```
UE::MVVM::FViewModelSummoner::FViewModelSummoner(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0697.md#sym-696594)

<a id="sym-696597"></a>

## UE::MVVM::FViewModelSummoner::CreateTabBody

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tabs/MVVMViewModelSummoner.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::MVVM::FViewModelSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696595)

<a id="sym-696598"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 20 · function

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter()
```

AST · строки 20–24

```
21 Инициализирует — : Value(99)
23 Операция — ++UE::MVVM::Private::GMVVMBindingExecTextCounter
```

<a id="sym-696599"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 27 · function

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter(const FMVVMBindingExecTextCounter & Other)
```

AST · строки 27–31

```
28 Инициализирует — : Value(Other.Value)
30 Операция — ++UE::MVVM::Private::GMVVMBindingExecTextCounter
```

<a id="sym-696600"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 33 · function

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter(FMVVMBindingExecTextCounter && Other)
```

AST · строки 33–37

```
34 Инициализирует — : Value(Other.Value)
36 Операция — ++UE::MVVM::Private::GMVVMBindingExecTextCounter
```

<a id="sym-696601"></a>

## FMVVMBindingExecTextCounter::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 40 · function

```
FMVVMBindingExecTextCounter & FMVVMBindingExecTextCounter::operator =(const FMVVMBindingExecTextCounter & Other)
```

Границы Ctags · строки 40–44

```
42 Записывает в Value значение Other.Value
43 Возвращает *this
```

<a id="sym-696602"></a>

## FMVVMBindingExecTextCounter::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 47 · function

```
FMVVMBindingExecTextCounter & FMVVMBindingExecTextCounter::operator =(FMVVMBindingExecTextCounter && Other)
```

Границы Ctags · строки 47–51

```
49 Записывает в Value значение Other.Value
50 Возвращает *this
```

<a id="sym-696603"></a>

## FMVVMBindingExecTextCounter::~FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 54 · function

```
FMVVMBindingExecTextCounter::~FMVVMBindingExecTextCounter()
```

AST · строки 54–57

```
56 Операция — --UE::MVVM::Private::GMVVMBindingExecTextCounter
```

<a id="sym-696604"></a>

## UMVVMViewModelBindingExecTest::ConversionStructToInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 60 · function

```
int32 UMVVMViewModelBindingExecTest::ConversionStructToInt(FMVVMBindingExecTextCounter Value)
```

AST · строки 60–63

```
62 Возвращает Value.Value
```

<a id="sym-696605"></a>

## UMVVMViewModelBindingExecTest::ConversionConstStructToInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 66 · function

```
int32 UMVVMViewModelBindingExecTest::ConversionConstStructToInt(const FMVVMBindingExecTextCounter & Value)
```

AST · строки 66–69

```
68 Возвращает Value.Value
```

<a id="sym-696606"></a>

## UMVVMViewModelBindingExecTest::ConversionArrayStructToArrayInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 72 · function

```
TArray<int32> UMVVMViewModelBindingExecTest::ConversionArrayStructToArrayInt(const TArray<FMVVMBindingExecTextCounter> & Values)
```

AST · строки 72–80

```
74 Объявляет — TArray<int32> Result;
75 Перебор — for (const FMVVMBindingExecTextCounter& Value : Values)
77   Вызывает Result.Add(Value.Value)
79 Возвращает Result
```

<a id="sym-696607"></a>

## UMVVMViewModelBindingExecTest::ConversionIntToStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 83 · function

```
FMVVMBindingExecTextCounter UMVVMViewModelBindingExecTest::ConversionIntToStruct(int32 Value)
```

AST · строки 83–88

```
85 Объявляет — FMVVMBindingExecTextCounter Tmp;
86 Записывает в Tmp.Value значение Value
87 Возвращает Tmp
```

<a id="sym-696608"></a>

## UMVVMViewModelBindingExecTest::ConversionConstIntToStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 91 · function

```
FMVVMBindingExecTextCounter UMVVMViewModelBindingExecTest::ConversionConstIntToStruct(const int32 & Value)
```

AST · строки 91–96

```
93 Объявляет — FMVVMBindingExecTextCounter Tmp;
94 Записывает в Tmp.Value значение Value
95 Возвращает Tmp
```

<a id="sym-696609"></a>

## UMVVMViewModelBindingExecTest::ConversionArrayIntToArrayStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 99 · function

```
TArray<FMVVMBindingExecTextCounter> UMVVMViewModelBindingExecTest::ConversionArrayIntToArrayStruct(const TArray<int32> & Values)
```

AST · строки 99–109

```
101 Объявляет — TArray<FMVVMBindingExecTextCounter> Result;
102 Перебор — for (const int32 Value : Values)
104   Объявляет — FMVVMBindingExecTextCounter Tmp;
105   Записывает в Tmp.Value значение Value
106   Вызывает Result.Add(Tmp)
108 Возвращает Result
```

<a id="sym-696610"></a>

## UMVVMViewModelBindingExecTest::ConversionIncFloat

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 111 · function

```
float UMVVMViewModelBindingExecTest::ConversionIncFloat(float Value)
```

AST · строки 111–114

```
113 Возвращает Value + 10.f
```

<a id="sym-696611"></a>

## UMVVMViewModelBindingExecTest::ConversionIncDouble

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 116 · function

```
float UMVVMViewModelBindingExecTest::ConversionIncDouble(double Value)
```

AST · строки 116–119

```
118 Возвращает (float)(Value + 10.0)
```

<a id="sym-696612"></a>

## FMVVMBindingExecuteTest::RunTest

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 129 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMVVMBindingExecuteTest,"System.Plugins.MVVM.BindingExecution",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FMVVMBindingExecuteTest::RunTest(const FString & Parameters)
```

AST · строки 129–689

```
131 Объявляет — UMVVMViewModelBindingExecTest* SourceObj = NewObject<UMVVMViewModelBindingExecTest>(GetTransientPackage(), TEXT("My Object Name Is The Best"));
132 Объявляет — UMVVMViewModelBindingExecTest* DestinationObj = NewObject<UMVVMViewModelBindingExecTest>();
133 Вызывает SourceObj->AddToRoot()
134 Вызывает DestinationObj->AddToRoot()
137 Объявляет — auto AssignPropertyA = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg) { SourceObj->PropertyA.Value = 4; DestinationObj->PropertyA.Value = 99; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyA != DestinationObj->PropertyA) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyA.Value != 4) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
161 Объявляет — FProperty* PropA = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyA));
162 Объявляет — UFunction* GetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterA));
163 Объявляет — UFunction* SetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterA));
164 Вызывает AssignPropertyA(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(PropA), TEXT("PropertyA = PropertyA"))
165 Вызывает AssignPropertyA(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(SetA), TEXT("SetPropertyA(PropertyA)"))
166 Вызывает AssignPropertyA(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(SetA), TEXT("SetPropertyA(GetPropertyA())"))
167 Вызывает AssignPropertyA(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(PropA), TEXT("PropertyA = GetPropertyA()"))
171 Объявляет — auto AssignPropertyB = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg) { SourceObj->PropertyB.Reset(); DestinationObj->PropertyB.Reset(); for (int32 Index = 0; Index < 4; ++Index) { SourceObj->PropertyB[SourceObj->PropertyB.Add(FMVVMBindingExecTextCounter())].Value = Index+5; } UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 4) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyB != DestinationObj->PropertyB) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyB[0].Value != 5) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
200 Объявляет — FProperty* PropB = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyB));
201 Объявляет — UFunction* GetB = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterB));
202 Объявляет — UFunction* SetB = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterB));
203 Вызывает AssignPropertyB(UE::MVVM::FMVVMFieldVariant(PropB), UE::MVVM::FMVVMFieldVariant(PropB), TEXT("PropertyB = PropertyB"))
204 Вызывает AssignPropertyB(UE::MVVM::FMVVMFieldVariant(PropB), UE::MVVM::FMVVMFieldVariant(SetB), TEXT("SetPropertyB(PropertyB)"))
205 Вызывает AssignPropertyB(UE::MVVM::FMVVMFieldVariant(GetB), UE::MVVM::FMVVMFieldVariant(SetB), TEXT("SetPropertyB(GetPropertyB())"))
206 Вызывает AssignPropertyB(UE::MVVM::FMVVMFieldVariant(GetB), UE::MVVM::FMVVMFieldVariant(PropB), TEXT("PropertyB = GetPropertyB()"))
210 Объявляет — auto AssignPropertyC = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg) { SourceObj->PropertyC = 88; DestinationObj->PropertyC = 99; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyC != DestinationObj->PropertyC) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyC != 88) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
234 Объявляет — FProperty* PropC = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyC));
235 Объявляет — UFunction* GetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterC));
236 Объявляет — UFunction* SetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterC));
237 Вызывает AssignPropertyC(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(PropC), TEXT("PropertyC = PropertyC"))
238 Вызывает AssignPropertyC(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(SetC), TEXT("SetPropertyC(PropertyC)"))
239 Вызывает AssignPropertyC(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(SetC), TEXT("SetPropertyC(GetPropertyC())"))
240 Вызывает AssignPropertyC(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(PropC), TEXT("PropertyC = GetPropertyC()"))
244 Объявляет — auto AssignPropertyD = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg) { SourceObj->PropertyD.Reset(); DestinationObj->PropertyD.Reset(); for (int32 Index = 0; Index < 4; ++Index) { SourceObj->PropertyD.Add(Index+10); } UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyD != DestinationObj->PropertyD) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyD[0] != 10) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
273 Объявляет — FProperty* PropD = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyD));
274 Объявляет — UFunction* GetD = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterD));
275 Объявляет — UFunction* SetD = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterD));
276 Вызывает AssignPropertyD(UE::MVVM::FMVVMFieldVariant(PropD), UE::MVVM::FMVVMFieldVariant(PropD), TEXT("PropertyD = PropertyD"))
277 Вызывает AssignPropertyD(UE::MVVM::FMVVMFieldVariant(PropD), UE::MVVM::FMVVMFieldVariant(SetD), TEXT("SetPropertyD(PropertyD)"))
278 Вызывает AssignPropertyD(UE::MVVM::FMVVMFieldVariant(GetD), UE::MVVM::FMVVMFieldVariant(SetD), TEXT("SetPropertyD(GetPropertyD())"))
279 Вызывает AssignPropertyD(UE::MVVM::FMVVMFieldVariant(GetD), UE::MVVM::FMVVMFieldVariant(PropD), TEXT("PropertyD = GetPropertyD()"))
282 Объявляет — auto AssignPropertyAToC = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyA.Value = 8; DestinationObj->PropertyC = 99; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyA.Value != DestinationObj->PropertyC) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyA.Value != 8) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
307 Объявляет — FProperty* PropA = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyA));
308 Объявляет — FProperty* PropC = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyC));
309 Объявляет — UFunction* GetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterA));
310 Объявляет — UFunction* SetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterC));
311 Объявляет — UFunction* Conversion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionStructToInt));
312 Объявляет — UFunction* ConversionRef = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionConstStructToInt));
313 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(PropC), Conversion, TEXT("PropertyC = ConversionStructToInt(PropertyA)"))
314 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(SetC), Conversion, TEXT("SetPropertyC(ConversionStructToInt(PropertyA))"))
315 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(SetC), Conversion, TEXT("SetPropertyC(ConversionStructToInt(GetPropertyA()))"))
316 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(PropC), Conversion, TEXT("PropertyC = ConversionStructToInt(GetPropertyA())"))
317 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(PropC), ConversionRef, TEXT("PropertyC = ConversionConstStructToInt(PropertyA)"))
318 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(PropA), UE::MVVM::FMVVMFieldVariant(SetC), ConversionRef, TEXT("SetPropertyC(ConversionConstStructToInt(PropertyA))"))
319 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(SetC), ConversionRef, TEXT("SetPropertyC(ConversionConstStructToInt(GetPropertyA()))"))
320 Вызывает AssignPropertyAToC(UE::MVVM::FMVVMFieldVariant(GetA), UE::MVVM::FMVVMFieldVariant(PropC), ConversionRef, TEXT("PropertyC = ConversionConstStructToInt(GetPropertyA())"))
323 Объявляет — auto AssignPropertyCToA = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyC = 159; DestinationObj->PropertyA.Value = 999; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyA.Value != DestinationObj->PropertyC) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyC != 159) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
348 Объявляет — FProperty* PropA = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyA));
349 Объявляет — FProperty* PropC = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyC));
350 Объявляет — UFunction* SetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterA));
351 Объявляет — UFunction* GetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterC));
352 Объявляет — UFunction* Conversion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionIntToStruct));
353 Объявляет — UFunction* ConversionRef = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionConstIntToStruct));
354 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(PropA), Conversion, TEXT("PropertyA = ConversionIntToStruct(PropertyC)"))
355 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(SetA), Conversion, TEXT("SetPropertyA(ConversionIntToStruct(PropertyC))"))
356 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(SetA), Conversion, TEXT("SetPropertyA(ConversionIntToStruct(GetPropertyC()))"))
357 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(PropA), Conversion, TEXT("PropertyA = ConversionIntToStruct(GetPropertyC())"))
358 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(PropA), ConversionRef, TEXT("PropertyA = ConversionConstIntToStruct(PropertyC)"))
359 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(PropC), UE::MVVM::FMVVMFieldVariant(SetA), ConversionRef, TEXT("SetPropertyA(ConversionConstIntToStruct(PropertyC))"))
360 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(SetA), ConversionRef, TEXT("SetPropertyA(ConversionConstIntToStruct(GetPropertyC()))"))
361 Вызывает AssignPropertyCToA(UE::MVVM::FMVVMFieldVariant(GetC), UE::MVVM::FMVVMFieldVariant(PropA), ConversionRef, TEXT("PropertyA = ConversionConstIntToStruct(GetPropertyC())"))
364 Объявляет — auto AssignPropertyBToD = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyB.Reset(); DestinationObj->PropertyD.Reset(); for (int32 Index = 0; Index < 4; ++Index) { SourceObj->PropertyB[SourceObj->PropertyB.Add(FMVVMBindingExecTextCounter())].Value = Index + 898; } UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } bool bIsSame = SourceObj->PropertyB.Num() == DestinationObj->PropertyB.Num(); if (bIsSame) { for (int32 Index = 0; Index < SourceObj->PropertyB.Num(); ++Index) { bIsSame = bIsSame && SourceObj->PropertyB[Index] == DestinationObj->PropertyD[Index]; } } if (!bIsSame) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyB[0].Value != 898) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
402 Объявляет — FProperty* PropB = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyB));
403 Объявляет — FProperty* PropD = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyD));
404 Объявляет — UFunction* GetB = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterB));
405 Объявляет — UFunction* SetD = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterD));
406 Объявляет — UFunction* Conversion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionArrayStructToArrayInt));
407 Вызывает AssignPropertyBToD(UE::MVVM::FMVVMFieldVariant(PropB), UE::MVVM::FMVVMFieldVariant(PropD), Conversion, TEXT("PropertyD = ConversionArrayStructToArrayInt(PropertyB)"))
408 Вызывает AssignPropertyBToD(UE::MVVM::FMVVMFieldVariant(PropB), UE::MVVM::FMVVMFieldVariant(SetD), Conversion, TEXT("SetPropertyD(ConversionArrayStructToArrayInt(PropertyB))"))
409 Вызывает AssignPropertyBToD(UE::MVVM::FMVVMFieldVariant(GetB), UE::MVVM::FMVVMFieldVariant(SetD), Conversion, TEXT("SetPropertyD(ConversionArrayStructToArrayInt(GetPropertyB()))"))
410 Вызывает AssignPropertyBToD(UE::MVVM::FMVVMFieldVariant(GetB), UE::MVVM::FMVVMFieldVariant(PropD), Conversion, TEXT("PropertyD = ConversionArrayStructToArrayInt(GetPropertyB())"))
413 Объявляет — auto AssignPropertyDToB = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyD.Reset(); DestinationObj->PropertyB.Reset(); for (int32 Index = 0; Index < 4; ++Index) { SourceObj->PropertyD.Add(Index + 987); } UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 4) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } bool bIsSame = SourceObj->PropertyD.Num() == DestinationObj->PropertyB.Num(); if (bIsSame) { for (int32 Index = 0; Index < SourceObj->PropertyD.Num(); ++Index) { bIsSame = bIsSame && DestinationObj->PropertyB[Index] == SourceObj->PropertyD[Index]; } } if (!bIsSame) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyD[0] != 987) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
451 Объявляет — FProperty* PropB = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyB));
452 Объявляет — FProperty* PropD = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyD));
453 Объявляет — UFunction* SetB = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterB));
454 Объявляет — UFunction* GetD = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterD));
455 Объявляет — UFunction* Conversion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionArrayIntToArrayStruct));
456 Вызывает AssignPropertyDToB(UE::MVVM::FMVVMFieldVariant(PropD), UE::MVVM::FMVVMFieldVariant(PropB), Conversion, TEXT("PropertyB = ConversionArrayIntToArrayStruct(PropertyD)"))
457 Вызывает AssignPropertyDToB(UE::MVVM::FMVVMFieldVariant(PropD), UE::MVVM::FMVVMFieldVariant(SetB), Conversion, TEXT("SetPropertyB(ConversionArrayIntToArrayStruct(PropertyD))"))
458 Вызывает AssignPropertyDToB(UE::MVVM::FMVVMFieldVariant(GetD), UE::MVVM::FMVVMFieldVariant(SetB), Conversion, TEXT("SetPropertyB(ConversionArrayIntToArrayStruct(GetPropertyD()))"))
459 Вызывает AssignPropertyDToB(UE::MVVM::FMVVMFieldVariant(GetD), UE::MVVM::FMVVMFieldVariant(PropB), Conversion, TEXT("PropertyB = ConversionArrayIntToArrayStruct(GetPropertyD())"))
462 Объявляет — auto AssignPropertyFloatDouble = [this, SourceObj, DestinationObj]( UE::MVVM::FMVVMFieldVariant SourceBindingFloat, UE::MVVM::FMVVMFieldVariant SourceBindingDouble , UE::MVVM::FMVVMFieldVariant DestinationBindingFloat, UE::MVVM::FMVVMFieldVariant DestinationBindingDouble , UFunction* Conversion , const TCHAR* Msg) { UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; SourceObj->PropertyFloat = 4.f; SourceObj->PropertyDouble = 4.0; DestinationObj->PropertyFloat = 99.f; DestinationObj->PropertyDouble = 99.0; float ConversionModifyFloat = Conversion ? 10.f : 0.f; float ConversionModifyDouble = Conversion ? 10.0 : 0.0; {// float to float UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingFloat); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingFloat); if (Conversion) { UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); } else { UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); } if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyFloat + ConversionModifyFloat, DestinationObj->PropertyFloat)) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyFloat, 4.f)) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } } {//float to double UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingFloat); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingDouble); if (Conversion) { UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); } else { UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); } if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyFloat + ConversionModifyFloat, DestinationObj->PropertyDouble)) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyFloat, 4.f)) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } } DestinationObj->PropertyFloat = 99.f; DestinationObj->PropertyDouble = 99.0; {//double to float UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingDouble); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingFloat); if (Conversion) { UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); } else { UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); } if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyDouble + ConversionModifyDouble, DestinationObj->PropertyFloat)) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyDouble, 4.0)) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } } {//double to double UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingDouble); UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingDouble); if (Conversion) { UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function); } else { UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination); } if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyDouble + ConversionModifyDouble, DestinationObj->PropertyDouble)) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (!FMath::IsNearlyEqual(SourceObj->PropertyDouble, 4.0)) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } } };
585 Объявляет — FProperty* PropFloat = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyFloat));
586 Объявляет — FProperty* PropertyFloatAccessor = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyFloatAccessor));
587 Объявляет — FProperty* PropDouble = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyDouble));
588 Объявляет — UFunction* GetFloat = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterFloat));
589 Объявляет — UFunction* GetDouble = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterDouble));
590 Объявляет — UFunction* SetFloat = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterFloat));
591 Объявляет — UFunction* SetDouble = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterDouble));
592 Объявляет — UFunction* ConversionIncFloatFuntion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionIncFloat));
593 Объявляет — UFunction* ConversionIncDoubleFuntion = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, ConversionIncDouble));
595 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), nullptr, TEXT("PropertyReal = PropertyReal"))
597 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), nullptr, TEXT("SetPropertyRead(PropertyRead)"))
599 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) ,UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), nullptr, TEXT("SetPropertyReal(GetPropertyReal())"))
601 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), nullptr, TEXT("PropertyReal = GetPropertyReal()"))
604 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), ConversionIncFloatFuntion, TEXT("PropertyReal = PropertyReal"))
606 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), ConversionIncFloatFuntion, TEXT("SetPropertyRead(PropertyRead)"))
608 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) , UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), ConversionIncFloatFuntion, TEXT("SetPropertyReal(GetPropertyReal())"))
610 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), ConversionIncFloatFuntion, TEXT("PropertyReal = GetPropertyReal()"))
613 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), ConversionIncDoubleFuntion, TEXT("PropertyReal = PropertyReal"))
615 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble) , UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), ConversionIncDoubleFuntion, TEXT("SetPropertyRead(PropertyRead)"))
617 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) , UE::MVVM::FMVVMFieldVariant(SetFloat), UE::MVVM::FMVVMFieldVariant(SetDouble), ConversionIncDoubleFuntion, TEXT("SetPropertyReal(GetPropertyReal())"))
619 Вызывает AssignPropertyFloatDouble(UE::MVVM::FMVVMFieldVariant(GetFloat), UE::MVVM::FMVVMFieldVariant(GetDouble) , UE::MVVM::FMVVMFieldVariant(PropFloat), UE::MVVM::FMVVMFieldVariant(PropDouble), ConversionIncDoubleFuntion, TEXT("PropertyReal = GetPropertyReal()"))
623 Объявляет — auto AssignPropertyAFromConversionFunction = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyA.Value = 448; DestinationObj->PropertyA.Value = 999; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext(SourceObj, Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyA != DestinationObj->PropertyA) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyA.Value != 448) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
647 Объявляет — FProperty* PropA = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyA));
648 Объявляет — UFunction* SetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterA));
649 Объявляет — UFunction* GetA = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterA));
650 Вызывает AssignPropertyAFromConversionFunction(UE::MVVM::FMVVMFieldVariant(PropA), GetA, TEXT("PropertyA = GetterA()"))
651 Вызывает AssignPropertyAFromConversionFunction(UE::MVVM::FMVVMFieldVariant(SetA), GetA, TEXT("SetPropertyA(GetterA())"))
654 Объявляет — auto AssignPropertyCFromConversionFunction = [this, SourceObj, DestinationObj](UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg) { SourceObj->PropertyC = 458; DestinationObj->PropertyC = 999; UE::MVVM::Private::GMVVMBindingExecTextCounter = 0; UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding); UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext(SourceObj, Conversion); UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Destination, Function); if (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0) // -V547 { AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg)); } if (SourceObj->PropertyC != DestinationObj->PropertyC) { AddError(FString::Printf(TEXT("%s failed the assignement."), Msg)); } if (SourceObj->PropertyC != 458) { AddError(FString::Printf(TEXT("%s the source value changes."), Msg)); } };
678 Объявляет — FProperty* PropC = UMVVMViewModelBindingExecTest::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingExecTest, PropertyC));
679 Объявляет — UFunction* SetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, SetterC));
680 Объявляет — UFunction* GetC = UMVVMViewModelBindingExecTest::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UMVVMViewModelBindingExecTest, GetterC));
681 Вызывает AssignPropertyCFromConversionFunction(UE::MVVM::FMVVMFieldVariant(PropC), GetC, TEXT("PropertyC = GetterC()"))
682 Вызывает AssignPropertyCFromConversionFunction(UE::MVVM::FMVVMFieldVariant(SetC), GetC, TEXT("SetPropertyC(GetterC())"))
685 Вызывает SourceObj->RemoveFromRoot()
686 Вызывает DestinationObj->RemoveFromRoot()
688 Возвращает true
```

<a id="sym-696613"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 138 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0102(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg)
```

Лямбда AST · строки 138–159

```
137 Захват лямбды — [this, SourceObj, DestinationObj]
139 Записывает в SourceObj->PropertyA.Value значение 4
140 Записывает в DestinationObj->PropertyA.Value значение 99
141 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
143 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
144 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
145 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
147 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
149   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
151 Если (SourceObj->PropertyA != DestinationObj->PropertyA)
153   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
155 Если (SourceObj->PropertyA.Value != 4)
157   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696614"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 172 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0202(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg)
```

Лямбда AST · строки 172–198

```
171 Захват лямбды — [this, SourceObj, DestinationObj]
173 Вызывает SourceObj->PropertyB.Reset()
174 Вызывает DestinationObj->PropertyB.Reset()
176 Цикл — for (int32 Index = 0; Index < 4; ++Index)
178   Записывает в SourceObj->PropertyB[SourceObj->PropertyB.Add(FMVVMBindingExecTextCounter())].Value значение Index+5
180 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
182 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
183 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
184 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
186 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 4)
188   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
190 Если (SourceObj->PropertyB != DestinationObj->PropertyB)
192   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
194 Если (SourceObj->PropertyB[0].Value != 5)
196   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696615"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 211 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0302(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg)
```

Лямбда AST · строки 211–232

```
210 Захват лямбды — [this, SourceObj, DestinationObj]
212 Записывает в SourceObj->PropertyC значение 88
213 Записывает в DestinationObj->PropertyC значение 99
214 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
216 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
217 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
218 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
220 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
222   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
224 Если (SourceObj->PropertyC != DestinationObj->PropertyC)
226   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
228 Если (SourceObj->PropertyC != 88)
230   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696616"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 245 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0402(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, const TCHAR* Msg)
```

Лямбда AST · строки 245–271

```
244 Захват лямбды — [this, SourceObj, DestinationObj]
246 Вызывает SourceObj->PropertyD.Reset()
247 Вызывает DestinationObj->PropertyD.Reset()
249 Цикл — for (int32 Index = 0; Index < 4; ++Index)
251   Вызывает SourceObj->PropertyD.Add(Index+10)
253 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
255 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
256 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
257 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
259 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
261   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
263 Если (SourceObj->PropertyD != DestinationObj->PropertyD)
265   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
267 Если (SourceObj->PropertyD[0] != 10)
269   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696617"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 283 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0502(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 283–305

```
282 Захват лямбды — [this, SourceObj, DestinationObj]
284 Записывает в SourceObj->PropertyA.Value значение 8
285 Записывает в DestinationObj->PropertyC значение 99
286 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
288 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
289 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
290 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
291 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
293 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
295   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
297 Если (SourceObj->PropertyA.Value != DestinationObj->PropertyC)
299   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
301 Если (SourceObj->PropertyA.Value != 8)
303   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696618"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 324 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0602(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 324–346

```
323 Захват лямбды — [this, SourceObj, DestinationObj]
325 Записывает в SourceObj->PropertyC значение 159
326 Записывает в DestinationObj->PropertyA.Value значение 999
327 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
329 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
330 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
331 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
332 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
334 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
336   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
338 Если (SourceObj->PropertyA.Value != DestinationObj->PropertyC)
340   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
342 Если (SourceObj->PropertyC != 159)
344   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696619"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 365 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0702(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 365–400

```
364 Захват лямбды — [this, SourceObj, DestinationObj]
366 Вызывает SourceObj->PropertyB.Reset()
367 Вызывает DestinationObj->PropertyD.Reset()
369 Цикл — for (int32 Index = 0; Index < 4; ++Index)
371   Записывает в SourceObj->PropertyB[SourceObj->PropertyB.Add(FMVVMBindingExecTextCounter())].Value значение Index + 898
373 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
375 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
376 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
377 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
378 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
380 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
382   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
384 Объявляет — bool bIsSame = SourceObj->PropertyB.Num() == DestinationObj->PropertyB.Num();
385 Если (bIsSame)
387   Цикл — for (int32 Index = 0; Index < SourceObj->PropertyB.Num(); ++Index)
389     Записывает в bIsSame значение bIsSame && SourceObj->PropertyB[Index] == DestinationObj->PropertyD[Index]
392 Если (!bIsSame)
394   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
396 Если (SourceObj->PropertyB[0].Value != 898)
398   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696620"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 414 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0802(UE::MVVM::FMVVMFieldVariant SourceBinding, UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 414–449

```
413 Захват лямбды — [this, SourceObj, DestinationObj]
415 Вызывает SourceObj->PropertyD.Reset()
416 Вызывает DestinationObj->PropertyB.Reset()
418 Цикл — for (int32 Index = 0; Index < 4; ++Index)
420   Вызывает SourceObj->PropertyD.Add(Index + 987)
422 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
424 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBinding);
425 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
426 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
427 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
429 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 4)
431   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
433 Объявляет — bool bIsSame = SourceObj->PropertyD.Num() == DestinationObj->PropertyB.Num();
434 Если (bIsSame)
436   Цикл — for (int32 Index = 0; Index < SourceObj->PropertyD.Num(); ++Index)
438     Записывает в bIsSame значение bIsSame && DestinationObj->PropertyB[Index] == SourceObj->PropertyD[Index]
441 Если (!bIsSame)
443   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
445 Если (SourceObj->PropertyD[0] != 987)
447   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696621"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 467 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0902( UE::MVVM::FMVVMFieldVariant SourceBindingFloat, UE::MVVM::FMVVMFieldVariant SourceBindingDouble , UE::MVVM::FMVVMFieldVariant DestinationBindingFloat, UE::MVVM::FMVVMFieldVariant DestinationBindingDouble , UFunction* Conversion , const TCHAR* Msg)
```

Лямбда AST · строки 467–583

```
462 Захват лямбды — [this, SourceObj, DestinationObj]
468 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
469 Записывает в SourceObj->PropertyFloat значение 4.f
470 Записывает в SourceObj->PropertyDouble значение 4.0
471 Записывает в DestinationObj->PropertyFloat значение 99.f
472 Записывает в DestinationObj->PropertyDouble значение 99.0
474 Объявляет — float ConversionModifyFloat = Conversion ? 10.f : 0.f;
475 Объявляет — float ConversionModifyDouble = Conversion ? 10.0 : 0.0;
478 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingFloat);
479 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingFloat);
480 Если (Conversion)
482   Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
483   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
485 Иначе
487   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
490 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
492   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
494 Если (!FMath::IsNearlyEqual(SourceObj->PropertyFloat + ConversionModifyFloat, DestinationObj->PropertyFloat))
496   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
498 Если (!FMath::IsNearlyEqual(SourceObj->PropertyFloat, 4.f))
500   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
504 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingFloat);
505 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingDouble);
506 Если (Conversion)
508   Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
509   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
511 Иначе
513   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
516 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
518   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
520 Если (!FMath::IsNearlyEqual(SourceObj->PropertyFloat + ConversionModifyFloat, DestinationObj->PropertyDouble))
522   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
524 Если (!FMath::IsNearlyEqual(SourceObj->PropertyFloat, 4.f))
526   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
529 Записывает в DestinationObj->PropertyFloat значение 99.f
530 Записывает в DestinationObj->PropertyDouble значение 99.0
532 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingDouble);
533 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingFloat);
534 Если (Conversion)
536   Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
537   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
539 Иначе
541   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
544 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
546   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
548 Если (!FMath::IsNearlyEqual(SourceObj->PropertyDouble + ConversionModifyDouble, DestinationObj->PropertyFloat))
550   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
552 Если (!FMath::IsNearlyEqual(SourceObj->PropertyDouble, 4.0))
554   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
558 Объявляет — UE::MVVM::FFieldContext Source(UE::MVVM::FObjectVariant(SourceObj), SourceBindingDouble);
559 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBindingDouble);
560 Если (Conversion)
562   Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext::MakeStaticFunction(Conversion);
563   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination, Function)
565 Иначе
567   Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Source, Destination)
570 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
572   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
574 Если (!FMath::IsNearlyEqual(SourceObj->PropertyDouble + ConversionModifyDouble, DestinationObj->PropertyDouble))
576   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
578 Если (!FMath::IsNearlyEqual(SourceObj->PropertyDouble, 4.0))
580   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696622"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 624 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0a02(UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 624–645

```
623 Захват лямбды — [this, SourceObj, DestinationObj]
625 Записывает в SourceObj->PropertyA.Value значение 448
626 Записывает в DestinationObj->PropertyA.Value значение 999
627 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
629 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
630 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext(SourceObj, Conversion);
631 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Destination, Function)
633 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
635   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
637 Если (SourceObj->PropertyA != DestinationObj->PropertyA)
639   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
641 Если (SourceObj->PropertyA.Value != 448)
643   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696623"></a>

## FMVVMBindingExecuteTest::RunTest::__anon675340af0b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.cpp, строка 655 · function

```
FMVVMBindingExecuteTest::RunTest::__anon675340af0b02(UE::MVVM::FMVVMFieldVariant DestinationBinding, UFunction* Conversion, const TCHAR* Msg)
```

Лямбда AST · строки 655–676

```
654 Захват лямбды — [this, SourceObj, DestinationObj]
656 Записывает в SourceObj->PropertyC значение 458
657 Записывает в DestinationObj->PropertyC значение 999
658 Записывает в UE::MVVM::Private::GMVVMBindingExecTextCounter значение 0
660 Объявляет — UE::MVVM::FFieldContext Destination(UE::MVVM::FObjectVariant(DestinationObj), DestinationBinding);
661 Объявляет — UE::MVVM::FFunctionContext Function = UE::MVVM::FFunctionContext(SourceObj, Conversion);
662 Вызывает UE::MVVM::BindingHelper::ExecuteBinding_NoCheck(Destination, Function)
664 Если (UE::MVVM::Private::GMVVMBindingExecTextCounter != 0)
666   Вызывает AddError(FString::Printf(TEXT("%s failed to release the reources."), Msg))
668 Если (SourceObj->PropertyC != DestinationObj->PropertyC)
670   Вызывает AddError(FString::Printf(TEXT("%s failed the assignement."), Msg))
672 Если (SourceObj->PropertyC != 458)
674   Вызывает AddError(FString::Printf(TEXT("%s the source value changes."), Msg))
```

<a id="sym-696624"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 14 · prototype

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter()
```

[Разбор связанной реализации](symbols-0697.md#sym-696598)

<a id="sym-696625"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 15 · prototype

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter(const FMVVMBindingExecTextCounter &)
```

[Разбор связанной реализации](symbols-0697.md#sym-696599)

<a id="sym-696626"></a>

## FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 16 · prototype

```
FMVVMBindingExecTextCounter::FMVVMBindingExecTextCounter(FMVVMBindingExecTextCounter &&)
```

[Разбор связанной реализации](symbols-0697.md#sym-696600)

<a id="sym-696627"></a>

## FMVVMBindingExecTextCounter::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 17 · prototype

```
FMVVMBindingExecTextCounter & FMVVMBindingExecTextCounter::operator =(const FMVVMBindingExecTextCounter &)
```

[Разбор связанной реализации](symbols-0697.md#sym-696601)

<a id="sym-696628"></a>

## FMVVMBindingExecTextCounter::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 18 · prototype

```
FMVVMBindingExecTextCounter & FMVVMBindingExecTextCounter::operator =(FMVVMBindingExecTextCounter &&)
```

[Разбор связанной реализации](symbols-0697.md#sym-696602)

<a id="sym-696629"></a>

## FMVVMBindingExecTextCounter::~FMVVMBindingExecTextCounter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 19 · prototype

```
FMVVMBindingExecTextCounter::~FMVVMBindingExecTextCounter()
```

[Разбор связанной реализации](symbols-0697.md#sym-696603)

<a id="sym-696630"></a>

## FMVVMBindingExecTextCounter::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 21 · function

```
bool FMVVMBindingExecTextCounter::operator ==(const FMVVMBindingExecTextCounter & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 21–24

```
23 Возвращает Value == Other.Value
```

<a id="sym-696631"></a>

## FMVVMBindingExecTextCounter::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 25 · function

```
bool FMVVMBindingExecTextCounter::operator !=(const FMVVMBindingExecTextCounter & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 25–28

```
27 Возвращает Value != Other.Value
```

<a id="sym-696632"></a>

## FMVVMBindingExecTextCounter::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 29 · function

```
bool FMVVMBindingExecTextCounter::operator ==(int32 Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.

AST · строки 29–32

```
31 Возвращает Value == Other
```

<a id="sym-696633"></a>

## FMVVMBindingExecTextCounter::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 33 · function

```
bool FMVVMBindingExecTextCounter::operator !=(int32 Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.

AST · строки 33–36

```
35 Возвращает Value != Other
```

<a id="sym-696634"></a>

## UMVVMViewModelBindingExecTest::GetPropertyFloatAccessor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 77 · function

```
float UMVVMViewModelBindingExecTest::GetPropertyFloatAccessor() const
```

AST · строки 77–77

```
77 Возвращает PropertyFloatAccessor
```

<a id="sym-696635"></a>

## UMVVMViewModelBindingExecTest::SetPropertyFloatAccessor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 78 · function

```
void UMVVMViewModelBindingExecTest::SetPropertyFloatAccessor(float InValue)
```

Выполняет присваивание PropertyFloatAccessor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в PropertyFloatAccessor значение InValue
```

<a id="sym-696636"></a>

## UMVVMViewModelBindingExecTest::GetterA

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 85 · function

```
FMVVMBindingExecTextCounter UMVVMViewModelBindingExecTest::GetterA() const
```

AST · строки 85–88

```
87 Возвращает PropertyA
```

<a id="sym-696637"></a>

## UMVVMViewModelBindingExecTest::GetterB

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 91 · function

```
TArray<FMVVMBindingExecTextCounter> UMVVMViewModelBindingExecTest::GetterB() const
```

AST · строки 91–94

```
93 Возвращает PropertyB
```

<a id="sym-696638"></a>

## UMVVMViewModelBindingExecTest::GetterC

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 97 · function

```
int32 UMVVMViewModelBindingExecTest::GetterC() const
```

AST · строки 97–100

```
99 Возвращает PropertyC
```

<a id="sym-696639"></a>

## UMVVMViewModelBindingExecTest::GetterD

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 103 · function

```
TArray<int32> UMVVMViewModelBindingExecTest::GetterD() const
```

AST · строки 103–106

```
105 Возвращает PropertyD
```

<a id="sym-696640"></a>

## UMVVMViewModelBindingExecTest::GetterFloat

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 109 · function

```
float UMVVMViewModelBindingExecTest::GetterFloat() const
```

AST · строки 109–112

```
111 Возвращает PropertyFloat
```

<a id="sym-696641"></a>

## UMVVMViewModelBindingExecTest::GetterDouble

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 115 · function

```
double UMVVMViewModelBindingExecTest::GetterDouble() const
```

AST · строки 115–118

```
117 Возвращает PropertyDouble
```

<a id="sym-696642"></a>

## UMVVMViewModelBindingExecTest::SetterA

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 121 · function

```
void UMVVMViewModelBindingExecTest::SetterA(FMVVMBindingExecTextCounter Value)
```

Выполняет присваивание PropertyA из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в PropertyA значение Value
```

<a id="sym-696643"></a>

## UMVVMViewModelBindingExecTest::SetterB

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 127 · function

```
void UMVVMViewModelBindingExecTest::SetterB(TArray<FMVVMBindingExecTextCounter> Value)
```

Выполняет присваивание PropertyB из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в PropertyB значение Value
```

<a id="sym-696644"></a>

## UMVVMViewModelBindingExecTest::SetterC

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 133 · function

```
void UMVVMViewModelBindingExecTest::SetterC(int32 Value)
```

Выполняет присваивание PropertyC из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в PropertyC значение Value
```

<a id="sym-696645"></a>

## UMVVMViewModelBindingExecTest::SetterD

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 139 · function

```
void UMVVMViewModelBindingExecTest::SetterD(TArray<int32> Value)
```

Выполняет присваивание PropertyD из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в PropertyD значение Value
```

<a id="sym-696646"></a>

## UMVVMViewModelBindingExecTest::SetterFloat

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 145 · function

```
void UMVVMViewModelBindingExecTest::SetterFloat(float Value)
```

Выполняет присваивание PropertyFloat из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в PropertyFloat значение Value
```

<a id="sym-696647"></a>

## UMVVMViewModelBindingExecTest::SetterDouble

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 151 · function

```
void UMVVMViewModelBindingExecTest::SetterDouble(double Value)
```

Выполняет присваивание PropertyDouble из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в PropertyDouble значение Value
```

<a id="sym-696648"></a>

## UMVVMViewModelBindingExecTest::ConversionStructToInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 158 · prototype

```
int32 UMVVMViewModelBindingExecTest::ConversionStructToInt(FMVVMBindingExecTextCounter Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696604)

<a id="sym-696649"></a>

## UMVVMViewModelBindingExecTest::ConversionConstStructToInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 161 · prototype

```
int32 UMVVMViewModelBindingExecTest::ConversionConstStructToInt(const FMVVMBindingExecTextCounter & Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696605)

<a id="sym-696650"></a>

## UMVVMViewModelBindingExecTest::ConversionArrayStructToArrayInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 164 · prototype

```
TArray<int32> UMVVMViewModelBindingExecTest::ConversionArrayStructToArrayInt(const TArray<FMVVMBindingExecTextCounter> & Values)
```

[Разбор связанной реализации](symbols-0697.md#sym-696606)

<a id="sym-696651"></a>

## UMVVMViewModelBindingExecTest::ConversionIntToStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 167 · prototype

```
FMVVMBindingExecTextCounter UMVVMViewModelBindingExecTest::ConversionIntToStruct(int32 Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696607)

<a id="sym-696652"></a>

## UMVVMViewModelBindingExecTest::ConversionConstIntToStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 170 · prototype

```
FMVVMBindingExecTextCounter UMVVMViewModelBindingExecTest::ConversionConstIntToStruct(const int32 & Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696608)

<a id="sym-696653"></a>

## UMVVMViewModelBindingExecTest::ConversionArrayIntToArrayStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 173 · prototype

```
TArray<FMVVMBindingExecTextCounter> UMVVMViewModelBindingExecTest::ConversionArrayIntToArrayStruct(const TArray<int32> & Values)
```

[Разбор связанной реализации](symbols-0697.md#sym-696609)

<a id="sym-696654"></a>

## UMVVMViewModelBindingExecTest::ConversionIncFloat

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 176 · prototype

```
float UMVVMViewModelBindingExecTest::ConversionIncFloat(float Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696610)

<a id="sym-696655"></a>

## UMVVMViewModelBindingExecTest::ConversionIncDouble

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingExecuteTest.h, строка 179 · prototype

```
float UMVVMViewModelBindingExecTest::ConversionIncDouble(double Value)
```

[Разбор связанной реализации](symbols-0697.md#sym-696611)

<a id="sym-696656"></a>

## FMVVMBindingHelperTest::RunTest

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.cpp, строка 20 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMVVMBindingHelperTest,"System.Plugins.MVVM.BindingHelper",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FMVVMBindingHelperTest::RunTest(const FString & Parameters)
```

AST · строки 20–215

```
22 Объявляет — auto TestProperty = [this](FName PropertyName , bool bIsValidForSourceBinding, bool bIsValidForDestinationBinding , bool bIsAccessibleDirectlyForSourceBinding, bool bIsAccessibleDirectlyForDestinationBinding , bool bIsAccessibleWithGetterForSourceBinding, bool bIsAccessibleWithSetterForDestinationBinding , bool bTryGetPropertyTypeForSourceBinding, bool bTryGetPropertyTypeForDestinationBinding) { FProperty* Property = UMVVMViewModelBindingHelperTest::StaticClass()->FindPropertyByName(PropertyName); check(Property); if (::UE::MVVM::BindingHelper::IsValidForSourceBinding(Property) != bIsValidForSourceBinding) { AddError(FString::Printf(TEXT("IsValidForSourceBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::IsValidForDestinationBinding(Property) != bIsValidForDestinationBinding) { AddError(FString::Printf(TEXT("IsValidForDestinationBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding(Property) != bIsAccessibleDirectlyForSourceBinding) { AddError(FString::Printf(TEXT("IsAccessibleDirectlyForSourceBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding(Property) != bIsAccessibleDirectlyForDestinationBinding) { AddError(FString::Printf(TEXT("IsAccessibleDirectlyForDestinationBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding(Property) != bIsAccessibleWithGetterForSourceBinding) { AddError(FString::Printf(TEXT("IsAccessibleWithGetterForSourceBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding(Property) != bIsAccessibleWithSetterForDestinationBinding) { AddError(FString::Printf(TEXT("IsAccessibleWithSetterForDestinationBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(Property).HasValue() != bTryGetPropertyTypeForSourceBinding) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *PropertyName.ToString())); } if (::UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(Property).HasValue() != bTryGetPropertyTypeForDestinationBinding) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *PropertyName.ToString())); } };
66 Вызывает TestProperty(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingHelperTest, PropertyA), false, false, false, false, false, false, false, false)
67 Вызывает TestProperty(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingHelperTest, PropertyB), true, true, true, true, false, false, true, true)
68 Вызывает TestProperty(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingHelperTest, PropertyC), true, false, true, false, false, false, true, false)
69 Вызывает TestProperty(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingHelperTest, PropertyD), true, true, true, true, true, true, true, true)
70 Вызывает TestProperty(GET_MEMBER_NAME_CHECKED(UMVVMViewModelBindingHelperTest, PropertyE), true, false, true, false, true, false, true, false)
72 Вызывает TestProperty("PropertyI", false, false, false, false, false, false, false, false)
73 Вызывает TestProperty("PropertyJ", true, true, true, true, false, false, true, true)
74 Вызывает TestProperty("PropertyK", true, false, true, false, false, false, true, false)
75 Вызывает TestProperty("PropertyL", true, true, true, true, true, true, true, true)
76 Вызывает TestProperty("PropertyM", true, false, true, false, true, false, true, false)
78 Вызывает TestProperty("PropertyX", false, false, false, false, false, false, false, false)
81 Объявляет — auto TestFunction = [this](FName FunctionName , bool bIsValidForSourceBinding, bool bIsValidForDestinationBinding, bool bIsValidForSimpleRuntimeConversion, bool bIsValidForComplexRuntimeConversion , FFieldClass* PropertyTypeForSourceBinding, FFieldClass* PropertyTypeForDestinationBinding) { UFunction* Function = UMVVMViewModelBindingHelperTest::StaticClass()->FindFunctionByName(FunctionName); check(Function); if (::UE::MVVM::BindingHelper::IsValidForSourceBinding(Function) != bIsValidForSourceBinding) { AddError(FString::Printf(TEXT("IsValidForSourceBinding failed for '%s'."), *FunctionName.ToString())); } if (::UE::MVVM::BindingHelper::IsValidForDestinationBinding(Function) != bIsValidForDestinationBinding) { AddError(FString::Printf(TEXT("IsValidForDestinationBinding failed for '%s'."), *FunctionName.ToString())); } if (::UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(Function) != bIsValidForSimpleRuntimeConversion) { AddError(FString::Printf(TEXT("IsValidForSimpleRuntimeConversion failed for '%s'."), *FunctionName.ToString())); } if (::UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion(Function) != bIsValidForComplexRuntimeConversion) { AddError(FString::Printf(TEXT("IsValidForComplexRuntimeConversion failed for '%s'."), *FunctionName.ToString())); } { TValueOrError<const FProperty*, FText> Result = ::UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(Function); if ((PropertyTypeForSourceBinding != nullptr) != Result.HasValue()) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *FunctionName.ToString())); } else if (PropertyTypeForSourceBinding && Result.GetValue()->GetClass() != PropertyTypeForSourceBinding) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *FunctionName.ToString())); } } { TValueOrError<const FProperty*, FText> Result = ::UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(Function); if ((PropertyTypeForDestinationBinding != nullptr) != Result.HasValue()) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *FunctionName.ToString())); } else if (PropertyTypeForDestinationBinding && Result.GetValue()->GetClass() != PropertyTypeForDestinationBinding) { AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *FunctionName.ToString())); } } };
129 Вызывает TestFunction("FunctionGetA", false, false, false, false, nullptr, nullptr)
130 Вызывает TestFunction("FunctionGetB", false, false, false, false, nullptr, nullptr)
131 Вызывает TestFunction("FunctionGetC", true, false, false, true, FIntProperty::StaticClass(), nullptr)
132 Вызывает TestFunction("FunctionGetD", false, false, true, false, nullptr, nullptr)
133 Вызывает TestFunction("FunctionGetE", false, false, false, false, nullptr, nullptr)
134 Вызывает TestFunction("FunctionGetF", true, false, false, true, FArrayProperty::StaticClass(), nullptr)
135 Вызывает TestFunction("FunctionGetG", true, false, false, true, FArrayProperty::StaticClass(), nullptr)
136 Вызывает TestFunction("FunctionGetH", false, false, false, false, nullptr, nullptr)
137 Вызывает TestFunction("FunctionGetI", false, false, false, false, nullptr, nullptr)
138 Вызывает TestFunction("FunctionGetJ", false, false, true, false, nullptr, nullptr)
140 Вызывает TestFunction("FunctionSetA", false, false, false, false, nullptr, nullptr)
141 Вызывает TestFunction("FunctionSetB", false, true, false, false, nullptr, FIntProperty::StaticClass())
142 Вызывает TestFunction("FunctionSetC", false, false, false, false, nullptr, nullptr)
143 Вызывает TestFunction("FunctionSetD", false, false, false, false, nullptr, nullptr)
144 Вызывает TestFunction("FunctionSetE", false, false, false, false, nullptr, nullptr)
145 Вызывает TestFunction("FunctionSetF", false, false, false, false, nullptr, nullptr)
146 Вызывает TestFunction("FunctionSetG", false, true, false, false, nullptr, FArrayProperty::StaticClass())
147 Вызывает TestFunction("FunctionSetH", false, false, false, false, nullptr, nullptr)
149 Вызывает TestFunction("FunctionGetProtected", true, false, false, true, FIntProperty::StaticClass(), nullptr)
150 Вызывает TestFunction("FunctionSetProtected", false, true, false, false, nullptr, FIntProperty::StaticClass())
151 Вызывает TestFunction("FunctionGetter", true, false, false, true, FIntProperty::StaticClass(), nullptr)
152 Вызывает TestFunction("FunctionSetter", false, true, false, false, nullptr, FIntProperty::StaticClass())
154 Вызывает TestFunction("FunctionConversionA", false, false, false, false, nullptr, nullptr)
155 Вызывает TestFunction("FunctionConversionB", false, false, false, true, nullptr, nullptr)
156 Вызывает TestFunction("FunctionConversionC", false, false, true, false, nullptr, nullptr)
157 Вызывает TestFunction("FunctionConversionD", false, false, false, false, nullptr, nullptr)
158 Вызывает TestFunction("FunctionConversionE", false, true, false, false, nullptr, FIntProperty::StaticClass())
159 Вызывает TestFunction("FunctionConversionF", false, false, false, false, nullptr, nullptr)
160 Вызывает TestFunction("FunctionConversionG", false, false, true, false, nullptr, nullptr)
161 Вызывает TestFunction("FunctionConversionH", false, false, true, false, nullptr, nullptr)
162 Вызывает TestFunction("FunctionConversionI", false, false, false, false, nullptr, nullptr)
163 Вызывает TestFunction("FunctionConversionJ", false, false, false, false, nullptr, nullptr)
165 Объявляет — auto TestConversionFunction = [this](FName FunctionName, FFieldClass* ExpectedReturnProperty, FFieldClass* ExpectedFirstProperty) { UFunction* Function = UMVVMViewModelBindingHelperTest::StaticClass()->FindFunctionByName(FunctionName); check(Function); const FProperty* ReturnProperty = ::UE::MVVM::BindingHelper::GetReturnProperty(Function); if (ExpectedReturnProperty) { if (!ReturnProperty || ReturnProperty->GetClass() != ExpectedReturnProperty) { AddError(FString::Printf(TEXT("GetReturnProperty failed for '%s'."), *FunctionName.ToString())); } } else { if (ReturnProperty) { AddError(FString::Printf(TEXT("GetReturnProperty failed for '%s'."), *FunctionName.ToString())); } } const FProperty* FirstProperty = ::UE::MVVM::BindingHelper::GetFirstArgumentProperty(Function); if (ExpectedFirstProperty) { if (!FirstProperty || FirstProperty->GetClass() != ExpectedFirstProperty) { AddError(FString::Printf(TEXT("GetFirstArgumentProperty failed for '%s'."), *FunctionName.ToString())); } } else { if (FirstProperty) { AddError(FString::Printf(TEXT("GetFirstArgumentProperty failed for '%s'."), *FunctionName.ToString())); } } };
203 Вызывает TestConversionFunction("FunctionConversionA", nullptr, nullptr)
204 Вызывает TestConversionFunction("FunctionConversionB", FIntProperty::StaticClass(), nullptr)
205 Вызывает TestConversionFunction("FunctionConversionC", FIntProperty::StaticClass(), FIntProperty::StaticClass())
206 Вызывает TestConversionFunction("FunctionConversionD", FIntProperty::StaticClass(), FIntProperty::StaticClass())
207 Вызывает TestConversionFunction("FunctionConversionE", nullptr, FIntProperty::StaticClass())
208 Вызывает TestConversionFunction("FunctionConversionF", nullptr, FIntProperty::StaticClass())
209 Вызывает TestConversionFunction("FunctionConversionG", FArrayProperty::StaticClass(), FSetProperty::StaticClass())
210 Вызывает TestConversionFunction("FunctionConversionH", FArrayProperty::StaticClass(), FSetProperty::StaticClass())
211 Вызывает TestConversionFunction("FunctionConversionI", nullptr, FSetProperty::StaticClass())
212 Вызывает TestConversionFunction("FunctionConversionJ", nullptr, FMapProperty::StaticClass())
214 Возвращает true
```

<a id="sym-696657"></a>

## FMVVMBindingHelperTest::RunTest::__anonbcfe325c0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.cpp, строка 27 · function

```
FMVVMBindingHelperTest::RunTest::__anonbcfe325c0102(FName PropertyName , bool bIsValidForSourceBinding, bool bIsValidForDestinationBinding , bool bIsAccessibleDirectlyForSourceBinding, bool bIsAccessibleDirectlyForDestinationBinding , bool bIsAccessibleWithGetterForSourceBinding, bool bIsAccessibleWithSetterForDestinationBinding , bool bTryGetPropertyTypeForSourceBinding, bool bTryGetPropertyTypeForDestinationBinding)
```

Лямбда AST · строки 27–64

```
22 Захват лямбды — [this]
28 Объявляет — FProperty* Property = UMVVMViewModelBindingHelperTest::StaticClass()->FindPropertyByName(PropertyName);
29 Вызывает check(Property)
31 Если (::UE::MVVM::BindingHelper::IsValidForSourceBinding(Property) != bIsValidForSourceBinding)
33   Вызывает AddError(FString::Printf(TEXT("IsValidForSourceBinding failed for '%s'."), *PropertyName.ToString()))
35 Если (::UE::MVVM::BindingHelper::IsValidForDestinationBinding(Property) != bIsValidForDestinationBinding)
37   Вызывает AddError(FString::Printf(TEXT("IsValidForDestinationBinding failed for '%s'."), *PropertyName.ToString()))
39 Если (::UE::MVVM::BindingHelper::IsAccessibleDirectlyForSourceBinding(Property) != bIsAccessibleDirectlyForSourceBinding)
41   Вызывает AddError(FString::Printf(TEXT("IsAccessibleDirectlyForSourceBinding failed for '%s'."), *PropertyName.ToString()))
43 Если (::UE::MVVM::BindingHelper::IsAccessibleDirectlyForDestinationBinding(Property) != bIsAccessibleDirectlyForDestinationBinding)
45   Вызывает AddError(FString::Printf(TEXT("IsAccessibleDirectlyForDestinationBinding failed for '%s'."), *PropertyName.ToString()))
47 Если (::UE::MVVM::BindingHelper::IsAccessibleWithGetterForSourceBinding(Property) != bIsAccessibleWithGetterForSourceBinding)
49   Вызывает AddError(FString::Printf(TEXT("IsAccessibleWithGetterForSourceBinding failed for '%s'."), *PropertyName.ToString()))
51 Если (::UE::MVVM::BindingHelper::IsAccessibleWithSetterForDestinationBinding(Property) != bIsAccessibleWithSetterForDestinationBinding)
53   Вызывает AddError(FString::Printf(TEXT("IsAccessibleWithSetterForDestinationBinding failed for '%s'."), *PropertyName.ToString()))
56 Если (::UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(Property).HasValue() != bTryGetPropertyTypeForSourceBinding)
58   Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *PropertyName.ToString()))
60 Если (::UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(Property).HasValue() != bTryGetPropertyTypeForDestinationBinding)
62   Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *PropertyName.ToString()))
```

<a id="sym-696658"></a>

## FMVVMBindingHelperTest::RunTest::__anonbcfe325c0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.cpp, строка 84 · function

```
FMVVMBindingHelperTest::RunTest::__anonbcfe325c0202(FName FunctionName , bool bIsValidForSourceBinding, bool bIsValidForDestinationBinding, bool bIsValidForSimpleRuntimeConversion, bool bIsValidForComplexRuntimeConversion , FFieldClass* PropertyTypeForSourceBinding, FFieldClass* PropertyTypeForDestinationBinding)
```

Лямбда AST · строки 84–127

```
81 Захват лямбды — [this]
85 Объявляет — UFunction* Function = UMVVMViewModelBindingHelperTest::StaticClass()->FindFunctionByName(FunctionName);
86 Вызывает check(Function)
88 Если (::UE::MVVM::BindingHelper::IsValidForSourceBinding(Function) != bIsValidForSourceBinding)
90   Вызывает AddError(FString::Printf(TEXT("IsValidForSourceBinding failed for '%s'."), *FunctionName.ToString()))
92 Если (::UE::MVVM::BindingHelper::IsValidForDestinationBinding(Function) != bIsValidForDestinationBinding)
94   Вызывает AddError(FString::Printf(TEXT("IsValidForDestinationBinding failed for '%s'."), *FunctionName.ToString()))
96 Если (::UE::MVVM::BindingHelper::IsValidForSimpleRuntimeConversion(Function) != bIsValidForSimpleRuntimeConversion)
98   Вызывает AddError(FString::Printf(TEXT("IsValidForSimpleRuntimeConversion failed for '%s'."), *FunctionName.ToString()))
100 Если (::UE::MVVM::BindingHelper::IsValidForComplexRuntimeConversion(Function) != bIsValidForComplexRuntimeConversion)
102   Вызывает AddError(FString::Printf(TEXT("IsValidForComplexRuntimeConversion failed for '%s'."), *FunctionName.ToString()))
106 Объявляет — TValueOrError<const FProperty*, FText> Result = ::UE::MVVM::BindingHelper::TryGetPropertyTypeForSourceBinding(Function);
107 Если ((PropertyTypeForSourceBinding != nullptr) != Result.HasValue())
109   Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *FunctionName.ToString()))
111 Иначе
111   Если (PropertyTypeForSourceBinding && Result.GetValue()->GetClass() != PropertyTypeForSourceBinding)
113     Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForSourceBinding failed for '%s'."), *FunctionName.ToString()))
117 Объявляет — TValueOrError<const FProperty*, FText> Result = ::UE::MVVM::BindingHelper::TryGetPropertyTypeForDestinationBinding(Function);
118 Если ((PropertyTypeForDestinationBinding != nullptr) != Result.HasValue())
120   Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *FunctionName.ToString()))
122 Иначе
122   Если (PropertyTypeForDestinationBinding && Result.GetValue()->GetClass() != PropertyTypeForDestinationBinding)
124     Вызывает AddError(FString::Printf(TEXT("TryGetPropertyTypeForDestinationBinding failed for '%s'."), *FunctionName.ToString()))
```

<a id="sym-696659"></a>

## FMVVMBindingHelperTest::RunTest::__anonbcfe325c0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.cpp, строка 166 · function

```
FMVVMBindingHelperTest::RunTest::__anonbcfe325c0302(FName FunctionName, FFieldClass* ExpectedReturnProperty, FFieldClass* ExpectedFirstProperty)
```

Лямбда AST · строки 166–201

```
165 Захват лямбды — [this]
167 Объявляет — UFunction* Function = UMVVMViewModelBindingHelperTest::StaticClass()->FindFunctionByName(FunctionName);
168 Вызывает check(Function)
170 Объявляет — const FProperty* ReturnProperty = ::UE::MVVM::BindingHelper::GetReturnProperty(Function);
171 Если (ExpectedReturnProperty)
173   Если (!ReturnProperty || ReturnProperty->GetClass() != ExpectedReturnProperty)
175     Вызывает AddError(FString::Printf(TEXT("GetReturnProperty failed for '%s'."), *FunctionName.ToString()))
178 Иначе
180   Если (ReturnProperty)
182     Вызывает AddError(FString::Printf(TEXT("GetReturnProperty failed for '%s'."), *FunctionName.ToString()))
186 Объявляет — const FProperty* FirstProperty = ::UE::MVVM::BindingHelper::GetFirstArgumentProperty(Function);
187 Если (ExpectedFirstProperty)
189   Если (!FirstProperty || FirstProperty->GetClass() != ExpectedFirstProperty)
191     Вызывает AddError(FString::Printf(TEXT("GetFirstArgumentProperty failed for '%s'."), *FunctionName.ToString()))
194 Иначе
196   Если (FirstProperty)
198     Вызывает AddError(FString::Printf(TEXT("GetFirstArgumentProperty failed for '%s'."), *FunctionName.ToString()))
```

<a id="sym-696660"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetA

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 53 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetA() const
```

AST · строки 53–56

```
55 Возвращает 0
```

<a id="sym-696661"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetB

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 59 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetB()
```

AST · строки 59–62

```
61 Возвращает 0
```

<a id="sym-696662"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetC

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 65 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetC() const
```

AST · строки 65–68

```
67 Возвращает 0
```

<a id="sym-696663"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetD

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 71 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetD(int32 Param1) const
```

AST · строки 71–74

```
73 Возвращает 0
```

<a id="sym-696664"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 77 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetE(int32 Param1,int32 Param2) const
```

AST · строки 77–80

```
79 Возвращает 0
```

<a id="sym-696665"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetF

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 83 · function

```
TArray<int32> UMVVMViewModelBindingHelperTest::FunctionGetF() const
```

AST · строки 83–86

```
85 Возвращает TArray<int32>()
```

<a id="sym-696666"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetG

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 89 · function

```
void UMVVMViewModelBindingHelperTest::FunctionGetG(TArray<int32> & Result) const
```

AST · строки 89–92

```
91 Записывает в Result значение TArray<int32>()
```

<a id="sym-696667"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetH

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 95 · function

```
void UMVVMViewModelBindingHelperTest::FunctionGetH(const TArray<int32> & Result) const
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-696668"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetI

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 100 · function

```
TArray<int32> UMVVMViewModelBindingHelperTest::FunctionGetI(TArray<int32> & Result) const
```

AST · строки 100–104

```
102 Записывает в Result значение TArray<int32>()
103 Возвращает Result
```

<a id="sym-696669"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetJ

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 107 · function

```
void UMVVMViewModelBindingHelperTest::FunctionGetJ(TArray<int32> & Result,const TArray<int32> & Value) const
```

Выполняет присваивание Result из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в Result значение Value
```

<a id="sym-696670"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetA

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 114 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetA(int32 Value)
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-696671"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetB

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 119 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetB(int32 Value)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-696672"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetC

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 124 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionSetC(int32 Param1)
```

AST · строки 124–127

```
126 Возвращает 0
```

<a id="sym-696673"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetD

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 130 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetD(int32 Param1) const
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-696674"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 135 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetE(int32 Param1,int32 Param2) const
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-696675"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetF

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 140 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetF(TArray<int32> & Param1)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-696676"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetG

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 145 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetG(const TArray<int32> & Param1)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-696677"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetH

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 150 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetH(TArray<int32> & Param1,const TArray<int32> & Param2)
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-696678"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionA

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 156 · function

```
void UMVVMViewModelBindingHelperTest::FunctionConversionA()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-696679"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionB

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 161 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionConversionB()
```

AST · строки 161–164

```
163 Возвращает 0
```

<a id="sym-696680"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionC

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 167 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionConversionC(int32 Param1)
```

AST · строки 167–170

```
169 Возвращает 0
```

<a id="sym-696681"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionD

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 173 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionConversionD(int32 Param1,int32 Param2)
```

AST · строки 173–176

```
175 Возвращает 0
```

<a id="sym-696682"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 179 · function

```
void UMVVMViewModelBindingHelperTest::FunctionConversionE(int32 Param1)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-696683"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionF

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 184 · function

```
void UMVVMViewModelBindingHelperTest::FunctionConversionF(int32 Param1,int32 Param2)
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-696684"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionG

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 189 · function

```
void UMVVMViewModelBindingHelperTest::FunctionConversionG(TArray<int32> & Param1,const TSet<int32> & Param2)
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-696685"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionH

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 194 · function

```
TArray<int32> UMVVMViewModelBindingHelperTest::FunctionConversionH(const TSet<int32> & Param1)
```

AST · строки 194–197

```
196 Возвращает TArray<int32>()
```

<a id="sym-696686"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionI

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 200 · function

```
TArray<int32> UMVVMViewModelBindingHelperTest::FunctionConversionI(const TSet<int32> & Param1,TMap<int32,int32> & Param2)
```

AST · строки 200–203

```
202 Возвращает TArray<int32>()
```

<a id="sym-696687"></a>

## UMVVMViewModelBindingHelperTest::FunctionConversionJ

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 206 · function

```
TArray<int32> UMVVMViewModelBindingHelperTest::FunctionConversionJ(TSet<int32> & Param1,const TMap<int32,int32> & Param2)
```

AST · строки 206–209

```
208 Возвращает TArray<int32>()
```

<a id="sym-696688"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetProtected

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 213 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetProtected() const
```

AST · строки 213–216

```
215 Возвращает 0
```

<a id="sym-696689"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetProtected

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 219 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetProtected(int32 Value)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-696690"></a>

## UMVVMViewModelBindingHelperTest::FunctionGetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 225 · function

```
int32 UMVVMViewModelBindingHelperTest::FunctionGetter() const
```

AST · строки 225–228

```
227 Возвращает 0
```

<a id="sym-696691"></a>

## UMVVMViewModelBindingHelperTest::FunctionSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMBindingHelperTest.h, строка 231 · function

```
void UMVVMViewModelBindingHelperTest::FunctionSetter(int32 Value)
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-696692"></a>

## FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.cpp, строка 20 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMVVMFieldPathHelperTestGenerateFieldPathList,"System.Plugins.MVVM.GetNotifyBindingInfoFromFieldPath",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest(const FString & Parameters)
```

AST · строки 20–223

```
22 Объявляет — using namespace UE::MVVM;
24 Объявляет — auto CompareResult = [this](const FieldPathHelper::FParsedNotifyBindingInfo& Result, const FieldPathHelper::FParsedNotifyBindingInfo& Expected, FStringView FieldPath) { if (Result.NotifyFieldClass != Expected.NotifyFieldClass) { AddError(FString::Printf(TEXT("Wrong NotifyFieldClass for '%s'"), FieldPath.GetData())); } if (Result.NotifyFieldId != Expected.NotifyFieldId) { AddError(FString::Printf(TEXT("Wrong NotifyFieldId for '%s'"), FieldPath.GetData())); } if (Result.ViewModelIndex != Expected.ViewModelIndex) { AddError(FString::Printf(TEXT("Wrong NotifyFieldId for '%s'"), FieldPath.GetData())); } };
40 Объявляет — auto Test = [this, &CompareResult](UClass* Accessor, FStringView FieldPath, TOptional<FieldPathHelper::FParsedNotifyBindingInfo> ExpectedResult) { TValueOrError<TArray<FMVVMConstFieldVariant>, FText> Fields = FieldPathHelper::GenerateFieldPathList(UMVVMWidgetFieldPathHelperTest::StaticClass(), FieldPath, true); if (Fields.HasError()) { AddError(FString::Printf(TEXT("The path for '%s' could not be generated."), FieldPath.GetData())); } else { TValueOrError<FieldPathHelper::FParsedNotifyBindingInfo, FText> BindingInfo = FieldPathHelper::GetNotifyBindingInfoFromFieldPath(UMVVMWidgetFieldPathHelperTest::StaticClass(), Fields.GetValue()); if (ExpectedResult.IsSet() && BindingInfo.HasError()) { AddError(FString::Printf(TEXT("GetNotifyBindingInfoFromFieldPath failed for '%s'. %s."), FieldPath.GetData(), *BindingInfo.GetError().ToString())); } else if (!ExpectedResult.IsSet() && BindingInfo.HasValue()) { AddError(FString::Printf(TEXT("GetNotifyBindingInfoFromFieldPath succeeed when it should had failed for '%s'"), FieldPath.GetData())); } else if (ExpectedResult.IsSet() && BindingInfo.HasValue()) { CompareResult(ExpectedResult.GetValue(), BindingInfo.GetValue(), FieldPath); } } };
68 Объявляет — FieldPathHelper::FParsedNotifyBindingInfo ExpectedInvalidInfo;
69 Объявляет — TOptional<FieldPathHelper::FParsedNotifyBindingInfo> ExpectedErrorInfo;
71 Записывает в ExpectedInvalidInfo.NotifyFieldClass значение nullptr
72 Записывает в ExpectedInvalidInfo.NotifyFieldId значение FFieldNotificationId()
73 Записывает в ExpectedInvalidInfo.ViewModelIndex значение INDEX_NONE
75 Объявляет — auto BuildInfo = [](UClass* Class, FName Notification, int32 Index) { FieldPathHelper::FParsedNotifyBindingInfo Result; Result.NotifyFieldClass = Class; Result.NotifyFieldId = FFieldNotificationId(Notification); Result.ViewModelIndex = Index; return Result; };
84 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyInt"), ExpectedInvalidInfo)
85 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), BuildInfo(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), -1))
86 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVector"), ExpectedInvalidInfo)
87 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVector.X"), ExpectedInvalidInfo)
88 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), BuildInfo(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), -1))
89 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify.X"), BuildInfo(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), -1))
90 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct"), ExpectedInvalidInfo)
91 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyInt"), ExpectedInvalidInfo)
92 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyVector"), ExpectedInvalidInfo)
93 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyVector.X"), ExpectedInvalidInfo)
94 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject"), ExpectedInvalidInfo)
95 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyInt"), ExpectedInvalidInfo)
96 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyVector"), ExpectedInvalidInfo)
97 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyVector.X"), ExpectedInvalidInfo)
98 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyObject"), ExpectedInvalidInfo)
99 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyObject.PropertyInt"), ExpectedInvalidInfo)
100 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyObject.PropertyVector"), ExpectedInvalidInfo)
101 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyObject.PropertyVector.X"), ExpectedInvalidInfo)
102 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyObject.PropertyViewModel"), ExpectedInvalidInfo)
103 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel"), ExpectedInvalidInfo)
104 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
105 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
106 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
107 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
108 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
109 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
110 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyObject"), ExpectedInvalidInfo)
111 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
112 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
113 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
114 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
115 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
116 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyStruct.PropertyViewModel.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
117 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject"), ExpectedInvalidInfo)
118 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyInt"), ExpectedInvalidInfo)
119 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyVector"), ExpectedInvalidInfo)
120 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyVector.X"), ExpectedInvalidInfo)
121 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject"), ExpectedInvalidInfo)
122 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject.PropertyInt"), ExpectedInvalidInfo)
123 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject.PropertyVector"), ExpectedInvalidInfo)
124 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject.PropertyVector.X"), ExpectedInvalidInfo)
125 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject.PropertyObject"), ExpectedInvalidInfo)
126 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyObject.PropertyViewModel"), ExpectedInvalidInfo)
127 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel"), ExpectedInvalidInfo)
128 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
129 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
130 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
131 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
132 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
133 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
134 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyObject"), ExpectedInvalidInfo)
135 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
136 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
137 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
138 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
139 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
140 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyObject.PropertyViewModel.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
141 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel"), ExpectedInvalidInfo)
142 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
143 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyIntNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), 0))
144 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
145 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
146 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyVectorNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 0))
147 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyVectorNotify.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 0))
148 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
149 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
150 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
151 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyObject"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
152 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyObject.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
153 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyStructNotify.PropertyViewModel"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyStructNotify"), 0))
154 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject"), ExpectedInvalidInfo)
155 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyInt"), ExpectedInvalidInfo)
156 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyVector"), ExpectedInvalidInfo)
157 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyVector.X"), ExpectedInvalidInfo)
158 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyObject"), ExpectedInvalidInfo)
159 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel"), ExpectedInvalidInfo)
160 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
161 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
162 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
163 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
164 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
165 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyObject.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
166 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel"), ExpectedInvalidInfo)
167 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
168 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
169 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
170 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
171 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
172 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
173 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyObject"), ExpectedInvalidInfo)
174 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyInt"), ExpectedInvalidInfo)
175 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
176 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyVector"), ExpectedInvalidInfo)
177 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyVector.X"), ExpectedInvalidInfo)
178 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
179 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModel.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
180 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
181 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
182 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyIntNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), 1))
183 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
184 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
185 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyVectorNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 1))
186 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyVectorNotify.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 1))
187 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyObject"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
188 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
189 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
190 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
191 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
192 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
193 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
194 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
195 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyIntNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), 2))
196 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
197 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
198 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 2))
199 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModel.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 2))
200 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
201 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
202 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyIntNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), 1))
203 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
204 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
205 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 1))
206 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 1))
207 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyObject"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
208 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
209 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyIntNotify"), ExpectedInvalidInfo)
210 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
211 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 0))
212 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyVectorNotify"), ExpectedInvalidInfo)
213 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModel.PropertyVectorNotify.X"), ExpectedInvalidInfo)
214 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyInt"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
215 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyIntNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyIntNotify"), 2))
216 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
217 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVector.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify"), 1))
218 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 2))
219 Вызывает Test(UMVVMWidgetFieldPathHelperTest::StaticClass(), TEXT("PropertyViewModelNotify.PropertyViewModelNotify.PropertyViewModelNotify.PropertyVectorNotify.X"), BuildInfo(UMVVMViewModelFieldPathHelperTest::StaticClass(), TEXT("PropertyVectorNotify"), 2))
222 Возвращает true
```

<a id="sym-696693"></a>

## FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.cpp, строка 25 · function

```
FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20102(const FieldPathHelper::FParsedNotifyBindingInfo& Result, const FieldPathHelper::FParsedNotifyBindingInfo& Expected, FStringView FieldPath)
```

Лямбда AST · строки 25–38

```
24 Захват лямбды — [this]
26 Если (Result.NotifyFieldClass != Expected.NotifyFieldClass)
28   Вызывает AddError(FString::Printf(TEXT("Wrong NotifyFieldClass for '%s'"), FieldPath.GetData()))
30 Если (Result.NotifyFieldId != Expected.NotifyFieldId)
32   Вызывает AddError(FString::Printf(TEXT("Wrong NotifyFieldId for '%s'"), FieldPath.GetData()))
34 Если (Result.ViewModelIndex != Expected.ViewModelIndex)
36   Вызывает AddError(FString::Printf(TEXT("Wrong NotifyFieldId for '%s'"), FieldPath.GetData()))
```

<a id="sym-696694"></a>

## FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.cpp, строка 41 · function

```
FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20202(UClass* Accessor, FStringView FieldPath, TOptional<FieldPathHelper::FParsedNotifyBindingInfo> ExpectedResult)
```

Лямбда AST · строки 41–63

```
40 Захват лямбды — [this, &CompareResult]
42 Объявляет — TValueOrError<TArray<FMVVMConstFieldVariant>, FText> Fields = FieldPathHelper::GenerateFieldPathList(UMVVMWidgetFieldPathHelperTest::StaticClass(), FieldPath, true);
43 Если (Fields.HasError())
45   Вызывает AddError(FString::Printf(TEXT("The path for '%s' could not be generated."), FieldPath.GetData()))
47 Иначе
49   Объявляет — TValueOrError<FieldPathHelper::FParsedNotifyBindingInfo, FText> BindingInfo = FieldPathHelper::GetNotifyBindingInfoFromFieldPath(UMVVMWidgetFieldPathHelperTest::StaticClass(), Fields.GetValue());
50   Если (ExpectedResult.IsSet() && BindingInfo.HasError())
52     Вызывает AddError(FString::Printf(TEXT("GetNotifyBindingInfoFromFieldPath failed for '%s'. %s."), FieldPath.GetData(), *BindingInfo.GetError().ToString()))
54   Иначе
54     Если (!ExpectedResult.IsSet() && BindingInfo.HasValue())
56       Вызывает AddError(FString::Printf(TEXT("GetNotifyBindingInfoFromFieldPath succeeed when it should had failed for '%s'"), FieldPath.GetData()))
58     Иначе
58       Если (ExpectedResult.IsSet() && BindingInfo.HasValue())
60         Вызывает CompareResult(ExpectedResult.GetValue(), BindingInfo.GetValue(), FieldPath)
```

<a id="sym-696695"></a>

## FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.cpp, строка 76 · function

```
FMVVMFieldPathHelperTestGenerateFieldPathList::RunTest::__anon1527bdd20302(UClass* Class, FName Notification, int32 Index)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — []
77 Объявляет — FieldPathHelper::FParsedNotifyBindingInfo Result;
78 Записывает в Result.NotifyFieldClass значение Class
79 Записывает в Result.NotifyFieldId значение FFieldNotificationId(Notification)
80 Записывает в Result.ViewModelIndex значение Index
81 Возвращает Result
```

<a id="sym-696696"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 45 · function

```
int32 UMVVMObjectFieldPathHelperTest::GetPropertyInt() const
```

AST · строки 45–45

```
45 Возвращает 0
```

<a id="sym-696697"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 47 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyInt(int32 Value)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-696698"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyIntWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 52 · function

```
int32 UMVVMObjectFieldPathHelperTest::GetPropertyIntWithGetterSetter() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-696699"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyIntWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 54 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyIntWithGetterSetter(int32 Value)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-696700"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyIntWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 59 · function

```
int32 UMVVMObjectFieldPathHelperTest::GetPropertyIntWithGetterSetterAndBP() const
```

AST · строки 59–59

```
59 Возвращает 0
```

<a id="sym-696701"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyIntWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 61 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyIntWithGetterSetterAndBP(int32 Value)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-696702"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyIntWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 66 · function

```
int32 UMVVMObjectFieldPathHelperTest::GetPropertyIntWithBPGetterSetter() const
```

AST · строки 66–66

```
66 Возвращает 0
```

<a id="sym-696703"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyIntWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 68 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyIntWithBPGetterSetter(int32 Value)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-696704"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyVector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 74 · function

```
FVector UMVVMObjectFieldPathHelperTest::GetPropertyVector() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FVector()
```

<a id="sym-696705"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyVector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 76 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyVector(FVector Value)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-696706"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 81 · function

```
FVector UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithGetterSetter() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает FVector()
```

<a id="sym-696707"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 83 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithGetterSetter(FVector Value)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-696708"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 88 · function

```
FVector UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithGetterSetterAndBP() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FVector()
```

<a id="sym-696709"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 90 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithGetterSetterAndBP(FVector Value)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-696710"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 95 · function

```
FVector UMVVMObjectFieldPathHelperTest::GetPropertyVectorWithBPGetterSetter() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает FVector()
```

<a id="sym-696711"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 97 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyVectorWithBPGetterSetter(FVector Value)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-696712"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 103 · function

```
FMVVMStructFieldPathHelperTest UMVVMObjectFieldPathHelperTest::GetPropertyStruct() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696713"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 105 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyStruct(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-696714"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyStructWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 110 · function

```
FMVVMStructFieldPathHelperTest UMVVMObjectFieldPathHelperTest::GetPropertyStructWithGetterSetter() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696715"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyStructWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 112 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyStructWithGetterSetter(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-696716"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyStructWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 117 · function

```
FMVVMStructFieldPathHelperTest UMVVMObjectFieldPathHelperTest::GetPropertyStructWithGetterSetterAndBP() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696717"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyStructWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 119 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyStructWithGetterSetterAndBP(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-696718"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyStructWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 124 · function

```
FMVVMStructFieldPathHelperTest UMVVMObjectFieldPathHelperTest::GetPropertyStructWithBPGetterSetter() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696719"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyStructWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 126 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyStructWithBPGetterSetter(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-696720"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 132 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–132

```
132 Возвращает nullptr
```

<a id="sym-696721"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 134 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyObject(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-696722"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 139 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 139–139

```
139 Возвращает nullptr
```

<a id="sym-696723"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 141 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithGetterSetter(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-696724"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 146 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithGetterSetterAndBP() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–146

```
146 Возвращает nullptr
```

<a id="sym-696725"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 148 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithGetterSetterAndBP(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-696726"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 153 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyObjectWithBPGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 153–153

```
153 Возвращает nullptr
```

<a id="sym-696727"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 155 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyObjectWithBPGetterSetter(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-696728"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 161 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyViewModel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-696729"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 163 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyViewModel(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-696730"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 168 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 168–168

```
168 Возвращает nullptr
```

<a id="sym-696731"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 170 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithGetterSetter(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-696732"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 175 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithGetterSetterAndBP() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 175–175

```
175 Возвращает nullptr
```

<a id="sym-696733"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 177 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithGetterSetterAndBP(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-696734"></a>

## UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 182 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMObjectFieldPathHelperTest::GetPropertyViewModelWithBPGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–182

```
182 Возвращает nullptr
```

<a id="sym-696735"></a>

## UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 184 · function

```
void UMVVMObjectFieldPathHelperTest::SetPropertyViewModelWithBPGetterSetter(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-696736"></a>

## UMVVMViewModelFieldPathHelperTestBase::AddFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 199 · function

```
FDelegateHandle UMVVMViewModelFieldPathHelperTestBase::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FDelegateHandle()
```

<a id="sym-696737"></a>

## UMVVMViewModelFieldPathHelperTestBase::RemoveFieldValueChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 200 · function

```
bool UMVVMViewModelFieldPathHelperTestBase::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–200

```
200 Возвращает false
```

<a id="sym-696738"></a>

## UMVVMViewModelFieldPathHelperTestBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 201 · function

```
int32 UMVVMViewModelFieldPathHelperTestBase::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

AST · строки 201–201

```
201 Возвращает 0
```

<a id="sym-696739"></a>

## UMVVMViewModelFieldPathHelperTestBase::RemoveAllFieldValueChangedDelegates

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 202 · function

```
int32 UMVVMViewModelFieldPathHelperTestBase::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

AST · строки 202–202

```
202 Возвращает 0
```

<a id="sym-696740"></a>

## UMVVMViewModelFieldPathHelperTestBase::GetFieldNotificationDescriptor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 203 · function

```
const UE::FieldNotification::IClassDescriptor & UMVVMViewModelFieldPathHelperTestBase::GetFieldNotificationDescriptor() const
```

Границы Ctags · строки 203–203

```
203 Объявляет — static FFieldNotificationClassDescriptor Tmp;
203 Возвращает Tmp
```

<a id="sym-696741"></a>

## UMVVMViewModelFieldPathHelperTestBase::BroadcastFieldValueChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 204 · function

```
void UMVVMViewModelFieldPathHelperTestBase::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-696742"></a>

## UMVVMViewModelFieldPathHelperTest::GetPropertyIntNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 218 · function

```
int32 UMVVMViewModelFieldPathHelperTest::GetPropertyIntNotify() const
```

AST · строки 218–218

```
218 Возвращает 0
```

<a id="sym-696743"></a>

## UMVVMViewModelFieldPathHelperTest::SetPropertyIntNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 220 · function

```
void UMVVMViewModelFieldPathHelperTest::SetPropertyIntNotify(int32 Value)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-696744"></a>

## UMVVMViewModelFieldPathHelperTest::GetPropertyVectorNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 226 · function

```
FVector UMVVMViewModelFieldPathHelperTest::GetPropertyVectorNotify() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает FVector()
```

<a id="sym-696745"></a>

## UMVVMViewModelFieldPathHelperTest::SetPropertyVectorNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 228 · function

```
void UMVVMViewModelFieldPathHelperTest::SetPropertyVectorNotify(FVector Value)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-696746"></a>

## UMVVMViewModelFieldPathHelperTest::GetPropertyStructNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 234 · function

```
FMVVMStructFieldPathHelperTest UMVVMViewModelFieldPathHelperTest::GetPropertyStructNotify() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696747"></a>

## UMVVMViewModelFieldPathHelperTest::SetPropertyStructNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 236 · function

```
void UMVVMViewModelFieldPathHelperTest::SetPropertyStructNotify(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-696748"></a>

## UMVVMViewModelFieldPathHelperTest::GetPropertyObjectNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 242 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMViewModelFieldPathHelperTest::GetPropertyObjectNotify() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-696749"></a>

## UMVVMViewModelFieldPathHelperTest::SetPropertyObjectNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 244 · function

```
void UMVVMViewModelFieldPathHelperTest::SetPropertyObjectNotify(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-696750"></a>

## UMVVMViewModelFieldPathHelperTest::GetPropertyViewModelNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 250 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMViewModelFieldPathHelperTest::GetPropertyViewModelNotify() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–250

```
250 Возвращает nullptr
```

<a id="sym-696751"></a>

## UMVVMViewModelFieldPathHelperTest::SetPropertyViewModelNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 252 · function

```
void UMVVMViewModelFieldPathHelperTest::SetPropertyViewModelNotify(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-696752"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 265 · function

```
int32 UMVVMWidgetFieldPathHelperTest::GetPropertyInt() const
```

AST · строки 265–265

```
265 Возвращает 0
```

<a id="sym-696753"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 267 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyInt(int32 Value)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-696754"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 272 · function

```
int32 UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithGetterSetter() const
```

AST · строки 272–272

```
272 Возвращает 0
```

<a id="sym-696755"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 274 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithGetterSetter(int32 Value)
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-696756"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 279 · function

```
int32 UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithGetterSetterAndBP() const
```

AST · строки 279–279

```
279 Возвращает 0
```

<a id="sym-696757"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 281 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithGetterSetterAndBP(int32 Value)
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-696758"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 286 · function

```
int32 UMVVMWidgetFieldPathHelperTest::GetPropertyIntWithBPGetterSetter() const
```

AST · строки 286–286

```
286 Возвращает 0
```

<a id="sym-696759"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 288 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyIntWithBPGetterSetter(int32 Value)
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-696760"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyIntNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 293 · function

```
int32 UMVVMWidgetFieldPathHelperTest::GetPropertyIntNotify() const
```

AST · строки 293–293

```
293 Возвращает 0
```

<a id="sym-696761"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyIntNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 295 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyIntNotify(int32 Value)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-696762"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyVector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 301 · function

```
FVector UMVVMWidgetFieldPathHelperTest::GetPropertyVector() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает FVector()
```

<a id="sym-696763"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyVector

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 303 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyVector(FVector Value)
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-696764"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 308 · function

```
FVector UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithGetterSetter() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает FVector()
```

<a id="sym-696765"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 310 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithGetterSetter(FVector Value)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-696766"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 315 · function

```
FVector UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithGetterSetterAndBP() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает FVector()
```

<a id="sym-696767"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 317 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithGetterSetterAndBP(FVector Value)
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-696768"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 322 · function

```
FVector UMVVMWidgetFieldPathHelperTest::GetPropertyVectorWithBPGetterSetter() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает FVector()
```

<a id="sym-696769"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 324 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyVectorWithBPGetterSetter(FVector Value)
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-696770"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyVectorNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 329 · function

```
FVector UMVVMWidgetFieldPathHelperTest::GetPropertyVectorNotify() const
```

Возвращает результат FVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает FVector()
```

<a id="sym-696771"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyVectorNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 331 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyVectorNotify(FVector Value)
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-696772"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 337 · function

```
FMVVMStructFieldPathHelperTest UMVVMWidgetFieldPathHelperTest::GetPropertyStruct() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696773"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 339 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyStruct(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-696774"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 344 · function

```
FMVVMStructFieldPathHelperTest UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithGetterSetter() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696775"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 346 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithGetterSetter(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-696776"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 351 · function

```
FMVVMStructFieldPathHelperTest UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithGetterSetterAndBP() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696777"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 353 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithGetterSetterAndBP(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-696778"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 358 · function

```
FMVVMStructFieldPathHelperTest UMVVMWidgetFieldPathHelperTest::GetPropertyStructWithBPGetterSetter() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696779"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 360 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyStructWithBPGetterSetter(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-696780"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyStructNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 365 · function

```
FMVVMStructFieldPathHelperTest UMVVMWidgetFieldPathHelperTest::GetPropertyStructNotify() const
```

Возвращает результат FMVVMStructFieldPathHelperTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает FMVVMStructFieldPathHelperTest()
```

<a id="sym-696781"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyStructNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 367 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyStructNotify(FMVVMStructFieldPathHelperTest Value)
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-696782"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 373 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 373–373

```
373 Возвращает nullptr
```

<a id="sym-696783"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyObject

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 375 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyObject(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-696784"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 380 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 380–380

```
380 Возвращает nullptr
```

<a id="sym-696785"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 382 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithGetterSetter(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-696786"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 387 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithGetterSetterAndBP() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 387–387

```
387 Возвращает nullptr
```

<a id="sym-696787"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 389 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithGetterSetterAndBP(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-696788"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 394 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyObjectWithBPGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 394–394

```
394 Возвращает nullptr
```

<a id="sym-696789"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 396 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyObjectWithBPGetterSetter(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-696790"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyObjectNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 401 · function

```
UMVVMObjectFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyObjectNotify() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 401–401

```
401 Возвращает nullptr
```

<a id="sym-696791"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyObjectNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 403 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyObjectNotify(UMVVMObjectFieldPathHelperTest * Value)
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-696792"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 409 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyViewModel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 409–409

```
409 Возвращает nullptr
```

<a id="sym-696793"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 411 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyViewModel(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-696794"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 416 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 416–416

```
416 Возвращает nullptr
```

<a id="sym-696795"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 418 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithGetterSetter(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-696796"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 423 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithGetterSetterAndBP() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 423–423

```
423 Возвращает nullptr
```

<a id="sym-696797"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithGetterSetterAndBP

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 425 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithGetterSetterAndBP(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-696798"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 430 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelWithBPGetterSetter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 430–430

```
430 Возвращает nullptr
```

<a id="sym-696799"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithBPGetterSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 432 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelWithBPGetterSetter(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 432–432

```
432 Пустое тело функции.
```

<a id="sym-696800"></a>

## UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 437 · function

```
UMVVMViewModelFieldPathHelperTest * UMVVMWidgetFieldPathHelperTest::GetPropertyViewModelNotify() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 437–437

```
437 Возвращает nullptr
```

<a id="sym-696801"></a>

## UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelNotify

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldPathHelperTest.h, строка 439 · function

```
void UMVVMWidgetFieldPathHelperTest::SetPropertyViewModelNotify(UMVVMViewModelFieldPathHelperTest * Value)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-696802"></a>

## FMVVMFieldValueChangedTest::RunTest

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 19 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMVVMFieldValueChangedTest,"System.Plugins.MVVM.FieldValueChanged",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FMVVMFieldValueChangedTest::RunTest(const FString & Parameters)
```

AST · строки 19–464

```
21 Объявляет — UMVVMFieldValueChangedTest* SourceObj = NewObject<UMVVMFieldValueChangedTest>();
22 Объявляет — TGCObjectScopeGuard<UObject> ScopeObject = TGCObjectScopeGuard<UObject>(SourceObj);
24 Операция — struct FCallbackHandler { void OnPropertyIntChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (InObject != SourceObj) { Test->AddError(TEXT("Wrong SourceObject in OnPropertyIntChanged")); } if (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt) { Test->AddError(TEXT("Wrong FFieldId in OnPropertyIntChanged")); } ++NumberPropertyIntChanged; } void OnPropertyFloatChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (InObject != SourceObj) { Test->AddError(TEXT("Wrong SourceObject in OnPropertyFloatChanged")); } if (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat) { Test->AddError(TEXT("Wrong FFieldId in OnPropertyFloatChanged")); } ++NumberPropertyFloatChanged; } void OnFunctionIntChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (InObject != SourceObj) { Test->AddError(TEXT("Wrong SourceObject in OnFunctionIntChanged")); } if (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt) { Test->AddError(TEXT("Wrong FFieldId in OnFunctionIntChanged")); } ++NumberFunctionIntChanged; } void OnFunctionFloatChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (InObject != SourceObj) { Test->AddError(TEXT("Wrong SourceObject in OnFunctionFloatChanged")); } if (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat) { Test->AddError(TEXT("Wrong FFieldId in OnFunctionFloatChanged")); } ++NumberFunctionFloatChanged; } void ResetValues() { NumberPropertyIntChanged = 0; NumberPropertyFloatChanged = 0; NumberFunctionIntChanged = 0; NumberFunctionFloatChanged = 0; } FMVVMFieldValueChangedTest* Test = nullptr; UMVVMFieldValueChangedTest* SourceObj = nullptr; int32 NumberPropertyIntChanged = 0; int32 NumberPropertyFloatChanged = 0; int32 NumberFunctionIntChanged = 0; int32 NumberFunctionFloatChanged = 0; }
93 Объявляет — const int32 NumInstances = 3;
94 Объявляет — TArray<FCallbackHandler> CallbackInstances;
95 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
97   Объявляет — FCallbackHandler& Instance = CallbackInstances.AddDefaulted_GetRef();
98   Записывает в Instance.Test значение this
99   Записывает в Instance.SourceObj значение SourceObj
102 Объявляет — auto ResetAllValues = [&]() { for (FCallbackHandler& Instance : CallbackInstances) { Instance.ResetValues(); } };
110 Объявляет — auto TestAllExpectedCountValues = [&](int32 InPropertyInt, int32 InPropertyFloat, int32 InFunctionInt, int32 InFunctionFloat) { int32 NumberPropertyIntChanged = 0; int32 NumberPropertyFloatChanged = 0; int32 NumberFunctionIntChanged = 0; int32 NumberFunctionFloatChanged = 0; for (FCallbackHandler& Instance : CallbackInstances) { NumberPropertyIntChanged += Instance.NumberPropertyIntChanged; NumberPropertyFloatChanged += Instance.NumberPropertyFloatChanged; NumberFunctionIntChanged += Instance.NumberFunctionIntChanged; NumberFunctionFloatChanged += Instance.NumberFunctionFloatChanged; } if (NumberPropertyIntChanged != InPropertyInt) { AddError(TEXT("Wrong number of callback called with PropertyInt")); } if (NumberPropertyFloatChanged != InPropertyFloat) { AddError(TEXT("Wrong number of callback called with PropertyFloat")); } if (NumberFunctionIntChanged != InFunctionInt) { AddError(TEXT("Wrong number of callback called with FunctionInt")); } if (NumberFunctionFloatChanged != InFunctionFloat) { AddError(TEXT("Wrong number of callback called with FunctionFloat")); } };
142 Объявляет — auto TestExpectedCountValues = [&](int32 EntryIndex, int32 InPropertyInt, int32 InPropertyFloat, int32 InFunctionInt, int32 InFunctionFloat) { FCallbackHandler& Instance = CallbackInstances[EntryIndex]; if (Instance.NumberPropertyIntChanged != InPropertyInt) { AddError(TEXT("Wrong number of callback called with PropertyInt")); } if (Instance.NumberPropertyFloatChanged != InPropertyFloat) { AddError(TEXT("Wrong number of callback called with PropertyFloat")); } if (Instance.NumberFunctionIntChanged != InFunctionInt) { AddError(TEXT("Wrong number of callback called with FunctionInt")); } if (Instance.NumberFunctionFloatChanged != InFunctionFloat) { AddError(TEXT("Wrong number of callback called with FunctionFloat")); } };
163 Объявляет — auto TestBroadcastAll = [&]() { SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt); SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat); SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt); SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat); };
172 Объявляет — FDelegateHandle HandleA_0 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged));
173 Объявляет — FDelegateHandle HandleB_0 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyFloatChanged));
174 Объявляет — FDelegateHandle HandleC_0 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionIntChanged));
175 Объявляет — FDelegateHandle HandleD_0 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionFloatChanged));
177 Вызывает TestAllExpectedCountValues(0, 0, 0, 0)
178 Вызывает ResetAllValues()
180 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt)
181 Вызывает TestAllExpectedCountValues(1, 0, 0, 0)
182 Вызывает TestExpectedCountValues(0, 1, 0, 0, 0)
183 Вызывает ResetAllValues()
185 Вызывает TestBroadcastAll()
186 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
187 Вызывает TestExpectedCountValues(0, 1, 1, 1, 1)
188 Вызывает ResetAllValues()
190 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, HandleB_0)
191 Вызывает TestBroadcastAll()
192 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
193 Вызывает TestExpectedCountValues(0, 1, 1, 1, 1)
194 Вызывает ResetAllValues()
196 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, HandleA_0)
197 Вызывает TestBroadcastAll()
198 Вызывает TestAllExpectedCountValues(0, 1, 1, 1)
199 Вызывает TestExpectedCountValues(0, 0, 1, 1, 1)
200 Вызывает ResetAllValues()
202 Записывает в HandleA_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged))
203 Вызывает TestBroadcastAll()
204 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
205 Вызывает TestExpectedCountValues(0, 1, 1, 1, 1)
206 Вызывает ResetAllValues()
208 Объявляет — FDelegateHandle HandleA_1 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged));
209 Объявляет — FDelegateHandle HandleB_1 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyFloatChanged));
210 Объявляет — FDelegateHandle HandleC_1 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionIntChanged));
211 Объявляет — FDelegateHandle HandleD_1 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionFloatChanged));
213 Вызывает TestBroadcastAll()
214 Вызывает TestAllExpectedCountValues(2, 2, 2, 2)
215 Вызывает TestExpectedCountValues(0, 2, 2, 2, 2)
216 Вызывает ResetAllValues()
218 Объявляет — FDelegateHandle HandleA_2 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnPropertyIntChanged));
219 Объявляет — FDelegateHandle HandleB_2 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnPropertyFloatChanged));
220 Объявляет — FDelegateHandle HandleC_2 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnFunctionIntChanged));
221 Объявляет — FDelegateHandle HandleD_2 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnFunctionFloatChanged));
223 Вызывает TestBroadcastAll()
224 Вызывает TestAllExpectedCountValues(3, 3, 3, 3)
225 Вызывает TestExpectedCountValues(0, 2, 2, 2, 2)
226 Вызывает ResetAllValues()
228 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, HandleA_0)
229 Вызывает TestBroadcastAll()
230 Вызывает TestAllExpectedCountValues(3, 3, 3, 3)
231 Вызывает TestExpectedCountValues(0, 2, 2, 2, 2)
232 Вызывает ResetAllValues()
234 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, HandleC_0)
235 Вызывает TestBroadcastAll()
236 Вызывает TestAllExpectedCountValues(3, 3, 2, 3)
237 Вызывает TestExpectedCountValues(0, 2, 2, 1, 2)
238 Вызывает ResetAllValues()
240 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, HandleC_0)
241 Вызывает TestBroadcastAll()
242 Вызывает TestAllExpectedCountValues(3, 3, 2, 3)
243 Вызывает TestExpectedCountValues(0, 2, 2, 1, 2)
244 Вызывает ResetAllValues()
246 Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, HandleA_0)
247 Вызывает TestBroadcastAll()
248 Вызывает TestAllExpectedCountValues(2, 3, 2, 3)
249 Вызывает TestExpectedCountValues(0, 1, 2, 1, 2)
250 Вызывает ResetAllValues()
252 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(&CallbackInstances[0])
253 Вызывает TestBroadcastAll()
254 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
255 Вызывает TestExpectedCountValues(0, 0, 0, 0, 0)
256 Вызывает ResetAllValues()
258 Записывает в HandleA_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged))
259 Записывает в HandleB_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyFloatChanged))
260 Записывает в HandleC_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionIntChanged))
261 Записывает в HandleD_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionFloatChanged))
263 Объявляет — FDelegateHandle HandleA_3 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnPropertyIntChanged));
264 Объявляет — FDelegateHandle HandleB_3 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnPropertyFloatChanged));
265 Объявляет — FDelegateHandle HandleC_3 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnFunctionIntChanged));
266 Объявляет — FDelegateHandle HandleD_3 = SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnFunctionFloatChanged));
268 Вызывает TestBroadcastAll()
269 Вызывает TestAllExpectedCountValues(3, 3, 3, 3)
270 Вызывает TestExpectedCountValues(0, 1, 1, 1, 1)
271 Вызывает TestExpectedCountValues(1, 1, 1, 1, 1)
272 Вызывает TestExpectedCountValues(2, 1, 1, 1, 1)
273 Вызывает ResetAllValues()
275 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt)
276 Вызывает TestAllExpectedCountValues(3, 0, 0, 0)
277 Вызывает TestExpectedCountValues(0, 1, 0, 0, 0)
278 Вызывает TestExpectedCountValues(1, 1, 0, 0, 0)
279 Вызывает TestExpectedCountValues(2, 1, 0, 0, 0)
280 Вызывает ResetAllValues()
282 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(&CallbackInstances[0])
283 Вызывает TestBroadcastAll()
284 Вызывает TestAllExpectedCountValues(2, 2, 2, 2)
285 Вызывает TestExpectedCountValues(0, 0, 0, 0, 0)
286 Вызывает TestExpectedCountValues(1, 1, 1, 1, 1)
287 Вызывает ResetAllValues()
289 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(&CallbackInstances[2])
290 Вызывает TestBroadcastAll()
291 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
292 Вызывает TestExpectedCountValues(1, 1, 1, 1, 1)
293 Вызывает ResetAllValues()
295 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(&CallbackInstances[0])
296 Вызывает TestBroadcastAll()
297 Вызывает TestAllExpectedCountValues(1, 1, 1, 1)
298 Вызывает TestExpectedCountValues(1, 1, 1, 1, 1)
299 Вызывает ResetAllValues()
301 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(&CallbackInstances[1])
302 Вызывает TestBroadcastAll()
303 Вызывает TestAllExpectedCountValues(0, 0, 0, 0)
304 Вызывает ResetAllValues()
306 Записывает в HandleA_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged))
307 Записывает в HandleB_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyFloatChanged))
308 Записывает в HandleC_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionIntChanged))
309 Записывает в HandleD_0 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionFloatChanged))
311 Записывает в HandleA_1 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyIntChanged))
312 Записывает в HandleB_1 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnPropertyFloatChanged))
313 Записывает в HandleC_1 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionIntChanged))
314 Записывает в HandleD_1 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[0], &FCallbackHandler::OnFunctionFloatChanged))
316 Записывает в HandleA_2 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnPropertyIntChanged))
317 Записывает в HandleB_2 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnPropertyFloatChanged))
318 Записывает в HandleC_2 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnFunctionIntChanged))
319 Записывает в HandleD_2 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[1], &FCallbackHandler::OnFunctionFloatChanged))
321 Записывает в HandleA_3 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnPropertyIntChanged))
322 Записывает в HandleB_3 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnPropertyFloatChanged))
323 Записывает в HandleC_3 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnFunctionIntChanged))
324 Записывает в HandleD_3 значение SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&CallbackInstances[2], &FCallbackHandler::OnFunctionFloatChanged))
326 Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, &CallbackInstances[0])
327 Вызывает TestBroadcastAll()
328 Вызывает TestAllExpectedCountValues(2, 4, 4, 4)
329 Вызывает TestExpectedCountValues(0, 0, 2, 2, 2)
330 Вызывает TestExpectedCountValues(1, 1, 1, 1, 1)
331 Вызывает ResetAllValues()
334 Операция — struct FRemoveCallbackHandler { FDelegateHandle ToRemoveHandle; UMVVMFieldValueChangedTest* SourceObj = nullptr; FCallbackHandler* CallbackHandler = nullptr; int32 NumberPropertyIntChanged = 0; int32 NumberPropertyFloatChanged = 0; int32 NumberFunctionIntChanged = 0; int32 NumberFunctionFloatChanged = 0; int32 NumberWasAddedWhileIteratingOther = 0; int32 NumberWasAddedWhileIterating = 0; void OnPropertyIntChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (SourceObj && ToRemoveHandle.IsValid()) { SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, ToRemoveHandle); } ++NumberPropertyIntChanged; } void OnPropertyFloatChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (SourceObj && CallbackHandler) { SourceObj->RemoveAllFieldValueChangedDelegates(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, CallbackHandler); } ++NumberPropertyFloatChanged; } void OnFunctionIntChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (SourceObj && CallbackHandler) { SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIteratingOther)); } ++NumberFunctionIntChanged; } void OnFunctionFloatChanged(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { if (SourceObj && CallbackHandler) { SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIterating)); } ++NumberFunctionFloatChanged; } void OnWasAddedWhileIteratingOther(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { // this one should be called when OnFunctionFloatChanged is called, not when OnFunctionIntChanged is called ++NumberWasAddedWhileIteratingOther; if (SourceObj && CallbackHandler) { SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIterating)); } } void OnWasAddedWhileIterating(UObject* InObject, UE::FieldNotification::FFieldId InFieldId) { // this one should be called when OnFunctionFloatChanged and OnWasAddedWhileIteratingOther are called ++NumberWasAddedWhileIterating; } void Reset() { NumberPropertyIntChanged = 0; NumberPropertyFloatChanged = 0; NumberFunctionIntChanged = 0; NumberFunctionFloatChanged = 0; NumberWasAddedWhileIteratingOther = 0; NumberWasAddedWhileIterating = 0; } void TestExpectedCount(FMVVMFieldValueChangedTest* TestOwner, int32 InPropertyInt, int32 InPropertyFloat, int32 InFunctionInt, int32 InFunctionFloat, int32 InAddedWhileIteratingOther, int32 InAddedWhileIterating) { if (NumberPropertyIntChanged != InPropertyInt) { TestOwner->AddError(TEXT("Wrong number of callback called with PropertyInt while iterating")); } if (NumberPropertyFloatChanged != InPropertyFloat) { TestOwner->AddError(TEXT("Wrong number of callback called with PropertyFloat while iterating")); } if (NumberFunctionIntChanged != InFunctionInt) { TestOwner->AddError(TEXT("Wrong number of callback called with FunctionInt while iterating")); } if (NumberFunctionFloatChanged != InFunctionFloat) { TestOwner->AddError(TEXT("Wrong number of callback called with FunctionFloat while iterating")); } if (NumberWasAddedWhileIteratingOther != InAddedWhileIteratingOther) { TestOwner->AddError(TEXT("Wrong number of callback called with AddedWhileIteratingOther while iterating")); } if (NumberWasAddedWhileIterating != InAddedWhileIterating) { TestOwner->AddError(TEXT("Wrong number of callback called with AddedWhileIterating while iterating")); } } }
428 Объявляет — FRemoveCallbackHandler RemoveCallbackInstance;
430 Записывает в RemoveCallbackInstance.SourceObj значение SourceObj
431 Записывает в RemoveCallbackInstance.ToRemoveHandle значение HandleA_2
432 Записывает в RemoveCallbackInstance.CallbackHandler значение &CallbackInstances[2]
434 Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&RemoveCallbackInstance, &FRemoveCallbackHandler::OnPropertyIntChanged))
435 Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&RemoveCallbackInstance, &FRemoveCallbackHandler::OnPropertyFloatChanged))
437 Вызывает TestBroadcastAll()
440 Вызывает RemoveCallbackInstance.TestExpectedCount(this, 1, 1, 0, 0, 0, 0)
441 Вызывает ResetAllValues()
442 Вызывает RemoveCallbackInstance.Reset()
444 Вызывает TestBroadcastAll()
445 Вызывает TestAllExpectedCountValues(1, 3, 4, 4)
446 Вызывает TestExpectedCountValues(0, 0, 2, 2, 2)
447 Вызывает TestExpectedCountValues(1, 0, 1, 1, 1)
448 Вызывает TestExpectedCountValues(2, 1, 0, 1, 1)
449 Вызывает RemoveCallbackInstance.TestExpectedCount(this, 1, 1, 0, 0, 0, 0)
450 Вызывает ResetAllValues()
451 Вызывает RemoveCallbackInstance.Reset()
453 Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(&RemoveCallbackInstance, &FRemoveCallbackHandler::OnFunctionIntChanged))
454 Вызывает TestBroadcastAll()
455 Вызывает TestAllExpectedCountValues(1, 3, 4, 4)
456 Вызывает TestExpectedCountValues(0, 0, 2, 2, 2)
457 Вызывает TestExpectedCountValues(1, 0, 1, 1, 1)
458 Вызывает TestExpectedCountValues(2, 1, 0, 1, 1)
459 Вызывает RemoveCallbackInstance.TestExpectedCount(this, 1, 1, 1, 0, 1, 1)
460 Вызывает ResetAllValues()
461 Вызывает RemoveCallbackInstance.Reset()
463 Возвращает true
```

<a id="sym-696803"></a>

## FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnPropertyIntChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 26 · function

```
void FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnPropertyIntChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 26–37

```
28 Если (InObject != SourceObj)
30   Вызывает Test->AddError(TEXT("Wrong SourceObject in OnPropertyIntChanged"))
32 Если (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt)
34   Вызывает Test->AddError(TEXT("Wrong FFieldId in OnPropertyIntChanged"))
36 Операция — ++NumberPropertyIntChanged
```

<a id="sym-696804"></a>

## FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnPropertyFloatChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 39 · function

```
void FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnPropertyFloatChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 39–50

```
41 Если (InObject != SourceObj)
43   Вызывает Test->AddError(TEXT("Wrong SourceObject in OnPropertyFloatChanged"))
45 Если (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat)
47   Вызывает Test->AddError(TEXT("Wrong FFieldId in OnPropertyFloatChanged"))
49 Операция — ++NumberPropertyFloatChanged
```

<a id="sym-696805"></a>

## FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnFunctionIntChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 52 · function

```
void FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnFunctionIntChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 52–63

```
54 Если (InObject != SourceObj)
56   Вызывает Test->AddError(TEXT("Wrong SourceObject in OnFunctionIntChanged"))
58 Если (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt)
60   Вызывает Test->AddError(TEXT("Wrong FFieldId in OnFunctionIntChanged"))
62 Операция — ++NumberFunctionIntChanged
```

<a id="sym-696806"></a>

## FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnFunctionFloatChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 65 · function

```
void FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::OnFunctionFloatChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 65–76

```
67 Если (InObject != SourceObj)
69   Вызывает Test->AddError(TEXT("Wrong SourceObject in OnFunctionFloatChanged"))
71 Если (InFieldId != UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat)
73   Вызывает Test->AddError(TEXT("Wrong FFieldId in OnFunctionFloatChanged"))
75 Операция — ++NumberFunctionFloatChanged
```

<a id="sym-696807"></a>

## FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::ResetValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 78 · function

```
void FMVVMFieldValueChangedTest::RunTest::FCallbackHandler::ResetValues()
```

AST · строки 78–84

```
80 Записывает в NumberPropertyIntChanged значение 0
81 Записывает в NumberPropertyFloatChanged значение 0
82 Записывает в NumberFunctionIntChanged значение 0
83 Записывает в NumberFunctionFloatChanged значение 0
```

<a id="sym-696808"></a>

## FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 103 · function

```
FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0102()
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [&]
104 Перебор — for (FCallbackHandler& Instance : CallbackInstances)
106   Вызывает Instance.ResetValues()
```

<a id="sym-696809"></a>

## FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 111 · function

```
FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0202(int32 InPropertyInt, int32 InPropertyFloat, int32 InFunctionInt, int32 InFunctionFloat)
```

Лямбда AST · строки 111–140

```
110 Захват лямбды — [&]
112 Объявляет — int32 NumberPropertyIntChanged = 0;
113 Объявляет — int32 NumberPropertyFloatChanged = 0;
114 Объявляет — int32 NumberFunctionIntChanged = 0;
115 Объявляет — int32 NumberFunctionFloatChanged = 0;
116 Перебор — for (FCallbackHandler& Instance : CallbackInstances)
118   Обновляет NumberPropertyIntChanged операцией += с Instance.NumberPropertyIntChanged
119   Обновляет NumberPropertyFloatChanged операцией += с Instance.NumberPropertyFloatChanged
120   Обновляет NumberFunctionIntChanged операцией += с Instance.NumberFunctionIntChanged
121   Обновляет NumberFunctionFloatChanged операцией += с Instance.NumberFunctionFloatChanged
124 Если (NumberPropertyIntChanged != InPropertyInt)
126   Вызывает AddError(TEXT("Wrong number of callback called with PropertyInt"))
128 Если (NumberPropertyFloatChanged != InPropertyFloat)
130   Вызывает AddError(TEXT("Wrong number of callback called with PropertyFloat"))
132 Если (NumberFunctionIntChanged != InFunctionInt)
134   Вызывает AddError(TEXT("Wrong number of callback called with FunctionInt"))
136 Если (NumberFunctionFloatChanged != InFunctionFloat)
138   Вызывает AddError(TEXT("Wrong number of callback called with FunctionFloat"))
```

<a id="sym-696810"></a>

## FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 143 · function

```
FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0302(int32 EntryIndex, int32 InPropertyInt, int32 InPropertyFloat, int32 InFunctionInt, int32 InFunctionFloat)
```

Лямбда AST · строки 143–161

```
142 Захват лямбды — [&]
144 Объявляет — FCallbackHandler& Instance = CallbackInstances[EntryIndex];
145 Если (Instance.NumberPropertyIntChanged != InPropertyInt)
147   Вызывает AddError(TEXT("Wrong number of callback called with PropertyInt"))
149 Если (Instance.NumberPropertyFloatChanged != InPropertyFloat)
151   Вызывает AddError(TEXT("Wrong number of callback called with PropertyFloat"))
153 Если (Instance.NumberFunctionIntChanged != InFunctionInt)
155   Вызывает AddError(TEXT("Wrong number of callback called with FunctionInt"))
157 Если (Instance.NumberFunctionFloatChanged != InFunctionFloat)
159   Вызывает AddError(TEXT("Wrong number of callback called with FunctionFloat"))
```

<a id="sym-696811"></a>

## FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 164 · function

```
FMVVMFieldValueChangedTest::RunTest::__anon3b79d02c0402()
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [&]
165 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt)
166 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat)
167 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionInt)
168 Вызывает SourceObj->BroadcastFieldValueChanged(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat)
```

<a id="sym-696812"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnPropertyIntChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 345 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnPropertyIntChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 345–352

```
347 Если (SourceObj && ToRemoveHandle.IsValid())
349   Вызывает SourceObj->RemoveFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyInt, ToRemoveHandle)
351 Операция — ++NumberPropertyIntChanged
```

<a id="sym-696813"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnPropertyFloatChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 353 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnPropertyFloatChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 353–360

```
355 Если (SourceObj && CallbackHandler)
357   Вызывает SourceObj->RemoveAllFieldValueChangedDelegates(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::PropertyFloat, CallbackHandler)
359 Операция — ++NumberPropertyFloatChanged
```

<a id="sym-696814"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnFunctionIntChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 361 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnFunctionIntChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 361–368

```
363 Если (SourceObj && CallbackHandler)
365   Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIteratingOther))
367 Операция — ++NumberFunctionIntChanged
```

<a id="sym-696815"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnFunctionFloatChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 369 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnFunctionFloatChanged(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 369–376

```
371 Если (SourceObj && CallbackHandler)
373   Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIterating))
375 Операция — ++NumberFunctionFloatChanged
```

<a id="sym-696816"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnWasAddedWhileIteratingOther

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 377 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnWasAddedWhileIteratingOther(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 377–385

```
380 Операция — ++NumberWasAddedWhileIteratingOther
381 Если (SourceObj && CallbackHandler)
383   Вызывает SourceObj->AddFieldValueChangedDelegate(UMVVMFieldValueChangedTest::FFieldNotificationClassDescriptor::FunctionFloat, UMVVMFieldValueChangedTest::FFieldValueChangedDelegate::CreateRaw(this, &FRemoveCallbackHandler::OnWasAddedWhileIterating))
```

<a id="sym-696817"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnWasAddedWhileIterating

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 386 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::OnWasAddedWhileIterating(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 386–390

```
389 Операция — ++NumberWasAddedWhileIterating
```

<a id="sym-696818"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 391 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::Reset()
```

AST · строки 391–399

```
393 Записывает в NumberPropertyIntChanged значение 0
394 Записывает в NumberPropertyFloatChanged значение 0
395 Записывает в NumberFunctionIntChanged значение 0
396 Записывает в NumberFunctionFloatChanged значение 0
397 Записывает в NumberWasAddedWhileIteratingOther значение 0
398 Записывает в NumberWasAddedWhileIterating значение 0
```

<a id="sym-696819"></a>

## FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::TestExpectedCount

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.cpp, строка 400 · function

```
void FMVVMFieldValueChangedTest::RunTest::FRemoveCallbackHandler::TestExpectedCount(FMVVMFieldValueChangedTest * TestOwner,int32 InPropertyInt,int32 InPropertyFloat,int32 InFunctionInt,int32 InFunctionFloat,int32 InAddedWhileIteratingOther,int32 InAddedWhileIterating)
```

AST · строки 400–426

```
402 Если (NumberPropertyIntChanged != InPropertyInt)
404   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with PropertyInt while iterating"))
406 Если (NumberPropertyFloatChanged != InPropertyFloat)
408   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with PropertyFloat while iterating"))
410 Если (NumberFunctionIntChanged != InFunctionInt)
412   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with FunctionInt while iterating"))
414 Если (NumberFunctionFloatChanged != InFunctionFloat)
416   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with FunctionFloat while iterating"))
418 Если (NumberWasAddedWhileIteratingOther != InAddedWhileIteratingOther)
420   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with AddedWhileIteratingOther while iterating"))
422 Если (NumberWasAddedWhileIterating != InAddedWhileIterating)
424   Вызывает TestOwner->AddError(TEXT("Wrong number of callback called with AddedWhileIterating while iterating"))
```

<a id="sym-696820"></a>

## UMVVMFieldValueChangedTest::FunctionInt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.h, строка 23 · function

```
int32 UMVVMFieldValueChangedTest::FunctionInt() const
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-696821"></a>

## UMVVMFieldValueChangedTest::FunctionFloat

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Tests/MVVMFieldValueChangedTest.h, строка 29 · function

```
float UMVVMFieldValueChangedTest::FunctionFloat() const
```

AST · строки 29–32

```
31 Возвращает 1.0f
```

<a id="sym-696822"></a>

## UE::MVVM::FBindingEntry::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 14 · function

```
FMVVMBlueprintViewBinding * UE::MVVM::FBindingEntry::GetBinding(UMVVMBlueprintView * View) const
```

Возвращает результат View->GetBinding с аргументами BindingId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает View->GetBinding(BindingId)
```

<a id="sym-696823"></a>

## UE::MVVM::FBindingEntry::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 19 · function

```
const FMVVMBlueprintViewBinding * UE::MVVM::FBindingEntry::GetBinding(const UMVVMBlueprintView * View) const
```

Возвращает результат View->GetBinding с аргументами BindingId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает View->GetBinding(BindingId)
```

<a id="sym-696824"></a>

## UE::MVVM::FBindingEntry::SetGroup

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 24 · function

```
void UE::MVVM::FBindingEntry::SetGroup(FName WidgetName)
```

AST · строки 24–30

```
26 Вызывает check(RowType == ERowType::None)
27 Записывает в RowType значение ERowType::Group
28 Записывает в Name значение WidgetName
29 Записывает в bGroupIsWidget значение true
```

<a id="sym-696825"></a>

## UE::MVVM::FBindingEntry::SetGroup

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 32 · function

```
void UE::MVVM::FBindingEntry::SetGroup(FName ViewModelName,FGuid ViewModelId)
```

AST · строки 32–46

```
34 Если (!ViewModelId.IsValid())
36   Вызывает SetGroup(ViewModelName)
38 Иначе
40   Вызывает check(RowType == ERowType::None)
41   Записывает в RowType значение ERowType::Group
42   Записывает в Name значение ViewModelName
43   Записывает в BindingId значение ViewModelId
44   Записывает в bGroupIsWidget значение false
```

<a id="sym-696826"></a>

## UE::MVVM::FBindingEntry::SetBindingId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 48 · function

```
void UE::MVVM::FBindingEntry::SetBindingId(FGuid Id)
```

AST · строки 48–53

```
50 Вызывает check(RowType == ERowType::None)
51 Записывает в RowType значение ERowType::Binding
52 Записывает в BindingId значение Id
```

<a id="sym-696827"></a>

## UE::MVVM::FBindingEntry::SetBindingParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 55 · function

```
void UE::MVVM::FBindingEntry::SetBindingParameter(FGuid Id,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

AST · строки 55–62

```
57 Вызывает check(RowType == ERowType::None)
58 Записывает в RowType значение ERowType::BindingParameter
59 Записывает в BindingId значение Id
60 Записывает в PinId значение MoveTemp(Parameter)
61 Записывает в PinType значение MoveTemp(ParameterType)
```

<a id="sym-696828"></a>

## UE::MVVM::FBindingEntry::GetEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 64 · function

```
UMVVMBlueprintViewEvent * UE::MVVM::FBindingEntry::GetEvent() const
```

Возвращает результат Event.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Event.Get()
```

<a id="sym-696829"></a>

## UE::MVVM::FBindingEntry::SetEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 69 · function

```
void UE::MVVM::FBindingEntry::SetEvent(UMVVMBlueprintViewEvent * InEvent)
```

AST · строки 69–74

```
71 Вызывает check(RowType == ERowType::None)
72 Записывает в RowType значение ERowType::Event
73 Записывает в Event значение InEvent
```

<a id="sym-696830"></a>

## UE::MVVM::FBindingEntry::SetEventParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 76 · function

```
void UE::MVVM::FBindingEntry::SetEventParameter(UMVVMBlueprintViewEvent * InEvent,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

AST · строки 76–83

```
78 Вызывает check(RowType == ERowType::None)
79 Записывает в RowType значение ERowType::EventParameter
80 Записывает в Event значение InEvent
81 Записывает в PinId значение MoveTemp(Parameter)
82 Записывает в PinType значение MoveTemp(ParameterType)
```

<a id="sym-696831"></a>

## UE::MVVM::FBindingEntry::GetCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 85 · function

```
UMVVMBlueprintViewCondition * UE::MVVM::FBindingEntry::GetCondition() const
```

Возвращает результат Condition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Condition.Get()
```

<a id="sym-696832"></a>

## UE::MVVM::FBindingEntry::SetCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 90 · function

```
void UE::MVVM::FBindingEntry::SetCondition(UMVVMBlueprintViewCondition * InCondition)
```

AST · строки 90–95

```
92 Вызывает check(RowType == ERowType::None)
93 Записывает в RowType значение ERowType::Condition
94 Записывает в Condition значение InCondition
```

<a id="sym-696833"></a>

## UE::MVVM::FBindingEntry::SetConditionParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 97 · function

```
void UE::MVVM::FBindingEntry::SetConditionParameter(UMVVMBlueprintViewCondition * InCondition,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

AST · строки 97–104

```
99 Вызывает check(RowType == ERowType::None)
100 Записывает в RowType значение ERowType::ConditionParameter
101 Записывает в Condition значение InCondition
102 Записывает в PinId значение MoveTemp(Parameter)
103 Записывает в PinType значение MoveTemp(ParameterType)
```

<a id="sym-696834"></a>

## UE::MVVM::FBindingEntry::AddChild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 107 · function

```
void UE::MVVM::FBindingEntry::AddChild(TSharedPtr<FBindingEntry> Child)
```

Передаёт управление AllChildren.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает AllChildren.Add(Child)
```

<a id="sym-696835"></a>

## UE::MVVM::FBindingEntry::AddFilteredChild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 112 · function

```
void UE::MVVM::FBindingEntry::AddFilteredChild(TSharedPtr<FBindingEntry> Child)
```

AST · строки 112–116

```
114 Вызывает FilteredChildren.Add(Child)
115 Записывает в bUseFilteredChildren значение true
```

<a id="sym-696836"></a>

## UE::MVVM::FBindingEntry::ResetChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 118 · function

```
void UE::MVVM::FBindingEntry::ResetChildren()
```

AST · строки 118–123

```
120 Вызывает AllChildren.Reset()
121 Вызывает FilteredChildren.Reset()
122 Записывает в bUseFilteredChildren значение false
```

<a id="sym-696837"></a>

## UE::MVVM::FBindingEntry::ResetFilteredChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 125 · function

```
void UE::MVVM::FBindingEntry::ResetFilteredChildren()
```

AST · строки 125–129

```
127 Вызывает FilteredChildren.Reset()
128 Записывает в bUseFilteredChildren значение false
```

<a id="sym-696838"></a>

## UE::MVVM::FBindingEntry::SetUseFilteredChildList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 131 · function

```
void UE::MVVM::FBindingEntry::SetUseFilteredChildList()
```

Выполняет присваивание bUseFilteredChildren из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в bUseFilteredChildren значение true
```

<a id="sym-696839"></a>

## UE::MVVM::FBindingEntry::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 136 · function

```
bool UE::MVVM::FBindingEntry::operator ==(const FBindingEntry & Other) const
```

AST · строки 136–145

```
138 Возвращает RowType == Other.RowType && Name == Other.Name && BindingId == Other.BindingId && PinId == Other.PinId && PinType == Other.PinType && Event == Other.Event && Condition == Other.Condition
```

<a id="sym-696840"></a>

## UE::MVVM::FBindingEntry::GetSearchNameString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.cpp, строка 147 · function

```
FString UE::MVVM::FBindingEntry::GetSearchNameString(UMVVMBlueprintView * View,UWidgetBlueprint * WidgetBP)
```

AST · строки 147–188

```
149 Объявляет — FString RowToString;
150 Объявляет — FString FunctionKeywords;
152 Выбор ветви — switch (RowType)
154   Ветка UE::MVVM::FBindingEntry::ERowType::Group
155     Записывает в RowToString значение Name.ToString()
156     Выходит из ближайшего цикла или switch — break;
157   Ветка UE::MVVM::FBindingEntry::ERowType::BindingParameter
158   Ветка UE::MVVM::FBindingEntry::ERowType::EventParameter
159   Ветка UE::MVVM::FBindingEntry::ERowType::ConditionParameter
160     Записывает в RowToString значение PinId.ToString()
161     Выходит из ближайшего цикла или switch — break;
162   Ветка UE::MVVM::FBindingEntry::ERowType::Binding
164     Объявляет — FMVVMBlueprintViewBinding* BindingInRow = GetBinding(View);
165     Вызывает check(BindingInRow)
166     Вызывает RowToString.Append(BindingInRow->GetSearchableString(WidgetBP))
168     Выходит из ближайшего цикла или switch — break;
169   Ветка UE::MVVM::FBindingEntry::ERowType::Event
170     Если (UMVVMBlueprintViewEvent* EventInRow = GetEvent())
172       Вызывает RowToString.Append(EventInRow->GetSearchableString())
174     Выходит из ближайшего цикла или switch — break;
175   Ветка UE::MVVM::FBindingEntry::ERowType::Condition
176     Если (UMVVMBlueprintViewCondition* ConditionInRow = GetCondition())
178       Вызывает RowToString.Append(ConditionInRow->GetSearchableString())
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
182     Выходит из ближайшего цикла или switch — break;
185 Вызывает RowToString.ReplaceInline(TEXT(" "), TEXT(""))
187 Возвращает RowToString
```

<a id="sym-696841"></a>

## UE::MVVM::FBindingEntry::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 37 · prototype

```
FMVVMBlueprintViewBinding * UE::MVVM::FBindingEntry::GetBinding(UMVVMBlueprintView * View) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696822)

<a id="sym-696842"></a>

## UE::MVVM::FBindingEntry::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 39 · prototype

```
const FMVVMBlueprintViewBinding * UE::MVVM::FBindingEntry::GetBinding(const UMVVMBlueprintView * View) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696823)

<a id="sym-696843"></a>

## UE::MVVM::FBindingEntry::GetRowType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 41 · function

```
ERowType UE::MVVM::FBindingEntry::GetRowType() const
```

AST · строки 41–44

```
43 Возвращает RowType
```

<a id="sym-696844"></a>

## UE::MVVM::FBindingEntry::GetGroupName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 47 · function

```
FName UE::MVVM::FBindingEntry::GetGroupName() const
```

AST · строки 47–50

```
49 Возвращает Name
```

<a id="sym-696845"></a>

## UE::MVVM::FBindingEntry::GetGroupAsViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 52 · function

```
FGuid UE::MVVM::FBindingEntry::GetGroupAsViewModel() const
```

AST · строки 52–55

```
54 Возвращает BindingId
```

<a id="sym-696846"></a>

## UE::MVVM::FBindingEntry::IsGroupWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 57 · function

```
bool UE::MVVM::FBindingEntry::IsGroupWidget() const
```

AST · строки 57–60

```
59 Возвращает bGroupIsWidget
```

<a id="sym-696847"></a>

## UE::MVVM::FBindingEntry::SetGroup

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 62 · prototype

```
void UE::MVVM::FBindingEntry::SetGroup(FName WidgetName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696824)

<a id="sym-696848"></a>

## UE::MVVM::FBindingEntry::SetGroup

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 63 · prototype

```
void UE::MVVM::FBindingEntry::SetGroup(FName ViewModelName,FGuid ViewModelId)
```

[Разбор связанной реализации](symbols-0697.md#sym-696825)

<a id="sym-696849"></a>

## UE::MVVM::FBindingEntry::GetBindingId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 66 · function

```
FGuid UE::MVVM::FBindingEntry::GetBindingId() const
```

AST · строки 66–69

```
68 Возвращает BindingId
```

<a id="sym-696850"></a>

## UE::MVVM::FBindingEntry::SetBindingId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 71 · prototype

```
void UE::MVVM::FBindingEntry::SetBindingId(FGuid Id)
```

[Разбор связанной реализации](symbols-0697.md#sym-696826)

<a id="sym-696851"></a>

## UE::MVVM::FBindingEntry::SetHasPathToVerseVariable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 73 · function

```
void UE::MVVM::FBindingEntry::SetHasPathToVerseVariable(bool bInHasPathToVerseVariable)
```

Выполняет присваивание bHasPathToVerseVariable из bInHasPathToVerseVariable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в bHasPathToVerseVariable значение bInHasPathToVerseVariable
```

<a id="sym-696852"></a>

## UE::MVVM::FBindingEntry::SetHasPathToViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 74 · function

```
void UE::MVVM::FBindingEntry::SetHasPathToViewModel(bool bInHasPathToViewModel)
```

Выполняет присваивание bHasPathToViewModel из bInHasPathToViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в bHasPathToViewModel значение bInHasPathToViewModel
```

<a id="sym-696853"></a>

## UE::MVVM::FBindingEntry::GetHasPathToVerseVariable

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 75 · function

```
bool UE::MVVM::FBindingEntry::GetHasPathToVerseVariable() const
```

AST · строки 75–75

```
75 Возвращает bHasPathToVerseVariable
```

<a id="sym-696854"></a>

## UE::MVVM::FBindingEntry::GetHasPathToViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 76 · function

```
bool UE::MVVM::FBindingEntry::GetHasPathToViewModel() const
```

AST · строки 76–76

```
76 Возвращает bHasPathToViewModel
```

<a id="sym-696855"></a>

## UE::MVVM::FBindingEntry::GetBindingParameterId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 79 · function

```
const FMVVMBlueprintPinId & UE::MVVM::FBindingEntry::GetBindingParameterId() const
```

Границы Ctags · строки 79–82

```
81 Возвращает PinId
```

<a id="sym-696856"></a>

## UE::MVVM::FBindingEntry::GetBindingParameterType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 84 · function

```
const FEdGraphPinType & UE::MVVM::FBindingEntry::GetBindingParameterType() const
```

Границы Ctags · строки 84–87

```
86 Возвращает PinType
```

<a id="sym-696857"></a>

## UE::MVVM::FBindingEntry::SetBindingParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 89 · prototype

```
void UE::MVVM::FBindingEntry::SetBindingParameter(FGuid Id,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

[Разбор связанной реализации](symbols-0697.md#sym-696827)

<a id="sym-696858"></a>

## UE::MVVM::FBindingEntry::GetEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 92 · prototype

```
UMVVMBlueprintViewEvent * UE::MVVM::FBindingEntry::GetEvent() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696828)

Комментарий исходника

```
~ event
```

<a id="sym-696859"></a>

## UE::MVVM::FBindingEntry::SetEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 94 · prototype

```
void UE::MVVM::FBindingEntry::SetEvent(UMVVMBlueprintViewEvent * InEvent)
```

[Разбор связанной реализации](symbols-0697.md#sym-696829)

<a id="sym-696860"></a>

## UE::MVVM::FBindingEntry::GetEventParameterId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 97 · function

```
const FMVVMBlueprintPinId & UE::MVVM::FBindingEntry::GetEventParameterId() const
```

Границы Ctags · строки 97–100

```
99 Возвращает PinId
```

<a id="sym-696861"></a>

## UE::MVVM::FBindingEntry::GetEventParameterType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 102 · function

```
const FEdGraphPinType & UE::MVVM::FBindingEntry::GetEventParameterType() const
```

Границы Ctags · строки 102–105

```
104 Возвращает PinType
```

<a id="sym-696862"></a>

## UE::MVVM::FBindingEntry::SetEventParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 107 · prototype

```
void UE::MVVM::FBindingEntry::SetEventParameter(UMVVMBlueprintViewEvent * Event,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

[Разбор связанной реализации](symbols-0697.md#sym-696830)

<a id="sym-696863"></a>

## UE::MVVM::FBindingEntry::GetCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 110 · prototype

```
UMVVMBlueprintViewCondition * UE::MVVM::FBindingEntry::GetCondition() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696831)

Комментарий исходника

```
~ condition
```

<a id="sym-696864"></a>

## UE::MVVM::FBindingEntry::SetCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 112 · prototype

```
void UE::MVVM::FBindingEntry::SetCondition(UMVVMBlueprintViewCondition * InCondition)
```

[Разбор связанной реализации](symbols-0697.md#sym-696832)

<a id="sym-696865"></a>

## UE::MVVM::FBindingEntry::GetConditionParameterId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 115 · function

```
const FMVVMBlueprintPinId & UE::MVVM::FBindingEntry::GetConditionParameterId() const
```

Границы Ctags · строки 115–118

```
117 Возвращает PinId
```

<a id="sym-696866"></a>

## UE::MVVM::FBindingEntry::GetConditionParameterType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 120 · function

```
const FEdGraphPinType & UE::MVVM::FBindingEntry::GetConditionParameterType() const
```

Границы Ctags · строки 120–123

```
122 Возвращает PinType
```

<a id="sym-696867"></a>

## UE::MVVM::FBindingEntry::SetConditionParameter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 125 · prototype

```
void UE::MVVM::FBindingEntry::SetConditionParameter(UMVVMBlueprintViewCondition * Condition,FMVVMBlueprintPinId Parameter,FEdGraphPinType ParameterType)
```

[Разбор связанной реализации](symbols-0697.md#sym-696833)

<a id="sym-696868"></a>

## UE::MVVM::FBindingEntry::GetAllChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 129 · function

```
TConstArrayView<TSharedPtr<FBindingEntry>> UE::MVVM::FBindingEntry::GetAllChildren() const
```

AST · строки 129–132

```
131 Возвращает AllChildren
```

<a id="sym-696869"></a>

## UE::MVVM::FBindingEntry::GetFilteredChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 134 · function

```
TConstArrayView<TSharedPtr<FBindingEntry>> UE::MVVM::FBindingEntry::GetFilteredChildren() const
```

Выбирает возвращаемое выражение по условию bUseFilteredChildren. При истинном условии вычисляется FilteredChildren, при ложном — AllChildren.

AST · строки 134–137

```
136 Возвращает bUseFilteredChildren ? FilteredChildren : AllChildren
```

<a id="sym-696870"></a>

## UE::MVVM::FBindingEntry::AddChild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 139 · prototype

```
void UE::MVVM::FBindingEntry::AddChild(TSharedPtr<FBindingEntry> Child)
```

[Разбор связанной реализации](symbols-0697.md#sym-696834)

<a id="sym-696871"></a>

## UE::MVVM::FBindingEntry::AddFilteredChild

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 141 · prototype

```
void UE::MVVM::FBindingEntry::AddFilteredChild(TSharedPtr<FBindingEntry> Child)
```

[Разбор связанной реализации](symbols-0697.md#sym-696835)

<a id="sym-696872"></a>

## UE::MVVM::FBindingEntry::ResetChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 143 · prototype

```
void UE::MVVM::FBindingEntry::ResetChildren()
```

[Разбор связанной реализации](symbols-0697.md#sym-696836)

<a id="sym-696873"></a>

## UE::MVVM::FBindingEntry::ResetFilteredChildren

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 144 · prototype

```
void UE::MVVM::FBindingEntry::ResetFilteredChildren()
```

[Разбор связанной реализации](symbols-0697.md#sym-696837)

<a id="sym-696874"></a>

## UE::MVVM::FBindingEntry::SetUseFilteredChildList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 146 · prototype

```
void UE::MVVM::FBindingEntry::SetUseFilteredChildList()
```

[Разбор связанной реализации](symbols-0697.md#sym-696838)

<a id="sym-696875"></a>

## UE::MVVM::FBindingEntry::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 148 · prototype

```
bool UE::MVVM::FBindingEntry::operator ==(const FBindingEntry & Other) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696839)

<a id="sym-696876"></a>

## UE::MVVM::FBindingEntry::GetSearchNameString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingEntry.h, строка 150 · prototype

```
FString UE::MVVM::FBindingEntry::GetSearchNameString(UMVVMBlueprintView * View,UWidgetBlueprint * WidgetBP)
```

[Разбор связанной реализации](symbols-0697.md#sym-696840)

<a id="sym-696877"></a>

## UE::MVVM::FBindingSource::GetClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 20 · function

```
const UClass * UE::MVVM::FBindingSource::GetClass() const
```

Возвращает результат Class.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Class.Get()
```

<a id="sym-696878"></a>

## UE::MVVM::FBindingSource::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 25 · function

```
FText UE::MVVM::FBindingSource::GetDisplayName() const
```

AST · строки 25–28

```
27 Возвращает DisplayName
```

<a id="sym-696879"></a>

## UE::MVVM::FBindingSource::ToBindingName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 30 · function

```
FMVVMBindingName UE::MVVM::FBindingSource::ToBindingName(const UWidgetBlueprint * WidgetBlueprint) const
```

AST · строки 30–51

```
32 Выбор ветви — switch (Source)
34   Ветка EMVVMBlueprintFieldPathSource::SelfContext
35     Возвращает FMVVMBindingName(WidgetBlueprint->GetFName())
37   Ветка EMVVMBlueprintFieldPathSource::ViewModel
38     Если (UMVVMBlueprintView* View = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()->GetView(WidgetBlueprint))
40       Если (const FMVVMBlueprintViewModelContext* ViewModel = View->FindViewModel(ViewModelId))
42         Возвращает FMVVMBindingName(ViewModel->GetViewModelName())
45     Возвращает FMVVMBindingName()
47   Ветка EMVVMBlueprintFieldPathSource::Widget
48     Возвращает FMVVMBindingName(WidgetName)
50 Возвращает FMVVMBindingName()
```

<a id="sym-696880"></a>

## UE::MVVM::FBindingSource::SetSourceTo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 53 · function

```
void UE::MVVM::FBindingSource::SetSourceTo(FMVVMBlueprintPropertyPath & PropertyPath) const
```

AST · строки 53–69

```
55 Выбор ветви — switch(Source)
57   Ветка EMVVMBlueprintFieldPathSource::SelfContext
58     Вызывает PropertyPath.SetSelfContext()
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EMVVMBlueprintFieldPathSource::ViewModel
61     Вызывает PropertyPath.SetViewModelId(ViewModelId)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка EMVVMBlueprintFieldPathSource::Widget
64     Вызывает PropertyPath.SetWidgetName(WidgetName)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка default
67     Вызывает PropertyPath.ResetSource()
```

<a id="sym-696881"></a>

## UE::MVVM::FBindingSource::CreateForBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 71 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForBlueprint(const UWidgetBlueprint * WidgetBlueprint)
```

AST · строки 71–80

```
73 Объявляет — FBindingSource Source;
75 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::SelfContext
76 Записывает в Source.DisplayName значение FText::FromString(WidgetBlueprint->GetName())
77 Записывает в Source.Class значение WidgetBlueprint->SkeletonGeneratedClass ? WidgetBlueprint->SkeletonGeneratedClass : WidgetBlueprint->GeneratedClass
79 Возвращает Source
```

<a id="sym-696882"></a>

## UE::MVVM::FBindingSource::CreateForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 82 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidget(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget)
```

AST · строки 82–97

```
84 Если (Widget->GetFName() == WidgetBlueprint->GetFName())
86   Возвращает CreateForBlueprint(WidgetBlueprint)
89 Объявляет — FBindingSource Source;
91 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::Widget
92 Записывает в Source.WidgetName значение Widget->GetFName()
93 Записывает в Source.DisplayName значение Widget->GetLabelText()
94 Записывает в Source.Class значение Widget->GetClass()
96 Возвращает Source
```

<a id="sym-696883"></a>

## UE::MVVM::FBindingSource::CreateForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 99 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidget(const UWidgetBlueprint * WidgetBlueprint,FName WidgetName)
```

AST · строки 99–117

```
101 Если (WidgetName == WidgetBlueprint->GetFName())
103   Возвращает CreateForBlueprint(WidgetBlueprint)
106 Объявляет — FBindingSource Source;
108 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::Widget
109 Записывает в Source.WidgetName значение WidgetName
110 Если (UWidget* Widget = WidgetBlueprint->WidgetTree->FindWidget(Source.WidgetName))
112   Записывает в Source.DisplayName значение Widget->GetLabelText()
113   Записывает в Source.Class значение Widget->GetClass()
116 Возвращает Source
```

<a id="sym-696884"></a>

## UE::MVVM::FBindingSource::CreateForWidgetComponent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 119 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidgetComponent(const UWidgetBlueprint * WidgetBlueprint,FName WidgetName,UUIComponent * Component)
```

AST · строки 119–131

```
121 Объявляет — FBindingSource Source;
123 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::Widget
124 Записывает в Source.WidgetName значение WidgetName
125 Если (UWidget* Widget = WidgetBlueprint->WidgetTree->FindWidget(Source.WidgetName))
127   Записывает в Source.DisplayName значение Widget->GetLabelText()
128   Записывает в Source.Class значение Component->GetClass()
130 Возвращает Source
```

<a id="sym-696885"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 133 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,FGuid ViewModelId)
```

AST · строки 133–151

```
135 Объявляет — FBindingSource Source;
137 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::ViewModel
138 Записывает в Source.ViewModelId значение ViewModelId
140 Объявляет — UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
141 Если (UMVVMBlueprintView* View = Subsystem->GetView(WidgetBlueprint))
143   Если (const FMVVMBlueprintViewModelContext* ViewModel = View->FindViewModel(Source.ViewModelId))
145     Записывает в Source.DisplayName значение ViewModel->GetDisplayName()
146     Записывает в Source.Class значение ViewModel->GetViewModelClass()
150 Возвращает Source
```

<a id="sym-696886"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 153 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,FName ViewModelName)
```

AST · строки 153–170

```
155 Объявляет — FBindingSource Source;
157 Объявляет — UMVVMEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>();
158 Если (UMVVMBlueprintView* View = Subsystem->GetView(WidgetBlueprint))
160   Если (const FMVVMBlueprintViewModelContext* ViewModel = View->FindViewModel(ViewModelName))
162     Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::ViewModel
163     Записывает в Source.ViewModelId значение ViewModel->GetViewModelId()
164     Записывает в Source.DisplayName значение ViewModel->GetDisplayName()
165     Записывает в Source.Class значение ViewModel->GetViewModelClass()
169 Возвращает Source
```

<a id="sym-696887"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 172 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewModelContext & ViewModelContext)
```

AST · строки 172–182

```
174 Объявляет — FBindingSource Source;
176 Записывает в Source.Source значение EMVVMBlueprintFieldPathSource::ViewModel
177 Записывает в Source.ViewModelId значение ViewModelContext.GetViewModelId()
178 Записывает в Source.DisplayName значение ViewModelContext.GetDisplayName()
179 Записывает в Source.Class значение ViewModelContext.GetViewModelClass()
181 Возвращает Source
```

<a id="sym-696888"></a>

## UE::MVVM::FBindingSource::CreateEmptySource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 184 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateEmptySource(UClass * ViewModel)
```

AST · строки 184–192

```
186 Объявляет — FBindingSource Source;
188 Записывает в Source.DisplayName значение ViewModel->GetDisplayNameText()
189 Записывает в Source.Class значение ViewModel
191 Возвращает Source
```

<a id="sym-696889"></a>

## UE::MVVM::FBindingSource::Matches

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 194 · function

```
bool UE::MVVM::FBindingSource::Matches(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath) const
```

AST · строки 194–210

```
196 Если (Source == PropertyPath.GetSource(WidgetBlueprint))
198   Выбор ветви — switch (Source)
200     Ветка EMVVMBlueprintFieldPathSource::ViewModel
201       Возвращает PropertyPath.GetViewModelId() == ViewModelId
202     Ветка EMVVMBlueprintFieldPathSource::Widget
203       Возвращает PropertyPath.GetWidgetName() == WidgetName
204     Ветка EMVVMBlueprintFieldPathSource::SelfContext
205     Ветка default
206       Возвращает true
209 Возвращает false
```

<a id="sym-696890"></a>

## UE::MVVM::FBindingSource::CreateFromPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.cpp, строка 212 · function

```
FBindingSource UE::MVVM::FBindingSource::CreateFromPropertyPath(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 212–224

```
214 Выбор ветви — switch (Path.GetSource(WidgetBlueprint))
216   Ветка EMVVMBlueprintFieldPathSource::SelfContext
217     Возвращает FBindingSource::CreateForBlueprint(WidgetBlueprint)
218   Ветка EMVVMBlueprintFieldPathSource::ViewModel
219     Возвращает FBindingSource::CreateForViewModel(WidgetBlueprint, Path.GetViewModelId())
220   Ветка EMVVMBlueprintFieldPathSource::Widget
221     Возвращает FBindingSource::CreateForWidget(WidgetBlueprint, Path.GetWidgetName())
223 Возвращает FBindingSource()
```

<a id="sym-696891"></a>

## UE::MVVM::FBindingSource::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 29 · function

```
bool UE::MVVM::FBindingSource::operator ==(const FBindingSource & Other) const
```

AST · строки 29–32

```
31 Возвращает Source == Other.Source && ViewModelId == Other.ViewModelId && WidgetName == Other.WidgetName && Class == Other.Class
```

<a id="sym-696892"></a>

## UE::MVVM::FBindingSource::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 34 · function

```
bool UE::MVVM::FBindingSource::operator !=(const FBindingSource & Other) const
```

AST · строки 34–37

```
36 Возвращает !(operator==(Other))
```

<a id="sym-696893"></a>

## UE::MVVM::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 39 · function

```
int32 UE::MVVM::GetTypeHash(const FBindingSource & InSource)
```

AST · строки 39–45

```
41 Объявляет — uint32 Hash = HashCombine(GetTypeHash(InSource.ViewModelId), GetTypeHash(InSource.WidgetName));
42 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InSource.Class))
43 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InSource.Source))
44 Возвращает Hash
```

<a id="sym-696894"></a>

## UE::MVVM::FBindingSource::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 47 · function

```
bool UE::MVVM::FBindingSource::IsValid() const
```

AST · строки 47–50

```
49 Возвращает Class != nullptr && Source != EMVVMBlueprintFieldPathSource::None
```

<a id="sym-696895"></a>

## UE::MVVM::FBindingSource::GetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 52 · function

```
EMVVMBlueprintFieldPathSource UE::MVVM::FBindingSource::GetSource() const
```

AST · строки 52–55

```
54 Возвращает Source
```

<a id="sym-696896"></a>

## UE::MVVM::FBindingSource::GetClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 57 · prototype

```
const UClass * UE::MVVM::FBindingSource::GetClass() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696877)

<a id="sym-696897"></a>

## UE::MVVM::FBindingSource::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 58 · prototype

```
FText UE::MVVM::FBindingSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696878)

<a id="sym-696898"></a>

## UE::MVVM::FBindingSource::GetWidgetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 60 · function

```
FName UE::MVVM::FBindingSource::GetWidgetName() const
```

AST · строки 60–63

```
62 Возвращает WidgetName
```

<a id="sym-696899"></a>

## UE::MVVM::FBindingSource::GetViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 65 · function

```
FGuid UE::MVVM::FBindingSource::GetViewModelId() const
```

AST · строки 65–68

```
67 Возвращает ViewModelId
```

<a id="sym-696900"></a>

## UE::MVVM::FBindingSource::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 70 · function

```
void UE::MVVM::FBindingSource::Reset()
```

AST · строки 70–77

```
72 Записывает в ViewModelId значение FGuid()
73 Записывает в WidgetName значение FName()
74 Записывает в Class значение nullptr
75 Записывает в DisplayName значение FText::GetEmpty()
76 Записывает в Source значение EMVVMBlueprintFieldPathSource::None
```

<a id="sym-696901"></a>

## UE::MVVM::FBindingSource::ToBindingName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 79 · prototype

```
FMVVMBindingName UE::MVVM::FBindingSource::ToBindingName(const UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696879)

<a id="sym-696902"></a>

## UE::MVVM::FBindingSource::SetSourceTo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 80 · prototype

```
void UE::MVVM::FBindingSource::SetSourceTo(FMVVMBlueprintPropertyPath & PropertyPath) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696880)

<a id="sym-696903"></a>

## UE::MVVM::FBindingSource::Matches

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 82 · prototype

```
bool UE::MVVM::FBindingSource::Matches(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath) const
```

[Разбор связанной реализации](symbols-0697.md#sym-696889)

<a id="sym-696904"></a>

## UE::MVVM::FBindingSource::CreateForBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 84 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForBlueprint(const UWidgetBlueprint * WidgetBlueprint)
```

[Разбор связанной реализации](symbols-0697.md#sym-696881)

<a id="sym-696905"></a>

## UE::MVVM::FBindingSource::CreateForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 85 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidget(const UWidgetBlueprint * WidgetBlueprint,const UWidget * Widget)
```

[Разбор связанной реализации](symbols-0697.md#sym-696882)

<a id="sym-696906"></a>

## UE::MVVM::FBindingSource::CreateForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 86 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidget(const UWidgetBlueprint * WidgetBlueprint,FName WidgetName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696883)

<a id="sym-696907"></a>

## UE::MVVM::FBindingSource::CreateForWidgetComponent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 87 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForWidgetComponent(const UWidgetBlueprint * WidgetBlueprint,FName WidgetName,UUIComponent * Component)
```

[Разбор связанной реализации](symbols-0697.md#sym-696884)

<a id="sym-696908"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 88 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,FGuid ViewModelId)
```

[Разбор связанной реализации](symbols-0697.md#sym-696885)

<a id="sym-696909"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 89 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,FName ViewModelName)
```

[Разбор связанной реализации](symbols-0697.md#sym-696886)

<a id="sym-696910"></a>

## UE::MVVM::FBindingSource::CreateForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 90 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateForViewModel(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintViewModelContext & ViewModelContext)
```

[Разбор связанной реализации](symbols-0697.md#sym-696887)

<a id="sym-696911"></a>

## UE::MVVM::FBindingSource::CreateEmptySource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 91 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateEmptySource(UClass * ViewModel)
```

[Разбор связанной реализации](symbols-0697.md#sym-696888)

<a id="sym-696912"></a>

## UE::MVVM::FBindingSource::CreateFromPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 92 · prototype

```
FBindingSource UE::MVVM::FBindingSource::CreateFromPropertyPath(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0697.md#sym-696890)

<a id="sym-696913"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 116 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<UE::MVVM::FBindingSource> &,TSet<UE::MVVM::FBindingSource> &,TMap<const U *,UE::MVVM::FBindingSource> &)
```

AST · строки 116–121

```
120 Пустое тело функции.
```

<a id="sym-696914"></a>

## TListTypeTraits::IsPtrValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 123 · function

```
bool TListTypeTraits::IsPtrValid(const UE::MVVM::FBindingSource & InPtr)
```

Возвращает результат InPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает InPtr.IsValid()
```

<a id="sym-696915"></a>

## TListTypeTraits::ResetPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 128 · function

```
void TListTypeTraits::ResetPtr(UE::MVVM::FBindingSource & InPtr)
```

Передаёт управление InPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает InPtr.Reset()
```

<a id="sym-696916"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 133 · function

```
UE::MVVM::FBindingSource TListTypeTraits::MakeNullPtr()
```

Возвращает результат UE::MVVM::FBindingSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает UE::MVVM::FBindingSource()
```

<a id="sym-696917"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 138 · function

```
UE::MVVM::FBindingSource TListTypeTraits::NullableItemTypeConvertToItemType(const UE::MVVM::FBindingSource & InPtr)
```

AST · строки 138–141

```
140 Возвращает InPtr
```

<a id="sym-696918"></a>

## TListTypeTraits::DebugDump

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMBindingSource.h, строка 143 · function

```
FString TListTypeTraits::DebugDump(UE::MVVM::FBindingSource InPtr)
```

AST · строки 143–146

```
145 Возвращает InPtr.GetDisplayName().ToString()
```

<a id="sym-696919"></a>

## UE::MVVM::FConversionFunctionValue::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 9 · function

```
FString UE::MVVM::FConversionFunctionValue::GetName() const
```

AST · строки 9–12

```
11 Возвращает ConversionFunction ? ConversionFunction->GetName() : ConversionNode ? ConversionNode->GetName() : FString()
```

<a id="sym-696920"></a>

## UE::MVVM::FConversionFunctionValue::GetFName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 14 · function

```
FName UE::MVVM::FConversionFunctionValue::GetFName() const
```

AST · строки 14–17

```
16 Возвращает ConversionFunction ? ConversionFunction->GetFName() : ConversionNode ? ConversionNode->GetFName() : FName()
```

<a id="sym-696921"></a>

## UE::MVVM::FConversionFunctionValue::GetFullGroupName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 19 · function

```
FString UE::MVVM::FConversionFunctionValue::GetFullGroupName(bool bStartWithOuter) const
```

AST · строки 19–22

```
21 Возвращает ConversionFunction ? ConversionFunction->GetFullGroupName(bStartWithOuter) : ConversionNode ? ConversionNode->GetFullGroupName(bStartWithOuter) : FString()
```

<a id="sym-696922"></a>

## UE::MVVM::FConversionFunctionValue::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 24 · function

```
FText UE::MVVM::FConversionFunctionValue::GetDisplayName() const
```

AST · строки 24–27

```
26 Возвращает ConversionFunction ? ConversionFunction->GetDisplayNameText() : ConversionNode ? ConversionNode.GetDefaultObject()->GetNodeTitle(ENodeTitleType::MenuTitle) : FText()
```

<a id="sym-696923"></a>

## UE::MVVM::FConversionFunctionValue::GetTooltip

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 29 · function

```
FText UE::MVVM::FConversionFunctionValue::GetTooltip() const
```

AST · строки 29–32

```
31 Возвращает ConversionFunction ? ConversionFunction->GetToolTipText() : ConversionNode ? ConversionNode->GetToolTipText() : FText()
```

<a id="sym-696924"></a>

## UE::MVVM::FConversionFunctionValue::GetCategory

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 34 · function

```
FText UE::MVVM::FConversionFunctionValue::GetCategory() const
```

AST · строки 34–38

```
36 Объявляет — static const FName NAME_Category = "Category";
37 Возвращает ConversionFunction ? ConversionFunction->GetMetaDataText(NAME_Category) : ConversionNode ? ConversionNode->GetMetaDataText(NAME_Category) : FText()
```

<a id="sym-696925"></a>

## UE::MVVM::Private::AddResult

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 43 · function

```
void UE::MVVM::Private::AddResult(TArray<FString> & Result,T * Value)
```

AST · строки 43–57

```
45 Вызывает Result.Add(Value->GetName())
46 Объявляет — const FString& DisplayName = Value->GetMetaData(FBlueprintMetadata::MD_DisplayName);
47 Если (DisplayName.Len() > 0)
49   Вызывает Result.Add(DisplayName)
52 Объявляет — FString MetadataKeywords = Value->GetMetaDataText(FBlueprintMetadata::MD_FunctionKeywords, TEXT("UObjectKeywords"), Value->GetFullGroupName(false)).ToString();
53 Если (MetadataKeywords.Len() > 0)
55   Вызывает Result.Add(MoveTemp(MetadataKeywords))
```

<a id="sym-696926"></a>

## UE::MVVM::FConversionFunctionValue::GetSearchKeywords

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMConversionFunctionValue.cpp, строка 60 · function

```
TArray<FString> UE::MVVM::FConversionFunctionValue::GetSearchKeywords() const
```

AST · строки 60–72

```
62 Объявляет — TArray<FString> Result;
63 Если (ConversionFunction)
65   Вызывает Private::AddResult(Result, ConversionFunction)
67 Иначе
67   Если (ConversionNode.Get())
69     Вызывает Private::AddResult(Result, ConversionNode.Get())
71 Возвращает Result
```

<a id="sym-696927"></a>

## FMVVMLinkedPinValue::FMVVMLinkedPinValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 7 · function

```
FMVVMLinkedPinValue::FMVVMLinkedPinValue(FMVVMBlueprintPropertyPath InPath)
```

AST · строки 7–9

```
8 Инициализирует — : PropertyPath(MoveTemp(InPath))
9 Пустое тело функции.
```

<a id="sym-696928"></a>

## FMVVMLinkedPinValue::FMVVMLinkedPinValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 11 · function

```
FMVVMLinkedPinValue::FMVVMLinkedPinValue(const UBlueprint * InBlueprint,FMVVMBlueprintFunctionReference InConversion)
```

AST · строки 11–21

```
13 Если (InConversion.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
15   Записывает в ConversionFunction значение InConversion.GetFunction(InBlueprint)
17 Иначе
17   Если (InConversion.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
19     Записывает в ConversionNode значение InConversion.GetNode()
```

<a id="sym-696929"></a>

## FMVVMLinkedPinValue::FMVVMLinkedPinValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 23 · function

```
FMVVMLinkedPinValue::FMVVMLinkedPinValue(UE::MVVM::FConversionFunctionValue Function)
```

AST · строки 23–26

```
24 Инициализирует — : ConversionFunction(Function.GetFunction()) , ConversionNode(Function.GetNode())
26 Пустое тело функции.
```

<a id="sym-696930"></a>

## FMVVMLinkedPinValue::FMVVMLinkedPinValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 28 · function

```
FMVVMLinkedPinValue::FMVVMLinkedPinValue(const UFunction * Function)
```

AST · строки 28–30

```
29 Инициализирует — : ConversionFunction(Function)
30 Пустое тело функции.
```

<a id="sym-696931"></a>

## FMVVMLinkedPinValue::FMVVMLinkedPinValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 32 · function

```
FMVVMLinkedPinValue::FMVVMLinkedPinValue(TSubclassOf<UK2Node> Node)
```

AST · строки 32–34

```
33 Инициализирует — : ConversionNode(Node)
34 Пустое тело функции.
```

<a id="sym-696932"></a>

## FMVVMLinkedPinValue::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 36 · function

```
bool FMVVMLinkedPinValue::IsValid() const
```

AST · строки 36–39

```
38 Возвращает ConversionFunction != nullptr || ConversionNode.Get() != nullptr || PropertyPath.IsValid()
```

<a id="sym-696933"></a>

## FMVVMLinkedPinValue::IsPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 41 · function

```
bool FMVVMLinkedPinValue::IsPropertyPath() const
```

Возвращает результат PropertyPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает PropertyPath.IsValid()
```

<a id="sym-696934"></a>

## FMVVMLinkedPinValue::GetPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 46 · function

```
const FMVVMBlueprintPropertyPath & FMVVMLinkedPinValue::GetPropertyPath() const
```

Границы Ctags · строки 46–49

```
48 Возвращает PropertyPath
```

<a id="sym-696935"></a>

## FMVVMLinkedPinValue::IsConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 51 · function

```
bool FMVVMLinkedPinValue::IsConversionFunction() const
```

Результат определяет оператор != для левого операнда ConversionFunction и правого операнда nullptr.

AST · строки 51–54

```
53 Возвращает ConversionFunction != nullptr
```

<a id="sym-696936"></a>

## FMVVMLinkedPinValue::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 56 · function

```
const UFunction * FMVVMLinkedPinValue::GetConversionFunction() const
```

AST · строки 56–59

```
58 Возвращает ConversionFunction
```

<a id="sym-696937"></a>

## FMVVMLinkedPinValue::IsConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 61 · function

```
bool FMVVMLinkedPinValue::IsConversionNode() const
```

AST · строки 61–64

```
63 Возвращает ConversionNode.Get() != nullptr
```

<a id="sym-696938"></a>

## FMVVMLinkedPinValue::GetConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Types/MVVMPinLinkedValue.cpp, строка 66 · function

```
TSubclassOf<UK2Node> FMVVMLinkedPinValue::GetConversionNode() const
```

AST · строки 66–69

```
68 Возвращает ConversionNode
```

<a id="sym-696939"></a>

## UE::MVVM::BindingEntry::SBaseRow::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 18 · function

```
void UE::MVVM::BindingEntry::SBaseRow::Construct(const FArguments & Args,SBindingsList * InBindingsList,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedPtr<FWidgetBlueprintEditor> & InBlueprintEditor,UWidgetBlueprint * InBlueprint,const TSharedPtr<FBindingEntry> & InEntry)
```

AST · строки 18–34

```
20 Записывает в BindingEntry значение InEntry
21 Записывает в WeakBlueprint значение InBlueprint
22 Записывает в WeakBlueprintEditor значение InBlueprintEditor
23 Записывает в BindingsList значение InBindingsList
25 Вызывает STableRow<TSharedPtr<FBindingEntry>>::Construct( STableRow<TSharedPtr<FBindingEntry>>::FArguments() .Padding(2.0f) .Style(FMVVMEditorStyle::Get(), GetTableRowStyle()) [ BuildRowWidget() ], OwnerTableView )
```

<a id="sym-696940"></a>

## UE::MVVM::BindingEntry::SBaseRow::BuildRowWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 36 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::BuildRowWidget()
```

AST · строки 36–39

```
38 Возвращает SNullWidget::NullWidget
```

<a id="sym-696941"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 41 · function

```
UWidgetBlueprint * UE::MVVM::BindingEntry::SBaseRow::GetBlueprint() const
```

Возвращает результат WeakBlueprint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает WeakBlueprint.Get()
```

<a id="sym-696942"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 46 · function

```
UMVVMBlueprintView * UE::MVVM::BindingEntry::SBaseRow::GetBlueprintView() const
```

AST · строки 46–49

```
48 Возвращает GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()->GetView(GetBlueprint())
```

<a id="sym-696943"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetEditorSubsystem

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 51 · function

```
UMVVMEditorSubsystem * UE::MVVM::BindingEntry::SBaseRow::GetEditorSubsystem() const
```

AST · строки 51–54

```
53 Возвращает GEditor->GetEditorSubsystem<UMVVMEditorSubsystem>()
```

<a id="sym-696944"></a>

## UE::MVVM::BindingEntry::SBaseRow::BuildContextMenuButton

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 56 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::BuildContextMenuButton()
```

AST · строки 56–69

```
58 Возвращает SNew(SComboButton) .ContentPadding(FMargin(2.f, 0.0f)) .ComboButtonStyle(&FMVVMEditorStyle::Get().GetWidgetStyle<FComboButtonStyle>("NoStyleComboButton")) .HasDownArrow(false) .OnGetMenuContent(this, &SBaseRow::HandleContextMenu) .ButtonContent() [ SNew(SImage) .Image(FMVVMEditorStyle::Get().GetBrush("Icon.Ellipsis")) .DesiredSizeOverride(FVector2D(6.0, 24.0)) ]
```

<a id="sym-696945"></a>

## UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 71 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu() const
```

AST · строки 71–101

```
73 Объявляет — TSharedPtr<FBindingEntry> Entry = GetEntry();
76 Вызывает BindingsList->SetSelection(MakeArrayView(&Entry, 1))
78 Объявляет — FMenuBuilder MenuBuilder = BindingEntry::FRowHelper::CreateContextMenu(GetBlueprint(), GetBlueprintView(), MakeArrayView(&Entry, 1));
81 Вызывает MenuBuilder.BeginSection("Developer", LOCTEXT("Developer", "Developer"))
83 Если (GetDefault<UMVVMDeveloperProjectSettings>()->bShowDeveloperGenerateGraphSettings)
85   Объявляет — bool bCanShowGraph = BindingEntry::FRowHelper::HasBlueprintGraph(GetBlueprintView(), Entry);
87   Объявляет — FUIAction ShowGraphAction;
88   Записывает в ShowGraphAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SBaseRow::HandleShowBlueprintGraph)
89   Записывает в ShowGraphAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanShowGraph]() { return bCanShowGraph; })
90   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ShowGraph", "Show binding graph") , LOCTEXT("ShowGraphTooltip", "Show the Blueprint graph that represent the binding." " The graph is always generated but may not be visible to the user.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.FindInBlueprints.MenuIcon") , ShowGraphAction)
97 Вызывает MenuBuilder.EndSection()
100 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-696946"></a>

## UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu::__anon6f372e870102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 89 · function

```
UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu::__anon6f372e870102()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [bCanShowGraph]
89 Возвращает bCanShowGraph
```

<a id="sym-696947"></a>

## UE::MVVM::BindingEntry::SBaseRow::HandleShowBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.cpp, строка 103 · function

```
void UE::MVVM::BindingEntry::SBaseRow::HandleShowBlueprintGraph() const
```

AST · строки 103–107

```
105 Объявляет — TSharedPtr<FBindingEntry> Entry = GetEntry();
106 Вызывает BindingEntry::FRowHelper::ShowBlueprintGraph(GetBlueprintEditor().Get(), GetBlueprint(), GetBlueprintView(), MakeArrayView(&Entry, 1))
```

<a id="sym-696948"></a>

## UE::MVVM::BindingEntry::SBaseRow::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 28 · function

```
UE::MVVM::BindingEntry::SBaseRow::SLATE_BEGIN_ARGS(SBaseRow)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-696949"></a>

## UE::MVVM::BindingEntry::SBaseRow::SLATE_END_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 29 · prototype

```
UE::MVVM::BindingEntry::SBaseRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-696950"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 33 · function

```
TSharedPtr<FBindingEntry> UE::MVVM::BindingEntry::SBaseRow::GetEntry() const
```

AST · строки 33–36

```
35 Возвращает BindingEntry
```

<a id="sym-696951"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetBlueprintEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 38 · function

```
TSharedPtr<FWidgetBlueprintEditor> UE::MVVM::BindingEntry::SBaseRow::GetBlueprintEditor() const
```

Возвращает результат WeakBlueprintEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает WeakBlueprintEditor.Pin()
```

<a id="sym-696952"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 43 · prototype

```
UWidgetBlueprint * UE::MVVM::BindingEntry::SBaseRow::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696941)

<a id="sym-696953"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 44 · prototype

```
UMVVMBlueprintView * UE::MVVM::BindingEntry::SBaseRow::GetBlueprintView() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696942)

<a id="sym-696954"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetEditorSubsystem

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 45 · prototype

```
UMVVMEditorSubsystem * UE::MVVM::BindingEntry::SBaseRow::GetEditorSubsystem() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696943)

<a id="sym-696955"></a>

## UE::MVVM::BindingEntry::SBaseRow::BuildRowWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::BuildRowWidget()
```

[Разбор связанной реализации](symbols-0697.md#sym-696940)

<a id="sym-696956"></a>

## UE::MVVM::BindingEntry::SBaseRow::GetTableRowStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 49 · prototype

```
const ANSICHAR * UE::MVVM::BindingEntry::SBaseRow::GetTableRowStyle() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-696957"></a>

## UE::MVVM::BindingEntry::SBaseRow::BuildContextMenuButton

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::BuildContextMenuButton()
```

[Разбор связанной реализации](symbols-0697.md#sym-696944)

<a id="sym-696958"></a>

## UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBaseRow::HandleContextMenu() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696945)

<a id="sym-696959"></a>

## UE::MVVM::BindingEntry::SBaseRow::HandleShowBlueprintGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBaseRow.h, строка 54 · prototype

```
void UE::MVVM::BindingEntry::SBaseRow::HandleShowBlueprintGraph() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696947)

<a id="sym-696960"></a>

## UE::MVVM::BindingEntry::Private::GetBindingModeNames

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 35 · function

```
TArray<FName> * UE::MVVM::BindingEntry::Private::GetBindingModeNames()
```

AST · строки 35–56

```
37 Объявляет — static TArray<FName> BindingModeNames;
39 Если (BindingModeNames.IsEmpty())
41   Объявляет — UEnum* ModeEnum = StaticEnum<EMVVMBindingMode>();
43   Вызывает BindingModeNames.Reserve(ModeEnum->NumEnums())
45   Цикл — for (int32 BindingIndex = 0; BindingIndex < ModeEnum->NumEnums() - 1; ++BindingIndex)
47     Объявляет — const bool bIsHidden = ModeEnum->HasMetaData(TEXT("Hidden"), BindingIndex);
48     Если (!bIsHidden)
50       Вызывает BindingModeNames.Add(ModeEnum->GetNameByIndex(BindingIndex))
55 Возвращает &BindingModeNames
```

<a id="sym-696961"></a>

## UE::MVVM::BindingEntry::SBindingRow::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 60 · function

```
void UE::MVVM::BindingEntry::SBindingRow::Construct(const FArguments & Args,SBindingsList * InBindingsList,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedPtr<FWidgetBlueprintEditor> & InBlueprintEditor,UWidgetBlueprint * InBlueprint,const TSharedPtr<FBindingEntry> & InEntry)
```

AST · строки 60–85

```
62 Объявляет — static IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode"));
63 Вызывает ensure(CVarDefaultExecutionMode)
64 Записывает в DefaultExecutionMode значение CVarDefaultExecutionMode ? (EMVVMExecutionMode)CVarDefaultExecutionMode->GetInt() : EMVVMExecutionMode::DelayedWhenSharedElseImmediate
66 Вызывает SBaseRow::Construct(SBaseRow::FArguments(), InBindingsList, OwnerTableView, InBlueprintEditor, InBlueprint, InEntry)
68 Объявляет — TSharedPtr<SWidget> ChildContent = ChildSlot.DetachWidget();
69 Операция — ChildSlot [ // Add a single pixel top and bottom border for this widget. SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0.0f, 2.0f, 0.0f, 1.0f) [ // Restore the border that we're meant to have that reacts to selection/hover/etc. SNew(SBorder) .BorderImage(this, &SBindingRow::GetBorderImage) .Padding(0.0f) [ ChildContent.ToSharedRef() ] ] ]
```

<a id="sym-696962"></a>

## UE::MVVM::BindingEntry::SBindingRow::BuildRowWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 87 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBindingRow::BuildRowWidget()
```

AST · строки 87–236

```
89 Объявляет — FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding();
91 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PlainBorder")) .Padding(0) .BorderBackgroundColor(this, &SBindingRow::GetErrorBorderColor) [ SNew(SBox) .HeightOverride(30) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 0) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SBindingRow::IsBindingCompiled) .OnCheckStateChanged(this, &SBindingRow::OnIsBindingCompileChanged) .ToolTipText(LOCTEXT("MVVMCompileTooltip", "Is compile")) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150) [ SNew(SFieldSelector, GetBlueprint()) .OnGetLinkedValue(this, &SBindingRow::GetFieldSelectedValue, false) .OnSelectionChanged(this, &SBindingRow::HandleFieldSelectionChanged, false) .OnGetSelectionContext(this, &SBindingRow::GetSelectedSelectionContext, false) .OnDrop(this, &SBindingRow::HandleFieldSelectorDrop, false) .OnDragOver(this, &SBindingRow::HandleFieldSelectorDragOver, false) .ShowContext(false) .CanCreateEvent(true) .ToolTipText(FText::Join(FText::FromString("\n"), LOCTEXT("MVVMDestTooltipHeader", "Destination"), LOCTEXT("MVVMDestTooltipBody", "The property to hook data into."))) ] ] + SHorizontalBox::Slot() .Padding(4.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SComboBox<FName>) .OptionsSource(Private::GetBindingModeNames()) .InitiallySelectedItem(StaticEnum<EMVVMBindingMode>()->GetNameByValue((int64)ViewBinding->BindingType)) .OnSelectionChanged(this, &SBindingRow::OnBindingModeSelectionChanged) .OnGenerateWidget(this, &SBindingRow::GenerateBindingModeWidget) .ToolTipText(this, &SBindingRow::GetCurrentBindingModeLabel) .Content() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &SBindingRow::GetCurrentBindingModeBrush) ] ] ] + SHorizontalBox::Slot() .Padding(4.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150.0f) [ SNew(SFieldSelector, GetBlueprint()) .OnGetLinkedValue(this, &SBindingRow::GetFieldSelectedValue, true) .OnSelectionChanged(this, &SBindingRow::HandleFieldSelectionChanged, true) .OnGetSelectionContext(this, &SBindingRow::GetSelectedSelectionContext, true) .OnDrop(this, &SBindingRow::HandleFieldSelectorDrop, true) .OnDragOver(this, &SBindingRow::HandleFieldSelectorDragOver, true) .ToolTipText(FText::Join(FText::FromString("\n"), LOCTEXT("MVVMSrcTooltipHeader", "Source"), LOCTEXT("MVVMSrcTooltipBody", "The source of data to bind to."))) ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(2.0f, 1.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SBindingRow::IsExecutionModeOverrideChecked) .OnCheckStateChanged(this, &SBindingRow::OnExecutionModeOverrideChanged) ] + SHorizontalBox::Slot() .Padding(2.0f, 1.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ContentPadding(FMargin(4.f, 0.f)) .OnGetMenuContent(this, &SBindingRow::OnGetExecutionModeMenuContent) .IsEnabled(this, &SBindingRow::IsExecutionModeOverridden) .ButtonContent() [ SNew(STextBlock) .Text(this, &SBindingRow::GetExecutioModeValue) .ToolTipText(this, &SBindingRow::GetExecutioModeValueToolTip) ] ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Icons.Error")) .Visibility(this, &SBindingRow::GetErrorButtonVisibility) .ToolTipText(this, &SBindingRow::GetErrorButtonToolTip) .OnClicked(this, &SBindingRow::OnErrorButtonClicked) ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ BuildContextMenuButton() ] ] ]
```

<a id="sym-696963"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetThisViewBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 238 · function

```
FMVVMBlueprintViewBinding * UE::MVVM::BindingEntry::SBindingRow::GetThisViewBinding() const
```

AST · строки 238–242

```
240 Объявляет — UMVVMBlueprintView* BlueprintView = GetBlueprintView();
241 Возвращает BlueprintView ? GetEntry()->GetBinding(BlueprintView) : nullptr
```

<a id="sym-696964"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetErrorBorderColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 244 · function

```
FSlateColor UE::MVVM::BindingEntry::SBindingRow::GetErrorBorderColor() const
```

AST · строки 244–259

```
246 Если (const FMVVMBlueprintViewBinding* ViewModelBinding = GetThisViewBinding())
248   Объявляет — UMVVMBlueprintView* BlueprintView = GetBlueprintView();
249   Если (BlueprintView->HasBindingMessage(ViewModelBinding->BindingId, EBindingMessageType::Error))
251     Возвращает FStyleColors::Error
253   Иначе
253     Если (BlueprintView->HasBindingMessage(ViewModelBinding->BindingId, EBindingMessageType::Warning))
255       Возвращает FStyleColors::Warning
258 Возвращает FStyleColors::Transparent
```

<a id="sym-696965"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsBindingEnabled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 261 · function

```
ECheckBoxState UE::MVVM::BindingEntry::SBindingRow::IsBindingEnabled() const
```

AST · строки 261–268

```
263 Если (const FMVVMBlueprintViewBinding* ViewModelBinding = GetThisViewBinding())
265   Возвращает ViewModelBinding->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
267 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-696966"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsBindingCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 270 · function

```
ECheckBoxState UE::MVVM::BindingEntry::SBindingRow::IsBindingCompiled() const
```

AST · строки 270–277

```
272 Если (const FMVVMBlueprintViewBinding* ViewModelBinding = GetThisViewBinding())
274   Возвращает ViewModelBinding->bCompile ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
276 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-696967"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetErrorButtonVisibility

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 279 · function

```
EVisibility UE::MVVM::BindingEntry::SBindingRow::GetErrorButtonVisibility() const
```

AST · строки 279–288

```
281 Если (const FMVVMBlueprintViewBinding* ViewModelBinding = GetThisViewBinding())
283   Объявляет — UMVVMBlueprintView* BlueprintView = GetBlueprintView();
284   Объявляет — const bool HasBindingMessage = BlueprintView->HasBindingMessage(ViewModelBinding->BindingId);
285   Возвращает HasBindingMessage ? EVisibility::Visible : EVisibility::Hidden
287 Возвращает EVisibility::Collapsed
```

<a id="sym-696968"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetErrorButtonToolTip

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 290 · function

```
FText UE::MVVM::BindingEntry::SBindingRow::GetErrorButtonToolTip() const
```

AST · строки 290–308

```
293 Если (const FMVVMBlueprintViewBinding* ViewModelBinding = GetThisViewBinding())
295   Объявляет — UMVVMBlueprintView* BlueprintView = GetBlueprintView();
296   Объявляет — TArray<FText> BindingErrorList = BlueprintView->GetBindingMessages(ViewModelBinding->BindingId, EBindingMessageType::Error);
297   Объявляет — TArray<FText> BindingWarningList = BlueprintView->GetBindingMessages(ViewModelBinding->BindingId, EBindingMessageType::Warning);
298   Объявляет — TArray<FText> BindingInfoList = BlueprintView->GetBindingMessages(ViewModelBinding->BindingId, EBindingMessageType::Info);
299   Вызывает BindingErrorList.Append(BindingWarningList)
300   Вызывает BindingErrorList.Append(BindingInfoList)
302   Объявляет — static const FText NewLineText = FText::FromString(TEXT("\n"));
303   Объявляет — FText HintText = LOCTEXT("ErrorButtonText", "Messages: (Click to show in a separate window)");
304   Объявляет — FText ErrorsText = FText::Join(NewLineText, BindingErrorList);
305   Возвращает FText::Join(NewLineText, HintText, ErrorsText)
307 Возвращает FText()
```

<a id="sym-696969"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnErrorButtonClicked

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 310 · function

```
FReply UE::MVVM::BindingEntry::SBindingRow::OnErrorButtonClicked()
```

AST · строки 310–351

```
312 Вызывает ErrorItems.Reset()
314 Объявляет — const UWidgetBlueprint* WidgetBlueprint = GetBlueprint();
315 Объявляет — const UMVVMBlueprintView* View = GetBlueprintView();
316 Объявляет — const FMVVMBlueprintViewBinding* ViewBinding = View ? GetEntry()->GetBinding(View) : nullptr;
317 Если (WidgetBlueprint && View && ViewBinding)
319   Перебор — for (const FText& ErrorText : View->GetBindingMessages(ViewBinding->BindingId, EBindingMessageType::Error))
321     Вызывает ErrorItems.Add(MakeShared<FText>(ErrorText))
324   Перебор — for (const FText& WarningText : View->GetBindingMessages(ViewBinding->BindingId, EBindingMessageType::Warning))
326     Вызывает ErrorItems.Add(MakeShared<FText>(WarningText))
329   Перебор — for (const FText& InfoText : View->GetBindingMessages(ViewBinding->BindingId, EBindingMessageType::Info))
331     Вызывает ErrorItems.Add(MakeShared<FText>(InfoText))
334   Объявляет — const FText BindingDisplayName = FText::FromString(ViewBinding->GetDisplayNameString(WidgetBlueprint));
335   Объявляет — TSharedRef<SCustomDialog> ErrorDialog = SNew(SCustomDialog) .Title(FText::Format(LOCTEXT("Compilation Messages", "Compilation messages for {0}"), BindingDisplayName)) .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")) }) .Content() [ SNew(SListView<TSharedPtr<FText>>) .ListItemsSource(&ErrorItems) .OnGenerateRow(this, &SBindingRow::OnGenerateErrorRow) ];
347   Вызывает ErrorDialog->Show()
350 Возвращает FReply::Handled()
```

<a id="sym-696970"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnGenerateErrorRow

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 353 · function

```
TSharedRef<ITableRow> UE::MVVM::BindingEntry::SBindingRow::OnGenerateErrorRow(TSharedPtr<FText> Text,const TSharedRef<STableViewBase> & TableView) const
```

AST · строки 353–365

```
355 Возвращает SNew(STableRow<TSharedPtr<FText>>, TableView) .Content() [ SNew(SBorder) .BorderBackgroundColor(FStyleColors::Background) [ SNew(STextBlock) .Text(*Text.Get()) ] ]
```

<a id="sym-696971"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetAvailableViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 367 · function

```
TArray<FBindingSource> UE::MVVM::BindingEntry::SBindingRow::GetAvailableViewModels() const
```

AST · строки 367–371

```
369 Объявляет — UMVVMEditorSubsystem* EditorSubsystem = GetEditorSubsystem();
370 Возвращает EditorSubsystem->GetAllViewModels(GetBlueprint())
```

<a id="sym-696972"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetFieldSelectedValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 373 · function

```
FMVVMLinkedPinValue UE::MVVM::BindingEntry::SBindingRow::GetFieldSelectedValue(bool bSourceToDest) const
```

AST · строки 373–395

```
375 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
378   Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = ViewBinding->Conversion.GetConversionFunction(bSourceToDest))
380     Если (ConversionFunction->GetConversionFunction().GetType() == EMVVMBlueprintFunctionReferenceType::Function)
382       Возвращает FMVVMLinkedPinValue(ConversionFunction->GetConversionFunction().GetFunction(GetBlueprint()))
384     Иначе
384       Если (ConversionFunction->GetConversionFunction().GetType() == EMVVMBlueprintFunctionReferenceType::Node)
386         Возвращает FMVVMLinkedPinValue(ConversionFunction->GetConversionFunction().GetNode())
389   Иначе
391     Возвращает FMVVMLinkedPinValue(bSourceToDest ? ViewBinding->SourcePath : ViewBinding->DestinationPath)
394 Возвращает FMVVMLinkedPinValue()
```

<a id="sym-696973"></a>

## UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 397 · function

```
void UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectionChanged(FMVVMLinkedPinValue Value,SFieldSelectorMenu::ESelectionType SelectionType,bool bSource)
```

AST · строки 397–444

```
399 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetBlueprint();
400 Объявляет — FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding();
401 Если (WidgetBlueprint && ViewBinding)
403   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
404   Если (bSource)
406     Если (Value.IsPropertyPath())
408       Вызывает Subsystem->SetSourcePathForBinding(WidgetBlueprint, *ViewBinding, Value.GetPropertyPath())
410     Иначе
410       Если (Value.IsConversionFunction())
412         Вызывает Subsystem->SetSourceToDestinationConversionFunction(WidgetBlueprint, *ViewBinding, FMVVMBlueprintFunctionReference(WidgetBlueprint, Value.GetConversionFunction()))
414       Иначе
414         Если (Value.IsConversionNode())
416           Вызывает Subsystem->SetSourceToDestinationConversionFunction(WidgetBlueprint, *ViewBinding, FMVVMBlueprintFunctionReference(Value.GetConversionNode()))
418         Иначе
420           Вызывает Subsystem->SetSourcePathForBinding(WidgetBlueprint, *ViewBinding, FMVVMBlueprintPropertyPath())
423   Иначе
425     Если (Value.IsPropertyPath())
427       Объявляет — const bool bAllowEventConversion = SelectionType == SFieldSelectorMenu::ESelectionType::Event;
428       Вызывает Subsystem->SetDestinationPathForBinding(WidgetBlueprint, *ViewBinding, Value.GetPropertyPath(), bAllowEventConversion)
430     Иначе
430       Если (Value.IsConversionFunction())
432         Вызывает Subsystem->SetDestinationToSourceConversionFunction(WidgetBlueprint, *ViewBinding, FMVVMBlueprintFunctionReference(WidgetBlueprint, Value.GetConversionFunction()))
434       Иначе
434         Если (Value.IsConversionNode())
436           Вызывает Subsystem->SetDestinationToSourceConversionFunction(WidgetBlueprint, *ViewBinding, FMVVMBlueprintFunctionReference(Value.GetConversionNode()))
438         Иначе
440           Вызывает Subsystem->SetDestinationPathForBinding(WidgetBlueprint, *ViewBinding, FMVVMBlueprintPropertyPath(), false)
```

<a id="sym-696974"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetSelectedSelectionContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 446 · function

```
FFieldSelectionContext UE::MVVM::BindingEntry::SBindingRow::GetSelectedSelectionContext(bool bSource) const
```

AST · строки 446–498

```
448 Объявляет — FFieldSelectionContext Result;
450 Объявляет — const UWidgetBlueprint* WidgetBlueprint = GetBlueprint();
451 Объявляет — const FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding();
452 Если (WidgetBlueprint == nullptr || ViewBinding == nullptr)
454   Возвращает Result
457 Записывает в Result.BindingMode значение ViewBinding->BindingType
460 Объявляет — TArray<FMVVMConstFieldVariant> Fields = bSource ? ViewBinding->DestinationPath.GetFields(WidgetBlueprint->SkeletonGeneratedClass) : ViewBinding->SourcePath.GetFields(WidgetBlueprint->SkeletonGeneratedClass);
461 Если (Fields.Num() > 0)
463   Объявляет — FMVVMConstFieldVariant LastField = Fields.Last();
464   Если (LastField.IsProperty())
466     Записывает в Result.AssignableTo значение LastField.GetProperty()
468   Иначе
468     Если (LastField.IsFunction())
470       Если (const UFunction* Function = LastField.GetFunction())
472         Записывает в Result.AssignableTo значение BindingHelper::GetReturnProperty(Function)
478 Если (!bSource && !ViewBinding->DestinationPath.GetWidgetName().IsNone())
480   Записывает в Result.FixedBindingSource значение FBindingSource::CreateForWidget(WidgetBlueprint, ViewBinding->DestinationPath.GetWidgetName())
483 Записывает в Result.bAllowWidgets значение true
484 Записывает в Result.bAllowViewModels значение bSource
485 Записывает в Result.bAllowConversionFunctions значение false
486 Объявляет — bool bIsReadingValue = (IsForwardBinding(ViewBinding->BindingType) && bSource) || (IsBackwardBinding(ViewBinding->BindingType) && !bSource);
488 Если (!(IsBackwardBinding(ViewBinding->BindingType) && IsForwardBinding(ViewBinding->BindingType)))
490   Записывает в Result.bAllowConversionFunctions значение bIsReadingValue
493 Записывает в Result.bReadable значение bIsReadingValue
494 Записывает в Result.bWritable значение (IsForwardBinding(ViewBinding->BindingType) && !bSource) || (IsBackwardBinding(ViewBinding->BindingType) && bSource)
497 Возвращает Result
```

<a id="sym-696975"></a>

## UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectorDrop

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 500 · function

```
FReply UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectorDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,bool bSource)
```

AST · строки 500–525

```
502 Объявляет — FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding();
503 Объявляет — UWidgetBlueprint* WidgetBlueprint = GetBlueprint();
504 Если (ViewBinding == nullptr)
506   Возвращает FReply::Unhandled()
509 Объявляет — TOptional<FMVVMBlueprintPropertyPath> PropertyPath = BindingEntry::FRowHelper::DropFieldSelector(WidgetBlueprint, DragDropEvent, bSource);
510 Если (!PropertyPath.IsSet())
512   Возвращает FReply::Handled()
515 Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
516 Если (bSource)
518   Вызывает Subsystem->SetSourcePathForBinding(WidgetBlueprint, *ViewBinding, PropertyPath.GetValue())
520 Иначе
522   Вызывает Subsystem->SetDestinationPathForBinding(WidgetBlueprint, *ViewBinding, PropertyPath.GetValue(), false)
524 Возвращает FReply::Handled()
```

<a id="sym-696976"></a>

## UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectorDragOver

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 527 · function

```
FReply UE::MVVM::BindingEntry::SBindingRow::HandleFieldSelectorDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,bool bSource)
```

AST · строки 527–530

```
529 Возвращает BindingEntry::FRowHelper::DragOverFieldSelector(GetBlueprint(), DragDropEvent, bSource)
```

<a id="sym-696977"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsExecutionModeOverrideChecked

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 532 · function

```
ECheckBoxState UE::MVVM::BindingEntry::SBindingRow::IsExecutionModeOverrideChecked() const
```

AST · строки 532–539

```
534 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
536   Возвращает ViewBinding->bOverrideExecutionMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
538 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-696978"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnExecutionModeOverrideChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 541 · function

```
void UE::MVVM::BindingEntry::SBindingRow::OnExecutionModeOverrideChanged(ECheckBoxState NewState)
```

AST · строки 541–555

```
543 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
545   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
546   Если (NewState == ECheckBoxState::Checked)
548     Вызывает Subsystem->OverrideExecutionModeForBinding(GetBlueprint(), *ViewBinding, DefaultExecutionMode)
550   Иначе
552     Вызывает Subsystem->ResetExecutionModeForBinding(GetBlueprint(), *ViewBinding)
```

<a id="sym-696979"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnExecutionModeSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 557 · function

```
void UE::MVVM::BindingEntry::SBindingRow::OnExecutionModeSelectionChanged(EMVVMExecutionMode Value)
```

AST · строки 557–564

```
559 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
561   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
562   Вызывает Subsystem->OverrideExecutionModeForBinding(GetBlueprint(), *ViewBinding, Value)
```

<a id="sym-696980"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnGetExecutionModeMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 566 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBindingRow::OnGetExecutionModeMenuContent()
```

AST · строки 566–595

```
568 Объявляет — const bool bCloseAfterSelection = true;
569 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, nullptr, true);
571 Объявляет — UEnum* Enum = StaticEnum<EMVVMExecutionMode>();
572 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++)
574   Объявляет — EMVVMExecutionMode Mode = static_cast<EMVVMExecutionMode>(Enum->GetValueByIndex(Index));
575   Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsExecutionModeAllowed(Mode))
577     Переходит к следующей итерации — continue;
580   Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByIndex(Index), Enum->GetToolTipTextByIndex(Index), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, Mode]() { OnExecutionModeSelectionChanged(Mode); }) ) )
594 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-696981"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnGetExecutionModeMenuContent::__anon661925270102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 587 · function

```
UE::MVVM::BindingEntry::SBindingRow::OnGetExecutionModeMenuContent::__anon661925270102()
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [this, Mode]
588 Вызывает OnExecutionModeSelectionChanged(Mode)
```

<a id="sym-696982"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetExecutioModeValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 597 · function

```
FText UE::MVVM::BindingEntry::SBindingRow::GetExecutioModeValue() const
```

AST · строки 597–608

```
599 Объявляет — EMVVMExecutionMode ExecutionMode = DefaultExecutionMode;
600 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
602   Если (ViewBinding->bOverrideExecutionMode)
604     Записывает в ExecutionMode значение ViewBinding->OverrideExecutionMode
607 Возвращает StaticEnum<EMVVMExecutionMode>()->GetDisplayNameTextByValue(static_cast<int64>(ExecutionMode))
```

<a id="sym-696983"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetExecutioModeValueToolTip

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 610 · function

```
FText UE::MVVM::BindingEntry::SBindingRow::GetExecutioModeValueToolTip() const
```

AST · строки 610–621

```
612 Объявляет — EMVVMExecutionMode ExecutionMode = DefaultExecutionMode;
613 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
615   Если (ViewBinding->bOverrideExecutionMode)
617     Записывает в ExecutionMode значение ViewBinding->OverrideExecutionMode
620 Возвращает StaticEnum<EMVVMExecutionMode>()->GetToolTipTextByIndex(static_cast<int64>(ExecutionMode))
```

<a id="sym-696984"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsExecutionModeOverridden

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 623 · function

```
bool UE::MVVM::BindingEntry::SBindingRow::IsExecutionModeOverridden() const
```

AST · строки 623–630

```
625 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
627   Возвращает ViewBinding->bOverrideExecutionMode
629 Возвращает false
```

<a id="sym-696985"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnIsBindingEnableChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 632 · function

```
void UE::MVVM::BindingEntry::SBindingRow::OnIsBindingEnableChanged(ECheckBoxState NewState)
```

AST · строки 632–644

```
634 Если (NewState == ECheckBoxState::Undetermined)
636   Завершает вызов без значения
639 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
641   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
642   Вызывает Subsystem->SetEnabledForBinding(GetBlueprint(), *ViewBinding, NewState == ECheckBoxState::Checked)
```

<a id="sym-696986"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnIsBindingCompileChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 646 · function

```
void UE::MVVM::BindingEntry::SBindingRow::OnIsBindingCompileChanged(ECheckBoxState NewState)
```

AST · строки 646–658

```
648 Если (NewState == ECheckBoxState::Undetermined)
650   Завершает вызов без значения
653 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
655   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
656   Вызывает Subsystem->SetCompileForBinding(GetBlueprint(), *ViewBinding, NewState == ECheckBoxState::Checked)
```

<a id="sym-696987"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetBindingModeBrush

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 660 · function

```
const FSlateBrush * UE::MVVM::BindingEntry::SBindingRow::GetBindingModeBrush(EMVVMBindingMode BindingMode) const
```

AST · строки 660–677

```
662 Выбор ветви — switch (BindingMode)
664   Ветка EMVVMBindingMode::OneTimeToDestination
665     Возвращает FMVVMEditorStyle::Get().GetBrush("BindingMode.OneTimeOneWay")
666   Ветка EMVVMBindingMode::OneWayToDestination
667     Возвращает FMVVMEditorStyle::Get().GetBrush("BindingMode.OneWayToSource")
668   Ветка EMVVMBindingMode::OneWayToSource
669     Возвращает FMVVMEditorStyle::Get().GetBrush("BindingMode.OneWay")
670   Ветка EMVVMBindingMode::OneTimeToSource
671     Возвращает nullptr
672   Ветка EMVVMBindingMode::TwoWay
673     Возвращает FMVVMEditorStyle::Get().GetBrush("BindingMode.TwoWay")
674   Ветка default
675     Возвращает nullptr
```

<a id="sym-696988"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetCurrentBindingModeBrush

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 679 · function

```
const FSlateBrush * UE::MVVM::BindingEntry::SBindingRow::GetCurrentBindingModeBrush() const
```

AST · строки 679–686

```
681 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
683   Возвращает GetBindingModeBrush(ViewBinding->BindingType)
685 Возвращает nullptr
```

<a id="sym-696989"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetCurrentBindingModeLabel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 688 · function

```
FText UE::MVVM::BindingEntry::SBindingRow::GetCurrentBindingModeLabel() const
```

AST · строки 688–695

```
690 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
692   Возвращает FText::Join(FText::FromString(TEXT("\n")), LOCTEXT("BindingMode", "Mode"), GetBindingModeLabel(ViewBinding->BindingType))
694 Возвращает FText::GetEmpty()
```

<a id="sym-696990"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetBindingModeLabel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 697 · function

```
FText UE::MVVM::BindingEntry::SBindingRow::GetBindingModeLabel(EMVVMBindingMode BindingMode) const
```

AST · строки 697–720

```
699 Объявляет — static FText OneTimeToDestinationLabel = LOCTEXT("OneTimeToDestinationLabel", "One Time To Widget");
700 Объявляет — static FText OneWayToDestinationLabel = LOCTEXT("OneWayToDestinationLabel", "One Way To Widget");
701 Объявляет — static FText OneWayToSourceLabel = LOCTEXT("OneWayToSourceLabel", "One Way To View Model");
702 Объявляет — static FText OneTimeToSourceLabel = LOCTEXT("OneTimeToSourceLabel", "One Time To View Model");
703 Объявляет — static FText TwoWayLabel = LOCTEXT("TwoWayLabel", "Two Way");
705 Выбор ветви — switch (BindingMode)
707   Ветка EMVVMBindingMode::OneTimeToDestination
708     Возвращает OneTimeToDestinationLabel
709   Ветка EMVVMBindingMode::OneWayToDestination
710     Возвращает OneWayToDestinationLabel
711   Ветка EMVVMBindingMode::OneWayToSource
712     Возвращает OneWayToSourceLabel
713   Ветка EMVVMBindingMode::OneTimeToSource
714     Возвращает OneTimeToSourceLabel
715   Ветка EMVVMBindingMode::TwoWay
716     Возвращает TwoWayLabel
717   Ветка default
718     Возвращает FText::GetEmpty()
```

<a id="sym-696991"></a>

## UE::MVVM::BindingEntry::SBindingRow::GenerateBindingModeWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 722 · function

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBindingRow::GenerateBindingModeWidget(FName ValueName) const
```

AST · строки 722–749

```
724 Объявляет — const UEnum* ModeEnum = StaticEnum<EMVVMBindingMode>();
725 Объявляет — int32 Index = ModeEnum->GetIndexByName(ValueName);
726 Объявляет — EMVVMBindingMode MVVMBindingMode = EMVVMBindingMode(Index);
727 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(GetBindingModeBrush(MVVMBindingMode)) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(GetBindingModeLabel(MVVMBindingMode)) .ToolTipText(ModeEnum->GetToolTipTextByIndex(Index)) ]
```

<a id="sym-696992"></a>

## UE::MVVM::BindingEntry::SBindingRow::OnBindingModeSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.cpp, строка 751 · function

```
void UE::MVVM::BindingEntry::SBindingRow::OnBindingModeSelectionChanged(FName ValueName,ESelectInfo::Type)
```

AST · строки 751–761

```
753 Если (FMVVMBlueprintViewBinding* ViewBinding = GetThisViewBinding())
755   Объявляет — const UEnum* ModeEnum = StaticEnum<EMVVMBindingMode>();
756   Объявляет — EMVVMBindingMode NewMode = (EMVVMBindingMode)ModeEnum->GetValueByName(ValueName);
758   Объявляет — UMVVMEditorSubsystem* Subsystem = GetEditorSubsystem();
759   Вызывает Subsystem->SetBindingTypeForBinding(GetBlueprint(), *ViewBinding, NewMode)
```

<a id="sym-696993"></a>

## UE::MVVM::BindingEntry::SBindingRow::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 27 · function

```
UE::MVVM::BindingEntry::SBindingRow::SLATE_BEGIN_ARGS(SBindingRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-696994"></a>

## UE::MVVM::BindingEntry::SBindingRow::SLATE_END_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 28 · prototype

```
UE::MVVM::BindingEntry::SBindingRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-696995"></a>

## UE::MVVM::BindingEntry::SBindingRow::BuildRowWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::MVVM::BindingEntry::SBindingRow::BuildRowWidget()
```

[Разбор связанной реализации](symbols-0697.md#sym-696962)

<a id="sym-696996"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetTableRowStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 34 · function

```
const ANSICHAR * UE::MVVM::BindingEntry::SBindingRow::GetTableRowStyle() const
```

AST · строки 34–37

```
36 Возвращает "BindingView.BindingRow"
```

<a id="sym-696997"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetThisViewBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 40 · prototype

```
FMVVMBlueprintViewBinding * UE::MVVM::BindingEntry::SBindingRow::GetThisViewBinding() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696963)

<a id="sym-696998"></a>

## UE::MVVM::BindingEntry::SBindingRow::GetErrorBorderColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 42 · prototype

```
FSlateColor UE::MVVM::BindingEntry::SBindingRow::GetErrorBorderColor() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696964)

<a id="sym-696999"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsBindingEnabled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 44 · prototype

```
ECheckBoxState UE::MVVM::BindingEntry::SBindingRow::IsBindingEnabled() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696965)

<a id="sym-697000"></a>

## UE::MVVM::BindingEntry::SBindingRow::IsBindingCompiled

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/Private/Widgets/BindingEntry/SMVVMBindingRow.h, строка 46 · prototype

```
ECheckBoxState UE::MVVM::BindingEntry::SBindingRow::IsBindingCompiled() const
```

[Разбор связанной реализации](symbols-0697.md#sym-696966)

