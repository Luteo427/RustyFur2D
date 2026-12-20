# Записи 239001–240000

[По модулям](README.md) · [Предыдущий том](symbols-0239.md) · [Следующий том](symbols-0241.md)

<a id="sym-239001"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 162 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239002"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 163 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-239003"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 194 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239004"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 195 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-239005"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 227 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239006"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 228 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-239007"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 254 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239008"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 255 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-239009"></a>

## Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 297 · prototype

```
OrderedColumnMap. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-239010"></a>

## Helpers::OrderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/Tests/TedsOutlinerColumnTests.cpp, строка 298 · prototype

```
Helpers::OrderColumns(TestColumns,TestColumnDescription,OrderedColumnMap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 751](symbols-0239.md#sym-238042)

<a id="sym-239011"></a>

## FTedsRowPickingMode::FTedsRowPickingMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/TedsRowPickingMode.cpp, строка 7 · function

```
FTedsRowPickingMode::FTedsRowPickingMode(const UE::Editor::Outliner::FTedsOutlinerParams & Params,FOnSceneOutlinerItemPicked OnItemPickedDelegate)
```

AST · строки 7–12

```
8 Инициализирует — : FTedsOutlinerMode(Params) , OnItemPicked(OnItemPickedDelegate)
10 Пустое тело функции.
```

<a id="sym-239012"></a>

## FTedsRowPickingMode::OnItemSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/TedsRowPickingMode.cpp, строка 14 · function

```
void FTedsRowPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 14–27

```
18 Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
19 Если (SelectedItems.Num() > 0)
21   Объявляет — auto FirstItem = SelectedItems[0];
22   Если (FirstItem->CanInteract())
24     Вызывает OnItemPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-239013"></a>

## FTedsRowPickingMode::OnFilterTextCommited

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/TedsRowPickingMode.cpp, строка 30 · function

```
void FTedsRowPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 30–42

```
35 Объявляет — TArray<UE::Editor::Outliner::FTedsOutlinerTreeItem*> OutlinerRows;
36 Вызывает Selection.Get(OutlinerRows)
37 Если (OutlinerRows.Num() == 1 && OutlinerRows[0])
40   Вызывает SceneOutliner->SetItemSelection(OutlinerRows[0]->AsShared(), true, ESelectInfo::OnKeyPress)
```

<a id="sym-239014"></a>

## SPropertyMenuTedsRowPicker::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 11 · function

```
void SPropertyMenuTedsRowPicker::Construct(const FArguments & InArgs)
```

AST · строки 11–117

```
13 Записывает в bAllowClear значение InArgs._AllowClear
14 Записывает в QueryFilter значение InArgs._QueryFilter
15 Записывает в ElementFilter значение InArgs._ElementFilter
16 Записывает в InteractiveFilter значение InArgs._InteractiveFilter
17 Записывает в OnSet значение InArgs._OnSet
19 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
21 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentTypedElementOperationsHeader", "Current Element"))
23 Если (bAllowClear)
25   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearElement", "Clear"), LOCTEXT("ClearElement_Tooltip", "Clears the item set on this field"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPropertyMenuTedsRowPicker::OnClear)) )
33 Вызывает MenuBuilder.EndSection()
35 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
37 Объявляет — TSharedPtr<SWidget> MenuContent;
39 Объявляет — using namespace UE::Editor::Outliner;
40 Объявляет — using namespace UE::Editor::DataStorage;
44 Объявляет — static const FVector2D ContentBrowserWindowSize(300.0f, 300.0f);
45 Объявляет — static const FVector2D SceneOutlinerWindowSize(350.0f, 300.0f);
47 Если (!AreEditorDataStorageFeaturesEnabled())
49   Записывает в MenuContent значение SNew(STextBlock) .Text(LOCTEXT("TEDSPluginNotEnabledText", "Typed Element Data Storage plugin required to use this property picker."))
52 Иначе
54   Объявляет — auto OnItemPicked = FOnSceneOutlinerItemPicked::CreateLambda([&](TSharedRef<ISceneOutlinerTreeItem> Item) { if (FTedsOutlinerTreeItem* ElementItem = Item->CastTo<FTedsOutlinerTreeItem>()) { if (ElementItem->IsValid()) { OnSet.ExecuteIfBound(ElementItem->GetRowHandle()); } } });
65   Объявляет — FSceneOutlinerInitializationOptions InitOptions;
66   Записывает в InitOptions.bShowHeaderRow значение true
67   Записывает в InitOptions.bShowTransient значение true
68   Записывает в InitOptions.bShowSearchBox значение true
70   Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([&](SSceneOutliner* Outliner) { FTedsOutlinerParams Params(Outliner); Params.QueryDescription = QueryFilter; Params.bForceShowParents = false; return new FTedsRowPickingMode(Params, OnItemPicked); })
78   Вызывает InitOptions.Filters->Add( MakeShared<TSceneOutlinerPredicateFilter<FTedsOutlinerTreeItem>>( FTedsOutlinerTreeItem::FFilterPredicate::CreateLambda([this](const UE::Editor::DataStorage::RowHandle RowHandle) -> bool { if (ElementFilter.IsBound()) { return ElementFilter.Execute(RowHandle); } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FTedsOutlinerTreeItem::FInteractivePredicate::CreateLambda([this](const UE::Editor::DataStorage::RowHandle RowHandle) -> bool { if (InteractiveFilter.IsBound()) { return InteractiveFilter.Execute(RowHandle); } return true; })))
97   Объявляет — TSharedPtr<SSceneOutliner> Outliner = SNew(SSceneOutliner, InitOptions);
99   Записывает в MenuContent значение SNew(SBox) .WidthOverride(static_cast<float>(SceneOutlinerWindowSize.X)) .HeightOverride(static_cast<float>(SceneOutlinerWindowSize.Y)) [ Outliner.ToSharedRef() ]
109 Вызывает MenuBuilder.AddWidget(MenuContent.ToSharedRef(), FText::GetEmpty(), true)
111 Вызывает MenuBuilder.EndSection()
113 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-239015"></a>

## SPropertyMenuTedsRowPicker::Construct::__anona1e065960102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 55 · function

```
SPropertyMenuTedsRowPicker::Construct::__anona1e065960102(TSharedRef<ISceneOutlinerTreeItem> Item)
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — [&]
56 Если (FTedsOutlinerTreeItem* ElementItem = Item->CastTo<FTedsOutlinerTreeItem>())
58   Если (ElementItem->IsValid())
60     Вызывает OnSet.ExecuteIfBound(ElementItem->GetRowHandle())
```

<a id="sym-239016"></a>

## SPropertyMenuTedsRowPicker::Construct::__anona1e065960202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 71 · function

```
SPropertyMenuTedsRowPicker::Construct::__anona1e065960202(SSceneOutliner* Outliner)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [&]
72 Объявляет — FTedsOutlinerParams Params(Outliner);
73 Записывает в Params.QueryDescription значение QueryFilter
74 Записывает в Params.bForceShowParents значение false
75 Возвращает new FTedsRowPickingMode(Params, OnItemPicked)
```

<a id="sym-239017"></a>

## SPropertyMenuTedsRowPicker::Construct::__anona1e065960302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 81 · function

```
bool SPropertyMenuTedsRowPicker::Construct::__anona1e065960302(const UE::Editor::DataStorage::RowHandle RowHandle)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [this]
82 Если (ElementFilter.IsBound())
84   Возвращает ElementFilter.Execute(RowHandle)
86 Возвращает true
```

<a id="sym-239018"></a>

## SPropertyMenuTedsRowPicker::Construct::__anona1e065960402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 89 · function

```
bool SPropertyMenuTedsRowPicker::Construct::__anona1e065960402(const UE::Editor::DataStorage::RowHandle RowHandle)
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [this]
90 Если (InteractiveFilter.IsBound())
92   Возвращает InteractiveFilter.Execute(RowHandle)
94 Возвращает true
```

<a id="sym-239019"></a>

## SPropertyMenuTedsRowPicker::OnClear

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 119 · function

```
void SPropertyMenuTedsRowPicker::OnClear()
```

AST · строки 119–123

```
121 Вызывает SetValue(UE::Editor::DataStorage::InvalidRowHandle)
122 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-239020"></a>

## SPropertyMenuTedsRowPicker::OnElementSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 125 · function

```
void SPropertyMenuTedsRowPicker::OnElementSelected(UE::Editor::DataStorage::RowHandle RowHandle)
```

AST · строки 125–129

```
127 Вызывает SetValue(RowHandle)
128 Вызывает OnClose.ExecuteIfBound()
```

<a id="sym-239021"></a>

## SPropertyMenuTedsRowPicker::SetValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Private/Widgets/SPropertyMenuTedsRowPicker.cpp, строка 131 · function

```
void SPropertyMenuTedsRowPicker::SetValue(UE::Editor::DataStorage::RowHandle RowHandle)
```

Передаёт управление OnSet.ExecuteIfBound с аргументами RowHandle. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает OnSet.ExecuteIfBound(RowHandle)
```

<a id="sym-239022"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTedsRowSelected,UE::Editor::DataStorage::RowHandle RowHandle)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTedsRowSelected,UE::Editor::DataStorage::RowHandle RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-239023"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterTedsRow,const UE::Editor::DataStorage::RowHandle RowHandle)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterTedsRow,const UE::Editor::DataStorage::RowHandle RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-239024"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldInteractTedsRow,const UE::Editor::DataStorage::RowHandle RowHandle)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldInteractTedsRow,const UE::Editor::DataStorage::RowHandle RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-239025"></a>

## FTedsRowPickingMode::FTedsRowPickingMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 21 · prototype

```
UE_API FTedsRowPickingMode::FTedsRowPickingMode(const UE::Editor::Outliner::FTedsOutlinerParams & Params,FOnSceneOutlinerItemPicked OnItemPickedDelegate)
```

[Разбор связанной реализации](symbols-0240.md#sym-239011)

<a id="sym-239026"></a>

## FTedsRowPickingMode::~FTedsRowPickingMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 23 · prototype

```
FTedsRowPickingMode::~FTedsRowPickingMode()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239027"></a>

## FTedsRowPickingMode::OnItemSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 25 · prototype

```
UE_API void FTedsRowPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0240.md#sym-239012)

<a id="sym-239028"></a>

## FTedsRowPickingMode::OnFilterTextCommited

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 28 · prototype

```
UE_API void FTedsRowPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0240.md#sym-239013)

Комментарий исходника

```
Allow the user to commit their selection by pressing enter if it is valid
```

<a id="sym-239029"></a>

## FTedsRowPickingMode::ShowViewButton

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/TedsRowPickingMode.h, строка 30 · function

```
bool FTedsRowPickingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-239030"></a>

## SPropertyMenuTedsRowPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/Widgets/SPropertyMenuTedsRowPicker.h, строка 13 · function

```
SPropertyMenuTedsRowPicker::SLATE_BEGIN_ARGS(SPropertyMenuTedsRowPicker)
```

AST · строки 13–17

```
14 Инициализирует — : _AllowClear(true) , _ElementFilter() , _InteractiveFilter()
17 Пустое тело функции.
```

<a id="sym-239031"></a>

## SPropertyMenuTedsRowPicker::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/Widgets/SPropertyMenuTedsRowPicker.h, строка 18 · prototype

```
SPropertyMenuTedsRowPicker::SLATE_ARGUMENT(bool,AllowClear)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-239032"></a>

## SPropertyMenuTedsRowPicker::OnClear

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/Widgets/SPropertyMenuTedsRowPicker.h, строка 30 · prototype

```
UE_API void SPropertyMenuTedsRowPicker::OnClear()
```

[Разбор связанной реализации](symbols-0240.md#sym-239019)

<a id="sym-239033"></a>

## SPropertyMenuTedsRowPicker::OnElementSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/Widgets/SPropertyMenuTedsRowPicker.h, строка 32 · prototype

```
UE_API void SPropertyMenuTedsRowPicker::OnElementSelected(UE::Editor::DataStorage::RowHandle RowHandle)
```

[Разбор связанной реализации](symbols-0240.md#sym-239020)

<a id="sym-239034"></a>

## SPropertyMenuTedsRowPicker::SetValue

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/Public/Widgets/SPropertyMenuTedsRowPicker.h, строка 34 · prototype

```
UE_API void SPropertyMenuTedsRowPicker::SetValue(UE::Editor::DataStorage::RowHandle RowHandle)
```

[Разбор связанной реализации](symbols-0240.md#sym-239021)

<a id="sym-239035"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveHash::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 15 · function

```
size_t UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveHash::operator ()(FString::ElementType Value) const
```

AST · строки 15–18

```
17 Возвращает TChar<FString::ElementType>::ToLower(Value)
```

<a id="sym-239036"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveCompare::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 19 · function

```
bool UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveCompare::operator ()(FString::ElementType Lhs,FString::ElementType Rhs) const
```

AST · строки 19–22

```
21 Возвращает Lhs == Rhs ? true : TChar<FString::ElementType>::ToLower(Lhs) == TChar<FString::ElementType>::ToLower(Rhs)
```

<a id="sym-239037"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FSearchContext::FSearchContext

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 24 · function

```
UE::Editor::DataStorage::QueryStack::Searching::FSearchContext::FSearchContext(FString InSearchString)
```

AST · строки 24–29

```
25 Инициализирует — : SearchString(MoveTemp(InSearchString)) , StringSearcher(FStringSearcher( *SearchString, *SearchString + SearchString.Len()))
28 Пустое тело функции.
```

<a id="sym-239038"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 31 · function

```
StringSearchFunction UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction(const FProperty * Property)
```

AST · строки 31–64

```
33 Если (const FStrProperty* StringProperty = CastField<FStrProperty>(Property))
35   Возвращает [](const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString) { // Assume that the property has been checked at a higher call. const FString* String = Property->ContainerPtrToValuePtr<FString>(Column); return String ? Searching::Search(*String, Context, TempString) : false; }
42 Иначе
42   Если (const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
44     Возвращает [](const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString) { // Assume that the property has been checked at a higher call. const FText* String = Property->ContainerPtrToValuePtr<FText>(Column); return String ? Searching::Search(*String, Context, TempString) : false; }
51   Иначе
51     Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
53       Возвращает [](const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString) { // Assume that the property has been checked at a higher call. const FName* String = Property->ContainerPtrToValuePtr<FName>(Column); return String ? Searching::Search(*String, Context, TempString) : false; }
60     Иначе
62       Возвращает nullptr
```

<a id="sym-239039"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 36 · function

```
UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070102(const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString)
```

Лямбда AST · строки 36–40

```
35 Захват лямбды — []
38 Объявляет — const FString* String = Property->ContainerPtrToValuePtr<FString>(Column);
39 Возвращает String ? Searching::Search(*String, Context, TempString) : false
```

<a id="sym-239040"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 45 · function

```
UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070202(const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — []
47 Объявляет — const FText* String = Property->ContainerPtrToValuePtr<FText>(Column);
48 Возвращает String ? Searching::Search(*String, Context, TempString) : false
```

<a id="sym-239041"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 54 · function

```
UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon5ecfd2070302(const Searching::FSearchContext& Context, const FProperty* Property, const void* Column, FString& TempString)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — []
56 Объявляет — const FName* String = Property->ContainerPtrToValuePtr<FName>(Column);
57 Возвращает String ? Searching::Search(*String, Context, TempString) : false
```

<a id="sym-239042"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 66 · function

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FString & String,const Searching::FSearchContext & Context,FString & TempString)
```

AST · строки 66–70

```
68 Объявляет — FStringView View(String);
69 Возвращает !String.IsEmpty() && std::search(View.begin(), View.end(), Context.StringSearcher) != View.end()
```

<a id="sym-239043"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 72 · function

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FName & String,const Searching::FSearchContext & Context,FString & TempString)
```

AST · строки 72–77

```
74 Вызывает TempString.Reset()
75 Вызывает String.ToString(TempString)
76 Возвращает Search(TempString, Context, TempString)
```

<a id="sym-239044"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 79 · function

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FText & String,const Searching::FSearchContext & Context,FString & TempString)
```

AST · строки 79–82

```
81 Возвращает Search(String.ToString(), Context, TempString)
```

<a id="sym-239045"></a>

## UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 84 · function

```
void UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns(TFunctionRef<void (const UScriptStruct *)> Callback)
```

AST · строки 84–106

```
86 Объявляет — static const FName SearchableMetaDataTag = FName("Searchable");
88 Объявляет — UScriptStruct* DataColumnType = FEditorDataStorageColumn::StaticStruct();
89 Вызывает ForEachObjectOfClass(UScriptStruct::StaticClass(), [Callback, DataColumnType](UObject* Object) { UScriptStruct* Struct = static_cast<UScriptStruct*>(Object); if (DataColumnType != Struct && Struct->IsChildOf(DataColumnType)) { // Don't use ListSearchableProperties since we can't early out and only need to find one for (TFieldIterator<FProperty> PropIt(Struct); PropIt; ++PropIt) { if ((*PropIt)->HasMetaData(SearchableMetaDataTag)) { Callback(Struct); break; } } } })
```

<a id="sym-239046"></a>

## UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns::__anon5ecfd2070402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 91 · function

```
UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns::__anon5ecfd2070402(UObject* Object)
```

Лямбда AST · строки 91–105

```
90 Захват лямбды — [Callback, DataColumnType]
92 Объявляет — UScriptStruct* Struct = static_cast<UScriptStruct*>(Object);
93 Если (DataColumnType != Struct && Struct->IsChildOf(DataColumnType))
96   Цикл — for (TFieldIterator<FProperty> PropIt(Struct); PropIt; ++PropIt)
98     Если ((*PropIt)->HasMetaData(SearchableMetaDataTag))
100       Вызывает Callback(Struct)
101       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239047"></a>

## UE::Editor::DataStorage::QueryStack::Searching::ListSearchableProperties

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Searching/SearchUtils.cpp, строка 108 · function

```
void UE::Editor::DataStorage::QueryStack::Searching::ListSearchableProperties(const UScriptStruct * ColumnType,TFunctionRef<void (const FProperty *)> Callback)
```

AST · строки 108–120

```
110 Объявляет — static const FName SearchableMetaDataTag = FName("Searchable");
112 Цикл — for (TFieldIterator<FProperty> PropertyIt(ColumnType); PropertyIt; ++PropertyIt)
114   Объявляет — const FProperty* Property = *PropertyIt;
115   Если (Property->HasMetaData(SearchableMetaDataTag))
117     Вызывает Callback(Property)
```

<a id="sym-239048"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 13 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier()
```

Передаёт управление AddBarrier с аргументами MainTaskList. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает AddBarrier(MainTaskList)
```

<a id="sym-239049"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 18 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes(TArrayView<FPrefix> Output,TConstArrayView<RowHandle> Input,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

Передаёт управление CollectPrefixes с аргументами MainTaskList, Output, Input, Storage, Sorter, BatchSize. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает CollectPrefixes(MainTaskList, Output, Input, Storage, Sorter, BatchSize)
```

<a id="sym-239050"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 24 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes(TArrayView<FPrefix> Prefixes,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,uint32 ByteIndex,int32 BatchSize)
```

Передаёт управление RefreshPrefixes с аргументами MainTaskList, Prefixes, Storage, Sorter, ByteIndex, BatchSize. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает RefreshPrefixes(MainTaskList, Prefixes, Storage, Sorter, ByteIndex, BatchSize)
```

<a id="sym-239051"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 30 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes(TArrayView<FPrefix> Output)
```

Передаёт управление RadixSortPrefixes с аргументами MainTaskList, Output. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RadixSortPrefixes(MainTaskList, Output)
```

<a id="sym-239052"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 35 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray(TArrayView<RowHandle> Output,TConstArrayView<FPrefix> Input)
```

Передаёт управление CopyPrefixesToRowHandleArray с аргументами MainTaskList, Output, Input. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает CopyPrefixesToRowHandleArray(MainTaskList, Output, Input)
```

<a id="sym-239053"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 40 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges(TArrayView<RowHandle> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

Передаёт управление ComparativeSortRowHandleRanges с аргументами MainTaskList, Rows, Storage, Sorter, BatchSize. Сам вызов записан как отдельная инструкция.

AST · строки 40–44

```
43 Вызывает ComparativeSortRowHandleRanges(MainTaskList, Rows, Storage, Sorter, BatchSize)
```

<a id="sym-239054"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 46 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges(TArrayView<RowHandle> Array,TArrayView<RowHandle> Scratch,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 SplitPosition)
```

Передаёт управление MergeSortedAdjacentRanges с аргументами MainTaskList, Array, Scratch, Storage, Sorter, SplitPosition. Сам вызов записан как отдельная инструкция.

AST · строки 46–50

```
49 Вызывает MergeSortedAdjacentRanges(MainTaskList, Array, Scratch, Storage, Sorter, SplitPosition)
```

<a id="sym-239055"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 52 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange(TArrayView<RowHandle> Array,TArrayView<FPrefix> Prefixes,TArrayView<FPrefix> PrefixesShadow,TSharedPtr<const FColumnSorterInterface> Sorter,const ICoreProvider & Storage,int32 PrefixBatchSize,int32 SortBatchSize)
```

Передаёт управление BucketizeRange с аргументами MainTaskList, Array, Prefixes, PrefixesShadow, Sorter, Storage, PrefixBatchSize, SortBatchSize, 0. Сам вызов записан как отдельная инструкция.

AST · строки 52–56

```
55 Вызывает BucketizeRange(MainTaskList, Array, Prefixes, PrefixesShadow, Sorter, Storage, PrefixBatchSize, SortBatchSize, 0)
```

<a id="sym-239056"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 58 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain(TaskReferenceChain & Output)
```

AST · строки 58–90

```
61 Цикл с условием — while (TaskChain* Next = PendingTasksQueue.Peek())
63   Вызывает PendingTasks.Add(MoveTemp(*Next))
64   Вызывает PendingTasksQueue.Dequeue()
68 Объявляет — auto AddTaskToChain = [](TaskReferenceChain& Output, TaskChain& Chain) { for (FPrefixCollectionBatch& Batch : Chain) { if (!Batch.bCompleted) { if (!Batch.Task.IsType<FTaskBarrier>()) { Output.Add(&Batch); } else { break; } } } };
85 Перебор — for (TaskChain& Chain : PendingTasks)
87   Вызывает AddTaskToChain(Output, Chain)
89 Вызывает AddTaskToChain(Output, MainTaskList)
```

<a id="sym-239057"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain::__anondf9de4a00102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 69 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain::__anondf9de4a00102(TaskReferenceChain& Output, TaskChain& Chain)
```

Лямбда AST · строки 69–84

```
68 Захват лямбды — []
70 Перебор — for (FPrefixCollectionBatch& Batch : Chain)
72   Если (!Batch.bCompleted)
74     Если (!Batch.Task.IsType<FTaskBarrier>())
76       Вызывает Output.Add(&Batch)
78     Иначе
80       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239058"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 92 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks()
```

AST · строки 92–123

```
94 Объявляет — auto HasCompleted = [](TaskChain& Chain) { for (FPrefixCollectionBatch& Batch : Chain) { if (!Batch.bCompleted) { if (Batch.Task.IsType<FTaskBarrier>()) { Batch.bCompleted = true; } else { return false; } } } return true; };
112 Цикл — for (auto It = PendingTasks.CreateIterator(); It; ++It)
114   Если (HasCompleted(*It))
116     Вызывает It.RemoveCurrentSwap()
119 Если (HasCompleted(MainTaskList))
121   Вызывает MainTaskList.Reset()
```

<a id="sym-239059"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks::__anondf9de4a00202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 95 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks::__anondf9de4a00202(TaskChain& Chain)
```

Лямбда AST · строки 95–111

```
94 Захват лямбды — []
96 Перебор — for (FPrefixCollectionBatch& Batch : Chain)
98   Если (!Batch.bCompleted)
100     Если (Batch.Task.IsType<FTaskBarrier>())
102       Записывает в Batch.bCompleted значение true
104     Иначе
106       Возвращает false
110 Возвращает true
```

<a id="sym-239060"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 125 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update(FTimespan AllottedTime)
```

AST · строки 125–155

```
127 Если (HasRemainingTasks())
129   Записывает в bIsUpdating значение true
130   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
131   Тело цикла — do
133     Вызывает BuildTaskChain(LocalTaskChain)
136     Вызывает ParallelFor(LocalTaskChain.Num(), [this, StartTime, AllottedTime](int32 Batch) { if (FTimespan(FPlatformTime::Cycles64() - StartTime) < AllottedTime) { FPrefixCollectionBatch* BatchInfo = LocalTaskChain[Batch]; checkf(BatchInfo->bCompleted == false, TEXT("Trying to execute an already completed sort task.")); BatchInfo->bCompleted = true; Visit(FTaskVisitor { .Owner = *this }, BatchInfo->Task); } }, EParallelForFlags::Unbalanced)
150     Вызывает RemoveCompletedTasks()
151     Вызывает LocalTaskChain.Reset()
131   Условие продолжения — (HasRemainingTasks() && FTimespan(FPlatformTime::Cycles64() - StartTime) < AllottedTime)
153   Записывает в bIsUpdating значение false
```

<a id="sym-239061"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update::__anondf9de4a00302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 137 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update::__anondf9de4a00302(int32 Batch)
```

Лямбда AST · строки 137–148

```
136 Захват лямбды — [this, StartTime, AllottedTime]
138 Если (FTimespan(FPlatformTime::Cycles64() - StartTime) < AllottedTime)
140   Объявляет — FPrefixCollectionBatch* BatchInfo = LocalTaskChain[Batch];
141   Вызывает checkf(BatchInfo->bCompleted == false, TEXT("Trying to execute an already completed sort task."))
142   Записывает в BatchInfo->bCompleted значение true
143   Вызывает Visit(FTaskVisitor { .Owner = *this }, BatchInfo->Task)
```

<a id="sym-239062"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::HasRemainingTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 157 · function

```
bool UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::HasRemainingTasks() const
```

AST · строки 157–160

```
159 Возвращает !MainTaskList.IsEmpty() || !PendingTasks.IsEmpty() || !PendingTasksQueue.IsEmpty()
```

<a id="sym-239063"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 162 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList(FString & Output)
```

AST · строки 162–194

```
164 Вызывает checkf(!bIsUpdating, TEXT("It's not allowed to call CompileRemainingTaskList while updating."))
166 Объявляет — FTaskPrinter Printer{ .Output = Output };
169 Цикл с условием — while (TaskChain* Next = PendingTasksQueue.Peek())
171   Вызывает PendingTasks.Add(MoveTemp(*Next))
172   Вызывает PendingTasksQueue.Dequeue()
175 Объявляет — auto ReportChain = [](FTaskPrinter& Printer, const TaskChain& Chain) { for (const FPrefixCollectionBatch& Batch : Chain) { Printer.Output.Append(TEXT("    ")); Visit(Printer, Batch.Task); Printer.Output.Append(Batch.bCompleted ? TEXT(" (Completed)\n") : TEXT("\n")); } };
185 Вызывает Output.Append(TEXT("  Main task list\n"))
186 Вызывает ReportChain(Printer, MainTaskList)
188 Объявляет — int32 BatchCount = 0;
189 Перебор — for (TaskChain& Chain : PendingTasks)
191   Вызывает Output.Appendf(TEXT("  Batch %i\n"), BatchCount++)
192   Вызывает ReportChain(Printer, Chain)
```

<a id="sym-239064"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList::__anondf9de4a00402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 176 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList::__anondf9de4a00402(FTaskPrinter& Printer, const TaskChain& Chain)
```

Лямбда AST · строки 176–183

```
175 Захват лямбды — []
177 Перебор — for (const FPrefixCollectionBatch& Batch : Chain)
179   Вызывает Printer.Output.Append(TEXT("    "))
180   Вызывает Visit(Printer, Batch.Task)
181   Вызывает Printer.Output.Append(Batch.bCompleted ? TEXT(" (Completed)\n") : TEXT("\n"))
```

<a id="sym-239065"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 196 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FTaskBarrier & Task)
```

Границы Ctags · строки 196–199

```
198 Вызывает checkf(false, TEXT("Task barriers should never be processed."))
```

<a id="sym-239066"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 201 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FCollectPrefixesTask & Task)
```

Границы Ctags · строки 201–219

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Collect prefixes")
205 Объявляет — const RowHandle* Source = Task.Input.GetData();
206 Объявляет — FPrefix* Target = Task.Output.GetData();
207 Объявляет — int32 Count = Task.Input.Num();
209 Цикл — for (int32 Index = 0; Index < Count; ++Index)
211   Объявляет — FPrefixInfo Result = Task.Sorter->CalculatePrefix(Task.Storage, *Source, 0);
212   Записывает в Target->Prefix значение Result.Prefix
213   Записывает в Target->Row значение *Source
214   Записывает в Target->bHasRemainingBytes значение Result.bHasRemainingBytes
216   Операция — Source++
217   Операция — Target++
```

<a id="sym-239067"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 221 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FRefreshPrefixesTask & Task)
```

Границы Ctags · строки 221–238

```
223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Refresh prefixes")
225 Перебор — for (FPrefix& Prefix : Task.Prefixes)
227   Если (Prefix.bHasRemainingBytes)
229     Объявляет — FPrefixInfo Result = Task.Sorter->CalculatePrefix(Task.Storage, Prefix.Row, Task.ByteIndex);
230     Записывает в Prefix.Prefix значение Result.Prefix
231     Записывает в Prefix.bHasRemainingBytes значение Result.bHasRemainingBytes
233   Иначе
235     Записывает в Prefix.Prefix значение 0
```

<a id="sym-239068"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 240 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FRadixSortPrefixesTask & Task)
```

Границы Ctags · строки 240–249

```
242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Radix sort prefixes")
244 Вызывает RadixSort64(Task.Output.GetData(), Task.Output.Num(), [](const FPrefix& Prefix) { return Prefix.Prefix; })
```

<a id="sym-239069"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 246 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00502(const FPrefix& Prefix)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает Prefix.Prefix
```

<a id="sym-239070"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 251 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FCopyPrefixesToRowHandleArrayTask & Task)
```

Границы Ctags · строки 251–265

```
253 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Copy out prefixes to array")
255 Объявляет — const FPrefix* InputIt = Task.Input.GetData();
256 Объявляет — const FPrefix* InputEnd = InputIt + Task.Input.Num();
257 Объявляет — RowHandle* OutputIt = Task.Output.GetData();
259 Цикл с условием — while (InputIt < InputEnd)
261   Записывает в *OutputIt значение InputIt->Row
262   Операция — OutputIt++
263   Операция — InputIt++
```

<a id="sym-239071"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 267 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FComparativeSortRowHandleRangeTask & Task)
```

Границы Ctags · строки 267–275

```
269 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Comparative sort")
271 Вызывает Algo::StableSort(Task.Rows, [&Task](RowHandle Left, RowHandle Right) { return Task.Sorter->Compare(Task.Storage, Left, Right) < 0; })
```

<a id="sym-239072"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 272 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00602(RowHandle Left, RowHandle Right)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&Task]
273 Возвращает Task.Sorter->Compare(Task.Storage, Left, Right) < 0
```

<a id="sym-239073"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 277 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FComparativeSortRowHandlePrefixRangeTask & Task)
```

Границы Ctags · строки 277–292

```
279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Comparative sort with prefix")
281 Вызывает Algo::StableSort(Task.Rows, [&Task](const FPrefix& Left, const FPrefix& Right) { if (Left.Prefix == Right.Prefix) { return Task.Sorter->Compare(Task.Storage, Left.Row, Right.Row) < 0; } else { return (Left.Prefix < Right.Prefix) ? true : false; } })
```

<a id="sym-239074"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 282 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00702(const FPrefix& Left, const FPrefix& Right)
```

Лямбда AST · строки 282–291

```
281 Захват лямбды — [&Task]
283 Если (Left.Prefix == Right.Prefix)
285   Возвращает Task.Sorter->Compare(Task.Storage, Left.Row, Right.Row) < 0
287 Иначе
289   Возвращает (Left.Prefix < Right.Prefix) ? true : false
```

<a id="sym-239075"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 294 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FMergeSortedAdjacentRangesTask & Task)
```

Границы Ctags · строки 294–343

```
296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Merge")
300 Объявляет — TArrayView<RowHandle> Left(Task.Array.GetData(), Task.SplitPosition);
302 Объявляет — RowHandle* LeftBegin = Task.Array.GetData();
303 Объявляет — RowHandle* RightBegin = LeftBegin + Task.SplitPosition;
304 Объявляет — RowHandle* LeftLast = RightBegin - 1;
305 Объявляет — RowHandle* LeftEnd = RightBegin;
306 Объявляет — RowHandle* RightEnd = LeftBegin + Task.Array.Num();
307 Объявляет — RowHandle* RightIt = RightEnd - 1;
308 Объявляет — RowHandle* InsertBack = RightIt;
310 Если (Task.Sorter->Compare(Task.Storage, *LeftLast, *RightBegin) > 0)
312   Объявляет — int32 RightCount = static_cast<int32>(RightEnd - RightBegin);
316   Вызывает FMemory::Memcpy(Task.Scratch.GetData(), RightBegin, RightCount * sizeof(RowHandle))
317   Записывает в RightBegin значение Task.Scratch.GetData()
318   Записывает в RightEnd значение RightBegin + RightCount
319   Записывает в RightIt значение RightEnd - 1
323   Цикл с условием — while (RightIt >= RightBegin)
325     Объявляет — int32 InsertPoint = Algo::LowerBound(Left, *RightIt, [&Task](RowHandle Left, RowHandle Right) { return Task.Sorter->Compare(Task.Storage, Left, Right) < 0; });
330     Если (int32 ReadBlockSize = Left.Num() - InsertPoint; ReadBlockSize > 0)
332       Обновляет InsertBack операцией -= с ReadBlockSize - 1
333       Вызывает FMemory::Memmove(InsertBack, Left.GetData() + InsertPoint, ReadBlockSize * sizeof(RowHandle))
334       Вызывает Left.LeftChopInline(ReadBlockSize)
335       Операция — InsertBack--
337     Записывает в *InsertBack значение *RightIt
338     Операция — RightIt--
339     Операция — InsertBack--
```

<a id="sym-239076"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 327 · function

```
UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()::__anondf9de4a00802(RowHandle Left, RowHandle Right)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&Task]
328 Возвращает Task.Sorter->Compare(Task.Storage, Left, Right) < 0
```

<a id="sym-239077"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 345 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FBucketizeRangesTask & Task)
```

Границы Ctags · строки 345–479

```
347 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Bucketize")
349 Объявляет — int32 Counts[256];
350 Вызывает FMemory::Memzero(Counts, sizeof(Counts))
351 Объявляет — bool bHasRemainingBytes[256];
352 Вызывает FMemory::Memzero(bHasRemainingBytes, sizeof(bHasRemainingBytes))
355 Объявляет — int32 Shift = 56 - ((Task.Index & 7) << 3);
356 Перебор — for (const FPrefix& Prefix : Task.Prefixes)
358   Объявляет — uint8 Index = static_cast<uint8>(Prefix.Prefix >> Shift);
359   Операция — Counts[Index]++
360   Записывает в bHasRemainingBytes[Index] значение bHasRemainingBytes[Index] || Prefix.bHasRemainingBytes
364 Объявляет — int32 Offsets[256];
365 Записывает в Offsets[0] значение 0
366 Цикл — for (int32 Index = 0; Index < 255; ++Index)
368   Записывает в Offsets[Index + 1] значение Offsets[Index] + Counts[Index]
372 Перебор — for (const FPrefix& Prefix : Task.Prefixes)
374   Объявляет — uint8 Index = static_cast<uint8>(Prefix.Prefix >> Shift);
375   Записывает в Task.PrefixesShadow[Offsets[Index]++] значение Prefix
379 Объявляет — uint32 NextIndex = Task.Index + 1;
380 Объявляет — TaskChain SubTasks;
381 Если ((NextIndex & 7) == 0)
383   Объявляет — int32 Offset = 0;
384   Объявляет — bool bAddedRefreshPrefixesTask = false;
385   Цикл — for (int32 Index = 0; Index < 256; ++Index)
387     Объявляет — int32 Count = Counts[Index];
388     Если (Count == 1)
392       Записывает в Task.Array[Offset] значение Task.PrefixesShadow[Offset].Row
394     Иначе
394       Если (bHasRemainingBytes[Index])
396         Вызывает Owner.RefreshPrefixes( SubTasks, Task.PrefixesShadow.Slice(Offset, Count), Task.Storage, Task.Sorter, NextIndex, Task.PrefixBatchSize)
398         Записывает в bAddedRefreshPrefixesTask значение true
400       Иначе
403         Цикл — for (int32 SubIndex = Offset; SubIndex < Offset + Count; ++SubIndex)
405           Записывает в Task.Array[SubIndex] значение Task.PrefixesShadow[SubIndex].Row
408     Обновляет Offset операцией += с Count
411   Если (bAddedRefreshPrefixesTask)
413     Вызывает Owner.AddBarrier(SubTasks)
415     Записывает в Offset значение 0
416     Цикл — for (int32 Index = 0; Index < 256; ++Index)
418       Объявляет — int32 Count = Counts[Index];
419       Если (bHasRemainingBytes[Index])
425         Вызывает Owner.BucketizeRange( SubTasks, Task.Array.Slice(Offset, Count), Task.PrefixesShadow.Slice(Offset, Count), Task.Prefixes.Slice(Offset, Count), Task.Sorter, Task.Storage, Task.PrefixBatchSize, Task.SortBatchSize, NextIndex)
432       Обновляет Offset операцией += с Count
436 Иначе
438   Объявляет — int32 Offset = 0;
439   Цикл — for (int32 Index = 0; Index < 256; ++Index)
441     Объявляет — int32 Count = Counts[Index];
442     Если (Count == 1)
446       Записывает в Task.Array[Offset] значение Task.PrefixesShadow[Offset].Row
448     Иначе
448       Если (Count > 1)
450         Если (Count < Task.SortBatchSize)
454           Объявляет — TArrayView<FPrefix> SubPrefixView = Task.PrefixesShadow.Slice(Offset, Count);
455           Объявляет — TaskChain CompareSortTask;
456           Вызывает CompareSortTask.Reserve(3)
457           Вызывает Owner.ComparativeSortRowHandlePrefixRanges(CompareSortTask, SubPrefixView, Task.Storage, Task.Sorter)
458           Вызывает Owner.AddBarrier(CompareSortTask)
459           Вызывает Owner.CopyPrefixesToRowHandleArray(CompareSortTask, Task.Array.Slice(Offset, Count), SubPrefixView)
460           Вызывает Owner.PendingTasksQueue.Enqueue(MoveTemp(CompareSortTask))
462         Иначе
464           Вызывает Owner.BucketizeRange( SubTasks, Task.Array.Slice(Offset, Count), Task.PrefixesShadow.Slice(Offset, Count), Task.Prefixes.Slice(Offset, Count), Task.Sorter, Task.Storage, Task.PrefixBatchSize, Task.SortBatchSize, NextIndex)
472     Обновляет Offset операцией += с Count
475 Если (!SubTasks.IsEmpty())
477   Вызывает Owner.PendingTasksQueue.Enqueue(MoveTemp(SubTasks))
```

<a id="sym-239078"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 481 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FTaskBarrier & Task)
```

Границы Ctags · строки 481–484

```
483 Обновляет Output операцией += с TEXT("- Barrier -")
```

<a id="sym-239079"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 486 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FCollectPrefixesTask & Task)
```

Границы Ctags · строки 486–490

```
488 Вызывает Output.Appendf(TEXT("Collect prefixes - Input [0x%p, %i], Output [0x%p, %i]"), Task.Input.GetData(), Task.Input.Num(), Task.Output.GetData(), Task.Output.Num())
```

<a id="sym-239080"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 492 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FRefreshPrefixesTask & Task)
```

Границы Ctags · строки 492–496

```
494 Вызывает Output.Appendf(TEXT("Refresh prefixes - Prefixes [0x%p, %i], Byte Index %u"), Task.Prefixes.GetData(), Task.Prefixes.Num(), Task.ByteIndex)
```

<a id="sym-239081"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 498 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FRadixSortPrefixesTask & Task)
```

Границы Ctags · строки 498–501

```
500 Вызывает Output.Appendf(TEXT("Radix sort prefixes - Output [0x%p, %i]"), Task.Output.GetData(), Task.Output.Num())
```

<a id="sym-239082"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 503 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FCopyPrefixesToRowHandleArrayTask & Task)
```

Границы Ctags · строки 503–507

```
505 Вызывает Output.Appendf(TEXT("Copy prefixes to row handle array - Input [0x%p, %i], Output [0x%p, %i]"), Task.Input.GetData(), Task.Input.Num(), Task.Output.GetData(), Task.Output.Num())
```

<a id="sym-239083"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 509 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FComparativeSortRowHandleRangeTask & Task)
```

Границы Ctags · строки 509–512

```
511 Вызывает Output.Appendf(TEXT("Comparative sort - Rows [0x%p, %i]"), Task.Rows.GetData(), Task.Rows.Num())
```

<a id="sym-239084"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 514 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FComparativeSortRowHandlePrefixRangeTask & Task)
```

Границы Ctags · строки 514–517

```
516 Вызывает Output.Appendf(TEXT("Comparative sort (prefixed) - Rows [0x%p, %i]"), Task.Rows.GetData(), Task.Rows.Num())
```

<a id="sym-239085"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 519 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FMergeSortedAdjacentRangesTask & Task)
```

Границы Ctags · строки 519–525

```
521 Вызывает Output.Appendf(TEXT("Comparative sort (prefixed) - Array [0x%p, %i], Scratch [0x%p, %i], Split pos %i"), Task.Array.GetData(), Task.Array.Num(), Task.Scratch.GetData(), Task.Scratch.Num(), Task.SplitPosition)
```

<a id="sym-239086"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 527 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FBucketizeRangesTask & Task)
```

Границы Ctags · строки 527–534

```
529 Вызывает Output.Appendf(TEXT("Bucketize range - Array [0x%p, %i], Prefixes [0x%p, %i], Shadow Prefixes [0x%p, %i] Prefix batch size %i, Sort batch size %i, Index %i"), Task.Array.GetData(), Task.Array.Num(), Task.Prefixes.GetData(), Task.Prefixes.Num(), Task.PrefixesShadow.GetData(), Task.PrefixesShadow.Num(), Task.PrefixBatchSize, Task.SortBatchSize, Task.Index)
```

<a id="sym-239087"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 536 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier(TaskChain & Tasks)
```

AST · строки 536–542

```
538 Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FTaskBarrier>(), FTaskBarrier{}) })
```

<a id="sym-239088"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 544 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Output,TConstArrayView<RowHandle> Input,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

AST · строки 544–567

```
547 Вызывает checkf(Output.Num() >= Input.Num(), TEXT("A prefix array can't be generated from an input that's smaller than the prefix table."))
549 Объявляет — int32 Count = Input.Num();
550 Вызывает Tasks.Reserve(Tasks.Num() + (Count / BatchSize) + 1)
551 Цикл — for (int32 Batch = 0; Batch < Count; Batch += BatchSize)
553   Объявляет — int32 SubBatchEnd = FMath::Min(Batch + BatchSize, Count);
554   Объявляет — int32 SubBatchCount = SubBatchEnd - Batch;
556   Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FCollectPrefixesTask>(), FCollectPrefixesTask { .Output = Output.Slice(Batch, SubBatchCount), .Input = Input.Slice(Batch, SubBatchCount), .Sorter = Sorter, .Storage = Storage }) })
```

<a id="sym-239089"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 569 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Prefixes,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,uint32 ByteIndex,int32 BatchSize)
```

AST · строки 569–590

```
572 Объявляет — int32 Count = Prefixes.Num();
573 Вызывает Tasks.Reserve(Tasks.Num() + (Count / BatchSize) + 1)
574 Цикл — for (int32 Batch = 0; Batch < Count; Batch += BatchSize)
576   Объявляет — int32 SubBatchEnd = FMath::Min(Batch + BatchSize, Count);
577   Объявляет — int32 SubBatchCount = SubBatchEnd - Batch;
579   Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FRefreshPrefixesTask>(), FRefreshPrefixesTask { .Prefixes = Prefixes.Slice(Batch, SubBatchCount), .Sorter = Sorter, .Storage = Storage, .ByteIndex = ByteIndex }) })
```

<a id="sym-239090"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 592 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Output)
```

AST · строки 592–601

```
594 Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FRadixSortPrefixesTask>(), FRadixSortPrefixesTask { .Output = Output }) })
```

<a id="sym-239091"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 603 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray(TaskChain & Tasks,TArrayView<RowHandle> Output,TConstArrayView<FPrefix> Input)
```

AST · строки 603–615

```
605 Вызывает checkf(Output.Num() == Input.Num(), TEXT("The input sort prefix list doesn't have the same number of entries as the row handle output array."))
607 Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FCopyPrefixesToRowHandleArrayTask>(), FCopyPrefixesToRowHandleArrayTask { .Output = Output, .Input = Input }) })
```

<a id="sym-239092"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 617 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges(TaskChain & Tasks,TArrayView<RowHandle> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

AST · строки 617–635

```
620 Объявляет — int32 Count = Rows.Num();
621 Вызывает Tasks.Reserve(Tasks.Num() + (Count / BatchSize) + 1)
622 Цикл — for (int32 Batch = 0; Batch < Count; Batch += BatchSize)
624   Объявляет — int32 SubBatchCount = FMath::Min(Batch + BatchSize, Count) - Batch;
625   Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FComparativeSortRowHandleRangeTask>(), FComparativeSortRowHandleRangeTask { .Rows = Rows.Slice(Batch, SubBatchCount), .Sorter = Sorter, .Storage = Storage }) })
```

<a id="sym-239093"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandlePrefixRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 637 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandlePrefixRanges(TaskChain & Tasks,TArrayView<FPrefix> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter)
```

AST · строки 637–649

```
640 Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FComparativeSortRowHandlePrefixRangeTask>(), FComparativeSortRowHandlePrefixRangeTask { .Rows = Rows, .Sorter = Sorter, .Storage = Storage }) })
```

<a id="sym-239094"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 651 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges(TaskChain & Tasks,TArrayView<RowHandle> Array,TArrayView<RowHandle> Scratch,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 SplitPosition)
```

AST · строки 651–690

```
654 Объявляет — int32 Count = Array.Num();
656 Цикл с условием — while (Count > SplitPosition)
658   Объявляет — int32 ScratchBatch = 0;
659   Объявляет — int32 BatchSize = SplitPosition * 2;
660   Вызывает Tasks.Reserve(Tasks.Num() + (Count / BatchSize) + 1)
661   Цикл — for (int32 Batch = 0; Batch < Count; Batch += BatchSize)
663     Объявляет — int32 SubBatchCount = FMath::Min(Batch + BatchSize, Count) - Batch;
664     Если (SubBatchCount > SplitPosition)
666       Объявляет — int32 SubBatchScratchCount = SubBatchCount - SplitPosition;
668       Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FMergeSortedAdjacentRangesTask>(), FMergeSortedAdjacentRangesTask { .Array = Array.Slice(Batch, SubBatchCount), .Scratch = Scratch.Slice(ScratchBatch, SubBatchScratchCount), .Sorter = Sorter, .Storage = Storage, .SplitPosition = SplitPosition }) })
679       Обновляет ScratchBatch операцией += с SubBatchScratchCount
683   Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FTaskBarrier>(), FTaskBarrier{}) })
688   Обновляет SplitPosition операцией *= с 2
```

<a id="sym-239095"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.cpp, строка 692 · function

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange(TaskChain & Tasks,TArrayView<RowHandle> Array,TArrayView<FPrefix> Prefixes,TArrayView<FPrefix> PrefixesShadow,TSharedPtr<const FColumnSorterInterface> Sorter,const ICoreProvider & Storage,int32 PrefixBatchSize,int32 SortBatchSize,uint32 ByteIndex)
```

AST · строки 692–710

```
696 Вызывает Tasks.Emplace(FPrefixCollectionBatch { .Task = TaskVariant(TInPlaceType<FBucketizeRangesTask>(), FBucketizeRangesTask { .Array = Array, .Prefixes = Prefixes, .PrefixesShadow = PrefixesShadow, .Sorter = Sorter, .Storage = Storage, .PrefixBatchSize = PrefixBatchSize, .SortBatchSize = SortBatchSize, .Index = ByteIndex }) })
```

<a id="sym-239096"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 33 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier()
```

[Разбор связанной реализации](symbols-0240.md#sym-239048)

<a id="sym-239097"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 34 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes(TArrayView<FPrefix> Output,TConstArrayView<RowHandle> Input,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239049)

<a id="sym-239098"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 36 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes(TArrayView<FPrefix> Prefixes,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,uint32 ByteIndex,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239050)

<a id="sym-239099"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 38 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes(TArrayView<FPrefix> Output)
```

[Разбор связанной реализации](symbols-0240.md#sym-239051)

<a id="sym-239100"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 39 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray(TArrayView<RowHandle> Output,TConstArrayView<FPrefix> Input)
```

[Разбор связанной реализации](symbols-0240.md#sym-239052)

<a id="sym-239101"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 40 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges(TArrayView<RowHandle> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239053)

<a id="sym-239102"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 42 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges(TArrayView<RowHandle> Array,TArrayView<RowHandle> Scratch,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 SplitPosition)
```

[Разбор связанной реализации](symbols-0240.md#sym-239054)

<a id="sym-239103"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 44 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange(TArrayView<RowHandle> Array,TArrayView<FPrefix> Prefixes,TArrayView<FPrefix> PrefixesShadow,TSharedPtr<const FColumnSorterInterface> Sorter,const ICoreProvider & Storage,int32 PrefixBatchSize,int32 SortBatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239055)

<a id="sym-239104"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 47 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239060)

<a id="sym-239105"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::HasRemainingTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 50 · prototype

```
bool UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::HasRemainingTasks() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239062)

Комментарий исходника

```
Whether or not there are still any tasks remaining. If this is called during update it may not provide accurate results.
```

<a id="sym-239106"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 55 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::PrintRemainingTaskList(FString & Output)
```

[Разбор связанной реализации](symbols-0240.md#sym-239063)

Комментарий исходника

```
Collects all tasks pending on various threads and compile them together into a list of remaining tasks. This cannot be safely
called if Update is doing work.
```

<a id="sym-239107"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 133 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FTaskBarrier & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239065)

<a id="sym-239108"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 134 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FCollectPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239066)

<a id="sym-239109"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 135 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FRefreshPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239067)

<a id="sym-239110"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 136 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FRadixSortPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239068)

<a id="sym-239111"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 137 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FCopyPrefixesToRowHandleArrayTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239070)

<a id="sym-239112"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 138 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FComparativeSortRowHandleRangeTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239071)

<a id="sym-239113"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 139 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FComparativeSortRowHandlePrefixRangeTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239073)

<a id="sym-239114"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 140 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FMergeSortedAdjacentRangesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239075)

<a id="sym-239115"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 141 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskVisitor::operator ()(const FBucketizeRangesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239077)

<a id="sym-239116"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 148 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FTaskBarrier & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239078)

<a id="sym-239117"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 149 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FCollectPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239079)

<a id="sym-239118"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 150 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FRefreshPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239080)

<a id="sym-239119"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 151 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FRadixSortPrefixesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239081)

<a id="sym-239120"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 152 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FCopyPrefixesToRowHandleArrayTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239082)

<a id="sym-239121"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 153 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FComparativeSortRowHandleRangeTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239083)

<a id="sym-239122"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 154 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FComparativeSortRowHandlePrefixRangeTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239084)

<a id="sym-239123"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 155 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FMergeSortedAdjacentRangesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239085)

<a id="sym-239124"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 156 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::FTaskPrinter::operator ()(const FBucketizeRangesTask & Task)
```

[Разбор связанной реализации](symbols-0240.md#sym-239086)

<a id="sym-239125"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 164 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::AddBarrier(TaskChain & Tasks)
```

[Разбор связанной реализации](symbols-0240.md#sym-239087)

<a id="sym-239126"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 165 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CollectPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Output,TConstArrayView<RowHandle> Input,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239088)

<a id="sym-239127"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 167 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RefreshPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Prefixes,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,uint32 ByteIndex,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239089)

<a id="sym-239128"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 169 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RadixSortPrefixes(TaskChain & Tasks,TArrayView<FPrefix> Output)
```

[Разбор связанной реализации](symbols-0240.md#sym-239090)

<a id="sym-239129"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 170 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::CopyPrefixesToRowHandleArray(TaskChain & Tasks,TArrayView<RowHandle> Output,TConstArrayView<FPrefix> Input)
```

[Разбор связанной реализации](symbols-0240.md#sym-239091)

<a id="sym-239130"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 171 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandleRanges(TaskChain & Tasks,TArrayView<RowHandle> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 BatchSize)
```

[Разбор связанной реализации](symbols-0240.md#sym-239092)

<a id="sym-239131"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandlePrefixRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 173 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::ComparativeSortRowHandlePrefixRanges(TaskChain & Tasks,TArrayView<FPrefix> Rows,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter)
```

[Разбор связанной реализации](symbols-0240.md#sym-239093)

<a id="sym-239132"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 175 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::MergeSortedAdjacentRanges(TaskChain & Tasks,TArrayView<RowHandle> Array,TArrayView<RowHandle> Scratch,const ICoreProvider & Storage,TSharedPtr<const FColumnSorterInterface> Sorter,int32 SplitPosition)
```

[Разбор связанной реализации](symbols-0240.md#sym-239094)

<a id="sym-239133"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 177 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BucketizeRange(TaskChain & Tasks,TArrayView<RowHandle> Array,TArrayView<FPrefix> Prefixes,TArrayView<FPrefix> PrefixesShadow,TSharedPtr<const FColumnSorterInterface> Sorter,const ICoreProvider & Storage,int32 PrefixBatchSize,int32 SortBatchSize,uint32 ByteIndex)
```

[Разбор связанной реализации](symbols-0240.md#sym-239095)

<a id="sym-239134"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 181 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::BuildTaskChain(TaskReferenceChain & Output)
```

[Разбор связанной реализации](symbols-0240.md#sym-239056)

<a id="sym-239135"></a>

## UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/Sorting/SortTasks.h, строка 182 · prototype

```
void UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks::RemoveCompletedTasks()
```

[Разбор связанной реализации](symbols-0240.md#sym-239058)

<a id="sym-239136"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::FColumnsSearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 16 · function

```
UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::FColumnsSearchNode(ICoreProvider & Storage,ESyncActions SyncAction)
```

AST · строки 16–20

```
17 Инициализирует — : Storage(Storage) , SyncAction(SyncAction)
19 Пустое тело функции.
```

<a id="sym-239137"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::~FColumnsSearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 22 · function

```
UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::~FColumnsSearchNode()
```

Передаёт управление UnregisterAllColumns без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UnregisterAllColumns()
```

<a id="sym-239138"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::StartSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 27 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::StartSearch(FString SearchString)
```

AST · строки 27–39

```
29 Если (!SearchString.IsEmpty())
31   Записывает в SearchContext значение MakeUnique<Searching::FSearchContext>(MoveTemp(SearchString))
32   Вызывает Rows.Empty()
33   Операция — Revision++
35 Иначе
37   Вызывает ClearSearch()
```

<a id="sym-239139"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ClearSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 41 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ClearSearch()
```

AST · строки 41–45

```
43 Вызывает ResetSearch()
44 Вызывает SearchContext.Reset()
```

<a id="sym-239140"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::IsSearching

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 47 · function

```
bool UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::IsSearching() const
```

AST · строки 47–50

```
49 Возвращает SearchContext.IsValid() && SearchContext->CurrentSearcher < Searchers.Num()
```

<a id="sym-239141"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetQuerySearchTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 52 · function

```
FTimespan UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetQuerySearchTime() const
```

AST · строки 52–55

```
54 Возвращает TotalSearchTime
```

<a id="sym-239142"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CalculateTotalSearchedCellCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 57 · function

```
uint64 UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CalculateTotalSearchedCellCount() const
```

AST · строки 57–65

```
59 Объявляет — uint64 TotalCount = 0;
60 Перебор — for (const FSearchQuery& Searcher : Searchers)
62   Обновляет TotalCount операцией += с Storage.RunQuery(Searcher.Query).Count
64 Возвращает TotalCount
```

<a id="sym-239143"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 67 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(const UScriptStruct * ColumnType,const Queries::FConditions & Conditions)
```

AST · строки 67–74

```
69 Вызывает Searching::ListSearchableProperties(ColumnType, [this, ColumnType, &Conditions](const FProperty* Property) { RegisterColumn(ColumnType, Property, Conditions); })
```

<a id="sym-239144"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn::__anon96a6012a0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 71 · function

```
UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn::__anon96a6012a0102(const FProperty* Property)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this, ColumnType, &Conditions]
72 Вызывает RegisterColumn(ColumnType, Property, Conditions)
```

<a id="sym-239145"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 76 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(const UScriptStruct * ColumnType,const FProperty * Property,Queries::FConditions Conditions)
```

AST · строки 76–96

```
78 Объявляет — using namespace UE::Editor::DataStorage;
79 Объявляет — using namespace UE::Editor::DataStorage::Queries;
81 Если (Searching::StringSearchFunction SearchFunction = Searching::CreateSearchFunction(Property); ensureMsgf(SearchFunction, TEXT("Property '%s' in Column '%s' is marked in metadata as searchable but doesn't have a searchable type."), *Property->GetName(), *ColumnType->GetFName().ToString()))
85   Объявляет — QueryHandle Query = CreateQuery(ColumnType, MoveTemp(Conditions));
86   Объявляет — uint64 QueryHash = Storage.CalculateQueryTablesTopologyHash(Query);
88   Вызывает Searchers.Add(FSearchQuery{ .Query = Query, .Hash = QueryHash, .SearchFunction = SearchFunction, .Property = Property, .ColumnType = ColumnType })
```

<a id="sym-239146"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::UnregisterAllColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 98 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::UnregisterAllColumns()
```

AST · строки 98–105

```
100 Перебор — for (FSearchQuery& Searcher : Searchers)
102   Вызывает Storage.UnregisterQuery(Searcher.Query)
104 Вызывает Searchers.Reset()
```

<a id="sym-239147"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 107 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRevision() const
```

AST · строки 107–110

```
109 Возвращает Revision
```

<a id="sym-239148"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 112 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::VisitParents(ParentListCallback Callback)
```

AST · строки 112–115

```
113 Пустое тело функции.
```

<a id="sym-239149"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 117 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::Update(FTimespan AllottedTime)
```

AST · строки 117–153

```
119 Если (Searching::FSearchContext* LocalSearchContext = SearchContext.Get())
121   Объявляет — double StartTime = FPlatformTime::Seconds();
123   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("[TEDS] FColumnsSearchNode Tick")
125   Если (SyncAction == ESyncActions::Refresh)
127     Объявляет — bool bIsDirty = false;
128     Перебор — for (FSearchQuery& Searcher : Searchers)
130       Объявляет — uint64 QueryHash = Storage.CalculateQueryTablesTopologyHash(Searcher.Query);
131       Записывает в bIsDirty значение bIsDirty || QueryHash != Searcher.Hash
132       Записывает в Searcher.Hash значение QueryHash
134     Если (bIsDirty)
136       Вызывает ResetSearch()
137       Записывает в LocalSearchContext->CurrentSearcher значение 0
141   Объявляет — double TimeBudget = AllottedTime.GetTotalSeconds();
142   Объявляет — double EndTime = FPlatformTime::Seconds();
143   Цикл с условием — while(LocalSearchContext->CurrentSearcher < Searchers.Num() && EndTime - StartTime < TimeBudget)
145     Вызывает RunSearch(*LocalSearchContext, Searchers[LocalSearchContext->CurrentSearcher])
146     Операция — LocalSearchContext->CurrentSearcher++
147     Записывает в EndTime значение FPlatformTime::Seconds()
148     Операция — Revision++
151   Обновляет TotalSearchTime операцией += с FTimespan::FromSeconds(EndTime - StartTime)
```

<a id="sym-239150"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 155 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Rows.GetRows()
```

<a id="sym-239151"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 160 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetMutableRows()
```

Границы Ctags · строки 160–163

```
162 Возвращает Rows
```

<a id="sym-239152"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CreateQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 165 · function

```
QueryHandle UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CreateQuery(const UScriptStruct * ColumnType,Queries::FConditions && Conditions)
```

AST · строки 165–187

```
167 Объявляет — using namespace UE::Editor::DataStorage::Queries;
169 Если (Conditions.IsEmpty())
171   Возвращает Storage.RegisterQuery( Select() .ReadOnly(ColumnType) .Compile())
176 Иначе
178   Объявляет — FEditorStorageQueryConditionCompileContext CompileContext(&Storage);
179   Вызывает Conditions.Compile(CompileContext)
181   Возвращает Storage.RegisterQuery( Select() .ReadOnly(ColumnType) .Where(MoveTemp(Conditions)) .Compile())
```

<a id="sym-239153"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 189 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch(const Searching::FSearchContext & Context,const FSearchQuery & Searcher)
```

AST · строки 189–237

```
191 Объявляет — using namespace UE::Editor::DataStorage;
192 Объявляет — using namespace UE::Editor::DataStorage::Queries;
194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("[TEDS] FColumnsSearchNode::RunSearch")
196 Объявляет — FConcurrentRowHandleSetCollector Collector;
198 Вызывает Storage.RunQuery(Searcher.Query, ERunQueryFlags::ParallelizeChunks | ERunQueryFlags::AutoBalanceParallelChunkProcessing, [&Context, &Searcher, &Collector](TQueryContext<RowBatchInfo> QueryContext) { if (const UScriptStruct* ColumnType = Searcher.ColumnType.Get(); ColumnType) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT( *FString::Printf(TEXT("[TEDS] FColumnsSearchNode query '%s'"), *ColumnType->GetFName().ToString())); int32 ColumnSize = ColumnType->GetCppStructOps() ? ColumnType->GetCppStructOps()->GetSize() : ColumnType->GetStructureSize(); FRowHandleArray Temp; // Run the compare on all columns in this batch and add the found results to the temp array. if (const char* ColumnData = reinterpret_cast<const char*>(QueryContext.GetColumnBatchAddress(ColumnType))) { TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FColumnsSearchNode query - Compare")); FString TempString; bool bReservedMemory = false; for (RowHandle Row : QueryContext.GetBatchRowHandles()) { if (Searcher.SearchFunction(Context, Searcher.Property, ColumnData, TempString)) { if (!bReservedMemory) { // Avoid reserving memory if there are no results. Temp.Reserve(QueryContext.GetBatchRowCount()); bReservedMemory = true; } Temp.Add(Row, FRowHandleArray::EFlags::IsUnique); } ColumnData += ColumnSize; } } Collector.Append(MoveTemp(Temp)); } })
236 Вызывает Collector.Collect(Rows)
```

<a id="sym-239154"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch::__anon96a6012a0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 201 · function

```
UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch::__anon96a6012a0202(TQueryContext<RowBatchInfo> QueryContext)
```

Лямбда AST · строки 201–234

```
200 Захват лямбды — [&Context, &Searcher, &Collector]
202 Если (const UScriptStruct* ColumnType = Searcher.ColumnType.Get(); ColumnType)
204   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT( *FString::Printf(TEXT("[TEDS] FColumnsSearchNode query '%s'"), *ColumnType->GetFName().ToString()))
207   Объявляет — int32 ColumnSize = ColumnType->GetCppStructOps() ? ColumnType->GetCppStructOps()->GetSize() : ColumnType->GetStructureSize();
209   Объявляет — FRowHandleArray Temp;
211   Если (const char* ColumnData = reinterpret_cast<const char*>(QueryContext.GetColumnBatchAddress(ColumnType)))
213     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FColumnsSearchNode query - Compare"))
215     Объявляет — FString TempString;
216     Объявляет — bool bReservedMemory = false;
217     Перебор — for (RowHandle Row : QueryContext.GetBatchRowHandles())
219       Если (Searcher.SearchFunction(Context, Searcher.Property, ColumnData, TempString))
221         Если (!bReservedMemory)
224           Вызывает Temp.Reserve(QueryContext.GetBatchRowCount())
225           Записывает в bReservedMemory значение true
227         Вызывает Temp.Add(Row, FRowHandleArray::EFlags::IsUnique)
229       Обновляет ColumnData операцией += с ColumnSize
232   Вызывает Collector.Append(MoveTemp(Temp))
```

<a id="sym-239155"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ResetSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsColumnsSearchNode.cpp, строка 239 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ResetSearch()
```

AST · строки 239–244

```
241 Записывает в TotalSearchTime значение 0
242 Вызывает Rows.Empty()
243 Операция — Revision++
```

<a id="sym-239156"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::FHierarchyRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 10 · function

```
UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::FHierarchyRowNode(ICoreProvider & Storage,FHierarchyHandle InHierarchyHandle,TSharedPtr<QueryStack::IRowNode> & InTopLevelRows,ESyncFlags InSyncFlags,EFilterFlags InFilterFlags)
```

AST · строки 10–22

```
16 Инициализирует — : TopLevelRows(InTopLevelRows) , Storage(Storage) , HierarchyHandle(InHierarchyHandle) , SyncFlags(InSyncFlags) , FilterFlags(InFilterFlags)
21 Пустое тело функции.
```

<a id="sym-239157"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 24 · function

```
QueryStack::INode::RevisionId UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRevision() const
```

AST · строки 24–27

```
26 Возвращает Revision
```

<a id="sym-239158"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 29 · function

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::Update(FTimespan AllottedTime)
```

AST · строки 29–71

```
31 Выбор ветви — switch (SyncFlags)
33   Ветка ESyncFlags::ParentRevisionDifferent
35     Если (TopLevelRows->GetRevision() != ParentRevision)
37       Вызывает Rows.Empty()
38       Вызывает RefreshInternal(Storage, Rows)
39       Операция — ++Revision
40       Записывает в ParentRevision значение TopLevelRows->GetRevision()
42     Выходит из ближайшего цикла или switch — break;
44   Ветка ESyncFlags::IncrementWhenDifferent
46     Объявляет — FRowHandleArray& TempArray = GetTempRowHandleArray();
47     Вызывает RefreshInternal(Storage, TempArray)
48     Вызывает TempArray.Sort()
49     Вызывает Rows.Sort()
50     Если (!TempArray.IsSame(Rows))
52       Записывает в Rows значение MoveTemp(TempArray)
53       Операция — ++Revision
54       Записывает в ParentRevision значение TopLevelRows->GetRevision()
56     Выходит из ближайшего цикла или switch — break;
58   Ветка ESyncFlags::Always
60     Вызывает Rows.Empty()
61     Вызывает RefreshInternal(Storage, Rows)
62     Операция — ++Revision
63     Записывает в ParentRevision значение TopLevelRows->GetRevision()
64     Выходит из ближайшего цикла или switch — break;
66   Ветка default
```

<a id="sym-239159"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 73 · function

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами TopLevelRows. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Callback(TopLevelRows)
```

<a id="sym-239160"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 78 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Rows.GetRows()
```

<a id="sym-239161"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 83 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetMutableRows()
```

Границы Ctags · строки 83–86

```
85 Возвращает Rows
```

<a id="sym-239162"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 88 · function

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal(ICoreProvider & InCoreProvider,FRowHandleArray & InRows) const
```

AST · строки 88–109

```
90 Вызывает InRows.Empty()
92 Объявляет — auto VisitFn = [&InRows, FilterFlags_ = FilterFlags](const ICoreProvider&, RowHandle ParentRow, RowHandle TargetRow) { if ((FilterFlags_ == EFilterFlags::OnlyIncludeChildRows) && (ParentRow == InvalidRowHandle)) { return; } InRows.Add(TargetRow); };
103 Объявляет — FRowHandleArrayView TopLevelRowsView = TopLevelRows->GetRows();
104 Перебор — for (RowHandle Row : TopLevelRowsView)
107   Вызывает Storage.WalkDepthFirst(HierarchyHandle, Row, VisitFn)
```

<a id="sym-239163"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal::__anon9e3a02920102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 93 · function

```
UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal::__anon9e3a02920102(const ICoreProvider&, RowHandle ParentRow, RowHandle TargetRow)
```

Лямбда AST · строки 93–100

```
92 Захват лямбды — [&InRows, FilterFlags_ = FilterFlags]
94 Если ((FilterFlags_ == EFilterFlags::OnlyIncludeChildRows) && (ParentRow == InvalidRowHandle))
96   Завершает вызов без значения
99 Вызывает InRows.Add(TargetRow)
```

<a id="sym-239164"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetTempRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsHierarchyNode.cpp, строка 111 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetTempRowHandleArray()
```

Границы Ctags · строки 111–115

```
113 Вызывает NewRows.Empty()
114 Возвращает NewRows
```

<a id="sym-239165"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::FQueryChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryChangeNotifyNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::FQueryChangeNotifyNode(TSharedPtr<IQueryNode> Parent,FOnQueryNodeChange ChangeEvent)
```

AST с фрагментами · строки 7–13

```
8 Инициализирует — : Parent(MoveTemp(Parent)) , OnChangeEvent(MoveTemp(ChangeEvent))
11 Вызывает checkf(Parent, TEXT("FQueryChangeNotifyNode requires that the parent is set."))
12 Вызывает checkf(OnChangeEvent.IsBound(), TEXT("FRowChangFQueryChangeNotifyNodeeNotifyNode requires a delegate."))
```

<a id="sym-239166"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryChangeNotifyNode.cpp, строка 15 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetRevision() const
```

Возвращает результат Parent->GetRevision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Parent->GetRevision()
```

<a id="sym-239167"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryChangeNotifyNode.cpp, строка 20 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Callback(Parent)
```

<a id="sym-239168"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryChangeNotifyNode.cpp, строка 25 · function

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetQuery() const
```

Возвращает результат Parent->GetQuery без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Parent->GetQuery()
```

<a id="sym-239169"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryChangeNotifyNode.cpp, строка 30 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::Update(FTimespan AllottedTime)
```

AST · строки 30–38

```
32 Объявляет — RevisionId CurrentRevision = Parent->GetRevision();
33 Если (CurrentRevision != CachedParentRevision)
35   Вызывает OnChangeEvent.Execute(Parent)
36   Записывает в CachedParentRevision значение CurrentRevision
```

<a id="sym-239170"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode(QueryHandle Query)
```

AST · строки 7–10

```
8 Инициализирует — : Query(Query)
9 Пустое тело функции.
```

<a id="sym-239171"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::SetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 12 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::SetQuery(QueryHandle InQuery)
```

AST · строки 12–16

```
14 Записывает в Query значение InQuery
15 Операция — Revision++
```

<a id="sym-239172"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 18 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetRevision() const
```

AST · строки 18–21

```
20 Возвращает Revision
```

<a id="sym-239173"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 23 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::Update(FTimespan AllottedTime)
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-239174"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 28 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::VisitParents(ParentListCallback Callback)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-239175"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryHandleNode.cpp, строка 33 · function

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetQuery() const
```

AST · строки 33–36

```
35 Возвращает Query
```

<a id="sym-239176"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::FQueryMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 11 · function

```
UE::Editor::DataStorage::QueryStack::FQueryMergeNode::FQueryMergeNode(ICoreProvider & InStorage,TConstArrayView<TSharedPtr<IQueryNode>> InParents)
```

AST · строки 11–22

```
12 Инициализирует — : Storage(InStorage)
14 Вызывает checkf(!InParents.IsEmpty(), TEXT("FQueryMergeNode requires at least one parent query."))
16 Вызывает Parents.Reserve(InParents.Num())
17 Перебор — for (const TSharedPtr<IQueryNode>& Parent : InParents)
19   Вызывает Parents.Emplace<FParentInfo>({ .Parent = Parent, .Revision = Parent->GetRevision()})
21 Вызывает Rebuild()
```

<a id="sym-239177"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::~FQueryMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 24 · function

```
UE::Editor::DataStorage::QueryStack::FQueryMergeNode::~FQueryMergeNode()
```

Передаёт управление Storage.UnregisterQuery с аргументами QueryHandle. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Storage.UnregisterQuery(QueryHandle)
```

<a id="sym-239178"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 29 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetRevision() const
```

AST · строки 29–32

```
31 Возвращает Revision
```

<a id="sym-239179"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 34 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Update(FTimespan AllottedTime)
```

AST · строки 34–52

```
36 Объявляет — bool bRebuild = false;
37 Перебор — for (FParentInfo& ParentInfo : Parents)
39   Объявляет — RevisionId ParentRevision = ParentInfo.Parent->GetRevision();
40   Если (ParentInfo.Revision != ParentRevision)
42     Записывает в bRebuild значение true
43     Записывает в ParentInfo.Revision значение ParentRevision
47 Если (bRebuild)
49   Вызывает Rebuild()
50   Операция — Revision++
```

<a id="sym-239180"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 54 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::VisitParents(ParentListCallback Callback)
```

AST · строки 54–60

```
56 Перебор — for (const FParentInfo& ParentInfo : Parents)
58   Вызывает Callback(ParentInfo.Parent)
```

<a id="sym-239181"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 62 · function

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetQuery() const
```

AST · строки 62–65

```
64 Возвращает QueryHandle
```

<a id="sym-239182"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Rebuild

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryMergeNode.cpp, строка 67 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Rebuild()
```

AST · строки 67–88

```
69 Вызывает Storage.UnregisterQuery(QueryHandle)
70 Записывает в QueryHandle значение InvalidQueryHandle
72 Объявляет — FQueryDescription FinalQueryDescription;
74 Объявляет — FText ErrorText;
76 Перебор — for (const FParentInfo& Parent : Parents)
78   Объявляет — FQueryDescription ParentQueryDescription = Storage.GetQueryDescription(Parent.Parent->GetQuery());
80   Если (!Queries::MergeQueries(FinalQueryDescription, ParentQueryDescription, &ErrorText))
82     Вызывает UE_LOGF(LogTedsQueryStack, Error, "Skipping Parent Query %ls due to error: %ls", *ParentQueryDescription.Callback.Name.ToString(), *ErrorText.ToString())
87 Записывает в QueryHandle значение Storage.RegisterQuery(MoveTemp(FinalQueryDescription))
```

<a id="sym-239183"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 9 · function

```
UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode(ICoreProvider & Storage)
```

AST · строки 9–12

```
10 Инициализирует — : Storage(Storage)
11 Пустое тело функции.
```

<a id="sym-239184"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 14 · function

```
UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode(ICoreProvider & Storage,UE::Editor::DataStorage::FQueryDescription Query)
```

AST · строки 14–18

```
15 Инициализирует — : QueryHandle(Storage.RegisterQuery(MoveTemp(Query))) , Storage(Storage)
17 Пустое тело функции.
```

<a id="sym-239185"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::~FQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 20 · function

```
UE::Editor::DataStorage::QueryStack::FQueryNode::~FQueryNode()
```

AST · строки 20–28

```
24 Если (UObjectInitialized() && !IsEngineExitRequested())
26   Вызывает Storage.UnregisterQuery(QueryHandle)
```

<a id="sym-239186"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::SetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 30 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::SetQuery(UE::Editor::DataStorage::FQueryDescription Query)
```

AST · строки 30–35

```
32 Вызывает Storage.UnregisterQuery(QueryHandle)
33 Записывает в QueryHandle значение Storage.RegisterQuery(MoveTemp(Query))
34 Операция — Revision++
```

<a id="sym-239187"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::ClearQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 37 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::ClearQuery()
```

AST · строки 37–45

```
39 Если (QueryHandle != InvalidQueryHandle)
41   Вызывает Storage.UnregisterQuery(QueryHandle)
42   Записывает в QueryHandle значение InvalidQueryHandle
43   Операция — Revision++
```

<a id="sym-239188"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 47 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FQueryNode::GetRevision() const
```

AST · строки 47–50

```
49 Возвращает Revision
```

<a id="sym-239189"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 52 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::Update(FTimespan AllottedTime)
```

AST · строки 52–55

```
53 Пустое тело функции.
```

<a id="sym-239190"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 57 · function

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::VisitParents(ParentListCallback Callback)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-239191"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryNode.cpp, строка 62 · function

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryNode::GetQuery() const
```

AST · строки 62–65

```
64 Возвращает QueryHandle
```

<a id="sym-239192"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 16 · function

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode(ICoreProvider & Storage,TSharedRef<IQueryNode> Query)
```

AST · строки 16–20

```
17 Инициализирует — : FRowQueryResultsNode(Storage, Query)
19 Вызывает UpdateSearchersList()
```

<a id="sym-239193"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 22 · function

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode(ICoreProvider & Storage,TSharedRef<IQueryNode> Query,ESyncActions SyncAction)
```

AST · строки 22–26

```
23 Инициализирует — : FRowQueryResultsNode(Storage, Query, SyncAction)
25 Вызывает UpdateSearchersList()
```

<a id="sym-239194"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::StartSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 28 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::StartSearch(FString SearchString)
```

AST · строки 28–40

```
30 Если (!SearchString.IsEmpty())
32   Записывает в bHasPendingSearch значение true
33   Записывает в SearchContext значение MakeUnique<Searching::FSearchContext>(MoveTemp(SearchString))
34   Вызывает ResetSearch()
36 Иначе
38   Вызывает ClearSearch()
```

<a id="sym-239195"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ClearSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 42 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ClearSearch()
```

AST · строки 42–46

```
44 Вызывает ResetSearch()
45 Вызывает SearchContext.Reset()
```

<a id="sym-239196"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::IsSearching

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 48 · function

```
bool UE::Editor::DataStorage::QueryStack::FQuerySearchNode::IsSearching() const
```

AST · строки 48–51

```
50 Возвращает SearchContext.IsValid() && bHasPendingSearch
```

<a id="sym-239197"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::GetQuerySearchTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 53 · function

```
FTimespan UE::Editor::DataStorage::QueryStack::FQuerySearchNode::GetQuerySearchTime() const
```

AST · строки 53–56

```
55 Возвращает TotalSearchTime
```

<a id="sym-239198"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::QueryUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 58 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::QueryUpdated()
```

AST · строки 58–65

```
60 Если (SearchContext.IsValid())
62   Записывает в bHasPendingSearch значение true
64 Вызывает UpdateSearchersList()
```

<a id="sym-239199"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 67 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RefreshInternal(FTimespan AllottedTime,FRowHandleArray & TargetRows)
```

AST · строки 67–82

```
69 Если (Searching::FSearchContext* LocalSearchContext = SearchContext.Get(); LocalSearchContext)
71   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("[TEDS] FQuerySearchNode Tick")
73   Объявляет — double StartTime = FPlatformTime::Seconds();
74   Вызывает RunSearch(*LocalSearchContext, TargetRows)
75   Объявляет — double EndTime = FPlatformTime::Seconds();
76   Записывает в TotalSearchTime значение FTimespan::FromSeconds(EndTime - StartTime)
78 Иначе
80   Вызывает FRowQueryResultsNode::RefreshInternal(AllottedTime, TargetRows)
```

<a id="sym-239200"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 84 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList()
```

AST · строки 84–128

```
87 Вызывает ResetSearch()
90 Объявляет — const FQueryDescription& Description = Storage.GetQueryDescription(QueryNode->GetQuery());
91 Вызывает Searchers.Reset()
93 Объявляет — auto AddSearcher = [](TArray<FSearchQuery>& InSearchers, const UScriptStruct* Column) { Searching::ListSearchableProperties(Column, [&InSearchers, Column](const FProperty* Property) { if (Searching::StringSearchFunction SearchFunction = Searching::CreateSearchFunction(Property)) { InSearchers.Add(FSearchQuery{ .SearchFunction = SearchFunction, .Property = Property, .ColumnType = Column, .ColumnSize = Column->GetCppStructOps() ? Column->GetCppStructOps()->GetSize() : Column->GetStructureSize() }); } }); };
110 Перебор — for (TWeakObjectPtr<const UScriptStruct> Column : Description.SelectionTypes)
112   Если (const UScriptStruct* ColumnPtr = Column.Get())
114     Вызывает AddSearcher(Searchers, ColumnPtr)
118 Перебор — for (const FDynamicColumnDescription& DynamicColumn : Description.DynamicSelectionTypes)
120   Если (DynamicColumn.TemplateType)
122     Если (const UScriptStruct* ColumnPtr = Storage.FindDynamicColumnType(*DynamicColumn.TemplateType, DynamicColumn.Identifier))
124       Вызывает AddSearcher(Searchers, ColumnPtr)
```

<a id="sym-239201"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList::__anon91804f7f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 94 · function

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList::__anon91804f7f0102(TArray<FSearchQuery>& InSearchers, const UScriptStruct* Column)
```

Лямбда AST · строки 94–108

```
93 Захват лямбды — []
95 Вызывает Searching::ListSearchableProperties(Column, [&InSearchers, Column](const FProperty* Property) { if (Searching::StringSearchFunction SearchFunction = Searching::CreateSearchFunction(Property)) { InSearchers.Add(FSearchQuery{ .SearchFunction = SearchFunction, .Property = Property, .ColumnType = Column, .ColumnSize = Column->GetCppStructOps() ? Column->GetCppStructOps()->GetSize() : Column->GetStructureSize() }); } })
```

<a id="sym-239202"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList::__anon91804f7f0102::__anon91804f7f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 97 · function

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList::__anon91804f7f0102::__anon91804f7f0202(const FProperty* Property)
```

Лямбда AST · строки 97–107

```
96 Захват лямбды — [&InSearchers, Column]
98 Если (Searching::StringSearchFunction SearchFunction = Searching::CreateSearchFunction(Property))
100   Вызывает InSearchers.Add(FSearchQuery{ .SearchFunction = SearchFunction, .Property = Property, .ColumnType = Column, .ColumnSize = Column->GetCppStructOps() ? Column->GetCppStructOps()->GetSize() : Column->GetStructureSize() })
```

<a id="sym-239203"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 130 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch(const Searching::FSearchContext & Context,FRowHandleArray & TargetRows)
```

AST · строки 130–194

```
132 Объявляет — using namespace UE::Editor::DataStorage;
133 Объявляет — using namespace UE::Editor::DataStorage::Queries;
135 Объявляет — FConcurrentRowHandleSetCollector Collector;
137 Вызывает Storage.RunQuery(QueryNode->GetQuery(), ERunQueryFlags::ParallelizeChunks | ERunQueryFlags::AutoBalanceParallelChunkProcessing | ERunQueryFlags::AllowBoundQueries | ERunQueryFlags::IgnoreActiveState, [this, &Context, &Collector](TQueryContext<RowBatchInfo> QueryContext) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TEXT("[TEDS] FQuerySearchNode query")); // Collect the column addresses. struct FInfo { const char* Address; const FSearchQuery& Searcher; }; TArray<FInfo, TInlineAllocator<InlineColumnCount>> ColumnInfo; ColumnInfo.Reserve(Searchers.Num()); for (const FSearchQuery& Searcher : Searchers) { if (const UScriptStruct* ColumnType = Searcher.ColumnType.Get(); ColumnType) { ColumnInfo.Add(FInfo { .Address = static_cast<const char*>(QueryContext.GetColumnBatchAddress(ColumnType)), .Searcher = Searcher }); } } FRowHandleArray Temp; FString TempString; bool bReservedMemory = false; for (RowHandle Row : QueryContext.GetBatchRowHandles()) { // Compare data on current row. for (const FInfo& Info : ColumnInfo) { if (Info.Searcher.SearchFunction(Context, Info.Searcher.Property, Info.Address, TempString)) { if (!bReservedMemory) { // Avoid reserving memory if there are no results. Temp.Reserve(QueryContext.GetBatchRowCount()); bReservedMemory = true; } Temp.Add(Row, FRowHandleArray::EFlags::IsUnique); break; // Make sure each row is only added once. } } // Move to next row for (FInfo& Info : ColumnInfo) { Info.Address += Info.Searcher.ColumnSize; } } Collector.Append(MoveTemp(Temp)); })
192 Вызывает Collector.Collect(TargetRows)
193 Записывает в bHasPendingSearch значение false
```

<a id="sym-239204"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch::__anon91804f7f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 141 · function

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch::__anon91804f7f0302(TQueryContext<RowBatchInfo> QueryContext)
```

Лямбда AST · строки 141–190

```
140 Захват лямбды — [this, &Context, &Collector]
142 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TEXT("[TEDS] FQuerySearchNode query"))
145 Операция — struct FInfo { const char* Address; const FSearchQuery& Searcher; }
146 Объявляет — TArray<FInfo, TInlineAllocator<InlineColumnCount>> ColumnInfo;
147 Вызывает ColumnInfo.Reserve(Searchers.Num())
148 Перебор — for (const FSearchQuery& Searcher : Searchers)
150   Если (const UScriptStruct* ColumnType = Searcher.ColumnType.Get(); ColumnType)
152     Вызывает ColumnInfo.Add(FInfo { .Address = static_cast<const char*>(QueryContext.GetColumnBatchAddress(ColumnType)), .Searcher = Searcher })
160 Объявляет — FRowHandleArray Temp;
161 Объявляет — FString TempString;
162 Объявляет — bool bReservedMemory = false;
164 Перебор — for (RowHandle Row : QueryContext.GetBatchRowHandles())
167   Перебор — for (const FInfo& Info : ColumnInfo)
169     Если (Info.Searcher.SearchFunction(Context, Info.Searcher.Property, Info.Address, TempString))
171       Если (!bReservedMemory)
174         Вызывает Temp.Reserve(QueryContext.GetBatchRowCount())
175         Записывает в bReservedMemory значение true
177       Вызывает Temp.Add(Row, FRowHandleArray::EFlags::IsUnique)
178       Выходит из ближайшего цикла или switch — break;
183   Перебор — for (FInfo& Info : ColumnInfo)
185     Обновляет Info.Address операцией += с Info.Searcher.ColumnSize
189 Вызывает Collector.Append(MoveTemp(Temp))
```

<a id="sym-239205"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ResetSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQuerySearchNode.cpp, строка 196 · function

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ResetSearch()
```

AST · строки 196–202

```
198 Записывает в TotalSearchTime значение 0
199 Записывает в TopologyHash значение 0
200 Вызывает Rows.Empty()
201 Операция — Revision++
```

<a id="sym-239206"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::~FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 14 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::~FExecutorBase()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239207"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetStackName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 16 · function

```
const FName & UE::Editor::DataStorage::QueryStack::FExecutorBase::GetStackName() const
```

Границы Ctags · строки 16–19

```
18 Возвращает StackName
```

<a id="sym-239208"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 21 · function

```
TSharedPtr<const INode> UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode() const
```

AST · строки 21–24

```
23 Возвращает RootNode
```

<a id="sym-239209"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 26 · function

```
TSharedPtr<INode> UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode()
```

AST · строки 26–29

```
28 Возвращает RootNode
```

<a id="sym-239210"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 31 · function

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase(const FName & InStackName,TSharedPtr<INode> InRootNode)
```

AST · строки 31–36

```
32 Инициализирует — : RootNode(MoveTemp(InRootNode)) , StackName(InStackName)
35 Вызывает checkf(RootNode, TEXT("Root node for Query Stack executor '%s' can't be a nullptr. "), *StackName.ToString())
```

<a id="sym-239211"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FullUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 38 · function

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::FullUpdate()
```

AST · строки 38–42

```
40 Вызывает checkf(RootNode, TEXT("Root node for Query Stack executor '%s' cannot be a nullptr for a full update."), *StackName.ToString())
41 Вызывает FullNodeUpdate(StackName, RootNode)
```

<a id="sym-239212"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 44 · function

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate(const FName & StackName,const TSharedPtr<INode> & Node)
```

AST · строки 44–54

```
46 Вызывает Node->VisitParents( [&Node, &StackName](TSharedPtr<INode> Parent) { checkf(Parent, TEXT("Parent node for Query Stack executor '%s' cannot be a nullptr for a full update."), *StackName.ToString()); checkf(Parent != Node, TEXT("Parent node for Query Stack executor '%s' cannot be itself for a full update."), *StackName.ToString()); FullNodeUpdate(StackName, Parent); })
53 Вызывает Node->Update(INode::UnlimitedTime)
```

<a id="sym-239213"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate::__anon85fd19680102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 48 · function

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate::__anon85fd19680102(TSharedPtr<INode> Parent)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [&Node, &StackName]
49 Вызывает checkf(Parent, TEXT("Parent node for Query Stack executor '%s' cannot be a nullptr for a full update."), *StackName.ToString())
50 Вызывает checkf(Parent != Node, TEXT("Parent node for Query Stack executor '%s' cannot be itself for a full update."), *StackName.ToString())
51 Вызывает FullNodeUpdate(StackName, Parent)
```

<a id="sym-239214"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 56 · function

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedUpdate(FTimespan AllottedTime)
```

AST · строки 56–60

```
58 Вызывает checkf(RootNode, TEXT("Root node for Query Stack executor '%s' cannot be a nullptr for a timed update."), *StackName.ToString())
59 Вызывает TimedNodeUpdate(StackName, RootNode, FPlatformTime::Cycles64(), AllottedTime)
```

<a id="sym-239215"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 62 · function

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate(const FName & StackName,const TSharedPtr<INode> & Node,uint64 StartTime,FTimespan AllottedTime)
```

AST · строки 62–76

```
64 Вызывает Node->VisitParents( [&Node, &StackName, StartTime, AllottedTime](TSharedPtr<INode> Parent) { checkf(Parent, TEXT("Parent node for Query Stack executor '%s' cannot be a nullptr for a timed update."), *StackName.ToString()); checkf(Parent != Node, TEXT("Parent node for Query Stack executor '%s' cannot be itself for a timed update."), *StackName.ToString()); TimedNodeUpdate(StackName, Parent, StartTime, AllottedTime); })
71 Объявляет — FTimespan Duration(FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime)));
72 Если (Duration < AllottedTime)
74   Вызывает Node->Update(AllottedTime - Duration)
```

<a id="sym-239216"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate::__anon85fd19680202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 66 · function

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate::__anon85fd19680202(TSharedPtr<INode> Parent)
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [&Node, &StackName, StartTime, AllottedTime]
67 Вызывает checkf(Parent, TEXT("Parent node for Query Stack executor '%s' cannot be a nullptr for a timed update."), *StackName.ToString())
68 Вызывает checkf(Parent != Node, TEXT("Parent node for Query Stack executor '%s' cannot be itself for a timed update."), *StackName.ToString())
69 Вызывает TimedNodeUpdate(StackName, Parent, StartTime, AllottedTime)
```

<a id="sym-239217"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 84 · function

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode,ICoreProvider::ECooperativeTaskPriority InPriority)
```

AST · строки 84–98

```
86 Инициализирует — : FExecutorBase(InStackName, MoveTemp(InRootNode)) , DataStorage(&InDataStorage) , Priority(InPriority)
90 Если (RootNode)
92   Вызывает DataStorage->RegisterCooperativeUpdate(StackName, InPriority, [this](FTimespan AllottedTime) { TimedUpdate(AllottedTime); })
```

<a id="sym-239218"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor::__anon85fd19680302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 94 · function

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor::__anon85fd19680302(FTimespan AllottedTime)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [this]
95 Вызывает TimedUpdate(AllottedTime)
```

<a id="sym-239219"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::~FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 100 · function

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::~FCooperativeExecutor()
```

AST · строки 100–106

```
102 Если (RootNode && DataStorage)
104   Вызывает DataStorage->UnregisterCooperativeUpdate(StackName)
```

<a id="sym-239220"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 108 · function

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor(FCooperativeExecutor && Rhs)
```

AST · строки 108–124

```
109 Инициализирует — : FExecutorBase(Rhs.StackName, MoveTemp(Rhs.RootNode)) , DataStorage(std::exchange(Rhs.DataStorage, nullptr)) , Priority(Rhs.Priority)
113 Если (RootNode && DataStorage)
116   Вызывает DataStorage->UnregisterCooperativeUpdate(StackName)
118   Вызывает DataStorage->RegisterCooperativeUpdate(StackName, Priority, [this](FTimespan AllottedTime) { TimedUpdate(AllottedTime); })
```

<a id="sym-239221"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor::__anon85fd19680402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 120 · function

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor::__anon85fd19680402(FTimespan AllottedTime)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Вызывает TimedUpdate(AllottedTime)
```

<a id="sym-239222"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 126 · function

```
FCooperativeExecutor & UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::operator =(FCooperativeExecutor && Rhs)
```

Границы Ctags · строки 126–134

```
128 Если (this != &Rhs)
130   Вызывает this->~FCooperativeExecutor()
131   Операция — new(this) FCooperativeExecutor(MoveTemp(Rhs))
133 Возвращает *this
```

<a id="sym-239223"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 142 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode)
```

AST · строки 142–150

```
143 Инициализирует — : FExecutorBase(InStackName, MoveTemp(InRootNode)) , DataStorage(&InDataStorage)
146 Если (RootNode)
148   Записывает в Delegate значение DataStorage->OnUpdate().AddRaw(this, &FOnUpdateExecutor::OnUpdate)
```

<a id="sym-239224"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::~FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 152 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::~FOnUpdateExecutor()
```

AST · строки 152–159

```
154 Если (DataStorage)
156   Вызывает DataStorage->OnUpdate().Remove(Delegate)
158 Вызывает Delegate.Reset()
```

<a id="sym-239225"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 161 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor(FOnUpdateExecutor && Rhs)
```

AST · строки 161–172

```
162 Инициализирует — : FExecutorBase(Rhs.StackName, MoveTemp(Rhs.RootNode)) , DataStorage(std::exchange(Rhs.DataStorage, nullptr))
165 Если (RootNode && DataStorage)
167   Вызывает DataStorage->OnUpdate().Remove(Rhs.Delegate)
168   Вызывает Rhs.Delegate.Reset()
170   Записывает в Delegate значение DataStorage->OnUpdate().AddRaw(this, &FOnUpdateExecutor::OnUpdate)
```

<a id="sym-239226"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 174 · function

```
FOnUpdateExecutor & UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::operator =(FOnUpdateExecutor && Rhs)
```

Границы Ctags · строки 174–182

```
176 Если (this != &Rhs)
178   Вызывает this->~FOnUpdateExecutor()
179   Операция — new(this) FOnUpdateExecutor(MoveTemp(Rhs))
181 Возвращает *this
```

<a id="sym-239227"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::OnUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 184 · function

```
void UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::OnUpdate()
```

Передаёт управление FullUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает FullUpdate()
```

<a id="sym-239228"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 195 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode)
```

AST · строки 195–203

```
196 Инициализирует — : FExecutorBase(InStackName, MoveTemp(InRootNode)) , DataStorage(&InDataStorage)
199 Если (RootNode)
201   Записывает в Delegate значение DataStorage->OnUpdateCompleted().AddRaw(this, &FOnUpdateCompletedExecutor::OnUpdateCompleted)
```

<a id="sym-239229"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::~FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 205 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::~FOnUpdateCompletedExecutor()
```

AST · строки 205–212

```
207 Если (DataStorage)
209   Вызывает DataStorage->OnUpdateCompleted().Remove(Delegate)
211 Вызывает Delegate.Reset()
```

<a id="sym-239230"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 214 · function

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor(FOnUpdateCompletedExecutor && Rhs)
```

AST · строки 214–225

```
215 Инициализирует — : FExecutorBase(Rhs.StackName, MoveTemp(Rhs.RootNode)) , DataStorage(std::exchange(Rhs.DataStorage, nullptr))
218 Если (RootNode && DataStorage)
220   Вызывает DataStorage->OnUpdateCompleted().Remove(Rhs.Delegate)
221   Вызывает Rhs.Delegate.Reset()
223   Записывает в Delegate значение DataStorage->OnUpdateCompleted().AddRaw(this, &FOnUpdateCompletedExecutor::OnUpdateCompleted)
```

<a id="sym-239231"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 227 · function

```
FOnUpdateCompletedExecutor & UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::operator =(FOnUpdateCompletedExecutor && Rhs)
```

Границы Ctags · строки 227–235

```
229 Если (this != &Rhs)
231   Вызывает this->~FOnUpdateCompletedExecutor()
232   Операция — new(this) FOnUpdateCompletedExecutor(MoveTemp(Rhs))
234 Возвращает *this
```

<a id="sym-239232"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::OnUpdateCompleted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 237 · function

```
void UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::OnUpdateCompleted()
```

Передаёт управление FullUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает FullUpdate()
```

<a id="sym-239233"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 248 · function

```
UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor(const FName & StackName,TSharedPtr<INode> RootNode)
```

AST · строки 248–251

```
249 Инициализирует — : FExecutorBase(StackName, MoveTemp(RootNode))
250 Пустое тело функции.
```

<a id="sym-239234"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 253 · function

```
void UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::Update(FTimespan AllottedTime)
```

AST · строки 253–259

```
255 Если (RootNode)
257   Вызывает TimedUpdate(AllottedTime)
```

<a id="sym-239235"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 267 · function

```
UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor(const FName & StackName,TSharedPtr<INode> RootNode)
```

AST · строки 267–270

```
268 Инициализирует — : FExecutorBase(StackName, MoveTemp(RootNode))
269 Пустое тело функции.
```

<a id="sym-239236"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackExecutor.cpp, строка 272 · function

```
void UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::Update()
```

AST · строки 272–278

```
274 Если (RootNode)
276   Вызывает FullUpdate()
```

<a id="sym-239237"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogTedsQueryStack)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-239238"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsQueryStackLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTedsQueryStack,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-239239"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode(FRowHandleArray Rows)
```

AST · строки 7–10

```
8 Инициализирует — : Rows(MoveTemp(Rows))
9 Пустое тело функции.
```

<a id="sym-239240"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::MarkDirty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 12 · function

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::MarkDirty()
```

AST · строки 12–15

```
14 Операция — Revision++
```

<a id="sym-239241"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 17 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRevision() const
```

AST · строки 17–20

```
19 Возвращает Revision
```

<a id="sym-239242"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 22 · function

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::Update(FTimespan AllottedTime)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-239243"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 26 · function

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::VisitParents(ParentListCallback Callback)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-239244"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 30 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Rows.GetRows()
```

<a id="sym-239245"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowArrayNode.cpp, строка 35 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetMutableRows()
```

Границы Ctags · строки 35–38

```
37 Возвращает Rows
```

<a id="sym-239246"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::FRowChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::FRowChangeNotifyNode(TSharedPtr<IRowNode> ParentNode,FOnRowNodeChange ChangeEvent)
```

AST с фрагментами · строки 7–13

```
8 Инициализирует — : Parent(MoveTemp(ParentNode)) , OnChangeEvent(MoveTemp(ChangeEvent))
11 Вызывает checkf(Parent, TEXT("FRowChangeNotifyNode requires that the parent is set."))
12 Вызывает checkf(OnChangeEvent.IsBound(), TEXT("FRowChangeNotifyNode requires a delegate."))
```

<a id="sym-239247"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 15 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRevision() const
```

Возвращает результат Parent->GetRevision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Parent->GetRevision()
```

<a id="sym-239248"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 20 · function

```
void UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Callback(Parent)
```

<a id="sym-239249"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 25 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRows() const
```

Возвращает результат Parent->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Parent->GetRows()
```

<a id="sym-239250"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 30 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetMutableRows()
```

Возвращает результат Parent->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает Parent->GetMutableRows()
```

<a id="sym-239251"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowChangeNotifyNode.cpp, строка 35 · function

```
void UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::Update(FTimespan AllottedTime)
```

AST · строки 35–43

```
37 Объявляет — RevisionId CurrentRevision = Parent->GetRevision();
38 Если (CurrentRevision != CachedParentRevision)
40   Вызывает OnChangeEvent.Execute(Parent)
41   Записывает в CachedParentRevision значение CurrentRevision
```

<a id="sym-239252"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::FRowCopyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowCopyNode::FRowCopyNode(TSharedPtr<IRowNode> InParent)
```

AST · строки 7–11

```
8 Инициализирует — : Parent(MoveTemp(InParent))
10 Вызывает Rows.Append(Parent->GetRows())
```

<a id="sym-239253"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 13 · function

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::Reset()
```

AST · строки 13–18

```
15 Вызывает Rows.Empty()
16 Вызывает Rows.Append(Parent->GetRows())
17 Операция — Revision++
```

<a id="sym-239254"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 20 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRevision() const
```

AST · строки 20–23

```
22 Возвращает Revision
```

<a id="sym-239255"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 25 · function

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::Update(FTimespan AllottedTime)
```

AST · строки 25–32

```
27 Если (Parent->GetRevision() != ParentRevision)
29   Вызывает Reset()
30   Записывает в ParentRevision значение Parent->GetRevision()
```

<a id="sym-239256"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 34 · function

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Callback(Parent)
```

<a id="sym-239257"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 39 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Rows.GetRows()
```

<a id="sym-239258"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowCopyNode.cpp, строка 44 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetMutableRows()
```

Границы Ctags · строки 44–47

```
46 Возвращает Rows
```

<a id="sym-239259"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 7 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Rows.GetRows()
```

<a id="sym-239260"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 12 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetMutableRows()
```

Границы Ctags · строки 12–15

```
14 Возвращает Rows
```

<a id="sym-239261"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 17 · function

```
IRowNode::RevisionId UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRevision() const
```

AST · строки 17–20

```
19 Возвращает Revision
```

<a id="sym-239262"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 22 · function

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::Update(FTimespan AllottedTime)
```

AST · строки 22–32

```
24 Если (CachedParentRevisionID != ParentRowNode->GetRevision())
26   Вызывает Rows.Reset()
27   Вызывает Storage->FilterRowsBy(Rows, ParentRowNode->GetRows(), Options, Filter)
29   Операция — ++Revision
30   Записывает в CachedParentRevisionID значение ParentRowNode->GetRevision()
```

<a id="sym-239263"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 34 · function

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами ParentRowNode. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Callback(ParentRowNode)
```

<a id="sym-239264"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::ForceRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowFilterNode.cpp, строка 39 · function

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::ForceRefresh()
```

Выполняет присваивание CachedParentRevisionID из UninitializedRevisionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в CachedParentRevisionID значение UninitializedRevisionId
```

<a id="sym-239265"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::FRowHandleSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::FRowHandleSortNode(TSharedPtr<IRowNode> InParent)
```

AST · строки 7–13

```
8 Инициализирует — : Parent(MoveTemp(InParent))
10 Объявляет — FRowHandleArray& ParentRows = Parent->GetMutableRows();
11 Вызывает ParentRows.Sort()
12 Записывает в ParentRevision значение Parent->GetRevision()
```

<a id="sym-239266"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 15 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRevision() const
```

AST · строки 15–18

```
17 Возвращает ParentRevision
```

<a id="sym-239267"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 20 · function

```
void UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::Update(FTimespan AllottedTime)
```

AST · строки 20–27

```
22 Если (Parent->GetRevision() != ParentRevision)
24   Вызывает Parent->GetMutableRows().Sort()
25   Записывает в ParentRevision значение Parent->GetRevision()
```

<a id="sym-239268"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 29 · function

```
void UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Callback(Parent)
```

<a id="sym-239269"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 34 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRows() const
```

Возвращает результат Parent->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Parent->GetRows()
```

<a id="sym-239270"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowHandleSortNode.cpp, строка 39 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetMutableRows()
```

Возвращает результат Parent->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает Parent->GetMutableRows()
```

<a id="sym-239271"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::FRowMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 8 · function

```
UE::Editor::DataStorage::QueryStack::FRowMergeNode::FRowMergeNode(TConstArrayView<TSharedPtr<IRowNode>> InParents,EMergeApproach InMergeApproach)
```

AST · строки 8–16

```
9 Инициализирует — : MergeApproach(InMergeApproach)
11 Перебор — for (const TSharedPtr<IRowNode>& Parent : InParents)
13   Вызывает Parents.Emplace<FParentInfo>({ .Parent = Parent, .Revision = Parent->GetRevision()})
15 Вызывает Merge()
```

<a id="sym-239272"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 18 · function

```
IRowNode::RevisionId UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRevision() const
```

AST · строки 18–21

```
20 Возвращает Revision
```

<a id="sym-239273"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 23 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::Update(FTimespan AllottedTime)
```

AST · строки 23–41

```
25 Объявляет — bool bRebuild = false;
26 Перебор — for (FParentInfo& ParentInfo : Parents)
28   Объявляет — RevisionId ParentRevision = ParentInfo.Parent->GetRevision();
29   Если (ParentInfo.Revision != ParentRevision)
31     Записывает в bRebuild значение true
32     Записывает в ParentInfo.Revision значение ParentRevision
36 Если (bRebuild)
38   Вызывает Merge()
39   Операция — Revision++
```

<a id="sym-239274"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 43 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::VisitParents(ParentListCallback Callback)
```

AST · строки 43–49

```
45 Перебор — for (const FParentInfo& ParentInfo : Parents)
47   Вызывает Callback(ParentInfo.Parent)
```

<a id="sym-239275"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 51 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Rows.GetRows()
```

<a id="sym-239276"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 56 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetMutableRows()
```

Границы Ctags · строки 56–59

```
58 Возвращает Rows
```

<a id="sym-239277"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::Merge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMergeNode.cpp, строка 61 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::Merge()
```

AST · строки 61–94

```
63 Вызывает Rows.Reset()
65 Объявляет — int32 TotalCount = 0;
66 Перебор — for (FParentInfo& Parent : Parents)
68   Обновляет TotalCount операцией += с Parent.Parent->GetRows().Num()
70 Вызывает Rows.Reserve(TotalCount)
72 Перебор — for (FParentInfo& Parent : Parents)
74   Вызывает Rows.Append(Parent.Parent->GetRows())
77 Выбор ветви — switch (MergeApproach)
79   Ветка EMergeApproach::Append
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EMergeApproach::Sorted
82     Вызывает Rows.Sort()
83     Выходит из ближайшего цикла или switch — break;
84   Ветка EMergeApproach::Unique
85     Вызывает Rows.MakeUnique()
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EMergeApproach::Repeating
88     Вызывает Rows.ReduceToDuplicates()
89     Выходит из ближайшего цикла или switch — break;
90   Ветка default
91     Вызывает checkf(false, TEXT("Unexpected merge type in FQueryStack_RowMerge."))
92     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239278"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 10 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParentNode,TSharedPtr<IQueryNode> InQueryNode)
```

AST · строки 10–19

```
12 Инициализирует — : QueryNode(MoveTemp(InQueryNode)) , ParentNode(MoveTemp(InParentNode)) , Storage(InStorage)
16 Вызывает checkf(ParentNode, TEXT("FRowMonitorNode requires a valid ParentNode."))
17 Вызывает UpdateColumnsFromQuery()
18 Вызывает UpdateMonitoredColumns()
```

<a id="sym-239279"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 21 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParentNode,TArray<TObjectPtr<const UScriptStruct>> InColumns)
```

AST · строки 21–29

```
23 Инициализирует — : MonitoredColumns(MoveTemp(InColumns)) , ParentNode(MoveTemp(InParentNode)) , Storage(InStorage)
27 Вызывает checkf(ParentNode, TEXT("FRowMonitorNode requires a valid ParentNode."))
28 Вызывает UpdateMonitoredColumns()
```

<a id="sym-239280"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 31 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IQueryNode> InQueryNode,TSharedPtr<IRowNode> InParentNode,TArray<TObjectPtr<const UScriptStruct>> InMonitoredColumns)
```

AST · строки 31–43

```
34 Инициализирует — : MonitoredColumns(MoveTemp(InMonitoredColumns)) , QueryNode(MoveTemp(InQueryNode)) , ParentNode(MoveTemp(InParentNode)) , Storage(InStorage) , bFixedColumns(true)
40 Вызывает checkf(ParentNode, TEXT("FRowMonitorNode requires a valid ParentNode."))
41 Вызывает UpdateColumnsFromQuery()
42 Вызывает UpdateMonitoredColumns()
```

<a id="sym-239281"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::~FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 45 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::~FRowMonitorNode()
```

AST · строки 45–51

```
47 Перебор — for (QueryHandle Observer : Observers)
49   Вызывает Storage.UnregisterQuery(Observer)
```

<a id="sym-239282"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 53 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRevision() const
```

AST · строки 53–56

```
55 Возвращает Revision
```

<a id="sym-239283"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 58 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::Update(FTimespan AllottedTime)
```

AST · строки 58–107

```
60 Если (QueryNode && QueryNode->GetRevision() != QueryRevision)
62   Вызывает UpdateColumnsFromQuery()
63   Вызывает UpdateMonitoredColumns()
64   Операция — Revision++
67 Объявляет — bool MergeChanges = true;
68 Если (ParentNode && ParentNode->GetRevision() != ParentRevision)
70   Записывает в ParentRevision значение ParentNode->GetRevision()
71   Операция — Revision++
72   Записывает в MergeChanges значение false
75 Если (MergeChanges && (!AddedRows.IsEmpty() || !RemovedRows.IsEmpty()))
77   Вызывает AddedRows.Sort()
78   Вызывает AddedRows.MakeUnique()
80   Вызывает RemovedRows.Sort()
81   Вызывает RemovedRows.MakeUnique()
83   Вызывает ResolveRemovedRows()
85   Если (ParentNode)
87     Объявляет — FRowHandleArray& TargetRows = ParentNode->GetMutableRows();
88     Вызывает TargetRows.SortedMerge(AddedRows)
89     Вызывает TargetRows.Remove(RemovedRows.GetRows())
92   Если (!AddedRows.IsEmpty())
94     Вызывает RowsAddedEvent.Broadcast(AddedRows.GetRows())
97   Если (!RemovedRows.IsEmpty())
99     Вызывает RowsRemovedEvent.Broadcast(RemovedRows.GetRows())
102   Вызывает AddedRows.Empty()
103   Вызывает RemovedRows.Empty()
105   Операция — Revision++
```

<a id="sym-239284"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 109 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::VisitParents(ParentListCallback Callback)
```

AST · строки 109–116

```
111 Если (QueryNode)
113   Вызывает Callback(QueryNode)
115 Вызывает Callback(ParentNode)
```

<a id="sym-239285"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 118 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRows() const
```

Возвращает результат ParentNode->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ParentNode->GetRows()
```

<a id="sym-239286"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 123 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetMutableRows()
```

Возвращает результат ParentNode->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает ParentNode->GetMutableRows()
```

<a id="sym-239287"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 128 · function

```
FRowMonitorNode::FOnRowsChanged & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsAdded()
```

Границы Ctags · строки 128–131

```
130 Возвращает RowsAddedEvent
```

<a id="sym-239288"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 133 · function

```
FRowMonitorNode::FOnRowsChanged & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsRemoved()
```

Границы Ctags · строки 133–136

```
135 Возвращает RowsRemovedEvent
```

<a id="sym-239289"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateColumnsFromQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 138 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateColumnsFromQuery()
```

AST · строки 138–207

```
140 Объявляет — using namespace UE::Editor::DataStorage::Queries;
142 Если (!bFixedColumns)
144   Если (QueryNode)
146     Объявляет — TSet<TObjectPtr<const UScriptStruct>> LocalColumns;
148     Объявляет — const FQueryDescription& Query = Storage.GetQueryDescription(QueryNode->GetQuery());
150     Объявляет — const FConditions* Conditions = Query.Conditions.GetPtrOrNull();
151     Объявляет — TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ComplexConditionColumns;
152     Если (Conditions && !Conditions->IsEmpty())
154       Записывает в ComplexConditionColumns значение Conditions->GetColumns()
157     Вызывает LocalColumns.Reserve(Query.SelectionTypes.Num() + Query.ConditionOperators.Num() + ComplexConditionColumns.Num())
160     Перебор — for (const TWeakObjectPtr<const UScriptStruct>& SelectionColumn : Query.SelectionTypes)
162       Если (const UScriptStruct* SelectionColumnPtr = SelectionColumn.Get())
164         Вызывает LocalColumns.Add(SelectionColumnPtr)
169     Объявляет — int32 NumConditions = Query.ConditionOperators.Num();
170     Цикл — for (int32 Index = 0; Index < NumConditions; ++Index)
172       Объявляет — FQueryDescription::EOperatorType Type = Query.ConditionTypes[Index];
173       Если (Type == FQueryDescription::EOperatorType::SimpleAll || Type == FQueryDescription::EOperatorType::SimpleAny)
176         Если (const UScriptStruct* ConditionColumn = Query.ConditionOperators[Index].Type.Get())
178           Вызывает LocalColumns.Add(ConditionColumn)
184     Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : ComplexConditionColumns)
186       Если (const UScriptStruct* ColumnType = Column.Get())
188         Вызывает LocalColumns.Add(ColumnType)
192     Вызывает MonitoredColumns.Empty()
193     Вызывает MonitoredColumns.Reserve(LocalColumns.Num())
194     Перебор — for (TObjectPtr<const UScriptStruct>& Column : LocalColumns)
196       Вызывает MonitoredColumns.Add(Column)
199     Записывает в QueryRevision значение QueryNode->GetRevision()
201   Иначе
203     Вызывает MonitoredColumns.Empty()
204     Записывает в QueryRevision значение UninitializedRevisionId
```

<a id="sym-239290"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 209 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns()
```

AST · строки 209–287

```
211 Объявляет — using namespace UE::Editor::DataStorage::Queries;
213 Объявляет — static FName Name = FName("QueryStack Row Monitor node");
215 Перебор — for (QueryHandle Observer : Observers)
217   Вызывает Storage.UnregisterQuery(Observer)
220 Вызывает Observers.Reset(MonitoredColumns.Num() * 2)
222 Если (QueryNode)
224   Объявляет — auto OnAdd = [this](const FQueryDescription&, IQueryContext& Context) { AddedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); };
228   Объявляет — auto OnRemove = [this](const FQueryDescription&, IQueryContext& Context) { RemovedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); };
233   Объявляет — const FQueryDescription& QueryBase = Storage.GetQueryDescription(QueryNode->GetQuery());
235   Перебор — for (const TObjectPtr<const UScriptStruct>& Column : MonitoredColumns)
237     Объявляет — FString OnAddName = TEXT("QueryStack Row Monitor node: OnAdd - ");
238     Вызывает Column->GetFName().AppendString(OnAddName)
239     Объявляет — FString OnRemoveName = TEXT("QueryStack Row Monitor node: OnRemove - ");
240     Вызывает Column->GetFName().AppendString(OnRemoveName)
242     Объявляет — FQueryDescription OnAddObserver = QueryBase;
243     Записывает в OnAddObserver.Callback.Name значение FName(OnAddName)
244     Записывает в OnAddObserver.Callback.Type значение EQueryCallbackType::ObserveAdd
245     Записывает в OnAddObserver.Callback.ExecutionMode значение EExecutionMode::GameThread
246     Записывает в OnAddObserver.Callback.Function значение OnAdd
247     Записывает в OnAddObserver.Callback.MonitoredType значение Column
248     Вызывает Observers.Add(Storage.RegisterQuery(MoveTemp(OnAddObserver)))
250     Объявляет — FQueryDescription OnRemoveObserver = QueryBase;
251     Записывает в OnRemoveObserver.Callback.Name значение FName(OnRemoveName)
252     Записывает в OnRemoveObserver.Callback.Type значение EQueryCallbackType::ObserveRemove
253     Записывает в OnRemoveObserver.Callback.ExecutionMode значение EExecutionMode::GameThread
254     Записывает в OnRemoveObserver.Callback.Function значение OnRemove
255     Записывает в OnRemoveObserver.Callback.MonitoredType значение Column
256     Вызывает Observers.Add(Storage.RegisterQuery(MoveTemp(OnRemoveObserver)))
259 Иначе
261   Объявляет — auto OnAdd = [this](IQueryContext& Context) { AddedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); };
265   Объявляет — auto OnRemove = [this](IQueryContext& Context) { RemovedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); };
270   Перебор — for (const TObjectPtr<const UScriptStruct>& Column : MonitoredColumns)
272     Объявляет — FString OnAddName = TEXT("QueryStack Row Monitor node: OnAdd - ");
273     Вызывает Column->GetFName().AppendString(OnAddName)
274     Объявляет — FString OnRemoveName = TEXT("QueryStack Row Monitor node: OnRemove - ");
275     Вызывает Column->GetFName().AppendString(OnRemoveName)
277     Вызывает Observers.Add(Storage.RegisterQuery(Select(FName(OnAddName), FObserver(FObserver::EEvent::Add, Column.Get()) .SetExecutionMode(EExecutionMode::GameThread), OnAdd) .Compile()))
281     Вызывает Observers.Add(Storage.RegisterQuery(Select(FName(OnRemoveName), FObserver(FObserver::EEvent::Remove, Column.Get()) .SetExecutionMode(EExecutionMode::GameThread), OnRemove) .Compile()))
```

<a id="sym-239291"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 225 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730102(const FQueryDescription&, IQueryContext& Context)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [this]
226 Вызывает AddedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-239292"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 229 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730202(const FQueryDescription&, IQueryContext& Context)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Вызывает RemovedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-239293"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 262 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730302(IQueryContext& Context)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this]
263 Вызывает AddedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-239294"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 266 · function

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns::__anone0bbab730402(IQueryContext& Context)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [this]
267 Вызывает RemovedRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-239295"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::ResolveRemovedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowMonitorNode.cpp, строка 289 · function

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::ResolveRemovedRows()
```

AST · строки 289–325

```
291 Если (QueryNode)
296   Объявляет — const FQueryDescription& Query = Storage.GetQueryDescription(QueryNode->GetQuery());
299   Если (!RemovedRows.IsSorted())
301     Вызывает RemovedRows.Sort()
306   Если (const Queries::FConditions* Conditions = Query.Conditions.GetPtrOrNull())
308     Объявляет — FRowHandleArray RowsToNotRemove;
309     Вызывает RowsToNotRemove.Reserve(RemovedRows.Num())
311     Перебор — for (RowHandle Row : RemovedRows.GetRows())
314       Если (Storage.MatchesColumns(Row, *Conditions))
317         Объявляет — static constexpr FRowHandleArrayView::EFlags Flags(FRowHandleArrayView::EFlags::IsSorted | FRowHandleArrayView::EFlags::IsUnique);
318         Вызывает RowsToNotRemove.Add(Row, Flags)
322     Вызывает RemovedRows.Remove(RowsToNotRemove.GetRows())
```

<a id="sym-239296"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::FRowOrderInversionNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::FRowOrderInversionNode(TSharedPtr<IRowNode> InParent,bool bInIsEnabled)
```

AST · строки 7–19

```
8 Инициализирует — : Parent(MoveTemp(InParent)) , bIsEnabled(bInIsEnabled)
11 Если (bInIsEnabled)
13   Вызывает ApplyOrder()
15 Иначе
17   Записывает в bRequiresSync значение true
```

<a id="sym-239297"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Enable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 21 · function

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Enable(bool bInIsEnabled)
```

Выполняет присваивание bIsEnabled из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в bIsEnabled значение bInIsEnabled
```

<a id="sym-239298"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 26 · function

```
bool UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::IsEnabled() const
```

AST · строки 26–29

```
28 Возвращает bIsEnabled
```

<a id="sym-239299"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 31 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRevision() const
```

AST · строки 31–34

```
33 Возвращает Revision
```

<a id="sym-239300"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 36 · function

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Update(FTimespan AllottedTime)
```

AST · строки 36–58

```
38 Объявляет — RevisionId LocalParentRevision = Parent->GetRevision();
39 Если (bIsEnabled)
41   Если (LocalParentRevision != ParentRevision || bRequiresSync)
43     Записывает в ParentRevision значение LocalParentRevision
44     Операция — Revision++
45     Записывает в bRequiresSync значение false
46     Вызывает ApplyOrder()
49 Иначе
51   Если (LocalParentRevision != ParentRevision)
53     Записывает в ParentRevision значение LocalParentRevision
54     Операция — Revision++
55     Записывает в bRequiresSync значение true
```

<a id="sym-239301"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 60 · function

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Callback(Parent)
```

<a id="sym-239302"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 65 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRows() const
```

Возвращает результат Parent->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Parent->GetRows()
```

<a id="sym-239303"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 70 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetMutableRows()
```

Возвращает результат Parent->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–73

```
72 Возвращает Parent->GetMutableRows()
```

<a id="sym-239304"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::ApplyOrder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowOrderInversionNode.cpp, строка 75 · function

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::ApplyOrder()
```

AST · строки 75–79

```
77 Вызывает Parent->GetMutableRows().InvertOrder()
78 Операция — Revision++
```

<a id="sym-239305"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 11 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode)
```

AST · строки 11–15

```
12 Инициализирует — : QueryNode(MoveTemp(InQueryNode)) , Storage(Storage)
14 Пустое тело функции.
```

<a id="sym-239306"></a>

## UE::Editor::DataStorage::QueryStack::RemapSyncOptions

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRowQueryResultsNode::ESyncActions UE::Editor::DataStorage::QueryStack::RemapSyncOptions(FRowQueryResultsNode::EDeprecatedSyncFlags SyncFlags)
```

AST · строки 19–37

```
21 Объявляет — bool bRequestIncrementWhenDifferent = EnumHasAllFlags(SyncFlags, FRowQueryResultsNode::EDeprecatedSyncFlags::IncrementWhenDifferent);
22 Вызывает EnumRemoveFlags(SyncFlags, FRowQueryResultsNode::ESyncFlags::IncrementWhenDifferent)
24 Выбор ветви — switch (SyncFlags)
26   Ветка default
27     Операция — [[fallthrough]];
28   Ветка FRowQueryResultsNode::ESyncFlags::None
29     Возвращает FRowQueryResultsNode::ESyncActions::None
30   Ветка FRowQueryResultsNode::ESyncFlags::RefreshOnUpdate
31     Возвращает bRequestIncrementWhenDifferent ? FRowQueryResultsNode::ESyncActions::RefreshOnUpdate : FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate
34   Ветка FRowQueryResultsNode::ESyncFlags::RefreshOnQueryChange
35     Возвращает FRowQueryResultsNode::ESyncActions::RefreshOnQueryChange
```

<a id="sym-239307"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 39 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,EDeprecatedSyncFlags InSyncFlags)
```

AST · строки 39–42

```
40 Инициализирует — : FRowQueryResultsNode(Storage, MoveTemp(InQueryNode), RemapSyncOptions(InSyncFlags))
41 Пустое тело функции.
```

<a id="sym-239308"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 45 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,ESyncActions InSyncAction)
```

AST · строки 45–50

```
46 Инициализирует — : QueryNode(MoveTemp(InQueryNode)) , Storage(Storage) , SyncAction(InSyncAction)
49 Пустое тело функции.
```

<a id="sym-239309"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 52 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRevision() const
```

AST · строки 52–55

```
54 Возвращает Revision
```

<a id="sym-239310"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 57 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh()
```

AST · строки 57–60

```
59 Вызывает Refresh(FTimespan::MaxValue())
```

<a id="sym-239311"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 62 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh(FTimespan AllottedTime)
```

AST · строки 62–67

```
64 Вызывает Rows.Empty()
65 Вызывает RefreshInternal(AllottedTime, Rows)
66 Операция — Revision++
```

<a id="sym-239312"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 69 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Update(FTimespan AllottedTime)
```

AST · строки 69–103

```
71 Объявляет — bool bUpdateQuery = QueryRevision != QueryNode->GetRevision();
72 Если (bUpdateQuery)
74   Записывает в QueryRevision значение QueryNode->GetRevision()
75   Записывает в TopologyHash значение 0
76   Вызывает QueryUpdated()
79 Выбор ветви — switch (SyncAction)
81   Ветка ESyncActions::None
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ESyncActions::RefreshOnUpdate
85     Объявляет — uint64 NewTopologyHash = Storage.CalculateQueryTablesTopologyHash(QueryNode->GetQuery());
86     Если (TopologyHash != NewTopologyHash)
88       Вызывает Refresh(AllottedTime)
89       Записывает в TopologyHash значение NewTopologyHash
91     Выходит из ближайшего цикла или switch — break;
93   Ветка ESyncActions::RefreshOnQueryChange
94     Если (bUpdateQuery)
96       Вызывает Refresh(AllottedTime)
98     Выходит из ближайшего цикла или switch — break;
99   Ветка ESyncActions::ForceRefreshOnUpdate
100     Вызывает Refresh(AllottedTime)
101     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239313"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 105 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами QueryNode. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Callback(QueryNode)
```

<a id="sym-239314"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 110 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Rows.GetRows()
```

<a id="sym-239315"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 115 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetMutableRows()
```

Границы Ctags · строки 115–118

```
117 Возвращает Rows
```

<a id="sym-239316"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 120 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal(FTimespan AllottedTime,FRowHandleArray & TargetRows)
```

Передаёт управление RefreshInternal с аргументами TargetRows. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает RefreshInternal(TargetRows)
```

<a id="sym-239317"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 125 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal(FRowHandleArray & TargetRows)
```

AST · строки 125–139

```
127 Объявляет — using namespace UE::Editor::DataStorage::Queries;
129 Объявляет — FQueryResult Result = Storage.RunQuery(QueryNode->GetQuery());
130 Вызывает TargetRows.Reserve(Result.Count)
132 Вызывает Storage.RunQuery(QueryNode->GetQuery(), EDirectQueryExecutionFlags::AllowBoundQueries | EDirectQueryExecutionFlags::IgnoreActiveState, CreateDirectQueryCallbackBinding( [&TargetRows](IDirectQueryContext& Context) { TargetRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique)); }))
```

<a id="sym-239318"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal::__anon00ab38530102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowQueryResultsNode.cpp, строка 136 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal::__anon00ab38530102(IDirectQueryContext& Context)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&TargetRows]
137 Вызывает TargetRows.Append(FRowHandleArrayView(Context.GetRowHandles(), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-239319"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 28 · function

```
UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParent,FTimespan InMaxFrameDuration)
```

AST · строки 28–34

```
30 Инициализирует — : Parent(MoveTemp(InParent)) , MaxFrameDuration(InMaxFrameDuration) , Storage(InStorage)
33 Пустое тело функции.
```

<a id="sym-239320"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 36 · function

```
UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParent,TSharedPtr<const FColumnSorterInterface> InColumnSorter,FTimespan InMaxFrameDuration)
```

AST · строки 36–43

```
38 Инициализирует — : ColumnSorter(MoveTemp(InColumnSorter)) , Parent(MoveTemp(InParent)) , MaxFrameDuration(InMaxFrameDuration) , Storage(InStorage)
42 Пустое тело функции.
```

<a id="sym-239321"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetColumnSorter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 45 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetColumnSorter(TSharedPtr<const FColumnSorterInterface> InColumnSorter)
```

AST · строки 45–53

```
49 Записывает в ColumnSorter значение MoveTemp(InColumnSorter)
52 Записывает в LastUpdatedRevision значение TNumericLimits<RevisionId>::Max()
```

<a id="sym-239322"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetColumnSorter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 55 · function

```
TSharedPtr<const FColumnSorterInterface> UE::Editor::DataStorage::QueryStack::FRowSortNode::GetColumnSorter() const
```

AST · строки 55–58

```
57 Возвращает ColumnSorter
```

<a id="sym-239323"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 60 · function

```
bool UE::Editor::DataStorage::QueryStack::FRowSortNode::IsSorting() const
```

Возвращает результат SortContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SortContext.IsValid()
```

<a id="sym-239324"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 65 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRevision() const
```

AST · строки 65–68

```
67 Возвращает Revision
```

<a id="sym-239325"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 70 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::Update(FTimespan AllottedTime)
```

AST · строки 70–129

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE("[TEDS Sorting] Sort node update")
74 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
76 Если (Parent->GetRevision() != LastUpdatedRevision)
78   Записывает в LastUpdatedRevision значение Parent->GetRevision()
80   Если (ColumnSorter)
83     Записывает в SortContext значение MakePimpl<Private::FSortContext>()
85     Выбор ветви — switch (ColumnSorter->GetSortType())
87       Ветка FColumnSorterInterface::ESortType::FixedSize64
88         Вызывает SetupFixedSize64()
89         Выходит из ближайшего цикла или switch — break;
90       Ветка FColumnSorterInterface::ESortType::FixedSizeOnly
91         Вызывает SetupFixedSizeOnly()
92         Выходит из ближайшего цикла или switch — break;
93       Ветка FColumnSorterInterface::ESortType::ComparativeSort
94         Вызывает SetupComparativeSort()
95         Выходит из ближайшего цикла или switch — break;
96       Ветка FColumnSorterInterface::ESortType::HybridSort
97         Вызывает SetupHybridSort()
98         Выходит из ближайшего цикла или switch — break;
99       Ветка default
100         Вызывает checkf(false, TEXT("Unsupported sort type: %i"), static_cast<int32>(ColumnSorter->GetSortType()))
101         Выходит из ближайшего цикла или switch — break;
104   Иначе
106     Операция — Revision++
110 Если (SortContext)
112   Если (SortContext->Tasks.HasRemainingTasks())
118     Вызывает SortContext->Tasks.Update(AllottedTime == INode::UnlimitedTime ? MaxFrameDuration : AllottedTime)
122   Если (!SortContext->Tasks.HasRemainingTasks())
125     Операция — Revision++
126     Вызывает SortContext.Reset()
```

<a id="sym-239326"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 131 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает Callback(Parent)
```

<a id="sym-239327"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSize64

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 136 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSize64()
```

AST · строки 136–151

```
138 Объявляет — FRowHandleArray& MutableRows = Parent->GetMutableRows();
139 Объявляет — FRowHandleArrayView Rows = Parent->GetRows();
140 Объявляет — TArrayView<RowHandle> RowView = MutableRows.GetMutableRows(MutableRows.IsUnique() ? FRowHandleArray::EFlags::IsUnique : FRowHandleArray::EFlags::None);
143 Вызывает SortContext->PrefixArray.AddUninitialized(Rows.Num())
144 Вызывает SortContext->Tasks.CollectPrefixes(SortContext->PrefixArray, Rows, Storage, ColumnSorter, Private::FSortContext::PrefixBatchSize)
145 Вызывает SortContext->Tasks.AddBarrier()
147 Вызывает SortContext->Tasks.RadixSortPrefixes(SortContext->PrefixArray)
148 Вызывает SortContext->Tasks.AddBarrier()
150 Вызывает SortContext->Tasks.CopyPrefixesToRowHandleArray(RowView, SortContext->PrefixArray)
```

<a id="sym-239328"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSizeOnly

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 153 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSizeOnly()
```

AST · строки 153–167

```
155 Объявляет — FRowHandleArray& MutableRows = Parent->GetMutableRows();
156 Объявляет — FRowHandleArrayView Rows = Parent->GetRows();
157 Вызывает SortContext->PrefixArray.AddUninitialized(Rows.Num())
158 Вызывает SortContext->Tasks.CollectPrefixes( SortContext->PrefixArray, Rows, Storage, ColumnSorter, Private::FSortContext::PrefixBatchSize)
160 Вызывает SortContext->Tasks.AddBarrier()
162 Вызывает SortContext->PrefixShadowArray.AddUninitialized(Rows.Num())
163 Объявляет — FRowHandleArray::EFlags Flags = MutableRows.IsUnique() ? FRowHandleArray::EFlags::IsUnique : FRowHandleArray::EFlags::None;
164 Вызывает SortContext->Tasks.BucketizeRange(MutableRows.GetMutableRows(Flags), SortContext->PrefixArray, SortContext->PrefixShadowArray, ColumnSorter, Storage, Private::FSortContext::PrefixBatchSize, 0 /* Never fall down to a comparative sort. The assumption is that this is called when all prefixes are the same limited size, though this is not mandatory. */)
```

<a id="sym-239329"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupComparativeSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 169 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupComparativeSort()
```

AST · строки 169–179

```
171 Объявляет — FRowHandleArray& MutableRows = Parent->GetMutableRows();
172 Объявляет — FRowHandleArray::EFlags Flags = MutableRows.IsUnique() ? FRowHandleArray::EFlags::IsUnique : FRowHandleArray::EFlags::None;
173 Вызывает SortContext->Tasks.ComparativeSortRowHandleRanges(MutableRows.GetMutableRows(Flags), Storage, ColumnSorter, Private::FSortContext::SortBatchSize)
174 Вызывает SortContext->Tasks.AddBarrier()
176 Вызывает SortContext->RowHandleArray.AddUninitialized(MutableRows.Num() / 2)
177 Вызывает SortContext->Tasks.MergeSortedAdjacentRanges( MutableRows.GetMutableRows(Flags), SortContext->RowHandleArray, Storage, ColumnSorter, Private::FSortContext::SortBatchSize)
```

<a id="sym-239330"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupHybridSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 181 · function

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupHybridSort()
```

AST · строки 181–206

```
183 Объявляет — FRowHandleArray& MutableRows = Parent->GetMutableRows();
184 Объявляет — FRowHandleArrayView Rows = Parent->GetRows();
186 Если (Rows.Num() >= Private::FSortContext::SortBatchSize)
188   Вызывает SortContext->PrefixArray.AddUninitialized(Rows.Num())
189   Вызывает SortContext->Tasks.CollectPrefixes( SortContext->PrefixArray, Rows, Storage, ColumnSorter, Private::FSortContext::PrefixBatchSize)
191   Вызывает SortContext->Tasks.AddBarrier()
193   Вызывает SortContext->PrefixShadowArray.AddUninitialized(Rows.Num())
194   Объявляет — FRowHandleArray::EFlags Flags = MutableRows.IsUnique() ? FRowHandleArray::EFlags::IsUnique : FRowHandleArray::EFlags::None;
195   Вызывает SortContext->Tasks.BucketizeRange(MutableRows.GetMutableRows(Flags), SortContext->PrefixArray, SortContext->PrefixShadowArray, ColumnSorter, Storage, Private::FSortContext::PrefixBatchSize, Private::FSortContext::SortBatchSize)
199 Иначе
203   Объявляет — FRowHandleArray::EFlags Flags = MutableRows.IsUnique() ? FRowHandleArray::EFlags::IsUnique : FRowHandleArray::EFlags::None;
204   Вызывает SortContext->Tasks.ComparativeSortRowHandleRanges(MutableRows.GetMutableRows(Flags), Storage, ColumnSorter, Private::FSortContext::SortBatchSize)
```

<a id="sym-239331"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 208 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRows() const
```

Возвращает результат Parent->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Parent->GetRows()
```

<a id="sym-239332"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowSortNode.cpp, строка 213 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowSortNode::GetMutableRows()
```

Возвращает результат Parent->GetMutableRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–216

```
215 Возвращает Parent->GetMutableRows()
```

<a id="sym-239333"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::FRowViewNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 7 · function

```
UE::Editor::DataStorage::QueryStack::FRowViewNode::FRowViewNode(FRowHandleArray & Rows)
```

AST · строки 7–9

```
8 Инициализирует — : Rows(&Rows)
9 Пустое тело функции.
```

<a id="sym-239334"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::MarkDirty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 11 · function

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::MarkDirty()
```

AST · строки 11–14

```
13 Операция — Revision++
```

<a id="sym-239335"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::ResetView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 16 · function

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::ResetView(FRowHandleArray & InRows)
```

AST · строки 16–20

```
18 Записывает в Rows значение &InRows
19 Вызывает MarkDirty()
```

<a id="sym-239336"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 22 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRevision() const
```

AST · строки 22–25

```
24 Возвращает Revision
```

<a id="sym-239337"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 27 · function

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::Update(FTimespan AllottedTime)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-239338"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 31 · function

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::VisitParents(ParentListCallback Callback)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-239339"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 36 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRows() const
```

Возвращает результат Rows->GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Rows->GetRows()
```

<a id="sym-239340"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Private/TedsRowViewNode.cpp, строка 41 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowViewNode::GetMutableRows()
```

Границы Ctags · строки 41–46

```
45 Возвращает *Rows
```

<a id="sym-239341"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveHash::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 40 · prototype

```
size_t UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveHash::operator ()(FString::ElementType Value) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239035)

<a id="sym-239342"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveCompare::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 44 · prototype

```
bool UE::Editor::DataStorage::QueryStack::Searching::FCaseInsensitiveCompare::operator ()(FString::ElementType Lhs,FString::ElementType Rhs) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239036)

<a id="sym-239343"></a>

## UE::Editor::DataStorage::QueryStack::Searching::FSearchContext::FSearchContext

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 50 · prototype

```
UE::Editor::DataStorage::QueryStack::Searching::FSearchContext::FSearchContext(FString InSearchString)
```

[Разбор связанной реализации](symbols-0240.md#sym-239037)

<a id="sym-239344"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 60 · prototype

```
requires Searching::SearchableMemberColumn<MemberVariable> StringSearchFunction UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction()
```

[Разбор связанной реализации](symbols-0240.md#sym-239352)

<a id="sym-239345"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 61 · prototype

```
StringSearchFunction UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0240.md#sym-239038)

<a id="sym-239346"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 64 · prototype

```
requires SearchableMemberColumn<MemberVariable> bool UE::Editor::DataStorage::QueryStack::Searching::Search(const void * Column,const FSearchContext & Context,FString & TempString)
```

[Разбор связанной реализации](symbols-0240.md#sym-239354)

<a id="sym-239347"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 65 · prototype

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FString & String,const FSearchContext & Context,FString & TempString)
```

Реализация для этой записи пока не установлена.

<a id="sym-239348"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 66 · prototype

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FName & String,const FSearchContext & Context,FString & TempString)
```

Реализация для этой записи пока не установлена.

<a id="sym-239349"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 67 · prototype

```
bool UE::Editor::DataStorage::QueryStack::Searching::Search(const FText & String,const FSearchContext & Context,FString & TempString)
```

Реализация для этой записи пока не установлена.

<a id="sym-239350"></a>

## UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 69 · prototype

```
void UE::Editor::DataStorage::QueryStack::Searching::ListSearchableColumns(TFunctionRef<void (const UScriptStruct *)> Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239045)

<a id="sym-239351"></a>

## UE::Editor::DataStorage::QueryStack::Searching::ListSearchableProperties

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.h, строка 70 · prototype

```
void UE::Editor::DataStorage::QueryStack::Searching::ListSearchableProperties(const UScriptStruct * ColumnType,TFunctionRef<void (const FProperty *)> Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239047)

<a id="sym-239352"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.inl, строка 6 · function

```
requires Searching::SearchableMemberColumn<MemberVariable> StringSearchFunction UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction()
```

AST · строки 6–12

```
8 Возвращает [](const Searching::FSearchContext& Context, const FProperty* Searcher, const void* Column, FString& TempString) { return Searching::Search<MemberVariable>(Column, Context, TempString); }
```

<a id="sym-239353"></a>

## UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon6cc7062b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.inl, строка 9 · function

```
UE::Editor::DataStorage::QueryStack::Searching::CreateSearchFunction::__anon6cc7062b0102(const Searching::FSearchContext& Context, const FProperty* Searcher, const void* Column, FString& TempString)
```

Лямбда AST · строки 9–11

```
8 Захват лямбды — []
10 Возвращает Searching::Search<MemberVariable>(Column, Context, TempString)
```

<a id="sym-239354"></a>

## UE::Editor::DataStorage::QueryStack::Searching::Search

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/Searching/SearchUtils.inl, строка 15 · function

```
requires SearchableMemberColumn<MemberVariable> bool UE::Editor::DataStorage::QueryStack::Searching::Search(const void * Column,const FSearchContext & Context,FString & TempString)
```

AST · строки 15–21

```
17 Операция — using Class = typename Searching::MemberPointerTraits<decltype(MemberVariable)>::ClassType;
19 Объявляет — const Class& ColumnCast = *static_cast<const Class*>(Column);
20 Возвращает Search(ColumnCast.*MemberVariable, Context, TempString)
```

<a id="sym-239355"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::FColumnsSearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 43 · prototype

```
UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::FColumnsSearchNode(ICoreProvider & Storage,ESyncActions SyncAction)
```

[Разбор связанной реализации](symbols-0240.md#sym-239136)

<a id="sym-239356"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::StartSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 50 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::StartSearch(FString SearchString)
```

[Разбор связанной реализации](symbols-0240.md#sym-239138)

Комментарий исходника

```
Starts searching for the provided string in all searchable columns that were selected in the query.
Results may not be collected and can take several frames to arrive.
```

<a id="sym-239357"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ClearSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 52 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ClearSearch()
```

[Разбор связанной реализации](symbols-0240.md#sym-239139)

Комментарий исходника

```
Resets a search.
```

<a id="sym-239358"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::IsSearching

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 54 · prototype

```
bool UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::IsSearching() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239140)

Комментарий исходника

```
Returns true if a search is still being processed.
```

<a id="sym-239359"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetQuerySearchTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 61 · prototype

```
FTimespan UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetQuerySearchTime() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239141)

Комментарий исходника

```
The total time spend on performing the search.
The returned time span represents the time spend performing search operations. This differs from the wall clock time in that
it exclusively tracks the time spend on performing one or more steps in the search.
```

<a id="sym-239360"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CalculateTotalSearchedCellCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 64 · prototype

```
uint64 UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CalculateTotalSearchedCellCount() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239142)

Комментарий исходника

```
The total number of cells that will be searched through.
```

<a id="sym-239361"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 71 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(Queries::FConditions Conditions={})
```

[Разбор связанной реализации](symbols-0240.md#sym-239374)

Комментарий исходника

```
Register a column to search.
All properties in the column that are marked with "Searchable" will be included.
```

<a id="sym-239362"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 76 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(const UScriptStruct * ColumnType,const Queries::FConditions & Conditions={})
```

[Разбор связанной реализации](symbols-0240.md#sym-239143)

Комментарий исходника

```
Register a column to search.
All properties in the column that are marked with "Searchable" will be included.
```

<a id="sym-239363"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 82 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(const UScriptStruct * ColumnType,const FProperty * Property,Queries::FConditions Conditions={})
```

[Разбор связанной реализации](symbols-0240.md#sym-239145)

Комментарий исходника

```
Register a specific property in a column to search.
Only the provided property will be searched if it contains a type that can be searched. It does not require to be marked with
the "Searchable" metadata.
```

<a id="sym-239364"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 88 · prototype

```
requires Searching::SearchableMemberColumn<MemberVariable> void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(Queries::FConditions Conditions={})
```

[Разбор связанной реализации](symbols-0240.md#sym-239375)

Комментарий исходника

```
Register a specific variable in a column to search.
Only the provided variable will be searched if it contains a type that can be searched.
```

<a id="sym-239365"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::UnregisterAllColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 90 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::UnregisterAllColumns()
```

[Разбор связанной реализации](symbols-0240.md#sym-239146)

Комментарий исходника

```
Clear all registered columns, properties and variables.
```

<a id="sym-239366"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 92 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239147)

<a id="sym-239367"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 93 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239148)

<a id="sym-239368"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 94 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239150)

<a id="sym-239369"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 95 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239151)

<a id="sym-239370"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 98 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239149)

<a id="sym-239371"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CreateQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 111 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::CreateQuery(const UScriptStruct * ColumnType,Queries::FConditions && Conditions)
```

[Разбор связанной реализации](symbols-0240.md#sym-239152)

Комментарий исходника

```
Exported because it's used in the template to bind to a member variable.
```

<a id="sym-239372"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 112 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RunSearch(const Searching::FSearchContext & Context,const FSearchQuery & Searcher)
```

[Разбор связанной реализации](symbols-0240.md#sym-239153)

<a id="sym-239373"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ResetSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 113 · prototype

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::ResetSearch()
```

[Разбор связанной реализации](symbols-0240.md#sym-239155)

<a id="sym-239374"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 127 · function

```
void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(Queries::FConditions Conditions)
```

AST · строки 127–130

```
129 Вызывает RegisterColumn(Column::StaticStruct(), MoveTemp(Conditions))
```

<a id="sym-239375"></a>

## UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsColumnsSearchNode.h, строка 133 · function

```
requires Searching::SearchableMemberColumn<MemberVariable> void UE::Editor::DataStorage::QueryStack::FColumnsSearchNode::RegisterColumn(Queries::FConditions Conditions)
```

AST · строки 133–141

```
135 Операция — using Class = typename Searching::MemberPointerTraits<decltype(MemberVariable)>::ClassType;
137 Вызывает Searchers.Add(FSearchQuery{ .Query = CreateQuery(Class::StaticStruct(), MoveTemp(Conditions)), .SearchFunction = Searching::CreateSearchFunction<MemberVariable>(), .ColumnType = Class::StaticStruct() })
```

<a id="sym-239376"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::FHierarchyRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 44 · prototype

```
UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::FHierarchyRowNode(ICoreProvider & Storage,FHierarchyHandle InHierarchyHandle,TSharedPtr<QueryStack::IRowNode> & InTopLevelRows,ESyncFlags SyncFlags,EFilterFlags FilterFlags=EFilterFlags::None)
```

[Разбор связанной реализации](symbols-0240.md#sym-239156)

<a id="sym-239377"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 51 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239157)

<a id="sym-239378"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 52 · prototype

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239159)

<a id="sym-239379"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 53 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239160)

<a id="sym-239380"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 54 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239161)

<a id="sym-239381"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 57 · prototype

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239158)

<a id="sym-239382"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 60 · prototype

```
void UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::RefreshInternal(ICoreProvider & InCoreProvider,FRowHandleArray & NewRows) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239162)

<a id="sym-239383"></a>

## UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetTempRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 61 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FHierarchyRowNode::GetTempRowHandleArray()
```

[Разбор связанной реализации](symbols-0240.md#sym-239164)

<a id="sym-239384"></a>

## UE::Editor::DataStorage::QueryStack::ENUM_CLASS_FLAGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsHierarchyNode.h, строка 76 · prototype

```
UE::Editor::DataStorage::QueryStack::ENUM_CLASS_FLAGS(FHierarchyRowNode::ESyncFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-239385"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 16 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::DECLARE_DELEGATE_OneParam(FOnQueryNodeChange,const TSharedPtr<IQueryNode> &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryNodeChange,const TSharedPtr<IQueryNode> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-239386"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::FQueryChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 18 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::FQueryChangeNotifyNode(TSharedPtr<IQueryNode> Parent,FOnQueryNodeChange ChangeEvent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239165)

<a id="sym-239387"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::~FQueryChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 19 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::~FQueryChangeNotifyNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239388"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 21 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239166)

<a id="sym-239389"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 22 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239167)

<a id="sym-239390"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 23 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::GetQuery() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239168)

<a id="sym-239391"></a>

## UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryChangeNotifyNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryChangeNotifyNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239169)

<a id="sym-239392"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 15 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239393"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 16 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryHandleNode::FQueryHandleNode(QueryHandle Query)
```

[Разбор связанной реализации](symbols-0240.md#sym-239170)

<a id="sym-239394"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::~FQueryHandleNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 17 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryHandleNode::~FQueryHandleNode()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239395"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::SetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 19 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::SetQuery(QueryHandle InQuery)
```

[Разбор связанной реализации](symbols-0240.md#sym-239171)

<a id="sym-239396"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 21 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239172)

<a id="sym-239397"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 22 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239174)

<a id="sym-239398"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 23 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryHandleNode::GetQuery() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239175)

<a id="sym-239399"></a>

## UE::Editor::DataStorage::QueryStack::FQueryHandleNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryHandleNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryHandleNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239173)

<a id="sym-239400"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::FQueryMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 22 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryMergeNode::FQueryMergeNode(ICoreProvider & InStorage,TConstArrayView<TSharedPtr<IQueryNode>> InParents)
```

[Разбор связанной реализации](symbols-0240.md#sym-239176)

<a id="sym-239401"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 25 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239178)

<a id="sym-239402"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239180)

<a id="sym-239403"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 27 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryMergeNode::GetQuery() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239181)

<a id="sym-239404"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 30 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239179)

<a id="sym-239405"></a>

## UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Rebuild

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryMergeNode.h, строка 31 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryMergeNode::Rebuild()
```

[Разбор связанной реализации](symbols-0240.md#sym-239182)

<a id="sym-239406"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 21 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode(ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239183)

<a id="sym-239407"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 22 · prototype

```
UE::Editor::DataStorage::QueryStack::FQueryNode::FQueryNode(ICoreProvider & Storage,UE::Editor::DataStorage::FQueryDescription Query)
```

[Разбор связанной реализации](symbols-0240.md#sym-239184)

<a id="sym-239408"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::SetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 25 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::SetQuery(UE::Editor::DataStorage::FQueryDescription Query)
```

[Разбор связанной реализации](symbols-0240.md#sym-239186)

<a id="sym-239409"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::ClearQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::ClearQuery()
```

[Разбор связанной реализации](symbols-0240.md#sym-239187)

<a id="sym-239410"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 28 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FQueryNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239188)

<a id="sym-239411"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 29 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239190)

<a id="sym-239412"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 30 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::FQueryNode::GetQuery() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239191)

<a id="sym-239413"></a>

## UE::Editor::DataStorage::QueryStack::FQueryNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryNode.h, строка 33 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQueryNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239189)

<a id="sym-239414"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 38 · prototype

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode(ICoreProvider & Storage,TSharedRef<IQueryNode> Query)
```

[Разбор связанной реализации](symbols-0240.md#sym-239192)

<a id="sym-239415"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 39 · prototype

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::FQuerySearchNode(ICoreProvider & Storage,TSharedRef<IQueryNode> Query,ESyncActions SyncAction)
```

[Разбор связанной реализации](symbols-0240.md#sym-239193)

<a id="sym-239416"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::~FQuerySearchNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 40 · prototype

```
UE::Editor::DataStorage::QueryStack::FQuerySearchNode::~FQuerySearchNode()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239417"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::StartSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 46 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::StartSearch(FString SearchString)
```

[Разбор связанной реализации](symbols-0240.md#sym-239194)

Комментарий исходника

```
Starts searching for the provided string in all searchable columns that were selected in the query.
Results may not be collected and can take several frames to arrive.
```

<a id="sym-239418"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ClearSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 48 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ClearSearch()
```

[Разбор связанной реализации](symbols-0240.md#sym-239195)

Комментарий исходника

```
Resets a search and makes this node behave as a pass-through, resulting in similar behavior to FRowQueryResultsNode.
```

<a id="sym-239419"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::IsSearching

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 50 · prototype

```
bool UE::Editor::DataStorage::QueryStack::FQuerySearchNode::IsSearching() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239196)

Комментарий исходника

```
Returns true if a search is still being processed.
```

<a id="sym-239420"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::GetQuerySearchTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 56 · prototype

```
FTimespan UE::Editor::DataStorage::QueryStack::FQuerySearchNode::GetQuerySearchTime() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239197)

Комментарий исходника

```
The total time spent on performing the search.
This exclusively tracks the time spend on performing one or more steps in the search.
```

<a id="sym-239421"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 61 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RefreshInternal(FTimespan AllottedTime,FRowHandleArray & TargetRows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239199)

<a id="sym-239422"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::QueryUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 62 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::QueryUpdated()
```

[Разбор связанной реализации](symbols-0240.md#sym-239198)

<a id="sym-239423"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 73 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::UpdateSearchersList()
```

[Разбор связанной реализации](symbols-0240.md#sym-239200)

<a id="sym-239424"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 74 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::RunSearch(const Searching::FSearchContext & Context,FRowHandleArray & TargetRows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239203)

<a id="sym-239425"></a>

## UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ResetSearch

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQuerySearchNode.h, строка 75 · prototype

```
void UE::Editor::DataStorage::QueryStack::FQuerySearchNode::ResetSearch()
```

[Разбор связанной реализации](symbols-0240.md#sym-239205)

<a id="sym-239426"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::~FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 17 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::~FExecutorBase()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239427"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetStackName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 19 · prototype

```
const FName & UE::Editor::DataStorage::QueryStack::FExecutorBase::GetStackName() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239207)

<a id="sym-239428"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 20 · prototype

```
TSharedPtr<const INode> UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239208)

<a id="sym-239429"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 21 · prototype

```
TSharedPtr<INode> UE::Editor::DataStorage::QueryStack::FExecutorBase::GetRootNode()
```

[Разбор связанной реализации](symbols-0240.md#sym-239209)

<a id="sym-239430"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 25 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239431"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 26 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase(const FName & InStackName,TSharedPtr<INode> InRootNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239210)

<a id="sym-239432"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 30 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase(const FExecutorBase &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-239433"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 31 · prototype

```
FExecutorBase & UE::Editor::DataStorage::QueryStack::FExecutorBase::operator =(const FExecutorBase &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-239434"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 33 · prototype

```
UE::Editor::DataStorage::QueryStack::FExecutorBase::FExecutorBase(FExecutorBase &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239435"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 34 · prototype

```
FExecutorBase & UE::Editor::DataStorage::QueryStack::FExecutorBase::operator =(FExecutorBase &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-239436"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FullUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 36 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::FullUpdate()
```

[Разбор связанной реализации](symbols-0240.md#sym-239211)

<a id="sym-239437"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 37 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedUpdate(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239214)

<a id="sym-239438"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 43 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::FullNodeUpdate(const FName & StackName,const TSharedPtr<INode> & Node)
```

[Разбор связанной реализации](symbols-0240.md#sym-239212)

<a id="sym-239439"></a>

## UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 44 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExecutorBase::TimedNodeUpdate(const FName & StackName,const TSharedPtr<INode> & Node,uint64 StartTime,FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239215)

<a id="sym-239440"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 55 · prototype

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239441"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 56 · prototype

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode,ICoreProvider::ECooperativeTaskPriority InPriority)
```

[Разбор связанной реализации](symbols-0240.md#sym-239217)

<a id="sym-239442"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 59 · prototype

```
UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::FCooperativeExecutor(FCooperativeExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239220)

<a id="sym-239443"></a>

## UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 60 · prototype

```
FCooperativeExecutor & UE::Editor::DataStorage::QueryStack::FCooperativeExecutor::operator =(FCooperativeExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239222)

<a id="sym-239444"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 75 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239445"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 76 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239223)

<a id="sym-239446"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 78 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::FOnUpdateExecutor(FOnUpdateExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239225)

<a id="sym-239447"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 79 · prototype

```
FOnUpdateExecutor & UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::operator =(FOnUpdateExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239226)

<a id="sym-239448"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::OnUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 84 · prototype

```
void UE::Editor::DataStorage::QueryStack::FOnUpdateExecutor::OnUpdate()
```

[Разбор связанной реализации](symbols-0240.md#sym-239227)

<a id="sym-239449"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 96 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239450"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 97 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor(const FName & InStackName,ICoreProvider & InDataStorage,TSharedPtr<INode> InRootNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239228)

<a id="sym-239451"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 99 · prototype

```
UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::FOnUpdateCompletedExecutor(FOnUpdateCompletedExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239230)

<a id="sym-239452"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 100 · prototype

```
FOnUpdateCompletedExecutor & UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::operator =(FOnUpdateCompletedExecutor && Rhs)
```

[Разбор связанной реализации](symbols-0240.md#sym-239231)

<a id="sym-239453"></a>

## UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::OnUpdateCompleted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 105 · prototype

```
void UE::Editor::DataStorage::QueryStack::FOnUpdateCompletedExecutor::OnUpdateCompleted()
```

[Разбор связанной реализации](symbols-0240.md#sym-239232)

<a id="sym-239454"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 118 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239455"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 119 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor(const FName & StackName,TSharedPtr<INode> RootNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239233)

<a id="sym-239456"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 121 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::FExplicitCooperativeExecutor(FExplicitCooperativeExecutor &&)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239457"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 122 · prototype

```
FExplicitCooperativeExecutor & UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::operator =(FExplicitCooperativeExecutor &&)
```

Явное объявление · строки 122–122

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-239458"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::~FExplicitCooperativeExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 124 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::~FExplicitCooperativeExecutor()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239459"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 126 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExplicitCooperativeExecutor::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239234)

<a id="sym-239460"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 136 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239461"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 137 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor(const FName & StackName,TSharedPtr<INode> RootNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239235)

<a id="sym-239462"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 139 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::FExplicitUpdateExecutor(FExplicitUpdateExecutor &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239463"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::operator =

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 140 · prototype

```
FExplicitUpdateExecutor & UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::operator =(FExplicitUpdateExecutor &&)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-239464"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::~FExplicitUpdateExecutor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 142 · prototype

```
UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::~FExplicitUpdateExecutor()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239465"></a>

## UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackExecutor.h, строка 144 · prototype

```
void UE::Editor::DataStorage::QueryStack::FExplicitUpdateExecutor::Update()
```

[Разбор связанной реализации](symbols-0240.md#sym-239236)

<a id="sym-239466"></a>

## UE::Editor::DataStorage::QueryStack::INode::~INode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 27 · prototype

```
UE::Editor::DataStorage::QueryStack::INode::~INode()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239467"></a>

## UE::Editor::DataStorage::QueryStack::INode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 33 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::INode::GetRevision() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239468"></a>

## UE::Editor::DataStorage::QueryStack::INode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 36 · prototype

```
void UE::Editor::DataStorage::QueryStack::INode::VisitParents(ParentListCallback Callback)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239469"></a>

## UE::Editor::DataStorage::QueryStack::INode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 45 · prototype

```
void UE::Editor::DataStorage::QueryStack::INode::Update(FTimespan AllottedTime)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239470"></a>

## UE::Editor::DataStorage::QueryStack::IQueryNode::~IQueryNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 52 · prototype

```
UE::Editor::DataStorage::QueryStack::IQueryNode::~IQueryNode()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239471"></a>

## UE::Editor::DataStorage::QueryStack::IQueryNode::GetQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 54 · prototype

```
QueryHandle UE::Editor::DataStorage::QueryStack::IQueryNode::GetQuery() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239472"></a>

## UE::Editor::DataStorage::QueryStack::IRowNode::~IRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 61 · prototype

```
UE::Editor::DataStorage::QueryStack::IRowNode::~IRowNode()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239473"></a>

## UE::Editor::DataStorage::QueryStack::IRowNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 63 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::IRowNode::GetRows() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239474"></a>

## UE::Editor::DataStorage::QueryStack::IRowNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsQueryStackInterfaces.h, строка 65 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::IRowNode::GetMutableRows()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-239475"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 19 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239476"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 20 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowArrayNode::FRowArrayNode(FRowHandleArray Rows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239239)

<a id="sym-239477"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::~FRowArrayNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 21 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowArrayNode::~FRowArrayNode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239478"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::MarkDirty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 23 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::MarkDirty()
```

[Разбор связанной реализации](symbols-0240.md#sym-239240)

<a id="sym-239479"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 25 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239241)

<a id="sym-239480"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239243)

<a id="sym-239481"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 27 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239244)

<a id="sym-239482"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 28 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowArrayNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239245)

<a id="sym-239483"></a>

## UE::Editor::DataStorage::QueryStack::FRowArrayNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowArrayNode.h, строка 31 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowArrayNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239242)

<a id="sym-239484"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 16 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::DECLARE_DELEGATE_OneParam(FOnRowNodeChange,const TSharedPtr<IRowNode> &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowNodeChange,const TSharedPtr<IRowNode> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-239485"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::FRowChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 18 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::FRowChangeNotifyNode(TSharedPtr<IRowNode> ParentNode,FOnRowNodeChange ChangeEvent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239246)

<a id="sym-239486"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::~FRowChangeNotifyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 19 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::~FRowChangeNotifyNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239487"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 21 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239247)

<a id="sym-239488"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 22 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239248)

<a id="sym-239489"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 23 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239249)

<a id="sym-239490"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 24 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239250)

<a id="sym-239491"></a>

## UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowChangeNotifyNode.h, строка 27 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowChangeNotifyNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239251)

<a id="sym-239492"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::FRowCopyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 20 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowCopyNode::FRowCopyNode(TSharedPtr<IRowNode> InParent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239252)

<a id="sym-239493"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::~FRowCopyNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 21 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowCopyNode::~FRowCopyNode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239494"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::Reset

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 24 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::Reset()
```

[Разбор связанной реализации](symbols-0240.md#sym-239253)

Комментарий исходника

```
Clears out the current row list and gets a fresh copy from the parent.
```

<a id="sym-239495"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 26 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239254)

<a id="sym-239496"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 27 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239256)

<a id="sym-239497"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 28 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239257)

<a id="sym-239498"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 29 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowCopyNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239258)

<a id="sym-239499"></a>

## UE::Editor::DataStorage::QueryStack::FRowCopyNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowCopyNode.h, строка 32 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowCopyNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239255)

<a id="sym-239500"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 25 · function

```
UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode(ICoreProvider * Storage,const TSharedPtr<IRowNode> & ParentRowNode,ICoreProvider::EFilterOptions Options,const Queries::TConstQueryFunction<bool> & Filter)
```

AST · строки 25–32

```
27 Инициализирует — : Storage(Storage) , Filter(Filter) , ParentRowNode(ParentRowNode) , Options(Options)
31 Пустое тело функции.
```

<a id="sym-239501"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 34 · function

```
UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode(ICoreProvider * Storage,const TSharedPtr<IRowNode> & ParentRowNode,const Queries::TConstQueryFunction<bool> & Filter)
```

AST · строки 34–40

```
35 Инициализирует — : FRowFilterNode( Storage, ParentRowNode, ICoreProvider::EFilterOptions::Default, Filter)
40 Пустое тело функции.
```

<a id="sym-239502"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 47 · function

```
UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode(ICoreProvider * Storage,const TSharedPtr<IRowNode> & ParentRowNode,ICoreProvider::EFilterOptions Options,FilterFunction && Filter)
```

AST · строки 47–54

```
49 Инициализирует — : FRowFilterNode( Storage, ParentRowNode, Options, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(Filter)))
54 Пустое тело функции.
```

<a id="sym-239503"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 61 · function

```
UE::Editor::DataStorage::QueryStack::FRowFilterNode::FRowFilterNode(ICoreProvider * Storage,const TSharedPtr<IRowNode> & ParentRowNode,FilterFunction && Filter)
```

AST · строки 61–67

```
62 Инициализирует — : FRowFilterNode( Storage, ParentRowNode, ICoreProvider::EFilterOptions::Default, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(Filter)))
67 Пустое тело функции.
```

<a id="sym-239504"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::~FRowFilterNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 69 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowFilterNode::~FRowFilterNode()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239505"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 71 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239259)

<a id="sym-239506"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 72 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239260)

<a id="sym-239507"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 73 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowFilterNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239261)

<a id="sym-239508"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 74 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239263)

<a id="sym-239509"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::ForceRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 77 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::ForceRefresh()
```

[Разбор связанной реализации](symbols-0240.md#sym-239264)

Комментарий исходника

```
Call this when external inputs into the filter, such as search strings or filtering groups, have been updated.
```

<a id="sym-239510"></a>

## UE::Editor::DataStorage::QueryStack::FRowFilterNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowFilterNode.h, строка 80 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowFilterNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239262)

<a id="sym-239511"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::FRowHandleSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 18 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::FRowHandleSortNode(TSharedPtr<IRowNode> InParent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239265)

<a id="sym-239512"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::~FRowHandleSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 19 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::~FRowHandleSortNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239513"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 21 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239266)

<a id="sym-239514"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 22 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239268)

<a id="sym-239515"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 23 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239269)

<a id="sym-239516"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 24 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239270)

<a id="sym-239517"></a>

## UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowHandleSortNode.h, строка 27 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowHandleSortNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239267)

<a id="sym-239518"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::FRowMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 23 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMergeNode::FRowMergeNode(TConstArrayView<TSharedPtr<IRowNode>> InParents,EMergeApproach InMergeApproach)
```

[Разбор связанной реализации](symbols-0240.md#sym-239271)

<a id="sym-239519"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::~FRowMergeNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 24 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMergeNode::~FRowMergeNode()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239520"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 26 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239272)

<a id="sym-239521"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 27 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239274)

<a id="sym-239522"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 28 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239275)

<a id="sym-239523"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 29 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowMergeNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239276)

<a id="sym-239524"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 32 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239273)

<a id="sym-239525"></a>

## UE::Editor::DataStorage::QueryStack::FRowMergeNode::Merge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMergeNode.h, строка 35 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMergeNode::Merge()
```

[Разбор связанной реализации](symbols-0240.md#sym-239277)

<a id="sym-239526"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 24 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRowsChanged,FRowHandleArrayView)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRowsChanged,FRowHandleArrayView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-239527"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 26 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParentNode,TSharedPtr<IQueryNode> InQueryNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239278)

<a id="sym-239528"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 28 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParentNode,TArray<TObjectPtr<const UScriptStruct>> InColumns)
```

[Разбор связанной реализации](symbols-0240.md#sym-239279)

<a id="sym-239529"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 30 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowMonitorNode::FRowMonitorNode(ICoreProvider & InStorage,TSharedPtr<IQueryNode> InQueryNode,TSharedPtr<IRowNode> InParentNode,TArray<TObjectPtr<const UScriptStruct>> InMonitoredColumns)
```

[Разбор связанной реализации](symbols-0240.md#sym-239280)

<a id="sym-239530"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 36 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239282)

<a id="sym-239531"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 37 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239284)

<a id="sym-239532"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 38 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239285)

<a id="sym-239533"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 39 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239286)

<a id="sym-239534"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 46 · prototype

```
FOnRowsChanged & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsAdded()
```

[Разбор связанной реализации](symbols-0240.md#sym-239287)

Комментарий исходника

```
Event that is called during Update() to allow systems to respond to monitored rows being added
```

<a id="sym-239535"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 49 · prototype

```
FOnRowsChanged & UE::Editor::DataStorage::QueryStack::FRowMonitorNode::OnMonitoredRowsRemoved()
```

[Разбор связанной реализации](symbols-0240.md#sym-239288)

Комментарий исходника

```
Event that is called during Update() to allow systems to respond to monitored rows being removed
```

<a id="sym-239536"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 52 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239283)

<a id="sym-239537"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateColumnsFromQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 55 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateColumnsFromQuery()
```

[Разбор связанной реализации](symbols-0240.md#sym-239289)

<a id="sym-239538"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 56 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::UpdateMonitoredColumns()
```

[Разбор связанной реализации](symbols-0240.md#sym-239290)

<a id="sym-239539"></a>

## UE::Editor::DataStorage::QueryStack::FRowMonitorNode::ResolveRemovedRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowMonitorNode.h, строка 57 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowMonitorNode::ResolveRemovedRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239295)

<a id="sym-239540"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::FRowOrderInversionNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 18 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::FRowOrderInversionNode(TSharedPtr<IRowNode> InParent,bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0240.md#sym-239296)

<a id="sym-239541"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::~FRowOrderInversionNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 19 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::~FRowOrderInversionNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239542"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Enable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 22 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Enable(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0240.md#sym-239297)

Комментарий исходника

```
Clears out the current row list and gets a fresh copy from the parent.
```

<a id="sym-239543"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 23 · prototype

```
bool UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::IsEnabled() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239298)

<a id="sym-239544"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 25 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239299)

<a id="sym-239545"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 26 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239301)

<a id="sym-239546"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 27 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239302)

<a id="sym-239547"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 28 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239303)

<a id="sym-239548"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 31 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239300)

<a id="sym-239549"></a>

## UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::ApplyOrder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowOrderInversionNode.h, строка 34 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowOrderInversionNode::ApplyOrder()
```

[Разбор связанной реализации](symbols-0240.md#sym-239304)

<a id="sym-239550"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 56 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239305)

<a id="sym-239551"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 57 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,ESyncActions InSyncAction)
```

[Разбор связанной реализации](symbols-0240.md#sym-239308)

<a id="sym-239552"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::~FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 58 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::~FRowQueryResultsNode()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239553"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 60 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh()
```

[Разбор связанной реализации](symbols-0240.md#sym-239310)

<a id="sym-239554"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 61 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Refresh(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239311)

<a id="sym-239555"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 63 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239309)

<a id="sym-239556"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 64 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239313)

<a id="sym-239557"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 65 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239314)

<a id="sym-239558"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 66 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239315)

<a id="sym-239559"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 69 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::FRowQueryResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,EDeprecatedSyncFlags InSyncFlags)
```

[Разбор связанной реализации](symbols-0240.md#sym-239307)

<a id="sym-239560"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 72 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239312)

<a id="sym-239561"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 73 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal(FTimespan AllottedTime,FRowHandleArray & TargetRows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239316)

<a id="sym-239562"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 74 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::RefreshInternal(FRowHandleArray & TargetRows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239317)

<a id="sym-239563"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::QueryUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowQueryResultsNode.h, строка 75 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryResultsNode::QueryUpdated()
```

Границы Ctags · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-239564"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 34 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode(ICoreProvider & InStorage,TSharedPtr<IRowNode> InParent,FTimespan InMaxFrameDuration=FTimespan::FromMilliseconds (10))
```

[Разбор связанной реализации](symbols-0240.md#sym-239319)

<a id="sym-239565"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 36 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowSortNode::FRowSortNode(ICoreProvider & InStorge,TSharedPtr<IRowNode> InParent,TSharedPtr<const FColumnSorterInterface> InColumnSorter,FTimespan InMaxFrameDuration=FTimespan::FromMilliseconds (10))
```

[Разбор связанной реализации](symbols-0240.md#sym-239320)

<a id="sym-239566"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::~FRowSortNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 38 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowSortNode::~FRowSortNode()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239567"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetColumnSorter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 40 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetColumnSorter(TSharedPtr<const FColumnSorterInterface> InColumnSorter)
```

[Разбор связанной реализации](symbols-0240.md#sym-239321)

<a id="sym-239568"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetColumnSorter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 41 · prototype

```
TSharedPtr<const FColumnSorterInterface> UE::Editor::DataStorage::QueryStack::FRowSortNode::GetColumnSorter() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239322)

<a id="sym-239569"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 42 · prototype

```
bool UE::Editor::DataStorage::QueryStack::FRowSortNode::IsSorting() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239323)

<a id="sym-239570"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 44 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239324)

<a id="sym-239571"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 45 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239326)

<a id="sym-239572"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 46 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowSortNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239331)

<a id="sym-239573"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 47 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowSortNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239332)

<a id="sym-239574"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 50 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239325)

<a id="sym-239575"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSize64

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 53 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSize64()
```

[Разбор связанной реализации](symbols-0240.md#sym-239327)

<a id="sym-239576"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSizeOnly

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 54 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupFixedSizeOnly()
```

[Разбор связанной реализации](symbols-0240.md#sym-239328)

<a id="sym-239577"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupComparativeSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 55 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupComparativeSort()
```

[Разбор связанной реализации](symbols-0240.md#sym-239329)

<a id="sym-239578"></a>

## UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupHybridSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowSortNode.h, строка 56 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowSortNode::SetupHybridSort()
```

[Разбор связанной реализации](symbols-0240.md#sym-239330)

<a id="sym-239579"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::FRowViewNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 17 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowViewNode::FRowViewNode(FRowHandleArray & Rows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239333)

<a id="sym-239580"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::~FRowViewNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 18 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowViewNode::~FRowViewNode()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239581"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::MarkDirty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 20 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::MarkDirty()
```

[Разбор связанной реализации](symbols-0240.md#sym-239334)

<a id="sym-239582"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::ResetView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 21 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::ResetView(FRowHandleArray & InRows)
```

[Разбор связанной реализации](symbols-0240.md#sym-239335)

<a id="sym-239583"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 23 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239336)

<a id="sym-239584"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 24 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239338)

<a id="sym-239585"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 25 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FRowViewNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239339)

<a id="sym-239586"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 26 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FRowViewNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239340)

<a id="sym-239587"></a>

## UE::Editor::DataStorage::QueryStack::FRowViewNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Public/TedsRowViewNode.h, строка 29 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowViewNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239337)

<a id="sym-239588"></a>

## Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowMergeNodeTests.cpp, строка 24 · prototype

```
Executor. Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-239589"></a>

## UE::Editor::DataStorage::Testing::FSimpleColumnSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 22 · function

```
ESortType UE::Editor::DataStorage::Testing::FSimpleColumnSorter::GetSortType() const
```

AST · строки 22–25

```
24 Возвращает ESortType::HybridSort
```

<a id="sym-239590"></a>

## UE::Editor::DataStorage::Testing::FSimpleColumnSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 27 · function

```
FText UE::Editor::DataStorage::Testing::FSimpleColumnSorter::GetShortName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FText::GetEmpty()
```

<a id="sym-239591"></a>

## UE::Editor::DataStorage::Testing::FSimpleColumnSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 32 · function

```
int32 UE::Editor::DataStorage::Testing::FSimpleColumnSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 32–36

```
34 Возвращает Left < Right ? -1 : (Left > Right ? 1 : 0)
```

<a id="sym-239592"></a>

## UE::Editor::DataStorage::Testing::FSimpleColumnSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 38 · function

```
FPrefixInfo UE::Editor::DataStorage::Testing::FSimpleColumnSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 38–45

```
40 Возвращает FPrefixInfo { .Prefix = Row, .bHasRemainingBytes = false }
```

<a id="sym-239593"></a>

## UE::Editor::DataStorage::Testing::FPrefixExpandedColumnSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 51 · function

```
FPrefixInfo UE::Editor::DataStorage::Testing::FPrefixExpandedColumnSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 51–58

```
53 Возвращает FPrefixInfo { .Prefix = static_cast<uint8>(Row >> (56 - ByteIndex)), .bHasRemainingBytes = (ByteIndex < 56) }
```

<a id="sym-239594"></a>

## UE::Editor::DataStorage::Testing::FPrefixVariableLengthColumnSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 64 · function

```
FPrefixInfo UE::Editor::DataStorage::Testing::FPrefixVariableLengthColumnSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 64–72

```
66 Объявляет — bool bHasRemainingBytes = ByteIndex < static_cast<uint8>(Row & 255);
67 Возвращает FPrefixInfo { .Prefix = bHasRemainingBytes ? (Row >> 8) : 0, .bHasRemainingBytes = bHasRemainingBytes }
```

<a id="sym-239595"></a>

## UE::Editor::DataStorage::Testing::FStringCompareColumnSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 80 · function

```
int32 UE::Editor::DataStorage::Testing::FStringCompareColumnSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 80–83

```
82 Возвращает Strings[static_cast<int32>(Left)].Compare(Strings[static_cast<int32>(Right)])
```

<a id="sym-239596"></a>

## UE::Editor::DataStorage::Testing::FStringCompareColumnSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 85 · function

```
FPrefixInfo UE::Editor::DataStorage::Testing::FStringCompareColumnSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 85–88

```
87 Возвращает CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseInsensitive{}, Strings[static_cast<int32>(Row)]))
```

<a id="sym-239597"></a>

## UE::Editor::DataStorage::Testing::FNameCompareColumnSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 97 · function

```
int32 UE::Editor::DataStorage::Testing::FNameCompareColumnSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 97–100

```
99 Возвращает TSortNameView(SortByType{}, Names[static_cast<int32>(Left)]).Compare(Names[static_cast<int32>(Right)])
```

<a id="sym-239598"></a>

## UE::Editor::DataStorage::Testing::FNameCompareColumnSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 102 · function

```
FPrefixInfo UE::Editor::DataStorage::Testing::FNameCompareColumnSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 102–105

```
104 Возвращает CreateSortPrefix(ByteIndex, TSortNameView(SortByType{}, Names[static_cast<int32>(Row)]))
```

<a id="sym-239599"></a>

## UE::Editor::DataStorage::Testing::RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 108 · function

```
void UE::Editor::DataStorage::Testing::RunTasks(UE::Editor::DataStorage::QueryStack::Sorting::FSortTasks & Tasks,bool bIterative)
```

AST · строки 108–133

```
113 Если (bIterative)
115   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
116   Цикл с условием — while (FTimespan(FPlatformTime::Cycles64() - StartTime) < FTimespan::FromSeconds(30) && Tasks.HasRemainingTasks())
118     Вызывает Tasks.Update(FTimespan::FromMilliseconds(10))
121 Иначе
123   Вызывает Tasks.Update(FTimespan::FromSeconds(30))
126 Если (Tasks.HasRemainingTasks())
128   Объявляет — FString Message = TEXT("Tasks ran, but after 30 seconds there was still remaining work.\n");
129   Вызывает Tasks.PrintRemainingTaskList(Message)
130   Вызывает CHECK_MESSAGE(*Message, false)
132 Вызывает CHECK_MESSAGE(TEXT("Not all tasks completed in time"), !Tasks.HasRemainingTasks())
```

<a id="sym-239600"></a>

## UE::Editor::DataStorage::Testing::UpdateNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 135 · function

```
void UE::Editor::DataStorage::Testing::UpdateNode(UE::Editor::DataStorage::ICoreProvider & DataStorage,const TSharedPtr<UE::Editor::DataStorage::QueryStack::FRowSortNode> & Node)
```

AST · строки 135–147

```
138 Объявляет — using namespace UE::Editor::DataStorage::QueryStack;
139 Объявляет — FExplicitCooperativeExecutor Executor("RowSortNodeTestExecutor", Node);
141 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
142 Тело цикла — do
144   Вызывает Executor.Update(FTimespan::FromMilliseconds(10))
142 Условие продолжения — (FTimespan(FPlatformTime::Cycles64() - StartTime) < FTimespan::FromSeconds(5) && Node->IsSorting())
146 Вызывает CHECK_MESSAGE(TEXT("Sorting didn't complete in time"), !Node->IsSorting())
```

<a id="sym-239601"></a>

## UE::Editor::DataStorage::Testing::CompareRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 149 · function

```
bool UE::Editor::DataStorage::Testing::CompareRows(TConstArrayView<RowHandle> Source,TConstArrayView<RowHandle> Compare)
```

AST · строки 149–166

```
151 Объявляет — int32 Count = Source.Num();
152 Если (Count == Compare.Num())
154   Объявляет — const RowHandle* SourceIt = Source.GetData();
155   Объявляет — const RowHandle* CompareIt = Compare.GetData();
156   Цикл — for (int32 Index = 0; Index < Count; ++Index)
158     Если (*SourceIt++ != *CompareIt++)
160       Возвращает false
163   Возвращает true
165 Возвращает false
```

<a id="sym-239602"></a>

## AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 188 · prototype

```
Tasks. AddBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-239603"></a>

## RadixSortPrefixes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 189 · prototype

```
Tasks. RadixSortPrefixes(Prefixes)
```

Реализация для этой записи пока не установлена.

<a id="sym-239604"></a>

## AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 190 · prototype

```
Tasks. AddBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-239605"></a>

## CopyPrefixesToRowHandleArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 191 · prototype

```
Tasks. CopyPrefixesToRowHandleArray(Array,Prefixes)
```

Реализация для этой записи пока не установлена.

<a id="sym-239606"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 192 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239607"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 210 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239608"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 242 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239609"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 275 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239610"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 309 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239611"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 323 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239612"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 336 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239613"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 349 · prototype

```
RunTasks(Tasks,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239614"></a>

## AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 372 · prototype

```
Tasks. AddBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-239615"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 374 · prototype

```
RunTasks(Tasks,true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239616"></a>

## AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 406 · prototype

```
Tasks. AddBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-239617"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 408 · prototype

```
RunTasks(Tasks,true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239618"></a>

## AddBarrier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 440 · prototype

```
Tasks. AddBarrier()
```

Реализация для этой записи пока не установлена.

<a id="sym-239619"></a>

## RunTasks

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 442 · prototype

```
RunTasks(Tasks,true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 480](symbols-0240.md#sym-239620)

<a id="sym-239620"></a>

## __anona450fd7e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 456 · function

```
__anona450fd7e0102(bool bWithComparisons)
```

Лямбда AST · строки 456–492

```
455 Захват лямбды — [this, Storage]
457 Объявляет — constexpr int32 Count = 1000;
459 Объявляет — TArray<RowHandle> Array;
460 Вызывает Array.Reserve(Count)
462 Цикл — for (int32 Random = 0; Random < Count; ++Random)
464   Вызывает Array.Add(FMath::Rand32())
467 Объявляет — TArray<RowHandle> Compare = Array;
468 Вызывает Algo::StableSort(Compare)
470 Объявляет — TArray<FPrefix> Prefixes;
471 Объявляет — TArray<FPrefix> PrefixesShadow;
472 Вызывает Prefixes.AddUninitialized(Array.Num())
473 Вызывает PrefixesShadow.AddUninitialized(Array.Num())
475 Объявляет — TSharedPtr<FPrefixExpandedColumnSorter> PrefixExpandedSorter = MakeShared<FPrefixExpandedColumnSorter>();
476 Объявляет — FSortTasks Tasks;
477 Вызывает Tasks.CollectPrefixes(Prefixes, Array, *Storage, PrefixExpandedSorter, 50)
478 Вызывает Tasks.AddBarrier()
479 Вызывает Tasks.BucketizeRange(Array, Prefixes, PrefixesShadow, PrefixExpandedSorter, *Storage, 50, bWithComparisons ? 50 : 0)
480 Вызывает RunTasks(Tasks, true)
482 Цикл — for (int32 Index = 0; Index < Count; ++Index)
484   Если (Array[Index] != Compare[Index])
486     Вызывает CHECK_MESSAGE( *FString::Printf(TEXT("Sorted array didn't match expectation. First conflict at index %i."), Index), false)
489     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239621"></a>

## BucketizeRangeLargeNumber

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 496 · prototype

```
BucketizeRangeLargeNumber(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-239622"></a>

## BucketizeRangeLargeNumber

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowSortNodeTests.cpp, строка 501 · prototype

```
BucketizeRangeLargeNumber(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-239623"></a>

## View

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowViewNodeTests.cpp, строка 17 · prototype

```
FRowViewNode View(RowHandles)
```

Реализация для этой записи пока не установлена.

<a id="sym-239624"></a>

## View

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowViewNodeTests.cpp, строка 31 · prototype

```
FRowViewNode View(RowHandles)
```

Реализация для этой записи пока не установлена.

<a id="sym-239625"></a>

## MarkDirty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/Tests/TedsRowViewNodeTests.cpp, строка 34 · prototype

```
View. MarkDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-239626"></a>

## UE::Editor::RevisionControl::Private::DetermineOverlayColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 56 · function

```
FColor UE::Editor::RevisionControl::Private::DetermineOverlayColor(const ICommonQueryContext & SCCContext,const FTypedElementUObjectColumn & Actor,bool bSelected)
```

AST · строки 56–129

```
58 Вызывает check(IsInGameThread())
60 Объявляет — const URevisionControlOverlaySettings* Settings = GetDefault<URevisionControlOverlaySettings>();
61 Объявляет — const uint8 Alpha = FMath::Lerp<uint8>(static_cast<uint8>(0), static_cast<uint8>(255), static_cast<float>(Settings->OverlayAlpha) / 100.f);
63 Ветка препроцессора — #if ENABLE_OVERLAY_DEBUG
64   Если (int32 Force = CVarDebugForceColorOnAll.GetValueOnGameThread())
66     Выбор ветви — switch(Force)
68       Ветка 1
69         Возвращает FColor(255, 0, 0, Alpha)
70       Ветка 2
71         Возвращает FColor(0, 255, 0, Alpha)
72       Ветка 3
73         Возвращает FColor(0, 0, 255, Alpha)
74       Ветка 4
75         Возвращает FColor(255, 255, 255, Alpha)
81 Объявляет — bool bExternal = Actor.Object.IsValid() ? Cast<AActor>(Actor.Object)->IsPackageExternal() : false;
82 Объявляет — bool bIgnored = !bExternal;
83 Если (!bIgnored && !bSelected)
85   Объявляет — const FSccStateColumn* SccState = SCCContext.GetColumn<FSccStateColumn>();
88   Если (SccState && SccState->bIsNotCurrent)
90     Если (Settings->bShowNotAtHeadRevision)
93       Возвращает FColor(225, 255, 61, Alpha)
98   Если (SccState && SccState->bIsExternallyLocked)
100     Если (Settings->bShowCheckedOutByOtherUser)
103       Возвращает FColor(239, 53, 53, Alpha)
108   Если (SccState && SccState->Modification == ESCCModification::Added)
110     Если (Settings->bShowOpenForAdd)
113       Возвращает FColor(0, 112, 224, Alpha)
118   Если (SccState && SccState->bIsLocked)
120     Если (Settings->bShowCheckedOut)
123       Возвращает FColor(31, 228, 75, Alpha)
128 Возвращает FColor(ForceInitToZero)
```

<a id="sym-239627"></a>

## URevisionControlDataStorageFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 132 · function

```
void URevisionControlDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 132–140

```
134 Объявляет — using namespace UE::Editor::DataStorage;
135 Вызывает DataStorage.RegisterTable( TTypedElementColumnTypeList< FTypedElementPackagePathColumn, FTypedElementPackageLoadedPathColumn, FSccStateColumn>(), PackageTableName)
```

<a id="sym-239628"></a>

## URevisionControlDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 142 · function

```
void URevisionControlDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 142–227

```
144 Объявляет — using namespace UE::Editor::DataStorage;
145 Объявляет — using namespace UE::Editor::RevisionControl::Private;
147 Вызывает CVarAutoPopulateState->AsVariable()->OnChangedDelegate().AddLambda( [this, &DataStorage](IConsoleVariable* AutoPopulate) { if (AutoPopulate->GetBool()) { RegisterFetchUpdates(DataStorage); } else { DataStorage.UnregisterQuery(MonitorNewPackagesHandle); MonitorNewPackagesHandle = InvalidQueryHandle; DataStorage.UnregisterQuery(FetchUpdates); FetchUpdates = InvalidQueryHandle; DataStorage.UnregisterQuery(StopFetchUpdates); StopFetchUpdates = InvalidQueryHandle; DataStorage.UnregisterQuery(RemoveStatusUpdateEndedTagQuery); RemoveStatusUpdateEndedTagQuery = InvalidQueryHandle; DataStorage.UnregisterQuery(RemoveStatusUpdateRequiredTagQuery); RemoveStatusUpdateRequiredTagQuery = InvalidQueryHandle; DataStorage.UnregisterQuery(RemoveSccStateDirtyTagQuery); RemoveSccStateDirtyTagQuery = InvalidQueryHandle; } } )
177 Вызывает CVarEnableOverlays->AsVariable()->OnChangedDelegate().AddLambda( [this, &DataStorage](IConsoleVariable* EnableOverlays) { if (EnableOverlays->GetBool()) { DataStorage.UnregisterQuery(RemoveOverlays); RemoveOverlays = InvalidQueryHandle; RegisterApplyOverlays(DataStorage); } else { DataStorage.UnregisterQuery(ApplyOverlaysObjectToSCC); ApplyOverlaysObjectToSCC = InvalidQueryHandle; DataStorage.UnregisterQuery(SelectionAdded); SelectionAdded = InvalidQueryHandle; DataStorage.UnregisterQuery(SelectionRemoved); SelectionRemoved = InvalidQueryHandle; DataStorage.UnregisterQuery(PackageReferenceAdded); PackageReferenceAdded = InvalidQueryHandle; DataStorage.UnregisterQuery(UpdateSCCForActors); UpdateSCCForActors = InvalidQueryHandle; DataStorage.UnregisterQuery(UpdateOverlays); UpdateOverlays = InvalidQueryHandle; RegisterRemoveOverlays(DataStorage); } } )
212 Если (CVarAutoPopulateState->GetBool())
214   Вызывает RegisterFetchUpdates(DataStorage)
217 Если (CVarEnableOverlays->GetBool())
219   Вызывает RegisterApplyOverlays(DataStorage)
221 Иначе
223   Вызывает RegisterRemoveOverlays(DataStorage)
226 Вызывает RegisterGeneralQueries(DataStorage)
```

<a id="sym-239629"></a>

## URevisionControlDataStorageFactory::RegisterQueries::__anonc28c3ee60102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 149 · function

```
URevisionControlDataStorageFactory::RegisterQueries::__anonc28c3ee60102(IConsoleVariable* AutoPopulate)
```

Лямбда AST · строки 149–174

```
148 Захват лямбды — [this, &DataStorage]
150 Если (AutoPopulate->GetBool())
152   Вызывает RegisterFetchUpdates(DataStorage)
154 Иначе
156   Вызывает DataStorage.UnregisterQuery(MonitorNewPackagesHandle)
157   Записывает в MonitorNewPackagesHandle значение InvalidQueryHandle
159   Вызывает DataStorage.UnregisterQuery(FetchUpdates)
160   Записывает в FetchUpdates значение InvalidQueryHandle
162   Вызывает DataStorage.UnregisterQuery(StopFetchUpdates)
163   Записывает в StopFetchUpdates значение InvalidQueryHandle
165   Вызывает DataStorage.UnregisterQuery(RemoveStatusUpdateEndedTagQuery)
166   Записывает в RemoveStatusUpdateEndedTagQuery значение InvalidQueryHandle
168   Вызывает DataStorage.UnregisterQuery(RemoveStatusUpdateRequiredTagQuery)
169   Записывает в RemoveStatusUpdateRequiredTagQuery значение InvalidQueryHandle
171   Вызывает DataStorage.UnregisterQuery(RemoveSccStateDirtyTagQuery)
172   Записывает в RemoveSccStateDirtyTagQuery значение InvalidQueryHandle
```

<a id="sym-239630"></a>

## URevisionControlDataStorageFactory::RegisterQueries::__anonc28c3ee60202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 179 · function

```
URevisionControlDataStorageFactory::RegisterQueries::__anonc28c3ee60202(IConsoleVariable* EnableOverlays)
```

Лямбда AST · строки 179–209

```
178 Захват лямбды — [this, &DataStorage]
180 Если (EnableOverlays->GetBool())
182   Вызывает DataStorage.UnregisterQuery(RemoveOverlays)
183   Записывает в RemoveOverlays значение InvalidQueryHandle
185   Вызывает RegisterApplyOverlays(DataStorage)
187 Иначе
189   Вызывает DataStorage.UnregisterQuery(ApplyOverlaysObjectToSCC)
190   Записывает в ApplyOverlaysObjectToSCC значение InvalidQueryHandle
192   Вызывает DataStorage.UnregisterQuery(SelectionAdded)
193   Записывает в SelectionAdded значение InvalidQueryHandle
195   Вызывает DataStorage.UnregisterQuery(SelectionRemoved)
196   Записывает в SelectionRemoved значение InvalidQueryHandle
198   Вызывает DataStorage.UnregisterQuery(PackageReferenceAdded)
199   Записывает в PackageReferenceAdded значение InvalidQueryHandle
201   Вызывает DataStorage.UnregisterQuery(UpdateSCCForActors)
202   Записывает в UpdateSCCForActors значение InvalidQueryHandle
204   Вызывает DataStorage.UnregisterQuery(UpdateOverlays)
205   Записывает в UpdateOverlays значение InvalidQueryHandle
207   Вызывает RegisterRemoveOverlays(DataStorage)
```

<a id="sym-239631"></a>

## URevisionControlDataStorageFactory::UpdateOverlaysForSCCState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 229 · function

```
void URevisionControlDataStorageFactory::UpdateOverlaysForSCCState(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 229–232

```
231 Вызывает DataStorage->ActivateQueries(TEXT("UpdateSCCForActors"))
```

<a id="sym-239632"></a>

## URevisionControlDataStorageFactory::UpdateOverlayColors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 234 · function

```
void URevisionControlDataStorageFactory::UpdateOverlayColors(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 234–237

```
236 Вызывает DataStorage->ActivateQueries(TEXT("UpdateOverlayForActors"))
```

<a id="sym-239633"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 239 · function

```
void URevisionControlDataStorageFactory::RegisterFetchUpdates(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 239–359

```
241 Объявляет — using namespace UE::Editor::DataStorage::Queries;
243 Объявляет — FSourceControlFileStatusMonitor& FileStatusMonitor = ISourceControlModule::Get().GetSourceControlFileStatusMonitor();
246 Если (MonitorNewPackagesHandle == InvalidQueryHandle)
248   Записывает в MonitorNewPackagesHandle значение DataStorage.RegisterQuery( Select( TEXT("Add FSCCStatusUpdateRequiredTag on new Package reference"), FObserver::OnAdd<FTypedElementPackageReference>() .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementPackageReference& PackageReference) { Context.AddColumns<FSCCStatusUpdateRequiredTag>(Row); }) .Compile())
260 Если (FetchUpdates == InvalidQueryHandle)
262   Записывает в FetchUpdates значение DataStorage.RegisterQuery( Select( TEXT("Start monitoring source control statuses when status update is required"), FObserver::OnAdd<FSCCStatusUpdateRequiredTag>() .SetExecutionMode(EExecutionMode::GameThread), [this, &FileStatusMonitor, &DataStorage](IQueryContext& Context, const FTypedElementPackageReference& PackageReference) { static FSourceControlFileStatusMonitor::FOnSourceControlFileStatus EmptyDelegate{}; if (const FTypedElementPackageFilePathOnDiskColumn* FilePathColumn = DataStorage.GetColumn<FTypedElementPackageFilePathOnDiskColumn>(PackageReference.Row)) { // do not monitor file not on disk, they would stay in the monitoring queue forever... // I think there is a use case for adding a file to the FileStatusMonitor before the file // is actually saved on disk see UnsavedAssetsTracker, but in our case, we definitely want // only files that exists. if (FPaths::FileExists(FilePathColumn->FilePathOnDisk)) { FileStatusMonitor.StartMonitoringFile( reinterpret_cast<uintptr_t>(this), FilePathColumn->FilePathOnDisk, EmptyDelegate); } } }) .Compile())
291 Если (StopFetchUpdates == InvalidQueryHandle)
293   Записывает в StopFetchUpdates значение DataStorage.RegisterQuery( Select( TEXT("Stop monitoring source control statuses when SCC sync has completed"), FObserver::OnAdd<FSCCStatusUpdateEndedTag>() .SetExecutionMode(EExecutionMode::GameThread), [this, &FileStatusMonitor, &DataStorage](IQueryContext& Context, RowHandle PackageRow) { if (const FTypedElementPackageFilePathOnDiskColumn* FilePathColumn = DataStorage.GetColumn<FTypedElementPackageFilePathOnDiskColumn>(PackageRow)) { FileStatusMonitor.StopMonitoringFile( reinterpret_cast<uintptr_t>(this), FilePathColumn->FilePathOnDisk ); } }) .Compile())
311 Если (RemoveStatusUpdateEndedTagQuery == InvalidQueryHandle)
314   Записывает в RemoveStatusUpdateEndedTagQuery значение DataStorage.RegisterQuery( Select( TEXT("Remove FSCCStatusUpdateEndedTag after observers have processed it"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row) { Context.RemoveColumns<FSCCStatusUpdateEndedTag>(Row); }) .Where() .All<FSCCStatusUpdateEndedTag>() .Compile())
328 Если (RemoveStatusUpdateRequiredTagQuery == InvalidQueryHandle)
330   Записывает в RemoveStatusUpdateRequiredTagQuery значение DataStorage.RegisterQuery( Select( TEXT("Remove FSCCStatusUpdateRequiredTag after observers have processed it"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row) { Context.RemoveColumns<FSCCStatusUpdateRequiredTag>(Row); }) .Where() .All<FSCCStatusUpdateRequiredTag>() .Compile())
344 Если (RemoveSccStateDirtyTagQuery == InvalidQueryHandle)
346   Записывает в RemoveSccStateDirtyTagQuery значение DataStorage.RegisterQuery( Select( TEXT("Remove FSccStateDirtyTag after observers have processed it"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row) { Context.RemoveColumns<FSccStateDirtyTag>(Row); }) .Where() .All<FSccStateDirtyTag>() .Compile())
```

<a id="sym-239634"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 254 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60302(IQueryContext& Context, RowHandle Row, const FTypedElementPackageReference& PackageReference)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — []
255 Вызывает Context.AddColumns<FSCCStatusUpdateRequiredTag>(Row)
```

<a id="sym-239635"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 268 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60402(IQueryContext& Context, const FTypedElementPackageReference& PackageReference)
```

Лямбда AST · строки 268–285

```
267 Захват лямбды — [this, &FileStatusMonitor, &DataStorage]
269 Объявляет — static FSourceControlFileStatusMonitor::FOnSourceControlFileStatus EmptyDelegate{};
271 Если (const FTypedElementPackageFilePathOnDiskColumn* FilePathColumn = DataStorage.GetColumn<FTypedElementPackageFilePathOnDiskColumn>(PackageReference.Row))
277   Если (FPaths::FileExists(FilePathColumn->FilePathOnDisk))
279     Вызывает FileStatusMonitor.StartMonitoringFile( reinterpret_cast<uintptr_t>(this), FilePathColumn->FilePathOnDisk, EmptyDelegate)
```

<a id="sym-239636"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 299 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60502(IQueryContext& Context, RowHandle PackageRow)
```

Лямбда AST · строки 299–307

```
298 Захват лямбды — [this, &FileStatusMonitor, &DataStorage]
300 Если (const FTypedElementPackageFilePathOnDiskColumn* FilePathColumn = DataStorage.GetColumn<FTypedElementPackageFilePathOnDiskColumn>(PackageRow))
302   Вызывает FileStatusMonitor.StopMonitoringFile( reinterpret_cast<uintptr_t>(this), FilePathColumn->FilePathOnDisk )
```

<a id="sym-239637"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 320 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60602(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Вызывает Context.RemoveColumns<FSCCStatusUpdateEndedTag>(Row)
```

<a id="sym-239638"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 336 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60702(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Вызывает Context.RemoveColumns<FSCCStatusUpdateRequiredTag>(Row)
```

<a id="sym-239639"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 352 · function

```
URevisionControlDataStorageFactory::RegisterFetchUpdates::__anonc28c3ee60802(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — []
353 Вызывает Context.RemoveColumns<FSccStateDirtyTag>(Row)
```

<a id="sym-239640"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 361 · function

```
void URevisionControlDataStorageFactory::RegisterApplyOverlays(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 361–556

```
363 Объявляет — using namespace UE::Editor::DataStorage::Queries;
364 Объявляет — using namespace UE::Editor::RevisionControl::Private;
366 Если (ApplyOverlaysObjectToSCC == InvalidQueryHandle)
368   Записывает в ApplyOverlaysObjectToSCC значение DataStorage.RegisterQuery( Select() .ReadOnly<FTypedElementPackagePathColumn>() .ReadOnly<FSccStateColumn>(EOptional::Yes) .Compile())
375 Если (UpdateSCCForActors == InvalidQueryHandle)
377   Вызывает check(ApplyOverlaysObjectToSCC != InvalidQueryHandle)
384   Записывает в UpdateSCCForActors значение DataStorage.RegisterQuery( Select( TEXT("Update overlay for all actors"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .SetExecutionMode(EExecutionMode::GameThread) .MakeActivatable(TEXT("UpdateSCCForActors")), [](IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementUObjectColumn& Actor, const FTypedElementPackageReference& PackageReference) { // Run a subquery on the SCC row to determine the overlay color ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); // If there is no overlay color, simply remove the column if (Color.Bits == 0) { ActorQueryContext.RemoveColumns<FTypedElementViewportOverlayColorColumn>(ObjectRow); return; } // If we already have the color column, only update it if the color has changed if(const FTypedElementViewportOverlayColorColumn* OverlayColorColumn = ActorQueryContext.GetColumn<FTypedElementViewportOverlayColorColumn>()) { if (Color != OverlayColorColumn->OverlayColor) { // Update color and add dirty flag to trigger rendering update ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow); } } // If we don't have the color column, add it else { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) ); }) .ReadOnly<FTypedElementViewportOverlayColorColumn>(EOptional::Yes) .Where() .All<FTypedElementActorTag>() .DependsOn() .SubQuery(ApplyOverlaysObjectToSCC) .Compile())
431 Если (SelectionAdded == InvalidQueryHandle)
433   Записывает в SelectionAdded значение DataStorage.RegisterQuery( Select( TEXT("Update Overlay on Selection"), FObserver::OnAdd<FTypedElementSelectionColumn>(), [this](IQueryContext& Context, RowHandle RowHandle, const FTypedElementSelectionColumn& SelectionColumn) { // We only care about the level editor's selection set for now. When the selection column is made dynamic // we can directly query for it if(SelectionColumn.SelectionSet.IsNone()) { // Since we know DetermineOverlayColor() removes the overlay when the row is selected we can directly // remove the column here to skip the need to do all the checks in there. But if that logic ever // changes we will have to update it here too Context.RemoveColumns<FTypedElementViewportOverlayColorColumn>(RowHandle); } }) .Where() .All<FTypedElementActorTag, FTypedElementViewportOverlayColorColumn, FTypedElementPackageReference>() .Compile())
454 Если (SelectionRemoved == InvalidQueryHandle)
456   Записывает в SelectionRemoved значение DataStorage.RegisterQuery( Select( TEXT("Update Overlay on Deselection"), FObserver::OnRemove<FTypedElementSelectionColumn>(), [this](IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementSelectionColumn& SelectionColumn, const FTypedElementPackageReference& PackageReference, const FTypedElementUObjectColumn& Actor) { // We only care about the level editor's selection set for now. When the selection column is made dynamic // we can directly query for it if(SelectionColumn.SelectionSet.IsNone()) { // When an item is deselected, add the viewport overlay color column to it if applicable ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { // We manually set the selection as false because the item is being deslected, but the row still has the selection column // when the observer is fired bool bSelected = false; FColor Color = DetermineOverlayColor(SubQueryContext, Actor, bSelected); if (Color.Bits != 0) { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) ); } }) .Where() .All<FTypedElementActorTag>() .DependsOn() .SubQuery(ApplyOverlaysObjectToSCC) .Compile())
490 Если (PackageReferenceAdded == InvalidQueryHandle)
498   Записывает в PackageReferenceAdded значение DataStorage.RegisterQuery( Select( TEXT("Add overlay on package reference added"), FObserver::OnAdd<FTypedElementPackageReference>(), [this](IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementPackageReference& PackageReference, const FTypedElementUObjectColumn& Actor) { ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); if (Color.Bits != 0) { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) ); }) .Where() .All<FTypedElementActorTag>() .None<FTypedElementViewportOverlayColorColumn>() .DependsOn() .SubQuery(ApplyOverlaysObjectToSCC) .Compile())
525 Если (UpdateOverlays == InvalidQueryHandle)
527   Записывает в UpdateOverlays значение DataStorage.RegisterQuery( Select( TEXT("Update overlay color for actors with overlays"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .SetExecutionMode(EExecutionMode::GameThread) .MakeActivatable(TEXT("UpdateOverlayForActors")), [](IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementUObjectColumn& Actor, const FTypedElementPackageReference& PackageReference, FTypedElementViewportOverlayColorColumn& OverlayColorColumn) { ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor, &OverlayColorColumn](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); if (Color != OverlayColorColumn.OverlayColor) { // Update color and add dirty flag to trigger rendering update OverlayColorColumn.OverlayColor = Color; ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow); } }) ); }) .Where() .All<FTypedElementActorTag>() .DependsOn() .SubQuery(ApplyOverlaysObjectToSCC) .Compile())
```

<a id="sym-239641"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 391 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60902(IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementUObjectColumn& Actor, const FTypedElementPackageReference& PackageReference)
```

Лямбда AST · строки 391–422

```
390 Захват лямбды — []
393 Вызывает ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); // If there is no overlay color, simply remove the column if (Color.Bits == 0) { ActorQueryContext.RemoveColumns<FTypedElementViewportOverlayColorColumn>(ObjectRow); return; } // If we already have the color column, only update it if the color has changed if(const FTypedElementViewportOverlayColorColumn* OverlayColorColumn = ActorQueryContext.GetColumn<FTypedElementViewportOverlayColorColumn>()) { if (Color != OverlayColorColumn->OverlayColor) { // Update color and add dirty flag to trigger rendering update ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow); } } // If we don't have the color column, add it else { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) )
```

<a id="sym-239642"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60902::__anonc28c3ee60a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 395 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60902::__anonc28c3ee60a02(const ISubqueryContext& SubQueryContext)
```

Лямбда AST · строки 395–420

```
394 Захват лямбды — [&ActorQueryContext, &ObjectRow, &Actor]
396 Объявляет — FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>());
399 Если (Color.Bits == 0)
401   Вызывает ActorQueryContext.RemoveColumns<FTypedElementViewportOverlayColorColumn>(ObjectRow)
402   Завершает вызов без значения
406 Если (const FTypedElementViewportOverlayColorColumn* OverlayColorColumn = ActorQueryContext.GetColumn<FTypedElementViewportOverlayColorColumn>())
408   Если (Color != OverlayColorColumn->OverlayColor)
411     Вызывает ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color })
412     Вызывает ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow)
416 Иначе
418   Вызывает ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color })
```

<a id="sym-239643"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 438 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60b02(IQueryContext& Context, RowHandle RowHandle, const FTypedElementSelectionColumn& SelectionColumn)
```

Лямбда AST · строки 438–448

```
437 Захват лямбды — [this]
441 Если (SelectionColumn.SelectionSet.IsNone())
446   Вызывает Context.RemoveColumns<FTypedElementViewportOverlayColorColumn>(RowHandle)
```

<a id="sym-239644"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 462 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60c02(IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementSelectionColumn& SelectionColumn, const FTypedElementPackageReference& PackageReference, const FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 462–482

```
460 Захват лямбды — [this]
465 Если (SelectionColumn.SelectionSet.IsNone())
468   Вызывает ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { // We manually set the selection as false because the item is being deslected, but the row still has the selection column // when the observer is fired bool bSelected = false; FColor Color = DetermineOverlayColor(SubQueryContext, Actor, bSelected); if (Color.Bits != 0) { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) )
```

<a id="sym-239645"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60c02::__anonc28c3ee60d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 470 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60c02::__anonc28c3ee60d02(const ISubqueryContext& SubQueryContext)
```

Лямбда AST · строки 470–479

```
469 Захват лямбды — [&ActorQueryContext, &ObjectRow, &Actor]
473 Объявляет — bool bSelected = false;
474 Объявляет — FColor Color = DetermineOverlayColor(SubQueryContext, Actor, bSelected);
475 Если (Color.Bits != 0)
477   Вызывает ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color })
```

<a id="sym-239646"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 504 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60e02(IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementPackageReference& PackageReference, const FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 504–515

```
502 Захват лямбды — [this]
505 Вызывает ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); if (Color.Bits != 0) { ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color }); } }) )
```

<a id="sym-239647"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60e02::__anonc28c3ee60f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 507 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee60e02::__anonc28c3ee60f02(const ISubqueryContext& SubQueryContext)
```

Лямбда AST · строки 507–513

```
506 Захват лямбды — [&ActorQueryContext, &ObjectRow, &Actor]
508 Объявляет — FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>());
509 Если (Color.Bits != 0)
511   Вызывает ActorQueryContext.AddColumn<FTypedElementViewportOverlayColorColumn>(ObjectRow, { .OverlayColor = Color })
```

<a id="sym-239648"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee61002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 535 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee61002(IQueryContext& ActorQueryContext, RowHandle ObjectRow, const FTypedElementUObjectColumn& Actor, const FTypedElementPackageReference& PackageReference, FTypedElementViewportOverlayColorColumn& OverlayColorColumn)
```

Лямбда AST · строки 535–549

```
533 Захват лямбды — []
536 Вызывает ActorQueryContext.RunSubquery(0, PackageReference.Row, CreateSubqueryCallbackBinding( [&ActorQueryContext, &ObjectRow, &Actor, &OverlayColorColumn](const ISubqueryContext& SubQueryContext) { FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>()); if (Color != OverlayColorColumn.OverlayColor) { // Update color and add dirty flag to trigger rendering update OverlayColorColumn.OverlayColor = Color; ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow); } }) )
```

<a id="sym-239649"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee61002::__anonc28c3ee61102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 538 · function

```
URevisionControlDataStorageFactory::RegisterApplyOverlays::__anonc28c3ee61002::__anonc28c3ee61102(const ISubqueryContext& SubQueryContext)
```

Лямбда AST · строки 538–547

```
537 Захват лямбды — [&ActorQueryContext, &ObjectRow, &Actor, &OverlayColorColumn]
539 Объявляет — FColor Color = DetermineOverlayColor(SubQueryContext, Actor, ActorQueryContext.HasColumn<FTypedElementSelectionColumn>());
541 Если (Color != OverlayColorColumn.OverlayColor)
544   Записывает в OverlayColorColumn.OverlayColor значение Color
545   Вызывает ActorQueryContext.AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow)
```

<a id="sym-239650"></a>

## URevisionControlDataStorageFactory::RegisterRemoveOverlays

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 558 · function

```
void URevisionControlDataStorageFactory::RegisterRemoveOverlays(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 558–583

```
560 Объявляет — using namespace UE::Editor::DataStorage::Queries;
562 Если (RemoveOverlays == InvalidQueryHandle)
569   Записывает в RemoveOverlays значение DataStorage.RegisterQuery( Select( TEXT("Remove selection overlay colors"), // This is in PrePhysics because the overlay->actor query is in DuringPhysics and contexts don't flush changes between tick groups FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle ObjectRow, FTypedElementUObjectColumn& Actor, const FTypedElementViewportOverlayColorColumn& ViewportColor) { Context.RemoveColumns<FTypedElementViewportOverlayColorColumn>(ObjectRow); }) .Where() .All<FTypedElementActorTag>() .Compile())
```

<a id="sym-239651"></a>

## URevisionControlDataStorageFactory::RegisterRemoveOverlays::__anonc28c3ee61202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 576 · function

```
URevisionControlDataStorageFactory::RegisterRemoveOverlays::__anonc28c3ee61202(IQueryContext& Context, RowHandle ObjectRow, FTypedElementUObjectColumn& Actor, const FTypedElementViewportOverlayColorColumn& ViewportColor)
```

Лямбда AST · строки 576–578

```
575 Захват лямбды — []
577 Вызывает Context.RemoveColumns<FTypedElementViewportOverlayColorColumn>(ObjectRow)
```

<a id="sym-239652"></a>

## URevisionControlDataStorageFactory::RegisterGeneralQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.cpp, строка 585 · function

```
void URevisionControlDataStorageFactory::RegisterGeneralQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 585–591

```
587 Объявляет — using namespace UE::Editor::DataStorage::Queries;
588 Объявляет — using namespace UE::Editor::RevisionControl::Private;
```

<a id="sym-239653"></a>

## URevisionControlDataStorageFactory::~URevisionControlDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 22 · prototype

```
URevisionControlDataStorageFactory::~URevisionControlDataStorageFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239654"></a>

## URevisionControlDataStorageFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 24 · prototype

```
void URevisionControlDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239627)

<a id="sym-239655"></a>

## URevisionControlDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 25 · prototype

```
void URevisionControlDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239628)

<a id="sym-239656"></a>

## URevisionControlDataStorageFactory::UpdateOverlaysForSCCState

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 28 · prototype

```
void URevisionControlDataStorageFactory::UpdateOverlaysForSCCState(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239631)

Комментарий исходника

```
Update the overlays for all SCC rows that contain the Column specified
```

<a id="sym-239657"></a>

## URevisionControlDataStorageFactory::UpdateOverlayColors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 31 · prototype

```
void URevisionControlDataStorageFactory::UpdateOverlayColors(UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239632)

Комментарий исходника

```
Update the color for all actors that currently have an overlay
```

<a id="sym-239658"></a>

## URevisionControlDataStorageFactory::RegisterFetchUpdates

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 35 · prototype

```
void URevisionControlDataStorageFactory::RegisterFetchUpdates(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239633)

<a id="sym-239659"></a>

## URevisionControlDataStorageFactory::RegisterApplyOverlays

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 36 · prototype

```
void URevisionControlDataStorageFactory::RegisterApplyOverlays(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239640)

<a id="sym-239660"></a>

## URevisionControlDataStorageFactory::RegisterRemoveOverlays

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 37 · prototype

```
void URevisionControlDataStorageFactory::RegisterRemoveOverlays(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239650)

<a id="sym-239661"></a>

## URevisionControlDataStorageFactory::RegisterGeneralQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Processors/RevisionControlProcessors.h, строка 38 · prototype

```
void URevisionControlDataStorageFactory::RegisterGeneralQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239652)

<a id="sym-239662"></a>

## UE::Editor::RevisionControl::Private::ResolvePackageReference

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 29 · function

```
void UE::Editor::RevisionControl::Private::ResolvePackageReference(IQueryContext & Context,UPackage * Package,const UObject * Object,RowHandle Row,RowHandle PackageRow,const FString & InFullFilePathOnDisk)
```

AST · строки 29–87

```
31 Объявляет — FTypedElementPackageReference PackageReference;
32 Записывает в PackageReference.Row значение PackageRow
33 Вызывает Context.AddColumn(Row, MoveTemp(PackageReference))
35 Объявляет — FTypedElementPackagePathColumn PathColumn;
36 Объявляет — FTypedElementPackageLoadedPathColumn LoadedPathColumn;
37 Объявляет — FTypedElementPackageFilePathOnDiskColumn FilePathOnDiskColumn;
39 Вызывает Package->GetPathName(nullptr, PathColumn.Path)
40 Записывает в LoadedPathColumn.LoadedPath значение Package->GetLoadedPath()
41 Записывает в FilePathOnDiskColumn.FilePathOnDisk значение InFullFilePathOnDisk
43 Вызывает Context.AddColumn(PackageRow, MoveTemp(PathColumn))
44 Вызывает Context.AddColumn(PackageRow, MoveTemp(LoadedPathColumn))
45 Вызывает Context.AddColumn(PackageRow, MoveTemp(FilePathOnDiskColumn))
48 Если (Package != GetTransientPackage() && !Package->HasAnyFlags(RF_Transient))
50   Если (Object->HasAnyFlags(RF_HasExternalPackage))
52     Если (const UObject* ExternalPackage = Object->GetExternalPackage(); Package == ExternalPackage)
54       Вызывает Context.AddColumns<FTedsPrimaryPackageObjectTag>(Row)
58   Иначе
58     Если (Context.HasColumn<FTypedElementClassDefaultObjectTag>())
60       Объявляет — const UObject* PackageObjectCDO = nullptr;
62       Если (const UBlueprint* PackageObjectBP = Cast<UBlueprint>(Object))
64         Если (const TSubclassOf<UObject> PackageObjectBPGeneratedClass = PackageObjectBP->GeneratedClass)
66           Записывает в PackageObjectCDO значение PackageObjectBPGeneratedClass->GetDefaultObject()
69       Иначе
71         Записывает в PackageObjectCDO значение Object->GetClass()->GetDefaultObject()
74       Если (Object == PackageObjectCDO)
76         Вызывает Context.AddColumns<FTedsPrimaryPackageObjectTag>(Row)
81 Если (Package->IsDirty())
83   Вызывает Context.AddColumns<FTedsPackageDirtyTag>(Row)
86 Вызывает Context.SetParentRow(Row, PackageRow)
```

<a id="sym-239663"></a>

## UTypedElementUObjectPackagePathFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 91 · function

```
void UTypedElementUObjectPackagePathFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 91–101

```
93 Объявляет — using namespace UE::Editor::DataStorage;
95 Объявляет — const FHierarchyRegistrationParams Params { .Name = PackageHierarchyName, };
100 Вызывает DataStorage.RegisterHierarchy(Params)
```

<a id="sym-239664"></a>

## UTypedElementUObjectPackagePathFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 103 · function

```
void UTypedElementUObjectPackagePathFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 103–150

```
105 Объявляет — using namespace UE::Editor::DataStorage::Queries;
107 Вызывает UE::Editor::RevisionControl::Private::CVarSyncPackageInformation->AsVariable()->OnChangedDelegate().AddLambda( [this, &DataStorage](IConsoleVariable* AutoPopulate) { if (AutoPopulate->GetBool()) { RegisterTryAddPackageRef(DataStorage); } else { DataStorage.UnregisterQuery(TryAddPackageRef); DataStorage.UnregisterQuery(TryReplacePackageRef); } } )
121 Вызывает DataStorage.RegisterQuery( Select( TEXT("Resolve package references"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementPackageUnresolvedReference& UnresolvedPackageReference) { const RowHandle PackageRow = Context.LookupMappedRow( UE::Editor::RevisionControl::MappingDomain, FMapKeyView(UnresolvedPackageReference.PathOnDisk)); if (!Context.IsRowAvailable(PackageRow)) { return; } if (const UObject* ObjectInstance = Object.Object.Get(); IsValid(ObjectInstance)) { if (UPackage* Package = ObjectInstance->GetPackage()) { Context.RemoveColumns(Row, { FTypedElementPackageUnresolvedReference::StaticStruct() }); UE::Editor::RevisionControl::Private::ResolvePackageReference(Context, Package, ObjectInstance, Row, PackageRow, UnresolvedPackageReference.PathOnDisk); } } }) .AccessesHierarchy(UE::Editor::DataStorage::PackageHierarchyName) .Compile())
146 Если (UE::Editor::RevisionControl::Private::CVarSyncPackageInformation->GetBool())
148   Вызывает RegisterTryAddPackageRef(DataStorage)
```

<a id="sym-239665"></a>

## UTypedElementUObjectPackagePathFactory::RegisterQueries::__anon8d60656d0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 109 · function

```
UTypedElementUObjectPackagePathFactory::RegisterQueries::__anon8d60656d0102(IConsoleVariable* AutoPopulate)
```

Лямбда AST · строки 109–119

```
108 Захват лямбды — [this, &DataStorage]
110 Если (AutoPopulate->GetBool())
112   Вызывает RegisterTryAddPackageRef(DataStorage)
114 Иначе
116   Вызывает DataStorage.UnregisterQuery(TryAddPackageRef)
117   Вызывает DataStorage.UnregisterQuery(TryReplacePackageRef)
```

<a id="sym-239666"></a>

## UTypedElementUObjectPackagePathFactory::RegisterQueries::__anon8d60656d0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 126 · function

```
UTypedElementUObjectPackagePathFactory::RegisterQueries::__anon8d60656d0202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementPackageUnresolvedReference& UnresolvedPackageReference)
```

Лямбда AST · строки 126–142

```
125 Захват лямбды — []
127 Объявляет — const RowHandle PackageRow = Context.LookupMappedRow( UE::Editor::RevisionControl::MappingDomain, FMapKeyView(UnresolvedPackageReference.PathOnDisk));
129 Если (!Context.IsRowAvailable(PackageRow))
131   Завершает вызов без значения
133 Если (const UObject* ObjectInstance = Object.Object.Get(); IsValid(ObjectInstance))
135   Если (UPackage* Package = ObjectInstance->GetPackage())
137     Вызывает Context.RemoveColumns(Row, { FTypedElementPackageUnresolvedReference::StaticStruct() })
139     Вызывает UE::Editor::RevisionControl::Private::ResolvePackageReference(Context, Package, ObjectInstance, Row, PackageRow, UnresolvedPackageReference.PathOnDisk)
```

<a id="sym-239667"></a>

## UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 152 · function

```
void UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 152–233

```
154 Объявляет — using namespace UE::Editor::DataStorage;
155 Объявляет — using namespace UE::Editor::DataStorage::Queries;
157 Операция — struct FRegisterPackageRowCommand { void operator()() { if (CoreProvider) { // Check in case this row was mapped before this command was pushed if (const RowHandle PackageRow = CoreProvider->LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(PackagePathname)); !CoreProvider->IsRowAvailable(PackageRow)) { if (const TableHandle PackageTable = CoreProvider->FindTable(PackageTableName); PackageTable != InvalidTableHandle) { const RowHandle Row = CoreProvider->AddRow(PackageTable); CoreProvider->MapRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(PackagePathname), Row); } } } } FString PackagePathname; ICoreProvider* CoreProvider = nullptr; }
178 Объявляет — auto PackageSyncCallback = [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { // Don't monitor transient objects since they will never exist on disk. And don't monitor objects in cooked packages since // they are (likely) not under the source control root and even if they happen to be, we didn't load the loose asset on disk. if (const UObject* ObjectInstance = Object.Object.Get(); IsValid(ObjectInstance) && !ObjectInstance->HasAnyFlags(RF_Transient | RF_BeginDestroyed)) { if (UPackage* Target = ObjectInstance->GetPackage(); !Target->HasAnyPackageFlags(PKG_Cooked)) { FString Path; Target->GetPathName(nullptr, Path); FString Extension = Target->ContainsMap() ? TEXT(".umap") : TEXT(".uasset"); if (FString PackageFilename; FPackageName::TryConvertLongPackageNameToFilename(Path, PackageFilename, Extension)) { FPaths::NormalizeFilename(PackageFilename); FString FullPackageFilename = FPaths::ConvertRelativePathToFull(PackageFilename); const RowHandle PackageRow = Context.LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKeyView(FullPackageFilename)); if (Context.IsRowAvailable(PackageRow)) { UE::Editor::RevisionControl::Private::ResolvePackageReference(Context, Target, ObjectInstance, Row, PackageRow, FullPackageFilename); } else { FTypedElementPackageUnresolvedReference UnresolvedPackageReference; UnresolvedPackageReference.PathOnDisk = FullPackageFilename; Context.AddColumn(Row, MoveTemp(UnresolvedPackageReference)); FRegisterPackageRowCommand Command { .PackagePathname = FullPackageFilename, .CoreProvider = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName), }; Context.PushCommand(Command); } } } } };
216 Записывает в TryAddPackageRef значение DataStorage.RegisterQuery( Select( TEXT("Sync UObject package info to new rows"), FObserver::OnAdd<FTypedElementUObjectColumn>() .SetExecutionMode(EExecutionMode::GameThread), PackageSyncCallback) .AccessesHierarchy(PackageHierarchyName) .Compile())
225 Записывает в TryReplacePackageRef значение DataStorage.RegisterQuery( Select( TEXT("Resync UObject package info to columns on package removal"), FObserver::OnRemove<FTypedElementPackageReference>() .SetExecutionMode(EExecutionMode::GameThread), PackageSyncCallback) .AccessesHierarchy(PackageHierarchyName) .Compile())
```

<a id="sym-239668"></a>

## UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef::FRegisterPackageRowCommand::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 159 · function

```
void UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef::FRegisterPackageRowCommand::operator ()()
```

AST · строки 159–173

```
161 Если (CoreProvider)
164   Если (const RowHandle PackageRow = CoreProvider->LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(PackagePathname)); !CoreProvider->IsRowAvailable(PackageRow))
166     Если (const TableHandle PackageTable = CoreProvider->FindTable(PackageTableName); PackageTable != InvalidTableHandle)
168       Объявляет — const RowHandle Row = CoreProvider->AddRow(PackageTable);
169       Вызывает CoreProvider->MapRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(PackagePathname), Row)
```

<a id="sym-239669"></a>

## UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef::__anon8d60656d0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.cpp, строка 179 · function

```
UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef::__anon8d60656d0302(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 179–214

```
178 Захват лямбды — []
182 Если (const UObject* ObjectInstance = Object.Object.Get(); IsValid(ObjectInstance) && !ObjectInstance->HasAnyFlags(RF_Transient | RF_BeginDestroyed))
184   Если (UPackage* Target = ObjectInstance->GetPackage(); !Target->HasAnyPackageFlags(PKG_Cooked))
186     Объявляет — FString Path;
187     Вызывает Target->GetPathName(nullptr, Path)
188     Объявляет — FString Extension = Target->ContainsMap() ? TEXT(".umap") : TEXT(".uasset");
189     Если (FString PackageFilename; FPackageName::TryConvertLongPackageNameToFilename(Path, PackageFilename, Extension))
191       Вызывает FPaths::NormalizeFilename(PackageFilename)
192       Объявляет — FString FullPackageFilename = FPaths::ConvertRelativePathToFull(PackageFilename);
193       Объявляет — const RowHandle PackageRow = Context.LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKeyView(FullPackageFilename));
194       Если (Context.IsRowAvailable(PackageRow))
196         Вызывает UE::Editor::RevisionControl::Private::ResolvePackageReference(Context, Target, ObjectInstance, Row, PackageRow, FullPackageFilename)
198       Иначе
200         Объявляет — FTypedElementPackageUnresolvedReference UnresolvedPackageReference;
201         Записывает в UnresolvedPackageReference.PathOnDisk значение FullPackageFilename
202         Вызывает Context.AddColumn(Row, MoveTemp(UnresolvedPackageReference))
204         Объявляет — FRegisterPackageRowCommand Command { .PackagePathname = FullPackageFilename, .CoreProvider = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName), };
209         Вызывает Context.PushCommand(Command)
```

<a id="sym-239670"></a>

## UTypedElementUObjectPackagePathFactory::~UTypedElementUObjectPackagePathFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.h, строка 21 · prototype

```
UTypedElementUObjectPackagePathFactory::~UTypedElementUObjectPackagePathFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239671"></a>

## UTypedElementUObjectPackagePathFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.h, строка 23 · prototype

```
void UTypedElementUObjectPackagePathFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239663)

<a id="sym-239672"></a>

## UTypedElementUObjectPackagePathFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.h, строка 24 · prototype

```
void UTypedElementUObjectPackagePathFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239664)

<a id="sym-239673"></a>

## UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/Queries/ObjectPackagePathToColumnQueries.h, строка 27 · prototype

```
void UTypedElementUObjectPackagePathFactory::RegisterTryAddPackageRef(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239667)

<a id="sym-239674"></a>

## UE::Editor::RevisionControl::Private::RefreshOverlayStates

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 14 · function

```
void UE::Editor::RevisionControl::Private::RefreshOverlayStates()
```

AST · строки 14–27

```
16 Если (!FModuleManager::Get().IsModuleLoaded("TypedElementFramework"))
18   Завершает вызов без значения
21 Объявляет — using namespace UE::Editor::DataStorage;
22 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
23 Если (const URevisionControlDataStorageFactory* Factory = DataStorage->FindFactory<URevisionControlDataStorageFactory>())
25   Вызывает Factory->UpdateOverlaysForSCCState(DataStorage)
```

<a id="sym-239675"></a>

## UE::Editor::RevisionControl::Private::RefreshOverlayColors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 29 · function

```
void UE::Editor::RevisionControl::Private::RefreshOverlayColors()
```

AST · строки 29–42

```
31 Если (!FModuleManager::Get().IsModuleLoaded("TypedElementFramework"))
33   Завершает вызов без значения
36 Объявляет — using namespace UE::Editor::DataStorage;
37 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
38 Если (const URevisionControlDataStorageFactory* Factory = DataStorage->FindFactory<URevisionControlDataStorageFactory>())
40   Вызывает Factory->UpdateOverlayColors(DataStorage)
```

<a id="sym-239676"></a>

## FTedsRevisionControlModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 45 · function

```
void FTedsRevisionControlModule::StartupModule()
```

AST · строки 45–51

```
47 Записывает в OverlayStatesChangedHandle значение URevisionControlOverlaySettings::OnOverlayStatesChanged.AddStatic( &UE::Editor::RevisionControl::Private::RefreshOverlayStates)
49 Записывает в OverlayColorsChangedHandle значение URevisionControlOverlaySettings::OnOverlayColorsChanged.AddStatic( &UE::Editor::RevisionControl::Private::RefreshOverlayColors)
```

<a id="sym-239677"></a>

## FTedsRevisionControlModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 53 · function

```
void FTedsRevisionControlModule::ShutdownModule()
```

AST · строки 53–57

```
55 Вызывает URevisionControlOverlaySettings::OnOverlayStatesChanged.Remove(OverlayStatesChangedHandle)
56 Вызывает URevisionControlOverlaySettings::OnOverlayColorsChanged.Remove(OverlayColorsChangedHandle)
```

<a id="sym-239678"></a>

## FTedsRevisionControlModule::AddReferencedObjects

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 59 · function

```
void FTedsRevisionControlModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-239679"></a>

## FTedsRevisionControlModule::GetReferencerName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.cpp, строка 63 · function

```
FString FTedsRevisionControlModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "Teds: Revision Control Module". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TEXT("Teds: Revision Control Module")
```

<a id="sym-239680"></a>

## FTedsRevisionControlModule::~FTedsRevisionControlModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.h, строка 14 · prototype

```
FTedsRevisionControlModule::~FTedsRevisionControlModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239681"></a>

## FTedsRevisionControlModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.h, строка 20 · prototype

```
void FTedsRevisionControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0240.md#sym-239676)

<a id="sym-239682"></a>

## FTedsRevisionControlModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.h, строка 21 · prototype

```
void FTedsRevisionControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0240.md#sym-239677)

<a id="sym-239683"></a>

## FTedsRevisionControlModule::AddReferencedObjects

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.h, строка 28 · prototype

```
void FTedsRevisionControlModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0240.md#sym-239678)

<a id="sym-239684"></a>

## FTedsRevisionControlModule::GetReferencerName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/Private/TedsRevisionControlModule.h, строка 29 · prototype

```
FString FTedsRevisionControlModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239679)

<a id="sym-239685"></a>

## UTedsSettingsEditorSubsystem::UTedsSettingsEditorSubsystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 19 · function

```
UTedsSettingsEditorSubsystem::UTedsSettingsEditorSubsystem()
```

AST · строки 19–24

```
20 Инициализирует — : UEditorSubsystem() , SettingsManager{ MakeShared<FTedsSettingsManager>() } , EnabledChangedDelegate{ }
23 Пустое тело функции.
```

<a id="sym-239686"></a>

## UTedsSettingsEditorSubsystem::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 26 · function

```
const bool UTedsSettingsEditorSubsystem::IsEnabled() const
```

Возвращает результат UE::Editor::Settings::Private::CVarTedsSettingsEnable.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UE::Editor::Settings::Private::CVarTedsSettingsEnable.GetValueOnGameThread()
```

<a id="sym-239687"></a>

## UTedsSettingsEditorSubsystem::OnEnabledChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 31 · function

```
UTedsSettingsEditorSubsystem::FOnEnabledChanged & UTedsSettingsEditorSubsystem::OnEnabledChanged()
```

Границы Ctags · строки 31–34

```
33 Возвращает EnabledChangedDelegate
```

<a id="sym-239688"></a>

## UTedsSettingsEditorSubsystem::FindSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 36 · function

```
UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsContainer(const FName & ContainerName) const
```

Возвращает результат SettingsManager->FindSettingsContainer с аргументами ContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает SettingsManager->FindSettingsContainer(ContainerName)
```

<a id="sym-239689"></a>

## UTedsSettingsEditorSubsystem::FindSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 41 · function

```
UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsCategory(const FName & ContainerName,const FName & CategoryName) const
```

Возвращает результат SettingsManager->FindSettingsCategory с аргументами ContainerName, CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает SettingsManager->FindSettingsCategory(ContainerName, CategoryName)
```

<a id="sym-239690"></a>

## UTedsSettingsEditorSubsystem::FindSettingsSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 46 · function

```
UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsSection(const FName & ContainerName,const FName & CategoryName,const FName & SectionName) const
```

Возвращает результат SettingsManager->FindSettingsSection с аргументами ContainerName, CategoryName, SectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает SettingsManager->FindSettingsSection(ContainerName, CategoryName, SectionName)
```

<a id="sym-239691"></a>

## UTedsSettingsEditorSubsystem::GetSettingsSectionFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 51 · function

```
bool UTedsSettingsEditorSubsystem::GetSettingsSectionFromRow(UE::Editor::DataStorage::RowHandle SectionRow,FName & OutContainerName,FName & OutCategoryName,FName & OutSectionName)
```

Возвращает результат SettingsManager->GetSettingsSectionFromRow с аргументами SectionRow, OutContainerName, OutCategoryName, OutSectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает SettingsManager->GetSettingsSectionFromRow(SectionRow, OutContainerName, OutCategoryName, OutSectionName)
```

<a id="sym-239692"></a>

## UTedsSettingsEditorSubsystem::GetSettingsCategoryFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 56 · function

```
bool UTedsSettingsEditorSubsystem::GetSettingsCategoryFromRow(UE::Editor::DataStorage::RowHandle CategoryRow,FName & OutContainerName,FName & OutCategoryName)
```

Возвращает результат SettingsManager->GetSettingsCategoryFromRow с аргументами CategoryRow, OutContainerName, OutCategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает SettingsManager->GetSettingsCategoryFromRow(CategoryRow, OutContainerName, OutCategoryName)
```

<a id="sym-239693"></a>

## UTedsSettingsEditorSubsystem::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 61 · function

```
void UTedsSettingsEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 61–88

```
63 Вызывает Super::Initialize(Collection)
65 Вызывает UE_LOGF(LogTedsSettings, Log, "UTedsSettingsEditorSubsystem::Initialize")
67 Вызывает UE::Editor::Settings::Private::CVarTedsSettingsEnable->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Variable) { const bool bIsEnabled = Variable->GetBool(); if (bIsEnabled) { SettingsManager->Initialize(); } else { SettingsManager->Shutdown(); } EnabledChangedDelegate.Broadcast(); }))
84 Если (UE::Editor::Settings::Private::CVarTedsSettingsEnable.GetValueOnGameThread())
86   Вызывает SettingsManager->Initialize()
```

<a id="sym-239694"></a>

## UTedsSettingsEditorSubsystem::Initialize::__anond563b9b90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 69 · function

```
UTedsSettingsEditorSubsystem::Initialize::__anond563b9b90102(IConsoleVariable* Variable)
```

Лямбда AST · строки 69–82

```
68 Захват лямбды — [this]
70 Объявляет — const bool bIsEnabled = Variable->GetBool();
72 Если (bIsEnabled)
74   Вызывает SettingsManager->Initialize()
76 Иначе
78   Вызывает SettingsManager->Shutdown()
81 Вызывает EnabledChangedDelegate.Broadcast()
```

<a id="sym-239695"></a>

## UTedsSettingsEditorSubsystem::Deinitialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsEditorSubsystem.cpp, строка 90 · function

```
void UTedsSettingsEditorSubsystem::Deinitialize()
```

AST · строки 90–100

```
92 Вызывает UE_LOGF(LogTedsSettings, Log, "UTedsSettingsEditorSubsystem::Deinitialize")
94 Если (UE::Editor::Settings::Private::CVarTedsSettingsEnable.GetValueOnGameThread())
96   Вызывает SettingsManager->Shutdown()
99 Вызывает Super::Deinitialize()
```

<a id="sym-239696"></a>

## UTedsSettingsFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsFactory.cpp, строка 10 · function

```
void UTedsSettingsFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 10–19

```
12 Объявляет — using namespace UE::Editor::DataStorage::Queries;
14 Объявляет — RowHandle PurposeRow = DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID());
16 Вызывает DataStorageUi.RegisterWidgetFactory<FSettingsContainerReferenceWidgetConstructor>(PurposeRow, TColumn<FSettingsContainerReferenceColumn>())
17 Вызывает DataStorageUi.RegisterWidgetFactory<FSettingsCategoryReferenceWidgetConstructor>(PurposeRow, TColumn<FSettingsCategoryReferenceColumn>())
18 Вызывает DataStorageUi.RegisterWidgetFactory<FSettingsSectionWidgetConstructor>(PurposeRow, TColumn<FSettingsSectionTag>())
```

<a id="sym-239697"></a>

## UTedsSettingsFactory::~UTedsSettingsFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsFactory.h, строка 17 · prototype

```
UTedsSettingsFactory::~UTedsSettingsFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239698"></a>

## UTedsSettingsFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsFactory.h, строка 19 · prototype

```
void UTedsSettingsFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239696)

<a id="sym-239699"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogTedsSettings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-239700"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTedsSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-239701"></a>

## UE::Editor::Settings::Private::GenerateContainerIndexKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 30 · function

```
UE::Editor::DataStorage::FMapKey UE::Editor::Settings::Private::GenerateContainerIndexKey(const FName & ContainerName)
```

AST · строки 30–36

```
32 Объявляет — FString Key = "ISettingsContainer: ";
33 Вызывает ContainerName.AppendString(Key)
35 Возвращает UE::Editor::DataStorage::FMapKey(MoveTemp(Key))
```

<a id="sym-239702"></a>

## UE::Editor::Settings::Private::GenerateCategoryIndexKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 38 · function

```
UE::Editor::DataStorage::FMapKey UE::Editor::Settings::Private::GenerateCategoryIndexKey(const FName & ContainerName,const FName & CategoryName)
```

AST · строки 38–46

```
40 Объявляет — FString Key = "ISettingsCategory: ";
41 Вызывает ContainerName.AppendString(Key)
42 Вызывает Key.AppendChar(TEXT(','))
43 Вызывает CategoryName.AppendString(Key)
45 Возвращает UE::Editor::DataStorage::FMapKey(MoveTemp(Key))
```

<a id="sym-239703"></a>

## UE::Editor::Settings::Private::GenerateSectionIndexKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 48 · function

```
UE::Editor::DataStorage::FMapKey UE::Editor::Settings::Private::GenerateSectionIndexKey(const FName & ContainerName,const FName & CategoryName,const FName & SectionName)
```

AST · строки 48–58

```
50 Объявляет — FString Key = "ISettingsSection: ";
51 Вызывает ContainerName.AppendString(Key)
52 Вызывает Key.AppendChar(TEXT(','))
53 Вызывает CategoryName.AppendString(Key)
54 Вызывает Key.AppendChar(TEXT(','))
55 Вызывает SectionName.AppendString(Key)
57 Возвращает UE::Editor::DataStorage::FMapKey(MoveTemp(Key))
```

<a id="sym-239704"></a>

## FTedsSettingsManager::FTedsSettingsManager

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 61 · function

```
FTedsSettingsManager::FTedsSettingsManager()
```

AST · строки 61–70

```
62 Инициализирует — : bIsInitialized{ false } , SelectAllSettingsQuery{ UE::Editor::DataStorage::InvalidQueryHandle } , SettingsContainerTable{ UE::Editor::DataStorage::InvalidTableHandle } , SettingsCategoryTable{ UE::Editor::DataStorage::InvalidTableHandle } , SettingsPropertyTable{ UE::Editor::DataStorage::InvalidTableHandle } , SettingsHierarchy{ } , SelectAllSettingsInModuleQueryMap{ }
69 Пустое тело функции.
```

<a id="sym-239705"></a>

## FTedsSettingsManager::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 72 · function

```
void FTedsSettingsManager::Initialize()
```

AST · строки 72–127

```
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsSettingsManager::Initialize)
76 Если (!bIsInitialized)
78   Объявляет — using namespace UE::Editor::DataStorage;
79   Объявляет — auto OnDataStorage = [this] { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); check(DataStorage); RegisterTables(*DataStorage); RegisterHierarchies(*DataStorage); RegisterQueries(*DataStorage); AddSettings(); //////////////////////////////////////////////////////////////////////////////////////////////////// // Take ownership of auto-discovered settings (UDeveloperSettings) registration from the SettingsEditorModule. // First, force the SettingsEditorModule to register any pending settings from modules that may have already loaded. // Then, disable the SettingsEditorModule's ability to register settings so that we can take over with incremental registration.
				ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
				ISettingsEditorModule& SettingsEditorModule = FModuleManager::LoadModuleChecked<ISettingsEditorModule>("SettingsEditor");

				// During the call to SettingsEditorModule.UpdateSettings we want to register any pending settings
				// but we don't want the SettingsEditorModule to remember those (if it did then it might try to unregister them while we're in charge) SettingsEditorModule.SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate::CreateLambda([this, &SettingsModule](UDeveloperSettings* Settings) { RegisterSettings(SettingsModule, Settings); return false; })); constexpr bool bForce = true; SettingsEditorModule.UpdateSettings(bForce); SettingsEditorModule.SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate::CreateLambda([](UDeveloperSettings* Settings) { return false; })); FModuleManager::Get().OnModulesChanged().AddSP(this, &FTedsSettingsManager::OnModulesChanged); //////////////////////////////////////////////////////////////////////////////////////////////////// };
116   Если (AreEditorDataStorageFeaturesEnabled())
118     Вызывает OnDataStorage()
120   Иначе
122     Вызывает OnEditorDataStorageFeaturesEnabled().AddSPLambda(this, OnDataStorage)
125   Записывает в bIsInitialized значение true
```

<a id="sym-239706"></a>

## FTedsSettingsManager::Initialize::__anon2a66c39e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 80 · function

```
FTedsSettingsManager::Initialize::__anon2a66c39e0102
```

Лямбда AST · строки 80–114

```
79 Захват лямбды — [this]
81 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
82 Вызывает check(DataStorage)
84 Вызывает RegisterTables(*DataStorage)
85 Вызывает RegisterHierarchies(*DataStorage)
86 Вызывает RegisterQueries(*DataStorage)
87 Вызывает AddSettings()
93 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
94 Объявляет — ISettingsEditorModule& SettingsEditorModule = FModuleManager::LoadModuleChecked<ISettingsEditorModule>("SettingsEditor");
98 Вызывает SettingsEditorModule.SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate::CreateLambda([this, &SettingsModule](UDeveloperSettings* Settings) { RegisterSettings(SettingsModule, Settings); return false; }))
104 Объявляет — constexpr bool bForce = true;
105 Вызывает SettingsEditorModule.UpdateSettings(bForce)
107 Вызывает SettingsEditorModule.SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate::CreateLambda([](UDeveloperSettings* Settings) { return false; }))
112 Вызывает FModuleManager::Get().OnModulesChanged().AddSP(this, &FTedsSettingsManager::OnModulesChanged)
```

<a id="sym-239707"></a>

## FTedsSettingsManager::Initialize::__anon2a66c39e0102::__anon2a66c39e0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 99 · function

```
FTedsSettingsManager::Initialize::__anon2a66c39e0102::__anon2a66c39e0202(UDeveloperSettings* Settings)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [this, &SettingsModule]
100 Вызывает RegisterSettings(SettingsModule, Settings)
101 Возвращает false
```

<a id="sym-239708"></a>

## FTedsSettingsManager::Initialize::__anon2a66c39e0102::__anon2a66c39e0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 108 · function

```
FTedsSettingsManager::Initialize::__anon2a66c39e0102::__anon2a66c39e0302(UDeveloperSettings* Settings)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает false
```

<a id="sym-239709"></a>

## FTedsSettingsManager::Shutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 129 · function

```
void FTedsSettingsManager::Shutdown()
```

AST · строки 129–154

```
131 Если (bIsInitialized)
133   Объявляет — using namespace UE::Editor::DataStorage;
134   Вызывает OnEditorDataStorageFeaturesEnabled().RemoveAll(this)
136   Если (AreEditorDataStorageFeaturesEnabled())
138     Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
140     Если (ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>("SettingsEditor"))
142       Вызывает SettingsEditorModule->SetShouldRegisterSettingCallback(nullptr)
145     Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
146     Вызывает check(DataStorage)
148     Вызывает RemoveSettings()
149     Вызывает UnregisterQueries(*DataStorage)
152   Записывает в bIsInitialized значение false
```

<a id="sym-239710"></a>

## FTedsSettingsManager::FindSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 156 · function

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsContainer(const FName & ContainerName) const
```

AST · строки 156–172

```
158 Объявляет — using namespace UE::Editor::DataStorage;
159 Объявляет — using namespace UE::Editor::Settings::Private;
161 Если (bIsInitialized)
163   Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
165     Объявляет — FMapKey ContainerIndexKey = GenerateContainerIndexKey(ContainerName);
167     Возвращает DataStorage->LookupMappedRow(Settings::MappingDomain, ContainerIndexKey)
171 Возвращает InvalidRowHandle
```

<a id="sym-239711"></a>

## FTedsSettingsManager::FindSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 174 · function

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsCategory(const FName & ContainerName,const FName & CategoryName) const
```

AST · строки 174–190

```
176 Объявляет — using namespace UE::Editor::DataStorage;
177 Объявляет — using namespace UE::Editor::Settings::Private;
179 Если (bIsInitialized)
181   Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
183     Объявляет — FMapKey CategoryIndexKey = GenerateCategoryIndexKey(ContainerName, CategoryName);
185     Возвращает DataStorage->LookupMappedRow(Settings::MappingDomain, CategoryIndexKey)
189 Возвращает InvalidRowHandle
```

<a id="sym-239712"></a>

## FTedsSettingsManager::FindSettingsSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 192 · function

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsSection(const FName & ContainerName,const FName & CategoryName,const FName & SectionName) const
```

AST · строки 192–208

```
194 Объявляет — using namespace UE::Editor::DataStorage;
195 Объявляет — using namespace UE::Editor::Settings::Private;
197 Если (bIsInitialized)
199   Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
201     Объявляет — FMapKey SectionIndexKey = GenerateSectionIndexKey(ContainerName, CategoryName, SectionName);
203     Возвращает DataStorage->LookupMappedRow(Settings::MappingDomain, SectionIndexKey)
207 Возвращает InvalidRowHandle
```

<a id="sym-239713"></a>

## FTedsSettingsManager::GetSettingsSectionFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 210 · function

```
bool FTedsSettingsManager::GetSettingsSectionFromRow(UE::Editor::DataStorage::RowHandle Row,FName & OutContainerName,FName & OutCategoryName,FName & OutSectionName)
```

AST · строки 210–237

```
212 Объявляет — using namespace UE::Editor::DataStorage;
214 Если (bIsInitialized)
216   Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
218     Если (DataStorage->IsRowAvailable(Row) && (DataStorage->HasColumns<FSettingsSectionTag>(Row)))
220       Объявляет — const FSettingsContainerReferenceColumn* ContainerReferenceColumn = DataStorage->GetColumn<FSettingsContainerReferenceColumn>(Row);
221       Объявляет — const FSettingsCategoryReferenceColumn* CategoryReferenceColumn = DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(Row);
222       Объявляет — const FSettingsNameColumn* NameColumn = DataStorage->GetColumn<FSettingsNameColumn>(Row);
224       Если (ContainerReferenceColumn && CategoryReferenceColumn && NameColumn)
226         Записывает в OutContainerName значение ContainerReferenceColumn->ContainerName
227         Записывает в OutCategoryName значение CategoryReferenceColumn->CategoryName
228         Записывает в OutSectionName значение NameColumn->Name
230         Возвращает true
236 Возвращает false
```

<a id="sym-239714"></a>

## FTedsSettingsManager::GetSettingsCategoryFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 239 · function

```
bool FTedsSettingsManager::GetSettingsCategoryFromRow(UE::Editor::DataStorage::RowHandle Row,FName & OutContainerName,FName & OutCategoryName)
```

AST · строки 239–264

```
241 Объявляет — using namespace UE::Editor::DataStorage;
243 Если (bIsInitialized)
245   Если (const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
247     Если (DataStorage->IsRowAvailable(Row) && DataStorage->HasColumns<FSettingsCategoryTag>(Row))
249       Объявляет — const FSettingsContainerReferenceColumn* ContainerReferenceColumn = DataStorage->GetColumn<FSettingsContainerReferenceColumn>(Row);
250       Объявляет — const FSettingsNameColumn* NameColumn = DataStorage->GetColumn<FSettingsNameColumn>(Row);
252       Если (ContainerReferenceColumn && NameColumn)
254         Записывает в OutContainerName значение ContainerReferenceColumn->ContainerName
255         Записывает в OutCategoryName значение NameColumn->Name
257         Возвращает true
263 Возвращает false
```

<a id="sym-239715"></a>

## FTedsSettingsManager::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 266 · function

```
void FTedsSettingsManager::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 266–290

```
268 Объявляет — using namespace UE::Editor::DataStorage;
270 Если (SettingsContainerTable == InvalidTableHandle)
272   Записывает в SettingsContainerTable значение DataStorage.RegisterTable( TTypedElementColumnTypeList<FSettingsNameColumn, FDisplayNameColumn, FDescriptionColumn, FSettingsContainerTag>(), FName(TEXT("Editor_SettingsContainerTable")))
277 Если (SettingsCategoryTable == InvalidTableHandle)
279   Записывает в SettingsCategoryTable значение DataStorage.RegisterTable( TTypedElementColumnTypeList<FSettingsContainerReferenceColumn, FSettingsNameColumn, FDisplayNameColumn, FDescriptionColumn, FSettingsCategoryTag>(), FName(TEXT("Editor_SettingsCategoryTable")))
284 Если (SettingsPropertyTable == InvalidTableHandle)
286   Записывает в SettingsPropertyTable значение DataStorage.RegisterTable( TTypedElementColumnTypeList<FSettingsNameColumn, FDisplayNameColumn, FDescriptionColumn, FSettingsPropertyTag>(), FName(TEXT("Editor_SettingsPropertyTable")))
```

<a id="sym-239716"></a>

## FTedsSettingsManager::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 292 · function

```
void FTedsSettingsManager::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 292–302

```
294 Объявляет — using namespace UE::Editor::DataStorage;
296 Объявляет — FHierarchyRegistrationParams HierarchyRegistrationParams { .Name = UE::Editor::DataStorage::Settings::HierarchyName };
301 Записывает в SettingsHierarchy значение DataStorage.RegisterHierarchy(HierarchyRegistrationParams)
```

<a id="sym-239717"></a>

## FTedsSettingsManager::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 304 · function

```
void FTedsSettingsManager::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 304–317

```
306 Объявляет — using namespace UE::Editor::DataStorage::Queries;
308 Если (SelectAllSettingsQuery == UE::Editor::DataStorage::InvalidQueryHandle)
310   Записывает в SelectAllSettingsQuery значение DataStorage.RegisterQuery( Select() .ReadOnly<FSettingsContainerReferenceColumn, FSettingsCategoryReferenceColumn, FSettingsNameColumn>() .Where() .All<FSettingsSectionTag>() .Compile())
```

<a id="sym-239718"></a>

## FTedsSettingsManager::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 319 · function

```
void FTedsSettingsManager::UnregisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 319–331

```
321 Объявляет — using namespace UE::Editor::DataStorage;
323 Вызывает DataStorage.UnregisterQuery(SelectAllSettingsQuery)
324 Записывает в SelectAllSettingsQuery значение InvalidQueryHandle
326 Перебор — for (const TPair<FName, QueryHandle>& Pairs : SelectAllSettingsInModuleQueryMap)
328   Вызывает DataStorage.UnregisterQuery(Pairs.Value)
330 Вызывает SelectAllSettingsInModuleQueryMap.Reset()
```

<a id="sym-239719"></a>

## FTedsSettingsManager::AddSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 333 · function

```
void FTedsSettingsManager::AddSettings()
```

AST · строки 333–348

```
335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.AddSettings)
337 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
339 Объявляет — TArray<FName> ContainerNames;
340 Вызывает SettingsModule.GetContainerNames(ContainerNames)
342 Перебор — for (FName ContainerName : ContainerNames)
344   Вызывает AddSettingsContainer(ContainerName)
347 Вызывает SettingsModule.OnContainerAdded().AddSP(this, &FTedsSettingsManager::AddSettingsContainer)
```

<a id="sym-239720"></a>

## FTedsSettingsManager::AddSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 350 · function

```
void FTedsSettingsManager::AddSettingsContainer(const FName & ContainerName)
```

AST · строки 350–397

```
352 Объявляет — using namespace UE::Editor::DataStorage;
353 Объявляет — using namespace UE::Editor::Settings::Private;
355 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.AddSettingsContainer)
357 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
359 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
360 Вызывает check(DataStorage)
362 Вызывает UE_LOGF(LogTedsSettings, Verbose, "Add Settings Container : '%ls'", *ContainerName.ToString())
364 Объявляет — ISettingsContainerPtr ContainerPtr = SettingsModule.GetContainer(ContainerName);
366 Объявляет — FMapKey ContainerIndexKey = GenerateContainerIndexKey(ContainerName);
367 Объявляет — RowHandle ContainerRow = DataStorage->LookupMappedRow(Settings::MappingDomain, ContainerIndexKey);
368 Если (ContainerRow == InvalidRowHandle)
370   Записывает в ContainerRow значение DataStorage->AddRow(SettingsContainerTable)
371   Вызывает DataStorage->AddColumn<FSettingsNameColumn>(ContainerRow, { .Name = ContainerName })
372   Вызывает DataStorage->AddColumn<FDisplayNameColumn>(ContainerRow, { .DisplayName = ContainerPtr->GetDisplayName() })
373   Вызывает DataStorage->AddColumn<FDescriptionColumn>(ContainerRow, { .Description = ContainerPtr->GetDescription() })
374   Вызывает DataStorage->AddColumn<FSettingsContainerTag>(ContainerRow)
376   Вызывает DataStorage->MapRow(Settings::MappingDomain, MoveTemp(ContainerIndexKey), ContainerRow)
379 Объявляет — TArray<ISettingsCategoryPtr> Categories;
380 Вызывает ContainerPtr->GetCategories(Categories)
382 Перебор — for (ISettingsCategoryPtr CategoryPtr : Categories)
384   Объявляет — const bool bQueryExistingRows = false;
385   Вызывает UpdateSettingsCategory(CategoryPtr, ContainerRow, bQueryExistingRows)
389 Вызывает ContainerPtr->OnCategoryModified().AddSPLambda(this, [this, ContainerPtr, ContainerRow](const FName& ModifiedCategoryName) { UE_LOGF(LogTedsSettings, Verbose, "Settings Category modified : '%ls->%ls'", *ContainerPtr->GetName().ToString(), *ModifiedCategoryName.ToString()); ISettingsCategoryPtr CategoryPtr = ContainerPtr->GetCategory(ModifiedCategoryName); UpdateSettingsCategory(CategoryPtr, ContainerRow); })
```

<a id="sym-239721"></a>

## FTedsSettingsManager::AddSettingsContainer::__anon2a66c39e0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 390 · function

```
FTedsSettingsManager::AddSettingsContainer::__anon2a66c39e0402(const FName& ModifiedCategoryName)
```

Лямбда AST · строки 390–396

```
389 Захват лямбды — [this, ContainerPtr, ContainerRow]
391 Вызывает UE_LOGF(LogTedsSettings, Verbose, "Settings Category modified : '%ls->%ls'", *ContainerPtr->GetName().ToString(), *ModifiedCategoryName.ToString())
393 Объявляет — ISettingsCategoryPtr CategoryPtr = ContainerPtr->GetCategory(ModifiedCategoryName);
395 Вызывает UpdateSettingsCategory(CategoryPtr, ContainerRow)
```

<a id="sym-239722"></a>

## FTedsSettingsManager::RemoveSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 399 · function

```
void FTedsSettingsManager::RemoveSettings()
```

AST · строки 399–454

```
401 Объявляет — using namespace UE::Editor::DataStorage;
402 Объявляет — using namespace UE::Editor::Settings::Private;
404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.RemoveSettings)
406 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
408 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
409 Вызывает check(DataStorage)
411 Объявляет — ICompatibilityProvider* DataStorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
412 Вызывает check(DataStorageCompatibility)
414 Вызывает SettingsModule.OnContainerAdded().RemoveAll(this)
416 Объявляет — TArray<FName> ContainerNames;
417 Вызывает SettingsModule.GetContainerNames(ContainerNames)
419 Перебор — for (FName ContainerName : ContainerNames)
421   Вызывает UE_LOGF(LogTedsSettings, Verbose, "Remove Settings Container : '%ls'", *ContainerName.ToString())
423   Объявляет — ISettingsContainerPtr ContainerPtr = SettingsModule.GetContainer(ContainerName);
425   Вызывает ContainerPtr->OnCategoryModified().RemoveAll(this)
427   Объявляет — FMapKey ContainerIndexKey = GenerateContainerIndexKey(ContainerName);
428   Объявляет — RowHandle ContainerRow = DataStorage->LookupMappedRow(Settings::MappingDomain, ContainerIndexKey);
429   Если (ContainerRow != InvalidRowHandle)
431     Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsToRemove;
432     Объявляет — FRowHandleArray RowsToRemove;
433     Объявляет — auto VisitRow = [DataStorage, DataStorageCompatibility, &RowsToRemove, &ObjectsToRemove](const ICoreProvider&, RowHandle, RowHandle TargetRow) { if (FTypedElementUObjectColumn* UObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(TargetRow)) { ObjectsToRemove.Add(UObjectColumn->Object); } else { RowsToRemove.Add(TargetRow); } };
445     Вызывает DataStorage->WalkDepthFirst(SettingsHierarchy, ContainerRow, VisitRow)
446     Вызывает DataStorage->BatchRemoveRows(RowsToRemove.GetRows())
448     Перебор — for (TWeakObjectPtr<UObject> ObjectToRemove : ObjectsToRemove)
450       Вызывает DataStorageCompatibility->RemoveCompatibleObject(ObjectToRemove)
```

<a id="sym-239723"></a>

## FTedsSettingsManager::RemoveSettings::__anon2a66c39e0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 434 · function

```
FTedsSettingsManager::RemoveSettings::__anon2a66c39e0502(const ICoreProvider&, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 434–443

```
433 Захват лямбды — [DataStorage, DataStorageCompatibility, &RowsToRemove, &ObjectsToRemove]
435 Если (FTypedElementUObjectColumn* UObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(TargetRow))
437   Вызывает ObjectsToRemove.Add(UObjectColumn->Object)
439 Иначе
441   Вызывает RowsToRemove.Add(TargetRow)
```

<a id="sym-239724"></a>

## FTedsSettingsManager::UpdateSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 456 · function

```
void FTedsSettingsManager::UpdateSettingsCategory(TSharedPtr<ISettingsCategory> SettingsCategory,UE::Editor::DataStorage::RowHandle ContainerRow,const bool bQueryExistingRows)
```

AST · строки 456–657

```
458 Объявляет — using namespace UE::Editor::DataStorage;
459 Объявляет — using namespace UE::Editor::Settings::Private;
461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.UpdateSettingsCategory)
463 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
464 Вызывает check(DataStorage)
466 Объявляет — ICompatibilityProvider* DataStorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
467 Вызывает check(DataStorageCompatibility)
469 Объявляет — const FSettingsNameColumn* ContainerNameColumn = DataStorage->GetColumn<FSettingsNameColumn>(ContainerRow);
470 Вызывает checkf(ContainerNameColumn, TEXT("FSettingsNameColumn must exist on ContainerRow: %llu"), ContainerRow)
472 Объявляет — const FName ContainerName = ContainerNameColumn->Name;
473 Объявляет — const FName CategoryName = SettingsCategory->GetName();
475 Вызывает UE_LOGF(LogTedsSettings, Verbose, "Update Settings Category: '%ls->%ls'", *ContainerName.ToString(), *CategoryName.ToString())
477 Объявляет — FMapKey CategoryIndexKey = GenerateCategoryIndexKey(ContainerName, CategoryName);
479 Объявляет — RowHandle CategoryRow = DataStorage->LookupMappedRow(Settings::MappingDomain, CategoryIndexKey);
480 Если (CategoryRow == InvalidRowHandle)
482   Записывает в CategoryRow значение DataStorage->AddRow(SettingsCategoryTable)
484   Вызывает DataStorage->AddColumn<FSettingsContainerReferenceColumn>(CategoryRow, { .ContainerName = ContainerName, .ContainerRow = ContainerRow })
485   Вызывает DataStorage->AddColumn<FSettingsNameColumn>(CategoryRow, { .Name = CategoryName })
486   Вызывает DataStorage->AddColumn<FDisplayNameColumn>(CategoryRow, { .DisplayName = SettingsCategory->GetDisplayName() })
487   Вызывает DataStorage->AddColumn<FDescriptionColumn>(CategoryRow, { .Description = SettingsCategory->GetDescription() })
488   Вызывает DataStorage->AddColumn<FSettingsCategoryTag>(CategoryRow)
490   Вызывает DataStorage->SetParentRow(SettingsHierarchy, CategoryRow, ContainerRow)
492   Вызывает DataStorage->MapRow(Settings::MappingDomain, MoveTemp(CategoryIndexKey), CategoryRow)
495 Объявляет — TArray<RowHandle> OldRowHandles;
496 Объявляет — TArray<FName> OldSectionNames;
499 Если (bQueryExistingRows)
501   Объявляет — using namespace UE::Editor::DataStorage::Queries;
503   Вызывает DataStorage->RunQuery(SelectAllSettingsQuery, CreateDirectQueryCallbackBinding( [&OldRowHandles, &OldSectionNames, ContainerName, CategoryName]( IDirectQueryContext& Context, const FSettingsContainerReferenceColumn* ContainerColumns, const FSettingsCategoryReferenceColumn* CategoryColumns, const FSettingsNameColumn* SectionNameColumns) { const uint32 RowCount = Context.GetRowCount(); for (uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex) { const FName& TempContainerName = ContainerColumns[RowIndex].ContainerName; const FName& TempCategoryName = CategoryColumns[RowIndex].CategoryName; if (TempContainerName == ContainerName && TempCategoryName == CategoryName) { OldRowHandles.Emplace(Context.GetRowHandles()[RowIndex]); OldSectionNames.Emplace(SectionNameColumns[RowIndex].Name); } } }))
526 Объявляет — TArray<FName> NewSectionNames;
527 Объявляет — TArray<ISettingsSectionPtr> NewSections;
529 Объявляет — const bool bIgnoreVisibility = true;
530 Вызывает SettingsCategory->GetSections(NewSections, bIgnoreVisibility)
533 Перебор — for (ISettingsSectionPtr SectionPtr : NewSections)
535   Объявляет — const FName& SectionName = SectionPtr->GetName();
537   Если (TStrongObjectPtr<UObject> SettingsObjectPtr = SectionPtr->GetSettingsObject().Pin(); SettingsObjectPtr)
539     Вызывает NewSectionNames.Emplace(SectionName)
541     Объявляет — FMapKey SectionIndexKey = GenerateSectionIndexKey(ContainerName, CategoryName, SectionName);
543     Объявляет — RowHandle OldSectionRow = DataStorage->LookupMappedRow(Settings::MappingDomain, SectionIndexKey);
544     Если (OldSectionRow != InvalidRowHandle)
546       Вызывает UE_LOGF(LogTedsSettings, Verbose, "Settings Section : '%ls' is already in data storage", *SectionName.ToString())
549     Объявляет — RowHandle NewSectionRow = DataStorageCompatibility->AddCompatibleObject(SettingsObjectPtr);
551     Вызывает DataStorage->AddColumn<FSettingsContainerReferenceColumn>(NewSectionRow, { .ContainerName = ContainerName, .ContainerRow = ContainerRow })
552     Вызывает DataStorage->AddColumn<FSettingsCategoryReferenceColumn>(NewSectionRow, { .CategoryName = CategoryName, .CategoryRow = CategoryRow })
553     Вызывает DataStorage->AddColumn<FSettingsNameColumn>(NewSectionRow, { .Name = SectionName })
554     Вызывает DataStorage->AddColumn<FDisplayNameColumn>(NewSectionRow, { .DisplayName = SectionPtr->GetDisplayName() })
555     Вызывает DataStorage->AddColumn<FDescriptionColumn>(NewSectionRow, { .Description = SectionPtr->GetDescription() })
557     Если (UPackage* ClassPackage = SettingsObjectPtr->GetClass()->GetOuterUPackage())
559       Объявляет — FName ModuleName = FPackageName::GetShortFName(ClassPackage->GetFName());
560       Вызывает DataStorage->AddColumn<FSettingsModuleTag>(NewSectionRow, ModuleName)
563     Если (OldSectionRow != InvalidRowHandle && OldSectionRow != NewSectionRow)
566       Объявляет — FRowHandleArray RowsToRemove;
567       Объявляет — auto VisitRow = [DataStorage, OldSectionRow, &RowsToRemove](const ICoreProvider&, RowHandle, RowHandle TargetRow) { if (TargetRow != OldSectionRow) { RowsToRemove.Add(TargetRow); } };
575       Вызывает DataStorage->WalkDepthFirst(SettingsHierarchy, OldSectionRow, VisitRow)
576       Вызывает DataStorage->BatchRemoveRows(RowsToRemove.GetRows())
578       Если (FTypedElementUObjectColumn* UObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(OldSectionRow))
580         Вызывает DataStorageCompatibility->RemoveCompatibleObject(UObjectColumn->Object)
582       Иначе
584         Вызывает DataStorage->RemoveRow(OldSectionRow)
588     Если (OldSectionRow != NewSectionRow)
590       Вызывает DataStorage->SetParentRow(SettingsHierarchy, NewSectionRow, CategoryRow)
592       Вызывает DataStorage->MapRow(Settings::MappingDomain, MoveTemp(SectionIndexKey), NewSectionRow)
594       Цикл — for (FProperty* Property = SettingsObjectPtr->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
596         Если (Property->HasAnyPropertyFlags(CPF_Transient) || !Property->HasAnyPropertyFlags(CPF_Edit))
598           Переходит к следующей итерации — continue;
601         Объявляет — RowHandle NewPropertyRow = DataStorage->AddRow(SettingsPropertyTable);
603         Вызывает DataStorage->AddColumn<FSettingsPropertyTag>(NewPropertyRow)
604         Вызывает DataStorage->AddColumn<FSettingsNameColumn>(NewPropertyRow, { .Name = Property->GetFName() })
605         Вызывает DataStorage->AddColumn<FDisplayNameColumn>(NewPropertyRow, { .DisplayName = Property->GetDisplayNameText() })
606         Вызывает DataStorage->AddColumn<FDescriptionColumn>(NewPropertyRow, { .Description = Property->GetToolTipText() })
608         Вызывает DataStorage->SetParentRow(SettingsHierarchy, NewPropertyRow, NewSectionRow)
613     Вызывает DataStorage->AddColumn<FSettingsSectionTag>(NewSectionRow)
615     Вызывает UE_CLOGF(OldSectionRow == InvalidRowHandle, LogTedsSettings, Verbose, "Added Settings Section : '%ls'", *SectionName.ToString())
616     Вызывает UE_CLOGF(OldSectionRow != InvalidRowHandle, LogTedsSettings, Verbose, "Updated Settings Section : '%ls'", *SectionName.ToString())
621 Цикл — for (int32 RowIndex = 0; RowIndex < OldSectionNames.Num(); ++RowIndex)
623   Объявляет — const FName& OldSectionName = OldSectionNames[RowIndex];
625   Если (NewSectionNames.Contains(OldSectionName))
627     Переходит к следующей итерации — continue;
630   Объявляет — RowHandle OldSectionRow = OldRowHandles[RowIndex];
631   Вызывает check(OldSectionRow != InvalidRowHandle)
634   Объявляет — FRowHandleArray RowsToRemove;
635   Объявляет — auto VisitRow = [DataStorage, OldSectionRow, &RowsToRemove](const ICoreProvider&, RowHandle, RowHandle TargetRow) { if (TargetRow != OldSectionRow) { RowsToRemove.Add(TargetRow); } };
643   Вызывает DataStorage->WalkDepthFirst(SettingsHierarchy, OldSectionRow, VisitRow)
644   Вызывает DataStorage->BatchRemoveRows(RowsToRemove.GetRows())
646   Если (FTypedElementUObjectColumn* UObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(OldSectionRow))
648     Вызывает DataStorageCompatibility->RemoveCompatibleObject(UObjectColumn->Object)
650   Иначе
652     Вызывает DataStorage->RemoveRow(OldSectionRow)
655   Вызывает UE_LOGF(LogTedsSettings, Verbose, "Removed Settings Section : '%ls'", *OldSectionName.ToString())
```

<a id="sym-239725"></a>

## FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 509 · function

```
FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0602( IDirectQueryContext& Context, const FSettingsContainerReferenceColumn* ContainerColumns, const FSettingsCategoryReferenceColumn* CategoryColumns, const FSettingsNameColumn* SectionNameColumns)
```

Лямбда AST · строки 509–523

```
504 Захват лямбды — [&OldRowHandles, &OldSectionNames, ContainerName, CategoryName]
510 Объявляет — const uint32 RowCount = Context.GetRowCount();
512 Цикл — for (uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex)
514   Объявляет — const FName& TempContainerName = ContainerColumns[RowIndex].ContainerName;
515   Объявляет — const FName& TempCategoryName = CategoryColumns[RowIndex].CategoryName;
516   Если (TempContainerName == ContainerName && TempCategoryName == CategoryName)
519     Вызывает OldRowHandles.Emplace(Context.GetRowHandles()[RowIndex])
520     Вызывает OldSectionNames.Emplace(SectionNameColumns[RowIndex].Name)
```

<a id="sym-239726"></a>

## FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 568 · function

```
FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0702(const ICoreProvider&, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 568–573

```
567 Захват лямбды — [DataStorage, OldSectionRow, &RowsToRemove]
569 Если (TargetRow != OldSectionRow)
571   Вызывает RowsToRemove.Add(TargetRow)
```

<a id="sym-239727"></a>

## FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 636 · function

```
FTedsSettingsManager::UpdateSettingsCategory::__anon2a66c39e0802(const ICoreProvider&, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 636–641

```
635 Захват лямбды — [DataStorage, OldSectionRow, &RowsToRemove]
637 Если (TargetRow != OldSectionRow)
639   Вызывает RowsToRemove.Add(TargetRow)
```

<a id="sym-239728"></a>

## FTedsSettingsManager::OnModulesChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 659 · function

```
void FTedsSettingsManager::OnModulesChanged(FName ModuleName,EModuleChangeReason ChangeReason)
```

AST · строки 659–669

```
661 Если (ChangeReason == EModuleChangeReason::ModuleLoaded)
663   Вызывает RegisterSettingsForModule(ModuleName)
665 Иначе
665   Если (ChangeReason == EModuleChangeReason::ModuleUnloaded)
667     Вызывает UnregisterSettingsForModule(ModuleName)
```

<a id="sym-239729"></a>

## FTedsSettingsManager::RegisterSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 671 · function

```
void FTedsSettingsManager::RegisterSettings(ISettingsModule & SettingsModule,UDeveloperSettings * Settings)
```

AST · строки 671–702

```
673 Объявляет — TSharedPtr<SWidget> CustomWidget = Settings->GetCustomSettingsWidget();
675 Объявляет — const FName ContainerName = Settings->GetContainerName();
676 Объявляет — const FName CategoryName = Settings->GetCategoryName();
677 Объявляет — const FName SectionName = Settings->GetSectionName();
679 Вызывает UE_LOGF(LogTedsSettings, Verbose, "Register Settings '%ls->%ls->%ls' with the ISettingsModule", *ContainerName.ToString(), *CategoryName.ToString(), *SectionName.ToString())
682 Если (CustomWidget.IsValid())
684   Вызывает SettingsModule.RegisterSettings( ContainerName, CategoryName, SectionName, Settings->GetSectionText(), Settings->GetSectionDescription(), CustomWidget.ToSharedRef())
692 Иначе
694   Вызывает SettingsModule.RegisterSettings( ContainerName, CategoryName, SectionName, Settings->GetSectionText(), Settings->GetSectionDescription(), Settings)
```

<a id="sym-239730"></a>

## FTedsSettingsManager::RegisterSettingsForModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 704 · function

```
void FTedsSettingsManager::RegisterSettingsForModule(FName ModuleName)
```

AST · строки 704–746

```
706 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.RegisterSettingsForModule)
709 Объявляет — const UPackage* const ClassPackage = FindPackage(nullptr, *(FString("/Script/") + ModuleName.ToString()));
710 Если (!ClassPackage)
712   Завершает вызов без значения
715 Объявляет — TArray<UObject*> PackageObjects;
716 Вызывает GetObjectsWithPackage(ClassPackage, PackageObjects, EGetObjectsFlags::None)
718 Объявляет — TArray<UDeveloperSettings*> SettingsObjects;
719 Перебор — for (UObject* Object : PackageObjects)
721   Объявляет — const UClass* CurrentClass = Cast<UClass>(Object);
723   Если (CurrentClass && !CurrentClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract) && CurrentClass->IsChildOf(UDeveloperSettings::StaticClass()))
727     Объявляет — UDeveloperSettings* SettingsObject = Cast<UDeveloperSettings>(CurrentClass->GetDefaultObject());
728     Если (SettingsObject && SettingsObject->SupportsAutoRegistration())
730       Вызывает SettingsObjects.Add(SettingsObject)
735 Если (!SettingsObjects.IsEmpty())
737   Вызывает UE_LOGF(LogTedsSettings, Verbose, "Register Settings from module : '%ls'", *ModuleName.ToString())
739   Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
741   Перебор — for (UDeveloperSettings* Settings : SettingsObjects)
743     Вызывает RegisterSettings(SettingsModule, Settings)
```

<a id="sym-239731"></a>

## FTedsSettingsManager::UnregisterSettingsForModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 748 · function

```
void FTedsSettingsManager::UnregisterSettingsForModule(FName ModuleName)
```

AST · строки 748–801

```
750 Объявляет — using namespace UE::Editor::DataStorage::Queries;
752 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TedsSettingsManager.UnregisterSettingsForModule)
754 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
755 Вызывает checkf(DataStorage, TEXT("DataStorage is not available"))
757 Объявляет — QueryHandle* SelectAllSettingsInModuleQuery = SelectAllSettingsInModuleQueryMap.Find(ModuleName);
759 Если (!SelectAllSettingsInModuleQuery)
761   Записывает в SelectAllSettingsInModuleQuery значение &SelectAllSettingsInModuleQueryMap.Emplace(ModuleName, DataStorage->RegisterQuery( Select() .ReadOnly<FSettingsContainerReferenceColumn, FSettingsCategoryReferenceColumn, FSettingsNameColumn>() .Where() .All<FSettingsSectionTag>() .All<FSettingsModuleTag>(ModuleName) .Compile()))
770 Объявляет — TArray<FName> ContainerNames;
771 Объявляет — TArray<FName> CategoryNames;
772 Объявляет — TArray<FName> SectionNames;
774 Вызывает DataStorage->RunQuery(*SelectAllSettingsInModuleQuery, CreateDirectQueryCallbackBinding( [&ContainerNames, &CategoryNames, &SectionNames](IDirectQueryContext& Context, const FSettingsContainerReferenceColumn* ContainerColumns, const FSettingsCategoryReferenceColumn* CategoryColumns, const FSettingsNameColumn* SectionNameColumns) { const uint32 RowCount = Context.GetRowCount(); for (uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex) { ContainerNames.Emplace(ContainerColumns[RowIndex].ContainerName); CategoryNames.Emplace(CategoryColumns[RowIndex].CategoryName); SectionNames.Emplace(SectionNameColumns[RowIndex].Name); } }))
790 Если (!ContainerNames.IsEmpty())
792   Вызывает UE_LOGF(LogTedsSettings, Verbose, "Unregister Settings from module : '%ls'", *ModuleName.ToString())
794   Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
796   Цикл — for (int32 i = 0; i < ContainerNames.Num(); ++i)
798     Вызывает SettingsModule.UnregisterSettings(ContainerNames[i], CategoryNames[i], SectionNames[i])
```

<a id="sym-239732"></a>

## FTedsSettingsManager::UnregisterSettingsForModule::__anon2a66c39e0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.cpp, строка 779 · function

```
FTedsSettingsManager::UnregisterSettingsForModule::__anon2a66c39e0902(IDirectQueryContext& Context, const FSettingsContainerReferenceColumn* ContainerColumns, const FSettingsCategoryReferenceColumn* CategoryColumns, const FSettingsNameColumn* SectionNameColumns)
```

Лямбда AST · строки 779–788

```
775 Захват лямбды — [&ContainerNames, &CategoryNames, &SectionNames]
780 Объявляет — const uint32 RowCount = Context.GetRowCount();
782 Цикл — for (uint32 RowIndex = 0; RowIndex < RowCount; ++RowIndex)
784   Вызывает ContainerNames.Emplace(ContainerColumns[RowIndex].ContainerName)
785   Вызывает CategoryNames.Emplace(CategoryColumns[RowIndex].CategoryName)
786   Вызывает SectionNames.Emplace(SectionNameColumns[RowIndex].Name)
```

<a id="sym-239733"></a>

## FTedsSettingsManager::FTedsSettingsManager

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 16 · prototype

```
FTedsSettingsManager::FTedsSettingsManager()
```

[Разбор связанной реализации](symbols-0240.md#sym-239704)

<a id="sym-239734"></a>

## FTedsSettingsManager::IsInitialized

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 18 · function

```
const bool FTedsSettingsManager::IsInitialized() const
```

AST · строки 18–21

```
20 Возвращает bIsInitialized
```

<a id="sym-239735"></a>

## FTedsSettingsManager::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 23 · prototype

```
void FTedsSettingsManager::Initialize()
```

[Разбор связанной реализации](symbols-0240.md#sym-239705)

<a id="sym-239736"></a>

## FTedsSettingsManager::Shutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 24 · prototype

```
void FTedsSettingsManager::Shutdown()
```

[Разбор связанной реализации](symbols-0240.md#sym-239709)

<a id="sym-239737"></a>

## FTedsSettingsManager::FindSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 26 · prototype

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsContainer(const FName & ContainerName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239710)

<a id="sym-239738"></a>

## FTedsSettingsManager::FindSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 28 · prototype

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsCategory(const FName & ContainerName,const FName & CategoryName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239711)

<a id="sym-239739"></a>

## FTedsSettingsManager::FindSettingsSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 30 · prototype

```
UE::Editor::DataStorage::RowHandle FTedsSettingsManager::FindSettingsSection(const FName & ContainerName,const FName & CategoryName,const FName & SectionName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239712)

<a id="sym-239740"></a>

## FTedsSettingsManager::GetSettingsSectionFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 32 · prototype

```
bool FTedsSettingsManager::GetSettingsSectionFromRow(UE::Editor::DataStorage::RowHandle Row,FName & OutContainerName,FName & OutCategoryName,FName & OutSectionName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239713)

<a id="sym-239741"></a>

## FTedsSettingsManager::GetSettingsCategoryFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 34 · prototype

```
bool FTedsSettingsManager::GetSettingsCategoryFromRow(UE::Editor::DataStorage::RowHandle Row,FName & OutContainerName,FName & OutCategoryName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239714)

<a id="sym-239742"></a>

## FTedsSettingsManager::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 38 · prototype

```
void FTedsSettingsManager::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239715)

<a id="sym-239743"></a>

## FTedsSettingsManager::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 39 · prototype

```
void FTedsSettingsManager::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239716)

<a id="sym-239744"></a>

## FTedsSettingsManager::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 41 · prototype

```
void FTedsSettingsManager::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239717)

<a id="sym-239745"></a>

## FTedsSettingsManager::UnregisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 42 · prototype

```
void FTedsSettingsManager::UnregisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239718)

<a id="sym-239746"></a>

## FTedsSettingsManager::AddSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 44 · prototype

```
void FTedsSettingsManager::AddSettings()
```

[Разбор связанной реализации](symbols-0240.md#sym-239719)

<a id="sym-239747"></a>

## FTedsSettingsManager::RemoveSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 45 · prototype

```
void FTedsSettingsManager::RemoveSettings()
```

[Разбор связанной реализации](symbols-0240.md#sym-239722)

<a id="sym-239748"></a>

## FTedsSettingsManager::AddSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 47 · prototype

```
void FTedsSettingsManager::AddSettingsContainer(const FName & ContainerName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239720)

<a id="sym-239749"></a>

## FTedsSettingsManager::UpdateSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 49 · prototype

```
void FTedsSettingsManager::UpdateSettingsCategory(TSharedPtr<ISettingsCategory> SettingsCategory,UE::Editor::DataStorage::RowHandle ContainerRow,const bool bQueryExistingRows=true)
```

[Разбор связанной реализации](symbols-0240.md#sym-239724)

<a id="sym-239750"></a>

## FTedsSettingsManager::OnModulesChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 51 · prototype

```
void FTedsSettingsManager::OnModulesChanged(FName ModuleName,EModuleChangeReason ChangeReason)
```

[Разбор связанной реализации](symbols-0240.md#sym-239728)

<a id="sym-239751"></a>

## FTedsSettingsManager::RegisterSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 53 · prototype

```
void FTedsSettingsManager::RegisterSettings(ISettingsModule & SettingsModule,UDeveloperSettings * Settings)
```

[Разбор связанной реализации](symbols-0240.md#sym-239729)

<a id="sym-239752"></a>

## FTedsSettingsManager::RegisterSettingsForModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 54 · prototype

```
void FTedsSettingsManager::RegisterSettingsForModule(FName ModuleName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239730)

<a id="sym-239753"></a>

## FTedsSettingsManager::UnregisterSettingsForModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsManager.h, строка 55 · prototype

```
void FTedsSettingsManager::UnregisterSettingsForModule(FName ModuleName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239731)

<a id="sym-239754"></a>

## FSettingsContainerReferenceWidgetConstructor::FSettingsContainerReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 15 · function

```
FSettingsContainerReferenceWidgetConstructor::FSettingsContainerReferenceWidgetConstructor()
```

AST · строки 15–18

```
16 Инициализирует — : FSimpleWidgetConstructor(FSettingsContainerReferenceWidgetConstructor::StaticStruct())
17 Пустое тело функции.
```

<a id="sym-239755"></a>

## FSettingsContainerReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 20 · function

```
TSharedPtr<SWidget> FSettingsContainerReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 20–62

```
27 Объявляет — using namespace UE::Editor::DataStorage;
29 Если (DataStorage->IsRowAvailable(TargetRow))
31   Объявляет — RowHandle ContainerRow = DataStorage->GetColumn<FSettingsContainerReferenceColumn>(TargetRow)->ContainerRow;
33   Если (DataStorage->IsRowAvailable(ContainerRow))
35     Объявляет — FAttributeBinder Binder(ContainerRow, DataStorage);
37     Возвращает SNew(SBox) .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Binder.BindData(&FDisplayNameColumn::DisplayName)) .ToolTip(SNew(SToolTip).Text(Binder.BindData(&FDescriptionColumn::Description))) ]
46   Иначе
48     Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
50     Возвращает SNew(SBox) .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FSettingsContainerReferenceColumn::ContainerName)) ]
61 Возвращает SNullWidget::NullWidget
```

<a id="sym-239756"></a>

## FSettingsContainerReferenceWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 64 · function

```
FText FSettingsContainerReferenceWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат NSLOCTEXT с аргументами "TedsSettingsWidgets", "SettingsContainerReferenceWidgetDisplayNameText", "Settings Container". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–69

```
68 Возвращает NSLOCTEXT("TedsSettingsWidgets", "SettingsContainerReferenceWidgetDisplayNameText", "Settings Container")
```

<a id="sym-239757"></a>

## FSettingsCategoryReferenceWidgetConstructor::FSettingsCategoryReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 71 · function

```
FSettingsCategoryReferenceWidgetConstructor::FSettingsCategoryReferenceWidgetConstructor()
```

AST · строки 71–74

```
72 Инициализирует — : FSimpleWidgetConstructor(FSettingsCategoryReferenceWidgetConstructor::StaticStruct())
73 Пустое тело функции.
```

<a id="sym-239758"></a>

## FSettingsCategoryReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 76 · function

```
TSharedPtr<SWidget> FSettingsCategoryReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 76–118

```
83 Объявляет — using namespace UE::Editor::DataStorage;
85 Если (DataStorage->IsRowAvailable(TargetRow))
87   Объявляет — RowHandle CategoryRow = DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(TargetRow)->CategoryRow;
89   Если (DataStorage->IsRowAvailable(CategoryRow))
91     Объявляет — FAttributeBinder Binder(CategoryRow, DataStorage);
93     Возвращает SNew(SBox) .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Binder.BindData(&FDisplayNameColumn::DisplayName)) .ToolTip(SNew(SToolTip).Text(Binder.BindData(&FDescriptionColumn::Description))) ]
102   Иначе
104     Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
106     Возвращает SNew(SBox) .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Binder.BindText(&FSettingsCategoryReferenceColumn::CategoryName)) ]
117 Возвращает SNullWidget::NullWidget
```

<a id="sym-239759"></a>

## FSettingsCategoryReferenceWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 120 · function

```
FText FSettingsCategoryReferenceWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат NSLOCTEXT с аргументами "TedsSettingsWidgets", "SettingsCategoryReferenceWidgetDisplayNameText", "Settings Category". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–125

```
124 Возвращает NSLOCTEXT("TedsSettingsWidgets", "SettingsCategoryReferenceWidgetDisplayNameText", "Settings Category")
```

<a id="sym-239760"></a>

## FSettingsSectionWidgetConstructor::FSettingsSectionWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 127 · function

```
FSettingsSectionWidgetConstructor::FSettingsSectionWidgetConstructor()
```

AST · строки 127–130

```
128 Инициализирует — : FSimpleWidgetConstructor(FSettingsSectionWidgetConstructor::StaticStruct())
129 Пустое тело функции.
```

<a id="sym-239761"></a>

## FSettingsSectionWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.cpp, строка 132 · function

```
TSharedPtr<SWidget> FSettingsSectionWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 132–156

```
139 Объявляет — using namespace UE::Editor::DataStorage;
141 Если (DataStorage->IsRowAvailable(TargetRow))
143   Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
145   Возвращает SNew(SBox) .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Binder.BindData(&FDisplayNameColumn::DisplayName)) .ToolTip(SNew(SToolTip).Text(Binder.BindData(&FDescriptionColumn::Description))) ]
155 Возвращает SNullWidget::NullWidget
```

<a id="sym-239762"></a>

## FSettingsContainerReferenceWidgetConstructor::FSettingsContainerReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 17 · prototype

```
FSettingsContainerReferenceWidgetConstructor::FSettingsContainerReferenceWidgetConstructor()
```

[Разбор связанной реализации](symbols-0240.md#sym-239754)

<a id="sym-239763"></a>

## FSettingsContainerReferenceWidgetConstructor::~FSettingsContainerReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 18 · prototype

```
FSettingsContainerReferenceWidgetConstructor::~FSettingsContainerReferenceWidgetConstructor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239764"></a>

## FSettingsContainerReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 20 · prototype

```
TSharedPtr<SWidget> FSettingsContainerReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239755)

<a id="sym-239765"></a>

## FSettingsContainerReferenceWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 27 · prototype

```
FText FSettingsContainerReferenceWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239756)

<a id="sym-239766"></a>

## FSettingsCategoryReferenceWidgetConstructor::FSettingsCategoryReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 40 · prototype

```
FSettingsCategoryReferenceWidgetConstructor::FSettingsCategoryReferenceWidgetConstructor()
```

[Разбор связанной реализации](symbols-0240.md#sym-239757)

<a id="sym-239767"></a>

## FSettingsCategoryReferenceWidgetConstructor::~FSettingsCategoryReferenceWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 41 · prototype

```
FSettingsCategoryReferenceWidgetConstructor::~FSettingsCategoryReferenceWidgetConstructor()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239768"></a>

## FSettingsCategoryReferenceWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 43 · prototype

```
TSharedPtr<SWidget> FSettingsCategoryReferenceWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239758)

<a id="sym-239769"></a>

## FSettingsCategoryReferenceWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 50 · prototype

```
FText FSettingsCategoryReferenceWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239759)

<a id="sym-239770"></a>

## FSettingsSectionWidgetConstructor::FSettingsSectionWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 63 · prototype

```
FSettingsSectionWidgetConstructor::FSettingsSectionWidgetConstructor()
```

[Разбор связанной реализации](symbols-0240.md#sym-239760)

<a id="sym-239771"></a>

## FSettingsSectionWidgetConstructor::~FSettingsSectionWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 64 · prototype

```
FSettingsSectionWidgetConstructor::~FSettingsSectionWidgetConstructor()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239772"></a>

## FSettingsSectionWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Private/TedsSettingsWidgets.h, строка 66 · prototype

```
TSharedPtr<SWidget> FSettingsSectionWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239761)

<a id="sym-239773"></a>

## UTedsSettingsEditorSubsystem::UTedsSettingsEditorSubsystem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 21 · prototype

```
UE_API UTedsSettingsEditorSubsystem::UTedsSettingsEditorSubsystem()
```

[Разбор связанной реализации](symbols-0240.md#sym-239685)

<a id="sym-239774"></a>

## UTedsSettingsEditorSubsystem::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 23 · prototype

```
UE_API const bool UTedsSettingsEditorSubsystem::IsEnabled() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239686)

<a id="sym-239775"></a>

## UTedsSettingsEditorSubsystem::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 25 · prototype

```
UTedsSettingsEditorSubsystem::DECLARE_MULTICAST_DELEGATE(FOnEnabledChanged)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnabledChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-239776"></a>

## UTedsSettingsEditorSubsystem::FindSettingsContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 35 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsContainer(const FName & ContainerName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239688)

Комментарий исходника

```
Finds an existing container row.

@param	ContainerName	The ContainerName to search for.

@return	The found row or InvalidRowHandle if no existing row is found.
```

<a id="sym-239777"></a>

## UTedsSettingsEditorSubsystem::FindSettingsCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 45 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsCategory(const FName & ContainerName,const FName & CategoryName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239689)

Комментарий исходника

```
Finds an existing category row.

@param	ContainerName	The ContainerName to search for.
@param	CategoryName	The CategoryName to search for.

@return	The found row or InvalidRowHandle if no existing row is found.
```

<a id="sym-239778"></a>

## UTedsSettingsEditorSubsystem::FindSettingsSection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 56 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UTedsSettingsEditorSubsystem::FindSettingsSection(const FName & ContainerName,const FName & CategoryName,const FName & SectionName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239690)

Комментарий исходника

```
Finds an existing section row.

@param	ContainerName	The ContainerName to search for.
@param	CategoryName	The CategoryName to search for.
@param	SectionName		The SectionName to search for.

@return	The found row or InvalidRowHandle if no existing row is found.
```

<a id="sym-239779"></a>

## UTedsSettingsEditorSubsystem::GetSettingsSectionFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 68 · prototype

```
UE_API bool UTedsSettingsEditorSubsystem::GetSettingsSectionFromRow(UE::Editor::DataStorage::RowHandle SectionRow,FName & OutContainerName,FName & OutCategoryName,FName & OutSectionName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239691)

Комментарий исходника

```
Gets the settings section details for the given section row.

@param	SectionRow			The section row from which to read settings details.
@param	OutContainerName	Reference to the ContainerName for the given row, only set if this method returns true.
@param	OutCategoryName		Reference to the CategoryName for the given row, only set if this method returns true.
@param	OutSectionName		Reference to the SectionName for the given row, only set if this method returns true.

@return	True if the settings section details are successfully returned in the out parameters.
```

<a id="sym-239780"></a>

## UTedsSettingsEditorSubsystem::GetSettingsCategoryFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 79 · prototype

```
UE_API bool UTedsSettingsEditorSubsystem::GetSettingsCategoryFromRow(UE::Editor::DataStorage::RowHandle CategoryRow,FName & OutContainerName,FName & OutCategoryName)
```

[Разбор связанной реализации](symbols-0240.md#sym-239692)

Комментарий исходника

```
Gets the settings category details for the given category row.

@param	CategoryRow			The category row from which to read settings details.
@param	OutContainerName	Reference to the ContainerName for the given row, only set if this method returns true.
@param	OutCategoryName		Reference to the CategoryName for the given row, only set if this method returns true.

@return	True if the settings category details are successfully returned in the out parameters.
```

<a id="sym-239781"></a>

## UTedsSettingsEditorSubsystem::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 83 · prototype

```
UE_API void UTedsSettingsEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0240.md#sym-239693)

<a id="sym-239782"></a>

## UTedsSettingsEditorSubsystem::Deinitialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Public/TedsSettingsEditorSubsystem.h, строка 84 · prototype

```
UE_API void UTedsSettingsEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0240.md#sym-239695)

<a id="sym-239783"></a>

## UE::Editor::Settings::Tests::CountSettingsRowsInDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 32 · function

```
uint32 UE::Editor::Settings::Tests::CountSettingsRowsInDataStorage()
```

AST · строки 32–37

```
34 Объявляет — DataStorage::FQueryResult Result = DataStorage->RunQuery(CountAllSettingsQuery);
36 Возвращает Result.Count
```

<a id="sym-239784"></a>

## UE::Editor::Settings::Tests::AwaitRowHandleThenVerify

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 40 · function

```
AUTORTFM_DISABLE void UE::Editor::Settings::Tests::AwaitRowHandleThenVerify(DataStorage::RowHandle RowHandle,const FDoneDelegate & Done,Func && OnVerify)
```

AST с фрагментами · строки 40–56

```
42 Объявляет — auto OnTick = [this, RowHandle, Done, OnVerify = Forward<Func>(OnVerify)](float FrameTime) { if (DataStorage->IsRowAssigned(RowHandle)) { ON_SCOPE_EXIT{ Done.Execute(); }; OnVerify(); return false; } return true; };
55 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda(OnTick))
```

<a id="sym-239785"></a>

## UE::Editor::Settings::Tests::AwaitRowHandleThenVerify::__anone089894e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 43 · function

```
UE::Editor::Settings::Tests::AwaitRowHandleThenVerify::__anone089894e0102(float FrameTime)
```

Лямбда AST с фрагментами · строки 43–53

```
42 Захват лямбды — [this, RowHandle, Done, OnVerify = Forward<Func>(OnVerify)]
44 Если (DataStorage->IsRowAssigned(RowHandle))
46   Операция — ON_SCOPE_EXIT{ Done.Execute(); }
48   Вызывает OnVerify()
50   Возвращает false
52 Возвращает true
```

<a id="sym-239786"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 58 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC(FTedsSettingsTestFixture)
```

Границы Ctags · строки 58–241

```
62 Вызывает check(GEditor)
63 Объявляет — UTedsSettingsEditorSubsystem* SettingsEditorSubsystem = GEditor->GetEditorSubsystem<UTedsSettingsEditorSubsystem>();
65 Вызывает SettingsEditorSubsystem->OnEnabledChanged().RemoveAll(this)
66 Вызывает SettingsEditorSubsystem->OnEnabledChanged().AddRaw(this, &FTedsSettingsTestFixture::Redefine)
68 Если (!SettingsEditorSubsystem->IsEnabled())
70   Завершает вызов без значения
73 Вызывает BeforeEach([this]() { using namespace UE::Editor::DataStorage; SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"); check(SettingsModule != nullptr); DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); check(DataStorage != nullptr); DataStorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName); check(DataStorageCompatibility != nullptr); { using namespace UE::Editor::DataStorage::Queries; CountAllSettingsQuery = DataStorage->RegisterQuery( Count() .Where() .Any<FSettingsSectionTag>() .Compile()); } BeforeRowCount = CountSettingsRowsInDataStorage(); })
97 Вызывает AfterEach([this]() { for (DataStorage::RowHandle RowHandle : TestRowHandles) { DataStorage->RemoveRow(RowHandle); } TestRowHandles.Empty(); CountAllSettingsQuery = DataStorage::InvalidQueryHandle; SettingsModule = nullptr; DataStorage = nullptr; DataStorageCompatibility = nullptr; })
110 Вызывает Describe("RegisterSettings", [this]() { LatentIt("Should add a row to editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); }); }); })
146 Вызывает Describe("UnregisterSettings", [this]() { LatentIt("Should remove a row from editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, TestSettingsObject, ContainerName, CategoryName, SectionName]() { uint32 AfterRegisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRegisterRowCount, BeforeRowCount + 1); SettingsModule->UnregisterSettings(ContainerName, CategoryName, SectionName); uint32 AfterUnregisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterUnregisterRowCount, BeforeRowCount); TestFalse(TEXT("IsRowAssigned"), DataStorage->IsRowAssigned(RowHandle)); DataStorage::RowHandle TestInvalidRowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); UTedsSettingsEditorSubsystem* SettingsEditorSubsystem = GEditor->GetEditorSubsystem<UTedsSettingsEditorSubsystem>(); TestInvalidRowHandle = SettingsEditorSubsystem->FindSettingsSection(ContainerName, CategoryName, SectionName); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); uint32 AfterFindOrAddRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterFindOrAddRowCount, BeforeRowCount); }); }); })
196 Вызывает Describe("RegisterSettings same container/category/section twice with different UObjects", [this]() { LatentIt("Should result in only a single row in editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject1 = NewObject<UTestSettings>(); TObjectPtr<UTestSettings> TestSettingsObject2 = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject1); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject2); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject1); TestEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle != DataStorage::InvalidRowHandle) { TestRowHandles.Push(RowHandle); } RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject2); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); }); }); })
```

<a id="sym-239787"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 74 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0202()
```

Лямбда AST · строки 74–95

```
73 Захват лямбды — [this]
75 Объявляет — using namespace UE::Editor::DataStorage;
76 Записывает в SettingsModule значение FModuleManager::GetModulePtr<ISettingsModule>("Settings")
77 Вызывает check(SettingsModule != nullptr)
79 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
80 Вызывает check(DataStorage != nullptr)
82 Записывает в DataStorageCompatibility значение GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
83 Вызывает check(DataStorageCompatibility != nullptr)
86 Объявляет — using namespace UE::Editor::DataStorage::Queries;
87 Записывает в CountAllSettingsQuery значение DataStorage->RegisterQuery( Count() .Where() .Any<FSettingsSectionTag>() .Compile())
94 Записывает в BeforeRowCount значение CountSettingsRowsInDataStorage()
```

<a id="sym-239788"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 98 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0302()
```

Лямбда AST · строки 98–108

```
97 Захват лямбды — [this]
99 Перебор — for (DataStorage::RowHandle RowHandle : TestRowHandles)
101   Вызывает DataStorage->RemoveRow(RowHandle)
103 Вызывает TestRowHandles.Empty()
104 Записывает в CountAllSettingsQuery значение DataStorage::InvalidQueryHandle
105 Записывает в SettingsModule значение nullptr
106 Записывает в DataStorage значение nullptr
107 Записывает в DataStorageCompatibility значение nullptr
```

<a id="sym-239789"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 111 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402()
```

Лямбда AST · строки 111–144

```
110 Захват лямбды — [this]
112 Вызывает LatentIt("Should add a row to editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); }); })
```

<a id="sym-239790"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402::__anone089894e0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 113 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402::__anone089894e0502(const FDoneDelegate& Done)
```

Лямбда AST · строки 113–143

```
112 Захват лямбды — [this]
114 Объявляет — const FName& ContainerName = FName(TEXT("TestContainer"));
115 Объявляет — const FName& CategoryName = FName(TEXT("TestCategory"));
116 Объявляет — const FName& SectionName = FName(TEXT("TestSection"));
118 Объявляет — TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>();
120 Вызывает SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject)
122 Объявляет — DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject);
123 Вызывает TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle)
125 Если (RowHandle == DataStorage::InvalidRowHandle)
127   Вызывает Done.Execute()
128   Завершает вызов без значения
131 Вызывает TestRowHandles.Push(RowHandle)
133 Вызывает AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); })
```

<a id="sym-239791"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402::__anone089894e0502::__anone089894e0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 134 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0402::__anone089894e0502::__anone089894e0602()
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — [this, RowHandle, ContainerName, CategoryName, SectionName]
135 Объявляет — uint32 AfterRowCount = CountSettingsRowsInDataStorage();
137 Вызывает TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1)
139 Вызывает TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName)
140 Вызывает TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName)
141 Вызывает TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName)
```

<a id="sym-239792"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 147 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702()
```

Лямбда AST · строки 147–194

```
146 Захват лямбды — [this]
148 Вызывает LatentIt("Should remove a row from editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, TestSettingsObject, ContainerName, CategoryName, SectionName]() { uint32 AfterRegisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRegisterRowCount, BeforeRowCount + 1); SettingsModule->UnregisterSettings(ContainerName, CategoryName, SectionName); uint32 AfterUnregisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterUnregisterRowCount, BeforeRowCount); TestFalse(TEXT("IsRowAssigned"), DataStorage->IsRowAssigned(RowHandle)); DataStorage::RowHandle TestInvalidRowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); UTedsSettingsEditorSubsystem* SettingsEditorSubsystem = GEditor->GetEditorSubsystem<UTedsSettingsEditorSubsystem>(); TestInvalidRowHandle = SettingsEditorSubsystem->FindSettingsSection(ContainerName, CategoryName, SectionName); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); uint32 AfterFindOrAddRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterFindOrAddRowCount, BeforeRowCount); }); })
```

<a id="sym-239793"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702::__anone089894e0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 149 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702::__anone089894e0802(const FDoneDelegate& Done)
```

Лямбда AST · строки 149–193

```
148 Захват лямбды — [this]
150 Объявляет — const FName& ContainerName = FName(TEXT("TestContainer"));
151 Объявляет — const FName& CategoryName = FName(TEXT("TestCategory"));
152 Объявляет — const FName& SectionName = FName(TEXT("TestSection"));
154 Объявляет — TObjectPtr<UTestSettings> TestSettingsObject = NewObject<UTestSettings>();
156 Вызывает SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject)
158 Объявляет — DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject);
159 Вызывает TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle)
161 Если (RowHandle == DataStorage::InvalidRowHandle)
163   Вызывает Done.Execute()
164   Завершает вызов без значения
167 Вызывает TestRowHandles.Push(RowHandle)
169 Вызывает AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, TestSettingsObject, ContainerName, CategoryName, SectionName]() { uint32 AfterRegisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRegisterRowCount, BeforeRowCount + 1); SettingsModule->UnregisterSettings(ContainerName, CategoryName, SectionName); uint32 AfterUnregisterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterUnregisterRowCount, BeforeRowCount); TestFalse(TEXT("IsRowAssigned"), DataStorage->IsRowAssigned(RowHandle)); DataStorage::RowHandle TestInvalidRowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); UTedsSettingsEditorSubsystem* SettingsEditorSubsystem = GEditor->GetEditorSubsystem<UTedsSettingsEditorSubsystem>(); TestInvalidRowHandle = SettingsEditorSubsystem->FindSettingsSection(ContainerName, CategoryName, SectionName); TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle); uint32 AfterFindOrAddRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterFindOrAddRowCount, BeforeRowCount); })
```

<a id="sym-239794"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702::__anone089894e0802::__anone089894e0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 170 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0702::__anone089894e0802::__anone089894e0902()
```

Лямбда AST · строки 170–192

```
169 Захват лямбды — [this, RowHandle, TestSettingsObject, ContainerName, CategoryName, SectionName]
171 Объявляет — uint32 AfterRegisterRowCount = CountSettingsRowsInDataStorage();
173 Вызывает TestEqual(TEXT("RowCount"), AfterRegisterRowCount, BeforeRowCount + 1)
175 Вызывает SettingsModule->UnregisterSettings(ContainerName, CategoryName, SectionName)
177 Объявляет — uint32 AfterUnregisterRowCount = CountSettingsRowsInDataStorage();
178 Вызывает TestEqual(TEXT("RowCount"), AfterUnregisterRowCount, BeforeRowCount)
180 Вызывает TestFalse(TEXT("IsRowAssigned"), DataStorage->IsRowAssigned(RowHandle))
182 Объявляет — DataStorage::RowHandle TestInvalidRowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject);
183 Вызывает TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle)
185 Объявляет — UTedsSettingsEditorSubsystem* SettingsEditorSubsystem = GEditor->GetEditorSubsystem<UTedsSettingsEditorSubsystem>();
187 Записывает в TestInvalidRowHandle значение SettingsEditorSubsystem->FindSettingsSection(ContainerName, CategoryName, SectionName)
188 Вызывает TestEqual(TEXT("InvalidRowHandle"), TestInvalidRowHandle, DataStorage::InvalidRowHandle)
190 Объявляет — uint32 AfterFindOrAddRowCount = CountSettingsRowsInDataStorage();
191 Вызывает TestEqual(TEXT("RowCount"), AfterFindOrAddRowCount, BeforeRowCount)
```

<a id="sym-239795"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 197 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02()
```

Лямбда AST · строки 197–240

```
196 Захват лямбды — [this]
198 Вызывает LatentIt("Should result in only a single row in editor data storage", [this](const FDoneDelegate& Done) { const FName& ContainerName = FName(TEXT("TestContainer")); const FName& CategoryName = FName(TEXT("TestCategory")); const FName& SectionName = FName(TEXT("TestSection")); TObjectPtr<UTestSettings> TestSettingsObject1 = NewObject<UTestSettings>(); TObjectPtr<UTestSettings> TestSettingsObject2 = NewObject<UTestSettings>(); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject1); SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject2); DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject1); TestEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle != DataStorage::InvalidRowHandle) { TestRowHandles.Push(RowHandle); } RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject2); TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle); if (RowHandle == DataStorage::InvalidRowHandle) { Done.Execute(); return; } TestRowHandles.Push(RowHandle); AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); }); })
```

<a id="sym-239796"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02::__anone089894e0b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 199 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02::__anone089894e0b02(const FDoneDelegate& Done)
```

Лямбда AST · строки 199–239

```
198 Захват лямбды — [this]
200 Объявляет — const FName& ContainerName = FName(TEXT("TestContainer"));
201 Объявляет — const FName& CategoryName = FName(TEXT("TestCategory"));
202 Объявляет — const FName& SectionName = FName(TEXT("TestSection"));
204 Объявляет — TObjectPtr<UTestSettings> TestSettingsObject1 = NewObject<UTestSettings>();
205 Объявляет — TObjectPtr<UTestSettings> TestSettingsObject2 = NewObject<UTestSettings>();
207 Вызывает SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject1)
208 Вызывает SettingsModule->RegisterSettings(ContainerName, CategoryName, SectionName, FText(), FText(), TestSettingsObject2)
210 Объявляет — DataStorage::RowHandle RowHandle = DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject1);
211 Вызывает TestEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle)
213 Если (RowHandle != DataStorage::InvalidRowHandle)
215   Вызывает TestRowHandles.Push(RowHandle)
218 Записывает в RowHandle значение DataStorageCompatibility->FindRowWithCompatibleObject(TestSettingsObject2)
219 Вызывает TestNotEqual(TEXT("RowHandle"), RowHandle, DataStorage::InvalidRowHandle)
221 Если (RowHandle == DataStorage::InvalidRowHandle)
223   Вызывает Done.Execute()
224   Завершает вызов без значения
227 Вызывает TestRowHandles.Push(RowHandle)
229 Вызывает AwaitRowHandleThenVerify(RowHandle, Done, [this, RowHandle, ContainerName, CategoryName, SectionName]() { uint32 AfterRowCount = CountSettingsRowsInDataStorage(); TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1); TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName); TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName); TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName); })
```

<a id="sym-239797"></a>

## UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02::__anone089894e0b02::__anone089894e0c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/Tests/TedsSettingsTests.cpp, строка 230 · function

```
UE::Editor::Settings::Tests::END_DEFINE_SPEC::__anone089894e0a02::__anone089894e0b02::__anone089894e0c02()
```

Лямбда AST · строки 230–238

```
229 Захват лямбды — [this, RowHandle, ContainerName, CategoryName, SectionName]
231 Объявляет — uint32 AfterRowCount = CountSettingsRowsInDataStorage();
233 Вызывает TestEqual(TEXT("RowCount"), AfterRowCount, BeforeRowCount + 1)
235 Вызывает TestEqual(TEXT("ContainerName"), DataStorage->GetColumn<FSettingsContainerReferenceColumn>(RowHandle)->ContainerName, ContainerName)
236 Вызывает TestEqual(TEXT("CategoryName"), DataStorage->GetColumn<FSettingsCategoryReferenceColumn>(RowHandle)->CategoryName, CategoryName)
237 Вызывает TestEqual(TEXT("SectionName"), DataStorage->GetColumn<FSettingsNameColumn>(RowHandle)->Name, SectionName)
```

<a id="sym-239798"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::FHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 10 · function

```
UE::Editor::DataStorage::FHierarchyViewerData::FHierarchyViewerData(ICoreProvider & Storage,FHierarchyHandle InHierarchyHandle)
```

AST · строки 10–14

```
11 Инициализирует — : HierarchyHandle(InHierarchyHandle)
13 Вызывает RegisterQueries(Storage)
```

<a id="sym-239799"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::~FHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 16 · function

```
UE::Editor::DataStorage::FHierarchyViewerData::~FHierarchyViewerData()
```

AST · строки 16–22

```
18 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
20   Вызывает UnRegisterQueries(*Storage)
```

<a id="sym-239800"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 24 · function

```
RowHandle UE::Editor::DataStorage::FHierarchyViewerData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

Возвращает результат Storage.GetParentRow с аргументами HierarchyHandle, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Storage.GetParentRow(HierarchyHandle, InRow)
```

<a id="sym-239801"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 29 · function

```
void UE::Editor::DataStorage::FHierarchyViewerData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

Передаёт управление Storage.WalkDepthFirst с аргументами HierarchyHandle, InRow, VisitFn, TraversalOrder. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает Storage.WalkDepthFirst(HierarchyHandle, InRow, VisitFn, TraversalOrder)
```

<a id="sym-239802"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 35 · function

```
FHierarchyHandle UE::Editor::DataStorage::FHierarchyViewerData::GetHierarchy() const
```

AST · строки 35–38

```
37 Возвращает HierarchyHandle
```

<a id="sym-239803"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 40 · function

```
void UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries(ICoreProvider & Storage)
```

AST · строки 40–68

```
42 Объявляет — using namespace UE::Editor::DataStorage::Queries;
44 Если (const UScriptStruct* ParentChangedColumn = Storage.GetParentChangedColumnType(HierarchyHandle))
46   Записывает в ParentAddedQuery значение Storage.RegisterQuery( Select( TEXT("On parent added to row"), FObserver(FObserver::EEvent::Add, ParentChangedColumn).SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row) { ParentChangedEvent.Broadcast(Row); }) .Compile())
57   Записывает в ParentRemovedQuery значение Storage.RegisterQuery( Select( TEXT("On parent removed from row"), FObserver(FObserver::EEvent::Remove, ParentChangedColumn).SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row) { ParentChangedEvent.Broadcast(Row); }) .Compile())
```

<a id="sym-239804"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries::__anon4474034e0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 52 · function

```
UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries::__anon4474034e0102(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Вызывает ParentChangedEvent.Broadcast(Row)
```

<a id="sym-239805"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries::__anon4474034e0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 63 · function

```
UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries::__anon4474034e0202(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Вызывает ParentChangedEvent.Broadcast(Row)
```

<a id="sym-239806"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::UnRegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 70 · function

```
void UE::Editor::DataStorage::FHierarchyViewerData::UnRegisterQueries(ICoreProvider & Storage)
```

AST · строки 70–74

```
72 Вызывает Storage.UnregisterQuery(ParentAddedQuery)
73 Вызывает Storage.UnregisterQuery(ParentRemovedQuery)
```

<a id="sym-239807"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 76 · function

```
UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData(ICoreProvider & Storage,TArray<FHierarchyHandle> OrderedHierarchyHandles)
```

AST · строки 76–88

```
78 Перебор — for (FHierarchyHandle Handle : OrderedHierarchyHandles)
80   Объявляет — TSharedRef<FHierarchyViewerData> Data = MakeShared<FHierarchyViewerData>(Storage, Handle);
81   Вызывает Data->OnHierarchyChangedEvent().AddLambda([this](RowHandle Row) { OnHierarchyChangedEvent().Broadcast(Row); })
86   Вызывает Hierarchies.Add(MoveTemp(Data))
```

<a id="sym-239808"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData::__anon4474034e0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 82 · function

```
UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData::__anon4474034e0302(RowHandle Row)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Вызывает OnHierarchyChangedEvent().Broadcast(Row)
```

<a id="sym-239809"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 90 · function

```
RowHandle UE::Editor::DataStorage::FHierarchyViewerMultiData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

AST · строки 90–103

```
92 Перебор — for (const TSharedPtr<FHierarchyViewerData>& Data : Hierarchies)
94   Объявляет — RowHandle Parent = Data->GetParent(Storage, InRow);
96   Если (Storage.IsRowAvailable(Parent))
98     Возвращает Parent
102 Возвращает InvalidRowHandle
```

<a id="sym-239810"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 105 · function

```
void UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

AST · строки 105–121

```
108 Объявляет — TSet<RowHandle> Visited;
110 Перебор — for (const TSharedPtr<FHierarchyViewerData>& Data : Hierarchies)
112   Вызывает Data->WalkDepthFirst(Storage, InRow, [&Visited, VisitFn](const ICoreProvider& Context, RowHandle Owner, RowHandle Target) { if (!Visited.Contains(Target)) { VisitFn(Context, Owner, Target); Visited.Add(Target); } }, TraversalOrder)
```

<a id="sym-239811"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst::__anon4474034e0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 113 · function

```
UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst::__anon4474034e0402(const ICoreProvider& Context, RowHandle Owner, RowHandle Target)
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [&Visited, VisitFn]
114 Если (!Visited.Contains(Target))
116   Вызывает VisitFn(Context, Owner, Target)
117   Вызывает Visited.Add(Target)
```

<a id="sym-239812"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::ForEachHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 123 · function

```
void UE::Editor::DataStorage::FHierarchyViewerMultiData::ForEachHierarchyData(TFunctionRef<bool (const TSharedRef<FHierarchyViewerData> &)> VisitFn) const
```

AST · строки 123–135

```
125 Перебор — for (const TSharedPtr<FHierarchyViewerData>& Data : Hierarchies)
127   Если (Data)
129     Если (!VisitFn(Data.ToSharedRef()))
131       Завершает вызов без значения
```

<a id="sym-239813"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::FRelationTypeHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 137 · function

```
UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::FRelationTypeHierarchyViewerData(RelationTypeHandle InRelationType)
```

AST · строки 137–140

```
138 Инициализирует — : RelationType(InRelationType)
139 Пустое тело функции.
```

<a id="sym-239814"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 142 · function

```
RowHandle UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

Возвращает результат Storage.GetRelationObject с аргументами RelationType, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Storage.GetRelationObject(RelationType, InRow)
```

<a id="sym-239815"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 147 · function

```
void UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder) const
```

AST · строки 147–158

```
152 Вызывает Storage.TraverseDescendants(RelationType, InRow, [&Storage, &VisitFn](RowHandle Current, RowHandle Parent, int32 /*Depth*/) { VisitFn(Storage, Parent, Current); }, TraversalOrder)
```

<a id="sym-239816"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst::__anon4474034e0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/HierarchyViewerIntefaces.cpp, строка 154 · function

```
UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst::__anon4474034e0502(RowHandle Current, RowHandle Parent, int32 )
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&Storage, &VisitFn]
155 Вызывает VisitFn(Storage, Parent, Current)
```

<a id="sym-239817"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::FAddParentHierarchyRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 9 · function

```
UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::FAddParentHierarchyRowNode(const ICoreProvider * InStorage,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyData,TSharedPtr<IRowNode> InParent)
```

AST · строки 9–17

```
11 Инициализирует — : Storage(InStorage) , HierarchyData(MoveTemp(InHierarchyData)) , Parent(MoveTemp(InParent))
15 Вызывает checkf(HierarchyData, TEXT("This node requires a valid hierarchy to view"))
16 Вызывает UpdateRows()
```

<a id="sym-239818"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 19 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Rows.GetRows()
```

<a id="sym-239819"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 24 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetMutableRows()
```

Границы Ctags · строки 24–27

```
26 Возвращает Rows
```

<a id="sym-239820"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 29 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRevision() const
```

AST · строки 29–32

```
31 Возвращает Revision
```

<a id="sym-239821"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 34 · function

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::Update(FTimespan AllottedTime)
```

AST · строки 34–42

```
36 Если (Parent->GetRevision() != CachedParentRevision)
38   Вызывает UpdateRows()
39   Записывает в CachedParentRevision значение Parent->GetRevision()
40   Операция — Revision++
```

<a id="sym-239822"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 44 · function

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Callback(Parent)
```

<a id="sym-239823"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::UpdateRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.cpp, строка 49 · function

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::UpdateRows()
```

AST · строки 49–76

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TEXT("[TEDS] FAddParentHierarchyRowNode Update"))
52 Объявляет — const FRowHandleArrayView ParentRows = Parent->GetRows();
54 Вызывает Rows.Empty()
55 Вызывает Rows.Append(ParentRows)
56 Вызывает Rows.Sort()
58 Перебор — for (const RowHandle Row : ParentRows)
60   Объявляет — RowHandle ParentRow = HierarchyData->GetParent(*Storage, Row);
61   Цикл с условием — while (ParentRow != InvalidRowHandle)
64     Если (!Rows.Contains(ParentRow))
66       Вызывает Rows.Add(ParentRow)
67       Записывает в ParentRow значение HierarchyData->GetParent(*Storage, ParentRow)
69     Иначе
72       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-239824"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::FAddParentHierarchyRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 23 · prototype

```
UE_API UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::FAddParentHierarchyRowNode(const ICoreProvider * InStorage,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyData,TSharedPtr<IRowNode> InParent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239817)

<a id="sym-239825"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::~FAddParentHierarchyRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 25 · prototype

```
UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::~FAddParentHierarchyRowNode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239826"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 28 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239818)

Комментарий исходника

```
Retrieve access to the rows used by this node.
```

<a id="sym-239827"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 29 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239819)

<a id="sym-239828"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 30 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239820)

<a id="sym-239829"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 31 · prototype

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239822)

<a id="sym-239830"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 34 · prototype

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239821)

<a id="sym-239831"></a>

## UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::UpdateRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/AddParentHierarchyRowsNode.h, строка 35 · prototype

```
void UE::Editor::DataStorage::QueryStack::FAddParentHierarchyRowNode::UpdateRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239823)

<a id="sym-239832"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::FTopLevelRowsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 9 · function

```
UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::FTopLevelRowsNode(const ICoreProvider * InStorage,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyData,TSharedPtr<IRowNode> InParent)
```

AST с фрагментами · строки 9–16

```
10 Инициализирует — : Storage(InStorage) , HierarchyData(MoveTemp(InHierarchyData)) , Parent(MoveTemp(InParent))
14 Вызывает checkf(HierarchyData, TEXT("This node requires a valid hierarchy to view"))
15 Вызывает UpdateRows()
```

<a id="sym-239833"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 18 · function

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRows() const
```

Возвращает результат Rows.GetRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Rows.GetRows()
```

<a id="sym-239834"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 23 · function

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetMutableRows()
```

Границы Ctags · строки 23–26

```
25 Возвращает Rows
```

<a id="sym-239835"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 28 · function

```
INode::RevisionId UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRevision() const
```

AST · строки 28–31

```
30 Возвращает Revision
```

<a id="sym-239836"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 33 · function

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::Update(FTimespan AllottedTime)
```

AST · строки 33–41

```
35 Если (Parent->GetRevision() != CachedParentRevision)
37   Вызывает UpdateRows()
38   Записывает в CachedParentRevision значение Parent->GetRevision()
39   Операция — Revision++
```

<a id="sym-239837"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 43 · function

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::VisitParents(ParentListCallback Callback)
```

Передаёт управление Callback с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Callback(Parent)
```

<a id="sym-239838"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::UpdateRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.cpp, строка 48 · function

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::UpdateRows()
```

AST · строки 48–72

```
50 Вызывает Rows.Empty()
51 Объявляет — FRowHandleArray RowsToCheck(Parent->GetRows());
52 Вызывает RowsToCheck.Sort()
54 Перебор — for (RowHandle Row : Parent->GetRows())
56   Объявляет — RowHandle ParentRow = HierarchyData->GetParent(*Storage, Row);
59   Если (Storage->IsRowAvailable(ParentRow))
62     Если (!RowsToCheck.Contains(ParentRow))
64       Вызывает Rows.Add(Row)
67   Иначе
69     Вызывает Rows.Add(Row)
```

<a id="sym-239839"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::FTopLevelRowsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 22 · prototype

```
UE_API UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::FTopLevelRowsNode(const ICoreProvider * InStorage,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyData,TSharedPtr<IRowNode> InParent)
```

[Разбор связанной реализации](symbols-0240.md#sym-239832)

<a id="sym-239840"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::~FTopLevelRowsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 23 · prototype

```
UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::~FTopLevelRowsNode()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-239841"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 26 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRows() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239833)

Комментарий исходника

```
Retrieve access to the rows used by this node.
```

<a id="sym-239842"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetMutableRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 27 · prototype

```
FRowHandleArray & UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetMutableRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239834)

<a id="sym-239843"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRevision

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 28 · prototype

```
RevisionId UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::GetRevision() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239835)

<a id="sym-239844"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::VisitParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 29 · prototype

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::VisitParents(ParentListCallback Callback)
```

[Разбор связанной реализации](symbols-0240.md#sym-239837)

<a id="sym-239845"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::Update

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 32 · prototype

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::Update(FTimespan AllottedTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239836)

<a id="sym-239846"></a>

## UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::UpdateRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/QueryStack/TopLevelRowsNode.h, строка 33 · prototype

```
void UE::Editor::DataStorage::QueryStack::FTopLevelRowsNode::UpdateRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239838)

<a id="sym-239847"></a>

## UE::Editor::DataStorage::FTedsFilter::SetTedsFilterBar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsFilter.cpp, строка 11 · function

```
void UE::Editor::DataStorage::FTedsFilter::SetTedsFilterBar(const TSharedPtr<STedsFilterBar> & InTedsFilterBar)
```

AST · строки 11–18

```
13 Записывает в TedsFilterBar значение InTedsFilterBar
14 Если (IsActiveByDefault())
16   Вызывает ActiveStateChanged(true)
```

<a id="sym-239848"></a>

## UE::Editor::DataStorage::FTedsFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsFilter.cpp, строка 20 · function

```
void UE::Editor::DataStorage::FTedsFilter::ActiveStateChanged(bool bActive)
```

AST · строки 20–59

```
22 Объявляет — using namespace UE::Editor::DataStorage::Queries;
24 Объявляет — const TSharedPtr<STedsFilterBar> TedsFilterBarPin = TedsFilterBar.Pin();
25 Если (ensureMsgf(TedsFilterBarPin, TEXT("No TedsFilterBar Context was set for the %s filter."), *FilterDisplayName.ToString()))
27   Если (bActive)
29     Если (bIsClassFilter)
32       Вызывает TedsFilterBarPin->AddClassQueryFunction(FilterName, FilterQuery.Get<TConstQueryFunction<bool>>())
34     Иначе
34       Если (FilterQuery.IsType<QueryHandle>())
36         Вызывает TedsFilterBarPin->AddExternalQuery(FilterName, FilterQuery.Get<QueryHandle>())
38       Иначе
40         Вызывает TedsFilterBarPin->AddExternalQueryFunction(FilterName, FilterQuery.Get<TConstQueryFunction<bool>>())
43   Иначе
45     Если (bIsClassFilter)
47       Вызывает TedsFilterBarPin->RemoveClassQueryFunction(FilterName)
49     Иначе
49       Если (FilterQuery.IsType<QueryHandle>())
51         Вызывает TedsFilterBarPin->RemoveExternalQuery(FilterName)
53       Иначе
55         Вызывает TedsFilterBarPin->RemoveExternalQueryFunction(FilterName)
```

<a id="sym-239849"></a>

## UE::Editor::DataStorage::FTedsFilter::PassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsFilter.cpp, строка 61 · function

```
bool UE::Editor::DataStorage::FTedsFilter::PassesFilter(FTedsRowHandle & InItem) const
```

Возвращает результат TedsFilterBar.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–66

```
65 Возвращает TedsFilterBar.IsValid()
```

<a id="sym-239850"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::FTedsTableViewerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 23 · function

```
UE::Editor::DataStorage::FTedsTableViewerColumn::FTedsTableViewerColumn(const FName & InColumnName,const IUiProvider::FWidgetConstructorPtr & InCellWidgetConstructor,const TArray<TWeakObjectPtr<const UScriptStruct>> & InMatchedColumns,const IUiProvider::FWidgetConstructorPtr & InHeaderWidgetConstructor,const FMetaData & InWidgetMetaData,const TArray<TSharedPtr<FColumnMetaData>> & InColumnMetaData)
```

AST · строки 23–79

```
26 Инициализирует — : ColumnName(InColumnName) , CellWidgetConstructor(InCellWidgetConstructor) , HeaderWidgetConstructor(InHeaderWidgetConstructor) , MatchedColumns(InMatchedColumns) , WidgetMetaData(InWidgetMetaData) , ColumnMetaData(InColumnMetaData)
33 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
34 Записывает в StorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
35 Записывает в StorageCompatibility значение GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
38 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : MatchedColumns)
40   Записывает в MatchedColumnConditions значение MatchedColumnConditions && Queries::TColumn(Column)
42 Вызывает MatchedColumnConditions.Compile(Queries::FEditorStorageQueryConditionCompileContext(Storage))
45 Объявляет — const bool* bColumnDisableSorting = nullptr;
46 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : InMatchedColumns)
48   Объявляет — const FMetaDataEntryView DisableSortingEntry = GetMetaData().FindForColumn(Column, "bColumnDisableSorting");
49   Записывает в bColumnDisableSorting значение DisableSortingEntry.TryGetExact<bool>()
50   Если (bColumnDisableSorting)
52     Выходит из ближайшего цикла или switch — break;
57 Если (HeaderWidgetConstructor)
59   Если (!bColumnDisableSorting || !*bColumnDisableSorting)
61     Записывает в ColumnSorters значение HeaderWidgetConstructor->ConstructColumnSorters(Storage, StorageUi, GetMetaData())
63   Записывает в ColumnSearchers значение HeaderWidgetConstructor->ConstructColumnSearchers(Storage, StorageUi, GetMetaData())
66 Если (CellWidgetConstructor && ColumnSorters.IsEmpty())
68   Если (ColumnSorters.IsEmpty() && (!bColumnDisableSorting || !*bColumnDisableSorting))
70     Записывает в ColumnSorters значение CellWidgetConstructor->ConstructColumnSorters(Storage, StorageUi, GetMetaData())
72   Если (ColumnSearchers.IsEmpty())
74     Записывает в ColumnSearchers значение CellWidgetConstructor->ConstructColumnSearchers(Storage, StorageUi, GetMetaData())
78 Вызывает RegisterQueries()
```

<a id="sym-239851"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::~FTedsTableViewerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 81 · function

```
UE::Editor::DataStorage::FTedsTableViewerColumn::~FTedsTableViewerColumn()
```

Передаёт управление UnRegisterQueries без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает UnRegisterQueries()
```

<a id="sym-239852"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 86 · function

```
TSharedPtr<SWidget> UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructRowWidget(RowHandle InRowHandle,TFunction<void (ICoreProvider &,const RowHandle &)> WidgetRowSetupDelegate) const
```

AST · строки 86–119

```
88 Объявляет — TSharedPtr<SWidget> RowWidget;
90 Если (CellWidgetConstructor && Storage->IsRowAssigned(InRowHandle))
92   Объявляет — const RowHandle UiRowHandle = Storage->AddRow(Storage->FindTable(TableViewerUtils::GetWidgetTableName()));
94   Объявляет — const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes = GetMatchedColumns();
95   Если (ColumnTypes.Num() == 1)
97     Вызывает Storage->AddColumn<FTypedElementScriptStructTypeInfoColumn>(UiRowHandle, FTypedElementScriptStructTypeInfoColumn{ .TypeInfo = *ColumnTypes.begin() })
100   Если (FTypedElementRowReferenceColumn* RowReference = Storage->GetColumn<FTypedElementRowReferenceColumn>(UiRowHandle))
102     Записывает в RowReference->Row значение InRowHandle
105   Если (FTypedElementSlateWidgetReferenceColumn* WidgetReferenceColumn = Storage->GetColumn<FTypedElementSlateWidgetReferenceColumn>(UiRowHandle))
107     Записывает в WidgetReferenceColumn->WidgetConstructor значение CellWidgetConstructor
110   Если (WidgetRowSetupDelegate)
112     Вызывает WidgetRowSetupDelegate(*Storage, UiRowHandle)
115   Записывает в RowWidget значение StorageUi->ConstructWidget(UiRowHandle, *CellWidgetConstructor, GetMetaData())
118 Возвращает RowWidget
```

<a id="sym-239853"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 121 · function

```
SHeaderRow::FColumn::FArguments UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructHeaderRowColumn()
```

AST · строки 121–243

```
123 Объявляет — const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes = GetMatchedColumns();
126 Объявляет — FText DefaultHeaderText = CellWidgetConstructor ? CellWidgetConstructor->CreateWidgetDisplayNameText(Storage) : FText::GetEmpty();
127 Если (DefaultHeaderText.IsEmpty())
129   Записывает в DefaultHeaderText значение FText::FromString(ColumnName.ToString())
132 Объявляет — TSharedPtr<SWidget> Widget;
133 Объявляет — RowHandle UiRowHandle = InvalidRowHandle;
134 Если (HeaderWidgetConstructor)
136   Записывает в UiRowHandle значение Storage->AddRow(Storage->FindTable(FName(TEXT("Editor_WidgetTable"))))
141   Если (FTypedElementSlateWidgetReferenceColumn* WidgetReferenceColumn = Storage->GetColumn<FTypedElementSlateWidgetReferenceColumn>(UiRowHandle))
143     Записывает в WidgetReferenceColumn->WidgetConstructor значение HeaderWidgetConstructor
146   Записывает в Widget значение StorageUi->ConstructWidget(UiRowHandle, *HeaderWidgetConstructor, GetMetaData())
149 Если (!Widget.IsValid())
151   Записывает в Widget значение SNew(STextBlock) .Text(DefaultHeaderText)
155 Объявляет — const bool* bAllowSorting;
156 Объявляет — const bool* bColumnInitialSortIsAscending;
157 Объявляет — const bool* bUseDisplayNameTooltipPtr;
160 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView MetaDataEntryView = GetMetaData().FindGeneric("bAllowSorting");
161 Записывает в bAllowSorting значение MetaDataEntryView.TryGetExact<bool>()
164 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView MetaDataEntryView = GetMetaData().FindForColumnsOrGeneric(ColumnTypes, "bColumnInitialSortIsAscending");
165 Записывает в bColumnInitialSortIsAscending значение MetaDataEntryView.TryGetExact<bool>()
168 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView MetaDataEntryView = GetMetaData().FindGeneric("bUseDisplayNameTooltip");
169 Записывает в bUseDisplayNameTooltipPtr значение MetaDataEntryView.TryGetExact<bool>()
171 Объявляет — const bool bUseDisplayNameTooltip = bUseDisplayNameTooltipPtr ? *bUseDisplayNameTooltipPtr : true;
173 Объявляет — FText TooltipFText;
174 Если (bUseDisplayNameTooltip)
176   Записывает в TooltipFText значение DefaultHeaderText
178 Иначе
180   Объявляет — FString TooltipText = TEXT("Data Storage columns:");
181   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : ColumnTypes)
183     Если (ColumnType.IsValid())
185       Обновляет TooltipText операцией += с TEXT("\n    ")
186       Вызывает ColumnType->AppendName(TooltipText)
189   Записывает в TooltipFText значение FText::FromString(MoveTemp(TooltipText))
192 Записывает в InitialSortMode значение EColumnSortMode::Ascending
193 Если (bColumnInitialSortIsAscending)
195   Записывает в InitialSortMode значение *bColumnInitialSortIsAscending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
198 Объявляет — SHeaderRow::FColumn::FArguments Column = SHeaderRow::Column(ColumnName) .FillWidth(1) .HeaderComboVisibility(EHeaderComboVisibility::OnHover) .DefaultTooltip(TooltipFText) .DefaultLabel(DefaultHeaderText) .SortMode_Raw(this, &FTedsTableViewerColumn::GetSortMode) .SortPriority_Raw(this, &FTedsTableViewerColumn::GetSortPriority) .IsSorting_Raw(this, &FTedsTableViewerColumn::IsSorting) .OnSort_Raw(this, &FTedsTableViewerColumn::OnSortCallback) .InitialSortMode(InitialSortMode) .CanManuallySort(bAllowSorting ? *bAllowSorting : true) .HeaderContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .MinDesiredHeight(20.0f) .VAlign(VAlign_Center) [ Widget.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Raw(this, &FTedsTableViewerColumn::GetSortText) .Visibility_Raw(this, &FTedsTableViewerColumn::GetSortTextVisibility) ] ];
231 Если (const FHeaderWidgetSizeColumn* HeaderProperties = Storage->GetColumn<FHeaderWidgetSizeColumn>(UiRowHandle))
233   Объявляет — float Width = HeaderProperties->Width;
234   Выбор ветви — switch (HeaderProperties->ColumnSizeMode)
236     Ветка EColumnSizeMode::Fill
236       Вызывает Column.FillWidth(Width)
236       Выходит из ближайшего цикла или switch — break;
237     Ветка EColumnSizeMode::Fixed
237       Вызывает Column.FixedWidth(Width)
237       Выходит из ближайшего цикла или switch — break;
238     Ветка EColumnSizeMode::Manual
238       Вызывает Column.ManualWidth(Width)
238       Выходит из ближайшего цикла или switch — break;
239     Ветка EColumnSizeMode::FillSized
239       Вызывает Column.FillSized(Width)
239       Выходит из ближайшего цикла или switch — break;
242 Возвращает Column
```

<a id="sym-239854"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 245 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::Tick()
```

AST · строки 245–253

```
248 Если (!RowsToUpdate.IsEmpty())
250   Вызывает UpdateWidgets()
251   Вызывает RowsToUpdate.Empty()
```

<a id="sym-239855"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetIsRowVisibleDelegate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 255 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetIsRowVisibleDelegate(FIsRowVisible InIsRowVisibleDelegate)
```

AST · строки 255–258

```
257 Записывает в IsRowVisibleDelegate значение MoveTemp(InIsRowVisibleDelegate)
```

<a id="sym-239856"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::OnGetSearchStringCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 260 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::OnGetSearchStringCallback(const RowHandle & InRowHandle,TArray<FString> & OutSearchStrings)
```

AST · строки 260–275

```
262 Если (Storage)
264   Объявляет — FString OutString;
265   Перебор — for (const TSharedPtr<const FColumnSearcherInterface>& Searcher : ColumnSearchers )
267     Вызывает OutString.Reset(FName::StringBufferSize)
268     Вызывает Searcher->GetSearchableString(OutString, *Storage, InRowHandle)
269     Если (!OutString.IsEmpty())
271       Вызывает OutSearchStrings.Add(OutString)
```

<a id="sym-239857"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::HasSortInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 277 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::HasSortInfo() const
```

AST · строки 277–280

```
279 Возвращает !ColumnSorters.IsEmpty()
```

<a id="sym-239858"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetInitialSortMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 282 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetInitialSortMode(EColumnSortMode::Type InSortMode)
```

AST · строки 282–286

```
284 Записывает в InitialSortMode значение InSortMode
285 Вызывает ClearSort()
```

<a id="sym-239859"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetSortDelegates

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 288 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetSortDelegates(FSortHandler InSortDelegates)
```

AST · строки 288–291

```
290 Записывает в SortDelegates значение MoveTemp(InSortDelegates)
```

<a id="sym-239860"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ClearSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 293 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::ClearSort()
```

AST · строки 293–299

```
295 Записывает в SorterShortName значение FText::GetEmpty()
296 Записывает в ColumnSorterIndex значение 0
297 Записывает в bIsSorted значение false
298 Записывает в SortPriority значение EColumnSortPriority::None
```

<a id="sym-239861"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 301 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries()
```

AST · строки 301–359

```
303 Объявляет — using namespace UE::Editor::DataStorage::Queries;
305 Объявляет — const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes = GetMatchedColumns();
308 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : ColumnTypes)
310   Объявляет — const FName ColumnAddObserverName = *(FString::Printf(TEXT("Column Add Monitor for %s Table Viewer Column, %s TEDS Column"), *ColumnName.ToString(), *ColumnType->GetName()));
311   Объявляет — FObserver AddObserver(FObserver::EEvent::Add, ColumnType.Get());
312   Вызывает AddObserver.SetExecutionMode(EExecutionMode::GameThread)
316   Объявляет — QueryHandle AddQueryHandle = Storage->RegisterQuery( Select( ColumnAddObserverName, AddObserver, [this](IQueryContext& Context, RowHandle Row) { RowsToUpdate.Add(TPair<RowHandle, bool>(Row, true)); }) .Where() .All(ColumnType.Get()) .Compile());
328   Вызывает InternalObserverQueries.Add(AddQueryHandle)
330   Объявляет — const FName ColumnRemoveObserverName = *(FString::Printf(TEXT("Column Remove Monitor for %s Table Viewer Column, %s TEDS Column"), *ColumnName.ToString(), *ColumnType->GetName()));
331   Объявляет — FObserver RemoveObserver(FObserver::EEvent::Remove, ColumnType.Get());
332   Вызывает RemoveObserver.SetExecutionMode(EExecutionMode::GameThread)
336   Объявляет — QueryHandle RemoveQueryHandle = Storage->RegisterQuery( Select( ColumnRemoveObserverName, RemoveObserver, [this](IQueryContext& Context, RowHandle Row) { RowsToUpdate.Add(TPair<RowHandle, bool>(Row, false)); }) .Where() .All(ColumnType.Get()) .Compile());
348   Вызывает InternalObserverQueries.Add(RemoveQueryHandle)
352 Объявляет — TArray<const UScriptStruct*> SelectionColumns({ FTypedElementSlateWidgetReferenceColumn::StaticStruct(), FTypedElementRowReferenceColumn::StaticStruct() });
355 Записывает в WidgetQuery значение Storage->RegisterQuery( Select() .ReadOnly(SelectionColumns) .Compile())
```

<a id="sym-239862"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries::__anon09fb6e430102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 321 · function

```
UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries::__anon09fb6e430102(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this]
322 Вызывает RowsToUpdate.Add(TPair<RowHandle, bool>(Row, true))
```

<a id="sym-239863"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries::__anon09fb6e430202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 341 · function

```
UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries::__anon09fb6e430202(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this]
342 Вызывает RowsToUpdate.Add(TPair<RowHandle, bool>(Row, false))
```

<a id="sym-239864"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UnRegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 361 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::UnRegisterQueries()
```

AST · строки 361–370

```
363 Перебор — for(const QueryHandle Query : InternalObserverQueries)
365   Вызывает Storage->UnregisterQuery(Query)
368 Вызывает Storage->UnregisterQuery(WidgetQuery)
```

<a id="sym-239865"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 372 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::IsRowVisible(const RowHandle InRowHandle) const
```

AST · строки 372–382

```
374 Если (IsRowVisibleDelegate.IsBound())
376   Возвращает IsRowVisibleDelegate.Execute(InRowHandle)
381 Возвращает true
```

<a id="sym-239866"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 384 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets()
```

AST · строки 384–479

```
386 Если (!CellWidgetConstructor)
388   Завершает вызов без значения
392 Записывает в RowsToUpdate значение RowsToUpdate.FilterByPredicate([this](const TPair<RowHandle, bool>& Pair) -> bool { // We don't have a widget for this item visible, so there is nothing to update
			if(!IsRowVisible(Pair.Key))
			{
				return false;
			}
			
			// Check if the row now matches the query conditions for this widget
			bool bMatchesQueryConditions = true;

			// First we try to match against the conditions provided by the widget constructor if possible
			const Queries::FConditions* WidgetConstructorConditions = CellWidgetConstructor->GetQueryConditions(Storage);
			if(WidgetConstructorConditions && WidgetConstructorConditions->IsCompiled())
			{
				bMatchesQueryConditions = bMatchesQueryConditions && Storage->MatchesColumns(Pair.Key, *WidgetConstructorConditions);
			}
			// If the widget constructor didn't provide any conditions, try to match against the columns we were provided on init else { bMatchesQueryConditions = bMatchesQueryConditions && Storage->MatchesColumns(Pair.Key, MatchedColumnConditions); } // If we are adding a column that we are monitoring and it now matches, or if we are removing a column that we are monitoring and it now // stops matching, there is a potential need for widget update return (bMatchesQueryConditions && Pair.Value) || (!bMatchesQueryConditions && !Pair.Value); })
420 Объявляет — using namespace UE::Editor::DataStorage::Queries;
422 Объявляет — TArray<RowHandle> MatchedWidgetRows;
423 Объявляет — DirectQueryCallback RowCollector = CreateDirectQueryCallbackBinding([&MatchedWidgetRows](const IDirectQueryContext& Context, const RowHandle*) { MatchedWidgetRows.Append(Context.GetRowHandles()); });
429 Вызывает Storage->RunQuery(WidgetQuery, RowCollector)
433 Перебор — for(RowHandle Row : MatchedWidgetRows)
435   Объявляет — const FTypedElementSlateWidgetReferenceColumn* WidgetColumn = Storage->GetColumn<FTypedElementSlateWidgetReferenceColumn>(Row);
436   Объявляет — const FTypedElementRowReferenceColumn* RowReferenceColumn = Storage->GetColumn<FTypedElementRowReferenceColumn>(Row);
438   Если (!ensureMsgf(WidgetColumn && RowReferenceColumn, TEXT("Expected to have the widget reference and row reference columns since we queried for them")))
441     Переходит к следующей итерации — continue;
445   Объявляет — bool* bColumnAddedPtr = RowsToUpdate.Find(RowReferenceColumn->Row);
447   Если (!bColumnAddedPtr)
449     Переходит к следующей итерации — continue;
453   Объявляет — const TSharedPtr<ITedsWidget> TedsWidget = WidgetColumn->TedsWidget.Pin();
454   Если (!TedsWidget)
456     Переходит к следующей итерации — continue;
460   Если (WidgetColumn->WidgetConstructor != CellWidgetConstructor)
462     Переходит к следующей итерации — continue;
466   Если (*bColumnAddedPtr)
468     Если (const TSharedPtr<SWidget> RowWidget = StorageUi->ConstructInternalWidget(Row, *CellWidgetConstructor, GetMetaData()))
470       Вызывает TedsWidget->SetContent(RowWidget.ToSharedRef())
474   Иначе
476     Вызывает TedsWidget->SetContent(SNullWidget::NullWidget)
```

<a id="sym-239867"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets::__anon09fb6e430302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 393 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets::__anon09fb6e430302(const TPair<RowHandle, bool>& Pair)
```

Лямбда AST · строки 393–418

```
392 Захват лямбды — [this]
395 Если (!IsRowVisible(Pair.Key))
397   Возвращает false
401 Объявляет — bool bMatchesQueryConditions = true;
404 Объявляет — const Queries::FConditions* WidgetConstructorConditions = CellWidgetConstructor->GetQueryConditions(Storage);
405 Если (WidgetConstructorConditions && WidgetConstructorConditions->IsCompiled())
407   Записывает в bMatchesQueryConditions значение bMatchesQueryConditions && Storage->MatchesColumns(Pair.Key, *WidgetConstructorConditions)
410 Иначе
412   Записывает в bMatchesQueryConditions значение bMatchesQueryConditions && Storage->MatchesColumns(Pair.Key, MatchedColumnConditions)
417 Возвращает (bMatchesQueryConditions && Pair.Value) || (!bMatchesQueryConditions && !Pair.Value)
```

<a id="sym-239868"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets::__anon09fb6e430402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 424 · function

```
UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets::__anon09fb6e430402(const IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&MatchedWidgetRows]
425 Вызывает MatchedWidgetRows.Append(Context.GetRowHandles())
```

<a id="sym-239869"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 481 · function

```
FComboMetaDataView<FGenericMetaDataView,FColumnsMetaDataView> UE::Editor::DataStorage::FTedsTableViewerColumn::GetMetaData() const
```

AST · строки 481–484

```
483 Возвращает FComboMetaDataView(FGenericMetaDataView(WidgetMetaData)).Next(FColumnsMetaDataView(ColumnMetaData))
```

<a id="sym-239870"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetColumnName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 486 · function

```
FName UE::Editor::DataStorage::FTedsTableViewerColumn::GetColumnName() const
```

AST · строки 486–489

```
488 Возвращает ColumnName
```

<a id="sym-239871"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetMatchedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 491 · function

```
TConstArrayView<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::FTedsTableViewerColumn::GetMatchedColumns() const
```

AST · строки 491–494

```
493 Возвращает MatchedColumns
```

<a id="sym-239872"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 496 · function

```
ICoreProvider * UE::Editor::DataStorage::FTedsTableViewerColumn::GetStorage() const
```

AST · строки 496–499

```
498 Возвращает Storage
```

<a id="sym-239873"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 501 · function

```
EColumnSortMode::Type UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortMode() const
```

AST · строки 501–514

```
503 Если (!bIsSorted)
505   Возвращает EColumnSortMode::None
508 Объявляет — const bool bMatchesInitialDirection = (ColumnSorterIndex & 1) == 1;
509 Возвращает bMatchesInitialDirection ? InitialSortMode : (InitialSortMode == EColumnSortMode::Ascending ? EColumnSortMode::Descending : EColumnSortMode::Ascending)
```

<a id="sym-239874"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortPriority

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 516 · function

```
EColumnSortPriority::Type UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortPriority() const
```

AST · строки 516–519

```
518 Возвращает SortPriority
```

<a id="sym-239875"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 521 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::IsSorting() const
```

AST · строки 521–524

```
523 Возвращает (bIsSorted && SortDelegates.IsSortingHandler.IsBound()) ? SortDelegates.IsSortingHandler.Execute() : false
```

<a id="sym-239876"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortTextVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 526 · function

```
EVisibility UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortTextVisibility() const
```

AST · строки 526–529

```
528 Возвращает (bIsSorted && !SorterShortName.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-239877"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 531 · function

```
FText UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortText() const
```

AST · строки 531–534

```
533 Возвращает SorterShortName
```

<a id="sym-239878"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::OnSortCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerColumn.cpp, строка 536 · function

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::OnSortCallback(EColumnSortPriority::Type InSortPriority,const FName & InColumnId,EColumnSortMode::Type InSortDirection)
```

AST · строки 536–572

```
539 Если (!ColumnSorters.IsEmpty() && InColumnId == ColumnName)
541   Записывает в bIsSorted значение true
543   Записывает в SortPriority значение (InSortPriority == EColumnSortPriority::Secondary) ? EColumnSortPriority::Secondary : EColumnSortPriority::Primary
545   Объявляет — TSharedPtr<const FColumnSorterInterface> Sorter = ColumnSorters[ColumnSorterIndex >> 1];
547   Если (ColumnSorters.Num() > 1)
549     Объявляет — FText ShortName = Sorter->GetShortName();
550     Записывает в SorterShortName значение ShortName.IsEmpty() ? FText::GetEmpty() : FText::Format(NSLOCTEXT("TedsTableViewColumn", "SorterName", " - {0}"), ShortName)
556   Если (InSortDirection == EColumnSortMode::None)
558     Записывает в InSortDirection значение (InitialSortMode != EColumnSortMode::None) ? InitialSortMode : EColumnSortMode::Ascending
562   Объявляет — const EColumnSortMode::Type CurrentSortDirection = GetSortMode();
563   Если (CurrentSortDirection != InSortDirection)
566     Записывает в ColumnSorterIndex значение (ColumnSorterIndex + 1) % (ColumnSorters.Num() * 2)
567     Вызывает ensure(GetSortMode() == InSortDirection)
570   Вызывает SortDelegates.OnSortHandler.ExecuteIfBound(ColumnName, Sorter, InSortDirection, SortPriority)
```

<a id="sym-239879"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::FTedsTableViewerModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 21 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::FTedsTableViewerModel(const FArguments & Args)
```

AST · строки 21–45

```
22 Инициализирует — : RequestedTedsColumns(Args.RequestedColumns) , GenericMetaData(Args.GenericMetaData) , ColumnMetaData(Args.ColumnMetaData) , CellWidgetPurpose(Args.CellWidgetPurpose) , HeaderWidgetPurpose(Args.HeaderWidgetPurpose) , IsItemVisible(Args.IsItemVisibleDelegate) , PrimaryColumn(Args.PrimaryColumn) , bShowHiddenRows(Args.bShowHiddenRows)
31 Если (!GenericMetaData.IsValid())
33   Записывает в GenericMetaData значение MakeShared<FMetaData>()
36 Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
37 Записывает в StorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
39 Записывает в ExecutorInstanceName значение FName("TableViewerModel", InstanceCounter++)
40 Вызывает SetQueryStack(Args.RowQueryStack, false)
42 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FTedsTableViewerModel::Tick), 0)
44 Вызывает GenerateColumns()
```

<a id="sym-239880"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::~FTedsTableViewerModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 47 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::~FTedsTableViewerModel()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-239881"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 52 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::Refresh()
```

AST · строки 52–67

```
54 Вызывает Items.Empty()
56 Объявляет — FRowHandleArrayView Rows = RowQueryStack->GetRows();
58 Перебор — for(const RowHandle RowHandle : Rows)
60   Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = RowHandle };
61   Вызывает Items.Add(TedsRowHandle)
64 Записывает в CachedRowQueryStackRevision значение RowQueryStack->GetRevision()
66 Вызывает OnModelChanged.Broadcast()
```

<a id="sym-239882"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 69 · function

```
TSharedPtr<QueryStack::IRowNode> UE::Editor::DataStorage::FTedsTableViewerModel::GetRowNode() const
```

AST · строки 69–72

```
71 Возвращает RowQueryStack
```

<a id="sym-239883"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetPrimaryColumnName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 74 · function

```
FName UE::Editor::DataStorage::FTedsTableViewerModel::GetPrimaryColumnName() const
```

AST · строки 74–77

```
76 Возвращает PrimaryUIColumnName
```

<a id="sym-239884"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 79 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns()
```

AST · строки 79–92

```
81 Вызывает RequestedTedsColumns.RemoveAll([](const TWeakObjectPtr<const UScriptStruct>& Column) { if (ColumnUtils::IsDynamicTemplate(Column.Get())) { UE_LOGF(LogTableViewer, Log, "%ls Column is a dynamic template which cannot be displayed in the table viewer and has been removed!", *Column->GetName()); return true; } return false; })
```

<a id="sym-239885"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns::__anonf80f2bc60102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 82 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns::__anonf80f2bc60102(const TWeakObjectPtr<const UScriptStruct>& Column)
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — []
83 Если (ColumnUtils::IsDynamicTemplate(Column.Get()))
85   Вызывает UE_LOGF(LogTableViewer, Log, "%ls Column is a dynamic template which cannot be displayed in the table viewer and has been removed!", *Column->GetName())
87   Возвращает true
90 Возвращает false
```

<a id="sym-239886"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 94 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::Tick(float DeltaTime)
```

AST · строки 94–111

```
96 Вызывает QueryStackExecutor.Update()
99 Если (RowQueryStack->GetRevision() != CachedRowQueryStackRevision)
101   Вызывает Refresh()
105 Перебор — for(const TSharedRef<FTedsTableViewerColumn>&Column : ColumnsView)
107   Вызывает Column->Tick()
110 Возвращает true
```

<a id="sym-239887"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 113 · function

```
const TArray<TableViewerItemPtr> & UE::Editor::DataStorage::FTedsTableViewerModel::GetItems() const
```

Границы Ctags · строки 113–116

```
115 Возвращает Items
```

<a id="sym-239888"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 118 · function

```
uint64 UE::Editor::DataStorage::FTedsTableViewerModel::GetRowCount() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Items.Num()
```

<a id="sym-239889"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 123 · function

```
uint64 UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnCount() const
```

Возвращает результат ColumnsView.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает ColumnsView.Num()
```

<a id="sym-239890"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 128 · function

```
TSharedPtr<FTedsTableViewerColumn> UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn(const FName & ColumnName) const
```

AST · строки 128–142

```
130 Объявляет — const TSharedRef<FTedsTableViewerColumn>* Column = ColumnsView.FindByPredicate([ColumnName] (const TSharedRef<FTedsTableViewerColumn>& InColumn) { return InColumn->GetColumnName() == ColumnName; });
136 Если (Column)
138   Возвращает *Column
141 Возвращает nullptr
```

<a id="sym-239891"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn::__anonf80f2bc60202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 132 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn::__anonf80f2bc60202(const TSharedRef<FTedsTableViewerColumn>& InColumn)
```

Лямбда AST · строки 132–134

```
130 Захват лямбды — [ColumnName]
133 Возвращает InColumn->GetColumnName() == ColumnName
```

<a id="sym-239892"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 144 · function

```
int32 UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex(const FName & ColumnName) const
```

AST · строки 144–151

```
146 Возвращает ColumnsView.IndexOfByPredicate([ColumnName] (const TSharedRef<FTedsTableViewerColumn>& InColumn) { return InColumn->GetColumnName() == ColumnName; })
```

<a id="sym-239893"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex::__anonf80f2bc60302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 148 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex::__anonf80f2bc60302(const TSharedRef<FTedsTableViewerColumn>& InColumn)
```

Лямбда AST · строки 148–150

```
146 Захват лямбды — [ColumnName]
149 Возвращает InColumn->GetColumnName() == ColumnName
```

<a id="sym-239894"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::ForEachColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 153 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::ForEachColumn(const TFunctionRef<void (const TSharedRef<FTedsTableViewerColumn> &)> & Delegate) const
```

AST · строки 153–159

```
155 Перебор — for(const TSharedRef<FTedsTableViewerColumn>& Column : ColumnsView)
157   Вызывает Delegate(Column)
```

<a id="sym-239895"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetOnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 161 · function

```
FTedsTableViewerModel::FOnModelChanged & UE::Editor::DataStorage::FTedsTableViewerModel::GetOnModelChanged()
```

Границы Ctags · строки 161–164

```
163 Возвращает OnModelChanged
```

<a id="sym-239896"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 166 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack(const TSharedPtr<QueryStack::IRowNode> & InRowQueryStack,bool bUpdateExecutor)
```

AST · строки 166–198

```
168 Вызывает checkf(InRowQueryStack, TEXT("The TEDS Table Viewer requires a valid query stack to provide it with rows to process."))
170 Объявляет — using namespace UE::Editor::DataStorage::Queries;
172 Объявляет — TSharedPtr<QueryStack::IRowNode> QueryStack = InRowQueryStack;
174 Если (!bShowHiddenRows)
176   Записывает в QueryStack значение MakeShared<QueryStack::FRowFilterNode>(Storage, QueryStack, [](TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context) { return !Context.CurrentTableHasColumns<FHideRowFromUITag>(); })
184 Записывает в RowSecondarySortingNode значение MakeShared<QueryStack::FRowSortNode>(*Storage, QueryStack, RowSecondarySortingNode ? RowSecondarySortingNode->GetColumnSorter() : nullptr)
185 Записывает в RowSecondaryInversionNode значение MakeShared<QueryStack::FRowOrderInversionNode>(RowSecondarySortingNode, RowSecondaryInversionNode ? RowSecondaryInversionNode->IsEnabled() : false)
186 Записывает в RowPrimarySortingNode значение MakeShared<QueryStack::FRowSortNode>(*Storage, RowSecondaryInversionNode, RowPrimarySortingNode ? RowPrimarySortingNode->GetColumnSorter() : nullptr)
187 Записывает в RowPrimaryInversionNode значение MakeShared<QueryStack::FRowOrderInversionNode>(RowPrimarySortingNode, RowPrimaryInversionNode ? RowPrimaryInversionNode->IsEnabled() : false)
188 Записывает в RowQueryStack значение RowPrimaryInversionNode
190 Записывает в QueryStackExecutor значение QueryStack::FExplicitUpdateExecutor(ExecutorInstanceName, RowQueryStack)
192 Если (bUpdateExecutor)
194   Вызывает QueryStackExecutor.Update()
197 Вызывает Refresh()
```

<a id="sym-239897"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack::__anonf80f2bc60402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 178 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack::__anonf80f2bc60402(TConstQueryContext<SingleRowInfo, CurrentTableInfo> Context)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает !Context.CurrentTableHasColumns<FHideRowFromUITag>()
```

<a id="sym-239898"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 200 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

AST · строки 200–204

```
202 Записывает в RequestedTedsColumns значение InColumns
203 Вызывает GenerateColumns()
```

<a id="sym-239899"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 206 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

AST · строки 206–216

```
210 Вызывает ColumnsView.Insert(InColumn, 0)
211 Вызывает InColumn->SetSortDelegates(FTedsTableViewerColumn::FSortHandler { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateRaw(this, &FTedsTableViewerModel::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateRaw(this, &FTedsTableViewerModel::IsSorting) })
```

<a id="sym-239900"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 218 · function

```
ICoreProvider * UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageInterface() const
```

AST · строки 218–221

```
220 Возвращает Storage
```

<a id="sym-239901"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageUiProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 223 · function

```
IUiProvider * UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageUiProvider() const
```

AST · строки 223–226

```
225 Возвращает StorageUi
```

<a id="sym-239902"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 228 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns()
```

AST · строки 228–317

```
230 Вызывает ValidateRequestedColumns()
232 Объявляет — RowHandle CellWidgetPurposeRow = StorageUi->FindPurpose(CellWidgetPurpose);
233 Объявляет — RowHandle HeaderWidgetPurposeRow = StorageUi->FindPurpose(HeaderWidgetPurpose);
235 Операция — using MatchApproach = IUiProvider::EMatchApproach;
236 Объявляет — int32 IndexOffset = 0;
238 Вызывает ColumnsView.Empty()
241 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, TSharedRef<FTedsTableViewerColumn>> NewColumnMap;
244 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnsCopy = RequestedTedsColumns;
247 Объявляет — auto ColumnConstructor = [this, &IndexOffset, &NewColumnMap, HeaderWidgetPurposeRow]( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns) { IUiProvider::FWidgetConstructorPtr HeaderConstructor = TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, FColumnsMetaDataView(ColumnMetaData), MatchedColumns, HeaderWidgetPurposeRow); FName NameId = TableViewerUtils::FindLongestMatchingName(MatchedColumns, IndexOffset); TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(MatchedColumns); // Currently we are passing in metadata for all columns to individual columns, we might want to only pass in the metadata for the matched columns // for each one TSharedRef<FTedsTableViewerColumn> Column = MakeShared<FTedsTableViewerColumn>(NameId, CellConstructor, MoveTemp(MatchedColumnsCopy), HeaderConstructor, *GenericMetaData, ColumnMetaData); Column->SetIsRowVisibleDelegate(FTedsTableViewerColumn::FIsRowVisible::CreateRaw(this, &FTedsTableViewerModel::IsRowVisible)); Column->SetSortDelegates(FTedsTableViewerColumn::FSortHandler { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateRaw(this, &FTedsTableViewerModel::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateRaw(this, &FTedsTableViewerModel::IsSorting) }); for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : MatchedColumns) { NewColumnMap.Emplace(ColumnType, Column); } ++IndexOffset; return true; };
279 Вызывает StorageUi->CreateWidgetConstructors(CellWidgetPurposeRow, MatchApproach::LongestMatch, ColumnsCopy, FColumnsMetaDataView(ColumnMetaData), ColumnConstructor)
283 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : RequestedTedsColumns)
285   Если (const TSharedRef<FTedsTableViewerColumn>* FoundColumn = NewColumnMap.Find(ColumnType))
289     Если (!GetColumn((*FoundColumn)->GetColumnName()))
291       Вызывает ColumnsView.Add(*FoundColumn)
297 Если (const TSharedRef<FTedsTableViewerColumn>* FoundPrimaryColumn = NewColumnMap.Find(PrimaryColumn))
299   Записывает в PrimaryUIColumnName значение (*FoundPrimaryColumn)->GetColumnName()
303   Объявляет — const FMetaDataEntryView MetaDataEntryView = (*FoundPrimaryColumn)->GetMetaData().FindForColumnOrGeneric(PrimaryColumn, "bColumnInitialSortIsAscending");
304   Объявляет — const bool* bColumnInitialSortIsAscending = MetaDataEntryView.TryGetExact<bool>();
305   Объявляет — EColumnSortMode::Type SortMode = EColumnSortMode::Ascending;
306   Если (bColumnInitialSortIsAscending)
308     Записывает в SortMode значение *bColumnInitialSortIsAscending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
310   Вызывает (*FoundPrimaryColumn)->SetInitialSortMode(SortMode)
311   Вызывает (*FoundPrimaryColumn)->OnSortCallback(EColumnSortPriority::Primary, PrimaryUIColumnName, SortMode)
313 Иначе
315   Записывает в PrimaryUIColumnName значение NAME_None
```

<a id="sym-239903"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns::__anonf80f2bc60502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 249 · function

```
UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns::__anonf80f2bc60502( IUiProvider::FWidgetConstructorPtr CellConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns)
```

Лямбда AST · строки 249–276

```
247 Захват лямбды — [this, &IndexOffset, &NewColumnMap, HeaderWidgetPurposeRow]
250 Объявляет — IUiProvider::FWidgetConstructorPtr HeaderConstructor = TableViewerUtils::CreateHeaderWidgetConstructor(*StorageUi, FColumnsMetaDataView(ColumnMetaData), MatchedColumns, HeaderWidgetPurposeRow);
253 Объявляет — FName NameId = TableViewerUtils::FindLongestMatchingName(MatchedColumns, IndexOffset);
255 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(MatchedColumns);
259 Объявляет — TSharedRef<FTedsTableViewerColumn> Column = MakeShared<FTedsTableViewerColumn>(NameId, CellConstructor, MoveTemp(MatchedColumnsCopy), HeaderConstructor, *GenericMetaData, ColumnMetaData);
262 Вызывает Column->SetIsRowVisibleDelegate(FTedsTableViewerColumn::FIsRowVisible::CreateRaw(this, &FTedsTableViewerModel::IsRowVisible))
263 Вызывает Column->SetSortDelegates(FTedsTableViewerColumn::FSortHandler { .OnSortHandler = FTedsTableViewerColumn::FOnSort::CreateRaw(this, &FTedsTableViewerModel::OnSort), .IsSortingHandler = FTedsTableViewerColumn::FIsSorting::CreateRaw(this, &FTedsTableViewerModel::IsSorting) })
269 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : MatchedColumns)
271   Вызывает NewColumnMap.Emplace(ColumnType, Column)
274 Операция — ++IndexOffset
275 Возвращает true
```

<a id="sym-239904"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 319 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::IsRowVisible(RowHandle InRowHandle) const
```

AST · строки 319–336

```
321 Если (!IsItemVisible.IsBound())
323   Возвращает true
327 Перебор — for(const TableViewerItemPtr& Item : Items)
329   Если (Item == InRowHandle)
331     Возвращает IsItemVisible.Execute(Item)
335 Возвращает true
```

<a id="sym-239905"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::OnSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 338 · function

```
void UE::Editor::DataStorage::FTedsTableViewerModel::OnSort(FName ColumnName,TSharedPtr<const FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority)
```

AST · строки 338–382

```
341 Если (RowPrimarySortingNode && RowSecondarySortingNode && RowPrimaryInversionNode && RowSecondaryInversionNode)
343   Если (Priority == EColumnSortPriority::Secondary)
345     Если (RowSecondarySortingNode->GetColumnSorter() != ColumnSorter)
347       Вызывает RowSecondarySortingNode->SetColumnSorter(ColumnSorter)
349     Вызывает RowSecondaryInversionNode->Enable(Direction != EColumnSortMode::Type::Ascending)
350     Записывает в SecondarySortColumnName значение ColumnName
352   Иначе
354     Если (RowPrimarySortingNode->GetColumnSorter() != ColumnSorter)
356       Вызывает RowPrimarySortingNode->SetColumnSorter(ColumnSorter)
358     Вызывает RowPrimaryInversionNode->Enable(Direction != EColumnSortMode::Type::Ascending)
359     Записывает в PrimarySortColumnName значение ColumnName
362     Записывает в SecondarySortColumnName значение NAME_None
363     Вызывает RowSecondarySortingNode->SetColumnSorter(nullptr)
364     Вызывает RowSecondaryInversionNode->Enable(false)
367 Иначе
370   Записывает в PrimarySortColumnName значение NAME_None
371   Записывает в SecondarySortColumnName значение NAME_None
374 Перебор — for (const TSharedRef<FTedsTableViewerColumn>& Column : ColumnsView)
376   Объявляет — FName LocalColumnName = Column->GetColumnName();
377   Если (LocalColumnName != PrimarySortColumnName && LocalColumnName != SecondarySortColumnName)
379     Вызывает Column->ClearSort()
```

<a id="sym-239906"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModel.cpp, строка 384 · function

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::IsSorting() const
```

AST · строки 384–389

```
386 Возвращает (RowPrimarySortingNode && RowSecondarySortingNode) ? (RowPrimarySortingNode->IsSorting() || RowSecondarySortingNode->IsSorting()) : false
```

<a id="sym-239907"></a>

## FTedsTableViewerModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModule.cpp, строка 10 · function

```
void FTedsTableViewerModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-239908"></a>

## FTedsTableViewerModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModule.cpp, строка 14 · function

```
void FTedsTableViewerModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-239909"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FTedsTableViewerModule,TedsTableViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-239910"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 26 · function

```
FName UE::Editor::DataStorage::TableViewerUtils::GetWidgetTableName()
```

AST · строки 26–29

```
28 Возвращает TableViewerWidgetTableName
```

<a id="sym-239911"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetWidgetHierarchyName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 31 · function

```
FName UE::Editor::DataStorage::TableViewerUtils::GetWidgetHierarchyName()
```

AST · строки 31–34

```
33 Возвращает TableViewerWidgetHierarchyName
```

<a id="sym-239912"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetRowWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 36 · function

```
FName UE::Editor::DataStorage::TableViewerUtils::GetRowWidgetTableName()
```

AST · строки 36–39

```
38 Возвращает TableViewerRowWidgetTableName
```

<a id="sym-239913"></a>

## UE::Editor::DataStorage::TableViewerUtils::FindLongestMatchingName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 42 · function

```
FName UE::Editor::DataStorage::TableViewerUtils::FindLongestMatchingName(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,int32 DefaultNameIndex)
```

AST · строки 42–91

```
44 Выбор ветви — switch (ColumnTypes.Num())
46   Ветка 0
47     Возвращает FName(TEXT("Column"), DefaultNameIndex)
48   Ветка 1
49     Возвращает FName(ColumnTypes[0]->GetDisplayNameText().ToString())
50   Ветка default
52     Объявляет — FText LongestMatchText = ColumnTypes[0]->GetDisplayNameText();
53     Объявляет — FStringView LongestMatch = LongestMatchText.ToString();
54     Объявляет — const TWeakObjectPtr<const UScriptStruct>* ItEnd = ColumnTypes.end();
55     Объявляет — const TWeakObjectPtr<const UScriptStruct>* It = ColumnTypes.begin();
56     Операция — ++It
57     Цикл — for (; It != ItEnd; ++It)
59       Объявляет — FText NextMatchText = (*It)->GetDisplayNameText();
60       Объявляет — FStringView NextMatch = NextMatchText.ToString();
62       Объявляет — int32 MatchSize = 0;
63       Объявляет — auto ItLeft = LongestMatch.begin();
64       Объявляет — auto ItLeftEnd = LongestMatch.end();
65       Объявляет — auto ItRight = NextMatch.begin();
66       Объявляет — auto ItRightEnd = NextMatch.end();
67       Цикл с условием — while ( ItLeft != ItLeftEnd && ItRight != ItRightEnd && *ItLeft == *ItRight)
72         Операция — ++MatchSize
73         Операция — ++ItLeft
74         Операция — ++ItRight
78       Если (MatchSize > 2)
80         Вызывает LongestMatch.LeftInline(MatchSize)
82       Иначе
85         Возвращает FName(ColumnTypes[0]->GetDisplayNameText().ToString())
88     Возвращает FName(LongestMatch)
90 Операция — ;
```

<a id="sym-239914"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateVerifiedColumnTypeArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 93 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::TableViewerUtils::CreateVerifiedColumnTypeArray(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes)
```

AST · строки 93–109

```
95 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> VerifiedColumnTypes;
96 Вызывает VerifiedColumnTypes.Reserve(ColumnTypes.Num())
97 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : ColumnTypes)
99   Если (ColumnType.IsValid())
101     Вызывает VerifiedColumnTypes.Add(ColumnType.Get())
103   Иначе
105     Вызывает UE_LOGF(LogEditorDataStorage, Verbose, "Invalid column provided to the table viewer")
108 Возвращает VerifiedColumnTypes
```

<a id="sym-239915"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 111 · function

```
IUiProvider::FWidgetConstructorPtr UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor(IUiProvider & StorageUi,const FMetaDataView & InMetaData,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,RowHandle PurposeRow)
```

AST · строки 111–134

```
114 Операция — using MatchApproach = IUiProvider::EMatchApproach;
116 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> VerifiedColumnTypes = CreateVerifiedColumnTypeArray(ColumnTypes);
117 Объявляет — IUiProvider::FWidgetConstructorPtr Constructor = nullptr;
119 Вызывает StorageUi.CreateWidgetConstructors(PurposeRow, MatchApproach::ExactMatch, VerifiedColumnTypes, InMetaData, [&Constructor, VerifiedColumnTypes]( IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumnTypes) { if (VerifiedColumnTypes.Num() == MatchedColumnTypes.Num()) { Constructor = MoveTemp(WidgetConstructor); } // Either this was the exact match so no need to search further or the longest possible chain didn't match so the next ones will // always be shorter in both cases just return. return false; })
133 Возвращает Constructor
```

<a id="sym-239916"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor::__anoncaf1d3e60102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 123 · function

```
UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor::__anoncaf1d3e60102( IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumnTypes)
```

Лямбда AST · строки 123–131

```
120 Захват лямбды — [&Constructor, VerifiedColumnTypes]
124 Если (VerifiedColumnTypes.Num() == MatchedColumnTypes.Num())
126   Записывает в Constructor значение MoveTemp(WidgetConstructor)
130 Возвращает false
```

<a id="sym-239917"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetIconForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 136 · function

```
const FSlateBrush * UE::Editor::DataStorage::TableViewerUtils::GetIconForRow(ICoreProvider * DataStorage,RowHandle Row)
```

AST · строки 136–189

```
138 Объявляет — static TMap<FName, const FSlateBrush*> CachedIconMap;
140 Объявляет — auto FindCachedIcon = [](const FName& IconName) -> const FSlateBrush* { if (const FSlateBrush** CachedBrush = CachedIconMap.Find(IconName)) { if (*CachedBrush) { return *CachedBrush; } } return nullptr; };
153 Если (const FTypedElementIconOverrideColumn* IconOverrideColumn = DataStorage->GetColumn<FTypedElementIconOverrideColumn>(Row))
155   Объявляет — const FName IconName = IconOverrideColumn->IconName;
157   Если (const FSlateBrush* CachedBrush = FindCachedIcon(IconName))
159     Возвращает CachedBrush
161   Иначе
161     Если (const FSlateBrush* CustomBrush = FSlateIconFinder::FindIcon(IconName).GetOptionalIcon())
163       Вызывает CachedIconMap.Add(IconName, CustomBrush)
164       Возвращает CustomBrush
168 Иначе
168   Если (const FTypedElementClassTypeInfoColumn* TypeInfoColumn = DataStorage->GetColumn<FTypedElementClassTypeInfoColumn>(Row))
170     Если (const UClass* Type = TypeInfoColumn->TypeInfo.Get())
172       Объявляет — const FName IconName = Type->GetFName();
174       Если (const FSlateBrush* CachedBrush = FindCachedIcon(IconName))
176         Возвращает CachedBrush
178       Иначе
178         Если (const FSlateBrush* TypeBrush = FSlateIconFinder::FindIconBrushForClass(Type))
180           Вызывает CachedIconMap.Add(IconName, TypeBrush)
181           Возвращает TypeBrush
187 Возвращает FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetOptionalIcon()
```

<a id="sym-239918"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetIconForRow::__anoncaf1d3e60202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 141 · function

```
const FSlateBrush * UE::Editor::DataStorage::TableViewerUtils::GetIconForRow::__anoncaf1d3e60202(const FName& IconName)
```

Лямбда AST · строки 141–150

```
140 Захват лямбды — []
142 Если (const FSlateBrush** CachedBrush = CachedIconMap.Find(IconName))
144   Если (*CachedBrush)
146     Возвращает *CachedBrush
149 Возвращает nullptr
```

<a id="sym-239919"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 191 · function

```
void UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey(const FName & InHierarchyIdentifier,const TableViewerItemPtr InItem,FMapKey & OutMapKey)
```

Передаёт управление CreateRowMappingKey с аргументами InHierarchyIdentifier, InItem.RowHandle, OutMapKey. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает CreateRowMappingKey(InHierarchyIdentifier, InItem.RowHandle, OutMapKey)
```

<a id="sym-239920"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 196 · function

```
void UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey(const FName & InHierarchyIdentifier,const RowHandle InItem,FMapKey & OutMapKey)
```

AST · строки 196–199

```
198 Записывает в OutMapKey значение FMapKey(FString::Printf(TEXT("%s.%llu"), *InHierarchyIdentifier.ToString(), InItem))
```

<a id="sym-239921"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetTableViewerRowUiRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 201 · function

```
RowHandle UE::Editor::DataStorage::TableViewerUtils::GetTableViewerRowUiRow(const ICoreProvider * DataStorage,const RowHandle ChildWidgetRow)
```

AST · строки 201–214

```
203 Объявляет — const FHierarchyHandle WidgetHierarchy = DataStorage->FindHierarchyByName(GetWidgetHierarchyName());
204 Объявляет — RowHandle ParentRow = ChildWidgetRow;
205 Цикл с условием — while (ParentRow != InvalidRowHandle)
207   Записывает в ParentRow значение DataStorage->GetParentRow(WidgetHierarchy, ParentRow)
208   Если (DataStorage->HasColumns<FTableViewerRowTag>(ParentRow))
210     Выходит из ближайшего цикла или switch — break;
213 Возвращает ParentRow
```

<a id="sym-239922"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetTableViewerUiRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 216 · function

```
RowHandle UE::Editor::DataStorage::TableViewerUtils::GetTableViewerUiRow(const ICoreProvider * DataStorage,const RowHandle ChildWidgetRow)
```

AST · строки 216–229

```
218 Объявляет — const FHierarchyHandle WidgetHierarchy = DataStorage->FindHierarchyByName(GetWidgetHierarchyName());
219 Объявляет — RowHandle ParentRow = ChildWidgetRow;
220 Цикл с условием — while (ParentRow != InvalidRowHandle)
222   Записывает в ParentRow значение DataStorage->GetParentRow(WidgetHierarchy, ParentRow)
223   Если (DataStorage->HasColumns<FTableViewerTag>(ParentRow))
225     Выходит из ближайшего цикла или switch — break;
228 Возвращает ParentRow
```

<a id="sym-239923"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 232 · function

```
void UE::Editor::DataStorage::TableViewerUtils::GetAllTableViewerUIRows(const ICoreProvider * DataStorage,const RowHandle TableViewerRowHandle,TArray<RowHandle> & OutRows)
```

AST · строки 232–245

```
234 Если (DataStorage)
236   Вызывает DataStorage->WalkDepthFirst(DataStorage->FindHierarchyByName(GetWidgetHierarchyName()), TableViewerRowHandle, [&OutRows](const ICoreProvider& Context, RowHandle, const RowHandle Target) { if (Context.HasColumns<FTedsTableViewerRowTag>(Target)) { OutRows.Add(Target); } })
```

<a id="sym-239924"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetAllTableViewerUIRows::__anoncaf1d3e60302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 238 · function

```
UE::Editor::DataStorage::TableViewerUtils::GetAllTableViewerUIRows::__anoncaf1d3e60302(const ICoreProvider& Context, RowHandle, const RowHandle Target)
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [&OutRows]
239 Если (Context.HasColumns<FTedsTableViewerRowTag>(Target))
241   Вызывает OutRows.Add(Target)
```

<a id="sym-239925"></a>

## UE::Editor::DataStorage::TableViewerUtils::RemoveAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 247 · function

```
void UE::Editor::DataStorage::TableViewerUtils::RemoveAllTableViewerUIRows(ICoreProvider * DataStorage,const RowHandle TableViewerRowHandle)
```

AST · строки 247–256

```
250 Если (DataStorage)
252   Объявляет — TArray<RowHandle> ChildUIRows;
253   Вызывает GetAllTableViewerUIRows(DataStorage, TableViewerRowHandle, ChildUIRows)
254   Вызывает DataStorage->BatchRemoveRows(ChildUIRows)
```

<a id="sym-239926"></a>

## UE::Editor::DataStorage::TableViewerUtils::DeactivateAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 258 · function

```
void UE::Editor::DataStorage::TableViewerUtils::DeactivateAllTableViewerUIRows(ICoreProvider * DataStorage,const RowHandle TableViewerRowHandle)
```

AST · строки 258–267

```
261 Если (DataStorage)
263   Объявляет — TArray<RowHandle> ChildUIRows;
264   Вызывает GetAllTableViewerUIRows(DataStorage, TableViewerRowHandle, ChildUIRows)
265   Вызывает DataStorage->BatchAddRemoveColumns(ChildUIRows, { FTedsTableViewerInactiveRowTag::StaticStruct() }, {})
```

<a id="sym-239927"></a>

## UE::Editor::DataStorage::TableViewerUtils::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 269 · function

```
void UE::Editor::DataStorage::TableViewerUtils::InitializeAllTableViewerUIRows(ICoreProvider * DataStorage,const TArray<TableViewerItemPtr> & Items,const FGetTableViewerRowMapping & GetTableViewerRowMapping,const FName & TableViewerIdentifier,const RowHandle TableViewerRowHandle,const bool bAddHierarchyTags)
```

AST · строки 269–312

```
274 Если (DataStorage)
276   Объявляет — const TableHandle RowWidgetTableHandle = DataStorage->FindTable(GetRowWidgetTableName());
277   Объявляет — const FHierarchyHandle WidgetHierarchyHandle = DataStorage->FindHierarchyByName(GetWidgetHierarchyName());
279   Если (RowWidgetTableHandle != InvalidTableHandle && DataStorage->IsValidHierarchyHandle(WidgetHierarchyHandle))
281     Перебор — for (const TableViewerItemPtr& Item : Items)
283       Объявляет — FMapKey MappingKey;
284       Если (GetTableViewerRowMapping.IsBound())
286         Вызывает GetTableViewerRowMapping.Execute(TableViewerIdentifier, Item, MappingKey)
288       Если (!MappingKey.IsSet())
290         Вызывает CreateRowMappingKey(TableViewerIdentifier, Item, MappingKey)
294       Если (const RowHandle ExistingRow = DataStorage->LookupMappedRow(TableViewerUIRowMappingDomain, MappingKey); DataStorage->IsRowAvailable(ExistingRow))
296         Вызывает DataStorage->RemoveColumns<FTedsTableViewerInactiveRowTag>(ExistingRow)
298       Иначе
300         Объявляет — const RowHandle AddedRow = DataStorage->AddRow(RowWidgetTableHandle);
302         Вызывает DataStorage->SetParentRow(WidgetHierarchyHandle, AddedRow, TableViewerRowHandle)
303         Вызывает DataStorage->MapRow(TableViewerUIRowMappingDomain, MappingKey, AddedRow)
304         Если (bAddHierarchyTags)
306           Вызывает DataStorage->AddColumns<FExpandedInUITag>(AddedRow)
```

<a id="sym-239928"></a>

## UTedsTableViewerFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 315 · function

```
void UTedsTableViewerFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 315–357

```
317 Объявляет — using namespace UE::Editor::DataStorage;
318 Объявляет — using namespace UE::Editor::DataStorage::Queries;
320 Операция — struct FRemoveAllInactiveTableViewerRowWidgetRows { void operator()() { if (Storage) { Storage->RemoveAllRowsWith<FTableViewerRowTag, FTedsTableViewerInactiveRowTag>(); } } ICoreProvider* Storage = nullptr; }
332 Объявляет — const QueryHandle TableViewerRowWidgetCount = DataStorage.RegisterQuery( Count() .Where() .All<FTableViewerRowTag>() .Compile() );
339 Вызывает DataStorage.RegisterQuery( Select( TEXT("Check if the max TableViewer Rows has been reached and command to purge all inactive rows"), FObserver::OnAdd<FTableViewerTag>(), [](IQueryContext& Context, RowHandle Row) { const FQueryResult QueryResult = Context.RunSubquery(0); if (QueryResult.Count > TableViewerUtils::MaxTableViewerRowWidgetRows) { Context.PushCommand(FRemoveAllInactiveTableViewerRowWidgetRows { .Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName) }); } }) .DependsOn() .SubQuery(TableViewerRowWidgetCount) .Compile())
```

<a id="sym-239929"></a>

## UTedsTableViewerFactory::RegisterQueries::FRemoveAllInactiveTableViewerRowWidgetRows::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 322 · function

```
void UTedsTableViewerFactory::RegisterQueries::FRemoveAllInactiveTableViewerRowWidgetRows::operator ()()
```

AST · строки 322–328

```
324 Если (Storage)
326   Вызывает Storage->RemoveAllRowsWith<FTableViewerRowTag, FTedsTableViewerInactiveRowTag>()
```

<a id="sym-239930"></a>

## UTedsTableViewerFactory::RegisterQueries::__anoncaf1d3e60402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 344 · function

```
UTedsTableViewerFactory::RegisterQueries::__anoncaf1d3e60402(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 344–353

```
343 Захват лямбды — []
345 Объявляет — const FQueryResult QueryResult = Context.RunSubquery(0);
346 Если (QueryResult.Count > TableViewerUtils::MaxTableViewerRowWidgetRows)
348   Вызывает Context.PushCommand(FRemoveAllInactiveTableViewerRowWidgetRows { .Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName) })
```

<a id="sym-239931"></a>

## UTedsTableViewerFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 359 · function

```
void UTedsTableViewerFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 359–370

```
361 Объявляет — using namespace UE::Editor::DataStorage;
362 Объявляет — const TableHandle BaseWidgetTable = DataStorage.FindTable(FName(TEXT("Editor_WidgetTable")));
363 Если (BaseWidgetTable != InvalidTableHandle)
365   Вызывает DataStorage.RegisterTable<FTypedElementRowReferenceColumn>(TableViewerUtils::TableViewerWidgetTableName, FTableRegistrationOptions{ .SourceTable = BaseWidgetTable })
369 Вызывает DataStorage.RegisterTable< FTableViewerRowTag>(TableViewerUtils::TableViewerRowWidgetTableName)
```

<a id="sym-239932"></a>

## UTedsTableViewerFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/TedsTableViewerUtils.cpp, строка 372 · function

```
void UTedsTableViewerFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 372–382

```
374 Объявляет — using namespace UE::Editor::DataStorage;
376 Объявляет — const FHierarchyRegistrationParams Params { .Name = TableViewerUtils::GetWidgetHierarchyName() };
381 Вызывает DataStorage.RegisterHierarchy(Params)
```

<a id="sym-239933"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::FTedsCompositeHierarchyViewerOption

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 18 · function

```
UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::FTedsCompositeHierarchyViewerOption(const FText & InSettingTitle,const FText & InSettingTitleToolTip,EOptionCategories InOptionCategory,bool bInActive)
```

AST · строки 18–24

```
19 Инициализирует — : OptionTitle(InSettingTitle) , OptionToolTip(InSettingTitleToolTip) , OptionCategory(InOptionCategory) , bActive(bInActive)
23 Пустое тело функции.
```

<a id="sym-239934"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::IsActive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 26 · function

```
bool UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::IsActive() const
```

AST · строки 26–29

```
28 Возвращает bActive
```

<a id="sym-239935"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::ToggleIsActive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 31 · function

```
void UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::ToggleIsActive()
```

AST · строки 31–35

```
33 Записывает в bActive значение !bActive
34 Вызывает OnToggleEvent.Broadcast(bActive)
```

<a id="sym-239936"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::AddMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 37 · function

```
void UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::AddMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 37–53

```
39 Объявляет — TSharedRef<FTedsCompositeHierarchyViewerOption> SharedThis = AsShared();
41 Вызывает InMenuBuilder.AddMenuEntry( OptionTitle, OptionToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SharedThis, &FTedsCompositeHierarchyViewerOption::ToggleIsActive), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedThis, &FTedsCompositeHierarchyViewerOption::IsActive) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-239937"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::GetCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 55 · function

```
FTedsCompositeHierarchyViewerOption::EOptionCategories UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::GetCategory() const
```

AST · строки 55–58

```
57 Возвращает OptionCategory
```

<a id="sym-239938"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 60 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct(const FArguments & InArgs,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyInterface)
```

AST · строки 60–222

```
62 Записывает в Options значение InArgs._Options
64 Объявляет — TSharedPtr<SVerticalBox> ContentWidget = SNew(SVerticalBox);
66 Объявляет — const bool bFilteringEnabled = InArgs._EnableFiltering;
67 Объявляет — const bool bSearchingEnabled = InArgs._EnableSearching;
68 Объявляет — const bool bSettingsEnabled = InArgs._EnableSettings;
70 Записывает в bShowFilteredOutParentHierarchy значение InArgs._ShowFilteredParentHierarchy
72 Объявляет — SHierarchyViewer::FArguments HierarchyViewerArgs = InArgs._HierarchyViewerArgs;
74 Записывает в QueryNode значение HierarchyViewerArgs._AllNodeProvider
75 Записывает в CompositeQueryNode значение QueryNode
77 Если (bFilteringEnabled || bSearchingEnabled)
80   Объявляет — TSharedPtr<SHorizontalBox> FilterSearchBar = SNew(SHorizontalBox);
82   Если (bSearchingEnabled)
84     Записывает в SearchBox значение SNew(STedsSearchBox) .InSearchableRowNode(CompositeQueryNode) .OutSearchNode(&SearchNode)
88     Если (SearchNode.IsValid())
91       Записывает в CompositeQueryNode значение SearchNode
92       Если (!bFilteringEnabled)
94         Вызывает AddFilteredParentRowsToQueryStack(&CompositeQueryNode, InHierarchyInterface)
98   Если (bFilteringEnabled)
100     Записывает в FilterBar значение SNew(STedsFilterBar) .InFilterableRowNode(CompositeQueryNode) .OutFilteredNode(&FilterNode) .CommonSectionFilters(InArgs._CommonSectionFilters) .Filters(InArgs._Filters) .UseSectionsForCategories(InArgs._UseSectionsForCategories) .OnPostFiltersChanged_Lambda([this]() { if (HierarchyViewer.IsValid() && FilterNode.IsValid()) { // Forward the updated FilterNode to the Model QueryStack since it holds a static copy to the old filter node // Only called when the filters have changed, meaning the query stack has to be recomputed CompositeQueryNode = FilterNode; AddFilteredParentRowsToQueryStack(&CompositeQueryNode, HierarchyViewer->HierarchyInterface); HierarchyViewer->SetQueryStack(CompositeQueryNode); } })
118     Если (FilterNode.IsValid())
123       Записывает в CompositeQueryNode значение FilterNode
124       Если (!bSearchingEnabled)
126         Вызывает AddFilteredParentRowsToQueryStack(&CompositeQueryNode, InHierarchyInterface)
132   Если (FilterBar)
134     Операция — FilterSearchBar->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f) [ FilterBar->MakeAddFilterButton(FilterBar.ToSharedRef()) ]
143   Если (SearchBox)
145     Операция — FilterSearchBar->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f) [ SearchBox.ToSharedRef() ]
156   Операция — ContentWidget->AddSlot() .AutoHeight() [ FilterSearchBar.ToSharedRef() ]
163   Если (bFilteringEnabled)
165     Операция — ContentWidget->AddSlot() .AutoHeight() .Padding(2.0f) [ FilterBar.ToSharedRef() ]
173   Если (bSettingsEnabled)
176     Операция — FilterSearchBar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(SettingsComboButton, SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") // Use the toolbar item style for this button .OnGetMenuContent(this, &STedsCompositeHierarchyViewer::GetSettingsButtonContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ]
194 Вызывает HierarchyViewerArgs.AllNodeProvider(CompositeQueryNode)
195 Вызывает SAssignNew(HierarchyViewer, SHierarchyViewer, MoveTemp(InHierarchyInterface)) .AllNodeProvider(HierarchyViewerArgs._AllNodeProvider) .TableViewerIdentifier(HierarchyViewerArgs._TableViewerIdentifier) .Columns(HierarchyViewerArgs._Columns) .EmptyRowsMessage(HierarchyViewerArgs._EmptyRowsMessage) .CellWidgetPurpose(HierarchyViewerArgs._CellWidgetPurpose) .HeaderWidgetPurpose(HierarchyViewerArgs._HeaderWidgetPurpose) .GenericMetaData(HierarchyViewerArgs._GenericMetaData) .ColumnMetaData(HierarchyViewerArgs._ColumnMetaData) .ListSelectionMode(HierarchyViewerArgs._ListSelectionMode) .OnSelectionChanged(HierarchyViewerArgs._OnSelectionChanged) .PersistUIRowsOnClose(HierarchyViewerArgs._PersistUIRowsOnClose) .GetCustomTableViewerRowMapping(HierarchyViewerArgs._GetCustomTableViewerRowMapping) .ExpandNewRows(HierarchyViewerArgs._ExpandNewRows) .PrimaryColumn(HierarchyViewerArgs._PrimaryColumn) .AllowInvisibleItemSelection(HierarchyViewerArgs._AllowInvisibleItemSelection) .ShowWires(HierarchyViewerArgs._ShowWires)
213 Операция — ContentWidget->AddSlot() [ HierarchyViewer->AsWidget() ]
218 Операция — ChildSlot [ ContentWidget.ToSharedRef() ]
```

<a id="sym-239939"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct::__anond8bc289a0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 107 · function

```
UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct::__anond8bc289a0102()
```

Лямбда AST · строки 107–116

```
106 Захват лямбды — [this]
108 Если (HierarchyViewer.IsValid() && FilterNode.IsValid())
112   Записывает в CompositeQueryNode значение FilterNode
113   Вызывает AddFilteredParentRowsToQueryStack(&CompositeQueryNode, HierarchyViewer->HierarchyInterface)
114   Вызывает HierarchyViewer->SetQueryStack(CompositeQueryNode)
```

<a id="sym-239940"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 224 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

AST · строки 224–230

```
228 Вызывает ensureMsgf(false, TEXT("SetQueryStack is not supported in the Composite Viewer yet."))
229 Вызывает HierarchyViewer->SetQueryStack(InRowQueryStack)
```

<a id="sym-239941"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 232 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

Передаёт управление HierarchyViewer->SetColumns с аргументами InColumns. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает HierarchyViewer->SetColumns(InColumns)
```

<a id="sym-239942"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 237 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

Передаёт управление HierarchyViewer->SetTableViewerIdentifier с аргументами NewIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает HierarchyViewer->SetTableViewerIdentifier(NewIdentifier)
```

<a id="sym-239943"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 242 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

Передаёт управление HierarchyViewer->AddCustomRowWidget с аргументами InColumn. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает HierarchyViewer->AddCustomRowWidget(InColumn)
```

<a id="sym-239944"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 247 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

Передаёт управление HierarchyViewer->ForEachSelectedRow с аргументами InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает HierarchyViewer->ForEachSelectedRow(InCallback)
```

<a id="sym-239945"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 252 · function

```
RowHandle UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetWidgetRowHandle() const
```

Возвращает результат HierarchyViewer->GetWidgetRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает HierarchyViewer->GetWidgetRowHandle()
```

<a id="sym-239946"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 257 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

Передаёт управление HierarchyViewer->SetSelection с аргументами Row, bSelected, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает HierarchyViewer->SetSelection(Row, bSelected, SelectInfo)
```

<a id="sym-239947"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 262 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ScrollIntoView(RowHandle Row) const
```

Передаёт управление HierarchyViewer->ScrollIntoView с аргументами Row. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает HierarchyViewer->ScrollIntoView(Row)
```

<a id="sym-239948"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 267 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ClearSelection() const
```

Передаёт управление HierarchyViewer->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает HierarchyViewer->ClearSelection()
```

<a id="sym-239949"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 272 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AsWidget()
```

Возвращает результат HierarchyViewer->AsWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает HierarchyViewer->AsWidget()
```

<a id="sym-239950"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 277 · function

```
bool UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelected(RowHandle InRow) const
```

Возвращает результат HierarchyViewer->IsSelected с аргументами InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает HierarchyViewer->IsSelected(InRow)
```

<a id="sym-239951"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 282 · function

```
bool UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelectedExclusively(RowHandle InRow) const
```

Возвращает результат HierarchyViewer->IsSelectedExclusively с аргументами InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает HierarchyViewer->IsSelectedExclusively(InRow)
```

<a id="sym-239952"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 287 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilter(const TSharedPtr<FTedsFilter> InFilter) const
```

AST · строки 287–293

```
289 Если (FilterBar)
291   Вызывает FilterBar->AddFilter(InFilter)
```

<a id="sym-239953"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 295 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilter) const
```

AST · строки 295–301

```
297 Если (FilterBar)
299   Вызывает FilterBar->AddFilters(InFilter)
```

<a id="sym-239954"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 303 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteFilter(const FName & InFilterName) const
```

AST · строки 303–309

```
305 Если (FilterBar)
307   Вызывает FilterBar->DeleteFilter(InFilterName)
```

<a id="sym-239955"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteAllFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 311 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteAllFilters() const
```

AST · строки 311–317

```
313 Если (FilterBar)
315   Вызывает FilterBar->DeleteAllFilters()
```

<a id="sym-239956"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetCommonFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 319 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetCommonFilters(const TArray<FName> & InFilters) const
```

AST · строки 319–325

```
321 Если (FilterBar)
323   Вызывает FilterBar->SetCommonFilters(InFilters)
```

<a id="sym-239957"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ReplaceFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 327 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ReplaceFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters,const bool bPersistFilterStates) const
```

AST · строки 327–333

```
329 Если (FilterBar)
331   Вызывает FilterBar->ReplaceFilters(InFilters, bPersistFilterStates)
```

<a id="sym-239958"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 335 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandAll() const
```

Передаёт управление HierarchyViewer->ExpandAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает HierarchyViewer->ExpandAll()
```

<a id="sym-239959"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::CollapseAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 340 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::CollapseAll() const
```

Передаёт управление HierarchyViewer->CollapseAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает HierarchyViewer->CollapseAll()
```

<a id="sym-239960"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandWithParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 345 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandWithParents(RowHandle Row)
```

Передаёт управление HierarchyViewer->ExpandWithParents с аргументами Row. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает HierarchyViewer->ExpandWithParents(Row)
```

<a id="sym-239961"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 350 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

AST · строки 350–353

```
352 Вызывает HierarchyViewer->SetDropHandler(MoveTemp(InDropHandler))
```

<a id="sym-239962"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilteredParentRowsToQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 355 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilteredParentRowsToQueryStack(TSharedPtr<QueryStack::IRowNode> * QueryStack,const TSharedPtr<IHierarchyViewerDataInterface> & HierarchyInterface)
```

AST · строки 355–386

```
357 Если (bShowFilteredOutParentHierarchy)
359   Объявляет — ICoreProvider* Storage = nullptr;
360   Если (HierarchyViewer.IsValid())
362     Если (const TSharedPtr<FTedsTableViewerModel> Model = HierarchyViewer->Model)
364       Записывает в Storage значение Model->GetDataStorageInterface()
367   Иначе
369     Записывает в Storage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
372   Если (Storage)
374     Объявляет — TSharedPtr<QueryStack::IRowNode> HierarchyNode = MakeShared<QueryStack::FAddParentHierarchyRowNode>( Storage, HierarchyInterface, *QueryStack);
381     Записывает в *QueryStack значение MakeShared<QueryStack::FRowMergeNode>( MakeConstArrayView({HierarchyNode, QueryNode}), QueryStack::FRowMergeNode::EMergeApproach::Repeating)
```

<a id="sym-239963"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetSettingsButtonContent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 388 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetSettingsButtonContent()
```

AST · строки 388–447

```
390 Объявляет — TArray<TSharedPtr<FTedsCompositeHierarchyViewerOption>> HierarchyOptions;
391 Объявляет — TArray<TSharedPtr<FTedsCompositeHierarchyViewerOption>> ShowOptions;
392 Вызывает HierarchyOptions.Reserve(Options.Num())
393 Вызывает ShowOptions.Reserve(Options.Num())
395 Перебор — for (TSharedPtr<FTedsCompositeHierarchyViewerOption>& Option : Options)
397   Выбор ветви — switch (Option->GetCategory())
399     Ветка FTedsCompositeHierarchyViewerOption::EOptionCategories::Hierarchy
400       Вызывает HierarchyOptions.Add(Option)
401       Выходит из ближайшего цикла или switch — break;
402     Ветка FTedsCompositeHierarchyViewerOption::EOptionCategories::Show
403       Вызывает ShowOptions.Add(Option)
404       Выходит из ближайшего цикла или switch — break;
405     Ветка default
406       Выходит из ближайшего цикла или switch — break;
410 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
412 Вызывает MenuBuilder.BeginSection("Hierarchy", LOCTEXT("HierarchyHeading", "Hierarchy"))
415 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExpandAll", "Expand All"), LOCTEXT("ExpandAllTooltip", "Expand all items in the Hierarchy."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STedsCompositeHierarchyViewer::ExpandAll) ) )
421 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseAll", "Collapse All"), LOCTEXT("CollapseAllTooltip", "Collapse all items in the Hierarchy."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STedsCompositeHierarchyViewer::CollapseAll) ) )
429 Перебор — for (const TSharedPtr<FTedsCompositeHierarchyViewerOption>& HierarchyOption : HierarchyOptions)
431   Вызывает HierarchyOption->AddMenu(MenuBuilder)
434 Вызывает MenuBuilder.EndSection()
437 Вызывает MenuBuilder.BeginSection("Show", LOCTEXT("ShowHeading", "Show"))
439 Перебор — for (const TSharedPtr<FTedsCompositeHierarchyViewerOption>& ShowOption : ShowOptions)
441   Вызывает ShowOption->AddMenu(MenuBuilder)
444 Вызывает MenuBuilder.EndSection()
446 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-239964"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleShowFilteredParentHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 449 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleShowFilteredParentHierarchy()
```

AST · строки 449–467

```
451 Записывает в bShowFilteredOutParentHierarchy значение !bShowFilteredOutParentHierarchy
453 Если (FilterNode.IsValid())
455   Записывает в CompositeQueryNode значение FilterNode
457 Иначе
457   Если (SearchNode.IsValid())
459     Записывает в CompositeQueryNode значение SearchNode
461   Иначе
463     Завершает вызов без значения
465 Вызывает AddFilteredParentRowsToQueryStack(&CompositeQueryNode, HierarchyViewer->HierarchyInterface)
466 Вызывает HierarchyViewer->SetQueryStack(CompositeQueryNode)
```

<a id="sym-239965"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleExpandNewRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/Composite/STedsCompositeHierarchyViewer.cpp, строка 469 · function

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleExpandNewRows()
```

AST · строки 469–472

```
471 Записывает в HierarchyViewer->bExpandNewRows значение !HierarchyViewer->bExpandNewRows
```

<a id="sym-239966"></a>

## UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 19 · function

```
UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_BEGIN_ARGS(SRowForeignKeyCellWidget)
```

AST · строки 19–23

```
20 Инициализирует — : _DataStorage(nullptr) , _Row(InvalidRowHandle)
22 Пустое тело функции.
```

<a id="sym-239967"></a>

## UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_ATTRIBUTE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 25 · function

```
UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_ATTRIBUTE(const ICoreProvider *,DataStorage)
```

Границы Ctags · строки 25–48

```
31 Записывает в DataStorage значение InArgs._DataStorage.Get()
32 Записывает в Row значение InArgs._Row.Get()
33 Записывает в Table значение DataStorage->FindTable(Row)
35 Операция — ChildSlot [ SAssignNew(TextBlock, STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .OnDoubleClicked_Lambda( [this](const FGeometry&, const FPointerEvent&) { SetText(); return FReply::Handled(); }) ]
47 Вызывает SetText()
```

<a id="sym-239968"></a>

## UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_ATTRIBUTE::__anonac7030e00102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 41 · function

```
UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SLATE_ATTRIBUTE::__anonac7030e00102(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this]
42 Вызывает SetText()
43 Возвращает FReply::Handled()
```

<a id="sym-239969"></a>

## UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SetText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 50 · function

```
void UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SetText()
```

AST · строки 50–82

```
52 Объявляет — FName Domain;
53 Объявляет — int32 Counter = 0;
56 Вызывает DataStorage->ListTableForeignKeyDomains(Table, true, [this, &Counter, &Domain](const FName& DomainName) { if (Counter == Index) { Domain = DomainName; } Counter++; })
64 Если (Counter > 0 && !Domain.IsNone())
66   Операция — Index++
67   Если (Index >= Counter)
69     Записывает в Index значение 0
72   Объявляет — FString Text = Domain.ToString();
73   Вызывает Text.Append(TEXT(": "))
74   Объявляет — FForeignKey Key = DataStorage->BuildForeignKey(Domain, Row);
75   Вызывает Text.Append(Key.ToString())
76   Вызывает TextBlock->SetText(FText::FromString(MoveTemp(Text)))
78 Иначе
80   Вызывает TextBlock->SetText(FText::GetEmpty())
```

<a id="sym-239970"></a>

## UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SetText::__anonac7030e00202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 57 · function

```
UE::Editor::DataStorage::Ui::SRowForeignKeyCellWidget::SetText::__anonac7030e00202(const FName& DomainName)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — [this, &Counter, &Domain]
58 Если (Counter == Index)
60   Записывает в Domain значение DomainName
62 Операция — Counter++
```

<a id="sym-239971"></a>

## URowForeignKeyWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 93 · function

```
void URowForeignKeyWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 93–98

```
95 Вызывает DataStorageUi.RegisterWidgetFactory(DataStorageUi.FindPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "RowForeignKey").GeneratePurposeID()), FRowForeignKeyWidgetConstructor::StaticStruct())
```

<a id="sym-239972"></a>

## URowForeignKeyWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 100 · function

```
void URowForeignKeyWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 100–106

```
102 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "RowForeignKey", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByName, LOCTEXT("GeneralRowForeignKeyPurpose", "Specific purpose to request a widget to display row foreign keys.")))
```

<a id="sym-239973"></a>

## FRowForeignKeyWidgetConstructor::FRowForeignKeyWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 108 · function

```
FRowForeignKeyWidgetConstructor::FRowForeignKeyWidgetConstructor()
```

AST · строки 108–112

```
109 Инициализирует — : Super(FRowForeignKeyWidgetConstructor::StaticStruct())
110 Пустое тело функции.
```

<a id="sym-239974"></a>

## FRowForeignKeyWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 114 · function

```
TSharedPtr<SWidget> FRowForeignKeyWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 114–119

```
116 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8, 0, 0, 0)
```

<a id="sym-239975"></a>

## FRowForeignKeyWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 121 · function

```
bool FRowForeignKeyWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 121–147

```
124 Объявляет — using namespace UE::Editor::DataStorage::Ui;
126 Вызывает checkf(Widget->GetType() == SBox::StaticWidgetClass().GetWidgetType(), TEXT("Stored widget with FRowForeignKeyWidgetConstructor doesn't match type %s, but was a %s."), *(SBox::StaticWidgetClass().GetWidgetType().ToString()), *(Widget->GetTypeAsString()))
131 Объявляет — SBox* BoxWidget = static_cast<SBox*>(Widget.Get());
133 Объявляет — UE::Editor::DataStorage::RowHandle TargetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
135 Если (const FTypedElementRowReferenceColumn* RowReferenceColumn = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row))
137   Вызывает BoxWidget->SetContent( SNew(SRowForeignKeyCellWidget) .DataStorage(DataStorage) .Row(RowReferenceColumn->Row))
142 Иначе
144   Вызывает BoxWidget->SetContent(SNullWidget::NullWidget)
146 Возвращает true
```

<a id="sym-239976"></a>

## FRowForeignKeyWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowForeignKeyWidget.cpp, строка 149 · function

```
FText FRowForeignKeyWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "RowForeignKeyColumnName", "Row Foreign Key". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–153

```
152 Возвращает LOCTEXT("RowForeignKeyColumnName", "Row Foreign Key")
```

<a id="sym-239977"></a>

## UE::Editor::DataStorage::FRowHandleSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 19 · function

```
int32 UE::Editor::DataStorage::FRowHandleSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 19–22

```
21 Возвращает (Left > Right) - (Left < Right)
```

<a id="sym-239978"></a>

## UE::Editor::DataStorage::FRowHandleSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 24 · function

```
FPrefixInfo UE::Editor::DataStorage::FRowHandleSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Возвращает результат CreateSortPrefix с аргументами ByteIndex, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает CreateSortPrefix(ByteIndex, Row)
```

<a id="sym-239979"></a>

## UE::Editor::DataStorage::FRowHandleSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 29 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FRowHandleSorter::GetSortType() const
```

AST · строки 29–32

```
31 Возвращает ESortType::FixedSize64
```

<a id="sym-239980"></a>

## UE::Editor::DataStorage::FRowHandleSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 34 · function

```
FText UE::Editor::DataStorage::FRowHandleSorter::GetShortName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FText::GetEmpty()
```

<a id="sym-239981"></a>

## URowHandleWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 40 · function

```
void URowHandleWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 40–45

```
42 Вызывает DataStorageUi.RegisterWidgetFactory(DataStorageUi.FindPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "RowHandle").GeneratePurposeID()), FRowHandleWidgetConstructor::StaticStruct())
```

<a id="sym-239982"></a>

## URowHandleWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 47 · function

```
void URowHandleWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 47–68

```
49 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "RowHandle", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByName, LOCTEXT("GeneralRowHandlePurpose", "Specific purpose to request a widget to display row handles.")))
54 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("RowDetails", "Cell", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByName, LOCTEXT("DetailsRowHandlePurpose", "Specific purpose to request a widget to display the details on a row (e.g SRowDetails)."), DataStorageUi.GetDefaultWidgetPurposeID()))
60 Объявляет — UE::Editor::DataStorage::IUiProvider::FPurposeID GeneralLargePurposeID = UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "Large").GeneratePurposeID();
63 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("RowDetails", "Cell", "Large", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralRowHandlePurpose", "Specific purpose to request a widget to display row handles."), GeneralLargePurposeID))
```

<a id="sym-239983"></a>

## FRowHandleWidgetConstructor::FRowHandleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 70 · function

```
FRowHandleWidgetConstructor::FRowHandleWidgetConstructor()
```

AST · строки 70–74

```
71 Инициализирует — : Super(FRowHandleWidgetConstructor::StaticStruct())
72 Пустое тело функции.
```

<a id="sym-239984"></a>

## FRowHandleWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 76 · function

```
TSharedPtr<SWidget> FRowHandleWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 76–81

```
78 Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8, 0, 0, 0)
```

<a id="sym-239985"></a>

## FRowHandleWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 83 · function

```
bool FRowHandleWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 83–110

```
86 Вызывает checkf(Widget->GetType() == SBox::StaticWidgetClass().GetWidgetType(), TEXT("Stored widget with FRowHandleWidgetConstructor doesn't match type %s, but was a %s."), *(SBox::StaticWidgetClass().GetWidgetType().ToString()), *(Widget->GetTypeAsString()))
91 Объявляет — SBox* BoxWidget = static_cast<SBox*>(Widget.Get());
93 Объявляет — UE::Editor::DataStorage::RowHandle TargetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
95 Если (const FTypedElementRowReferenceColumn* RowReferenceColumn = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row))
97   Записывает в TargetRowHandle значение RowReferenceColumn->Row
100 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
101 Вызывает NumberFormattingOptions.SetUseGrouping(false)
102 Объявляет — const FText Text = FText::AsNumber(TargetRowHandle, &NumberFormattingOptions);
104 Вызывает BoxWidget->SetContent( SNew(STextBlock) .Text(Text) .ColorAndOpacity(FSlateColor::UseForeground()) )
109 Возвращает true
```

<a id="sym-239986"></a>

## FRowHandleWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 112 · function

```
FText FRowHandleWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат LOCTEXT с аргументами "RowHandleColumnName", "Row Handle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–116

```
115 Возвращает LOCTEXT("RowHandleColumnName", "Row Handle")
```

<a id="sym-239987"></a>

## FRowHandleWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/RowHandleWidget.cpp, строка 118 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FRowHandleWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 118–128

```
123 Объявляет — using namespace UE::Editor::DataStorage;
124 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FRowHandleSorter>() })
```

<a id="sym-239988"></a>

## UE::Editor::DataStorage::SRowDetails::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 26 · function

```
void UE::Editor::DataStorage::SRowDetails::Construct(const FArguments & InArgs)
```

AST · строки 26–74

```
28 Записывает в bShowAllDetails значение InArgs._ShowAllDetails
29 Записывает в bShowUnpopulatedColumns значение InArgs._ShowUnpopulatedColumns
31 Записывает в WidgetPurpose значение InArgs._WidgetPurposeOverride
32 Если (!WidgetPurpose.IsSet())
34   Записывает в WidgetPurpose значение IUiProvider::FPurposeInfo("RowDetails", "Cell", "Large").GeneratePurposeID()
37 Вызывает checkf(AreEditorDataStorageFeaturesEnabled(), TEXT("Unable to initialize SRowDetails without the editor data storage interfaces."))
39 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
40 Записывает в DataStorageUi значение GetMutableDataStorageFeature<IUiProvider>(UiFeatureName)
41 Вызывает check(DataStorage)
42 Вызывает check(DataStorageUi)
44 Записывает в OnRelatedRowSelectedDelegate значение InArgs._OnRelatedRowSelected
45 Записывает в RequestedTedsColumns значение InArgs._Columns
46 Записывает в NameMetaData значение InArgs._NameMetaData
47 Записывает в DataMetaData значение InArgs._DataMetaData
48 Записывает в ColumnMetaData значение InArgs._ColumnMetaData
49 Записывает в RowPadding значение InArgs._RowPadding
51 Операция — ChildSlot [ SAssignNew(ListView, SListView<RowDetailsItemPtr>) .ListItemsSource(&Items) .SelectionMode(InArgs._SelectionMode) .OnGenerateRow(this, &SRowDetails::CreateRow) .Visibility_Lambda([this]() { return Items.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible; }) .HeaderRow ( InArgs._HeaderRow ? InArgs._HeaderRow.ToSharedRef() : SNew(SHeaderRow) +SHeaderRow::Column(NameColumn) .DefaultLabel(FText::FromString(TEXT("Name"))) .FillWidth(0.3f) +SHeaderRow::Column(DataColumn) .DefaultLabel(FText::FromString(TEXT("Value"))) .FillWidth(0.7f) ) ]
```

<a id="sym-239989"></a>

## UE::Editor::DataStorage::SRowDetails::Construct::__anonf198e7a20102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 58 · function

```
UE::Editor::DataStorage::SRowDetails::Construct::__anonf198e7a20102()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Возвращает Items.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-239990"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 76 · function

```
void UE::Editor::DataStorage::SRowDetails::SetRow(RowHandle Row)
```

AST · строки 76–191

```
78 Вызывает ClearRow()
80 Если (!DataStorage->IsRowAssigned(Row))
82   Завершает вызов без значения
86 Объявляет — TMap<TWeakObjectPtr<const UScriptStruct>, TSharedRef<FRowDetailsItem>> NewColumnMap;
88 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Columns = RequestedTedsColumns;
89 Если (Columns.IsEmpty())
91   Вызывает DataStorage->ListColumns(Row, [&Columns](const UScriptStruct& ColumnType) { Columns.Emplace(&ColumnType); return true; })
97   Вызывает Columns.Sort( [](const TWeakObjectPtr<const UScriptStruct>& Lhs, const TWeakObjectPtr<const UScriptStruct>& Rhs) { return Lhs->GetDisplayNameText().CompareTo(Rhs->GetDisplayNameText()) < 0; })
103 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnsCopy = Columns;
105 Объявляет — RowHandle PurposeRow = DataStorageUi->FindPurpose(WidgetPurpose);
107 Объявляет — static const FMetaData EmptyMetaData;
109 Объявляет — FComboMetaDataView<FGenericMetaDataView, FColumnsMetaDataView> MetaDataView = FComboMetaDataView(FGenericMetaDataView(DataMetaData ? *DataMetaData : EmptyMetaData)) .Next(FColumnsMetaDataView(ColumnMetaData));
113 Объявляет — int32 IndexOffset = 0;
116 Вызывает DataStorageUi->CreateWidgetConstructors(PurposeRow, IUiProvider::EMatchApproach::LongestMatch, ColumnsCopy, MetaDataView, [this, Row, &NewColumnMap, &IndexOffset]( IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns) { if (!bShowUnpopulatedColumns && !DataStorage->HasColumns(Row, MatchedColumns)) { return true; } TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(MatchedColumns); FName NameId = TableViewerUtils::FindLongestMatchingName(MatchedColumns, IndexOffset); TSharedRef<FRowDetailsItem> Item = MakeShared<FRowDetailsItem>(NameId, MoveTemp(MatchedColumnsCopy), WidgetConstructor, Row); for (const TWeakObjectPtr<const UScriptStruct>& Column : MatchedColumns) { NewColumnMap.Emplace(Column, Item); } ++IndexOffset; return true; })
138 Если (bShowAllDetails)
142   Перебор — for (TWeakObjectPtr<const UScriptStruct> Column : ColumnsCopy)
144     Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(DataStorageUi->GetDefaultWidgetPurposeID()), MetaDataView, [this, Column, Row, &NewColumnMap, &IndexOffset]( IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns) { FName NameId = TableViewerUtils::FindLongestMatchingName({Column}, IndexOffset); NewColumnMap.Emplace(Column, MakeShared<FRowDetailsItem>(NameId, TArray{Column}, MoveTemp(Constructor), Row)); ++IndexOffset; return true; })
157 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& ColumnType : Columns)
159   Если (const TSharedRef<FRowDetailsItem>* FoundColumn = NewColumnMap.Find(ColumnType))
163     Если (!HasItem((*FoundColumn)->Name))
165       Вызывает Items.Add(*FoundColumn)
171 Вызывает DataStorage->ListRelationTypes([this, Row](RelationTypeHandle Type, const FName& TypeName) { TArray<RowHandle> Objects; DataStorage->GetRelationObjects(Type, Row, Objects); for (RowHandle Object : Objects) { FName ItemName = FName(*FString::Printf(TEXT("%s (Object)"), *TypeName.ToString())); Items.Add(MakeShared<FRowDetailsItem>(ItemName, Row, Object)); } TArray<RowHandle> Subjects; DataStorage->GetRelationSubjects(Type, Row, Subjects); for (RowHandle Subject : Subjects) { FName ItemName = FName(*FString::Printf(TEXT("%s (Subject)"), *TypeName.ToString())); Items.Add(MakeShared<FRowDetailsItem>(ItemName, Row, Subject)); } })
190 Вызывает ListView->RequestListRefresh()
```

<a id="sym-239991"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 92 · function

```
UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20202(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&Columns]
93 Вызывает Columns.Emplace(&ColumnType)
94 Возвращает true
```

<a id="sym-239992"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 99 · function

```
UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20302(const TWeakObjectPtr<const UScriptStruct>& Lhs, const TWeakObjectPtr<const UScriptStruct>& Rhs)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — []
100 Возвращает Lhs->GetDisplayNameText().CompareTo(Rhs->GetDisplayNameText()) < 0
```

<a id="sym-239993"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 119 · function

```
UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20402( IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns)
```

Лямбда AST · строки 119–136

```
117 Захват лямбды — [this, Row, &NewColumnMap, &IndexOffset]
120 Если (!bShowUnpopulatedColumns && !DataStorage->HasColumns(Row, MatchedColumns))
122   Возвращает true
125 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(MatchedColumns);
126 Объявляет — FName NameId = TableViewerUtils::FindLongestMatchingName(MatchedColumns, IndexOffset);
127 Объявляет — TSharedRef<FRowDetailsItem> Item = MakeShared<FRowDetailsItem>(NameId, MoveTemp(MatchedColumnsCopy), WidgetConstructor, Row);
129 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : MatchedColumns)
131   Вызывает NewColumnMap.Emplace(Column, Item)
134 Операция — ++IndexOffset
135 Возвращает true
```

<a id="sym-239994"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 147 · function

```
UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20502( IUiProvider::FWidgetConstructorPtr Constructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> MatchedColumns)
```

Лямбда AST · строки 147–152

```
145 Захват лямбды — [this, Column, Row, &NewColumnMap, &IndexOffset]
148 Объявляет — FName NameId = TableViewerUtils::FindLongestMatchingName({Column}, IndexOffset);
149 Вызывает NewColumnMap.Emplace(Column, MakeShared<FRowDetailsItem>(NameId, TArray{Column}, MoveTemp(Constructor), Row))
150 Операция — ++IndexOffset
151 Возвращает true
```

<a id="sym-239995"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 172 · function

```
UE::Editor::DataStorage::SRowDetails::SetRow::__anonf198e7a20602(RelationTypeHandle Type, const FName& TypeName)
```

Лямбда AST · строки 172–188

```
171 Захват лямбды — [this, Row]
173 Объявляет — TArray<RowHandle> Objects;
174 Вызывает DataStorage->GetRelationObjects(Type, Row, Objects)
175 Перебор — for (RowHandle Object : Objects)
177   Объявляет — FName ItemName = FName(*FString::Printf(TEXT("%s (Object)"), *TypeName.ToString()));
178   Вызывает Items.Add(MakeShared<FRowDetailsItem>(ItemName, Row, Object))
181 Объявляет — TArray<RowHandle> Subjects;
182 Вызывает DataStorage->GetRelationSubjects(Type, Row, Subjects)
183 Перебор — for (RowHandle Subject : Subjects)
185   Объявляет — FName ItemName = FName(*FString::Printf(TEXT("%s (Subject)"), *TypeName.ToString()));
186   Вызывает Items.Add(MakeShared<FRowDetailsItem>(ItemName, Row, Subject))
```

<a id="sym-239996"></a>

## UE::Editor::DataStorage::SRowDetails::ClearRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 193 · function

```
void UE::Editor::DataStorage::SRowDetails::ClearRow()
```

AST · строки 193–204

```
195 Перебор — for (const RowDetailsItemPtr& Item : Items)
197   Если (DataStorage->IsRowAvailable(Item->WidgetRow))
199     Вызывает DataStorage->RemoveRow(Item->WidgetRow)
202 Вызывает Items.Reset()
203 Вызывает ListView->RequestListRefresh()
```

<a id="sym-239997"></a>

## UE::Editor::DataStorage::SRowDetails::CreateRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 206 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::SRowDetails::CreateRow(RowDetailsItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 206–213

```
208 Объявляет — TSharedRef<SRowDetailsRow> Row = SNew(SRowDetailsRow, OwnerTable, SharedThis(this)) .Item(MoveTemp(InItem)) .Padding(RowPadding);
212 Возвращает Row
```

<a id="sym-239998"></a>

## UE::Editor::DataStorage::SRowDetails::HasItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 215 · function

```
bool UE::Editor::DataStorage::SRowDetails::HasItem(const FName & ItemName) const
```

AST · строки 215–222

```
217 Возвращает Items.FindByPredicate([ItemName] (const RowDetailsItemPtr& InItem) { return InItem->Name == ItemName; }) != nullptr
```

<a id="sym-239999"></a>

## UE::Editor::DataStorage::SRowDetails::HasItem::__anonf198e7a20702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 219 · function

```
UE::Editor::DataStorage::SRowDetails::HasItem::__anonf198e7a20702(const RowDetailsItemPtr& InItem)
```

Лямбда AST · строки 219–221

```
217 Захват лямбды — [ItemName]
220 Возвращает InItem->Name == ItemName
```

<a id="sym-240000"></a>

## UE::Editor::DataStorage::SRowDetailsRow::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 227 · function

```
void UE::Editor::DataStorage::SRowDetailsRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<SRowDetails> & InOwnerRowDetails)
```

AST · строки 227–234

```
229 Записывает в Item значение InArgs._Item
230 Вызывает check(Item)
231 Записывает в OwnerRowDetails значение InOwnerRowDetails
233 Вызывает SMultiColumnTableRow<RowDetailsItemPtr>::Construct(FSuperRowType::FArguments().Padding(InArgs._Padding), OwnerTableView)
```

