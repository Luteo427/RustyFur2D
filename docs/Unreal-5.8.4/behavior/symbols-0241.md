# Записи 240001–241000

[По модулям](README.md) · [Предыдущий том](symbols-0240.md) · [Следующий том](symbols-0242.md)

<a id="sym-240001"></a>

## UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 236 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 236–317

```
238 Объявляет — TSharedPtr<SRowDetails> RowDetails = OwnerRowDetails.Pin();
239 Если (!RowDetails)
241   Возвращает SNullWidget::NullWidget
245 Если (Item->IsRelationItem())
247   Если (ColumnName == SRowDetails::NameColumn)
249     Возвращает SNew(STextBlock).Text(FText::FromName(Item->Name))
251   Иначе
251     Если (ColumnName == SRowDetails::DataColumn)
253       Объявляет — const RowHandle RelatedRow = Item->RelatedRow;
254       Возвращает SNew(SButton) .Text(FText::FromString(FString::Printf(TEXT("Row %llu"), RelatedRow))) .OnClicked_Lambda([RowDetails, RelatedRow]() { RowDetails->NotifyRelatedRowSelected(RelatedRow); return FReply::Handled(); })
262   Возвращает SNullWidget::NullWidget
265 Объявляет — ICoreProvider* DataStorage = RowDetails->GetDataStorage();
266 Если (!DataStorage->IsRowAvailable(Item->WidgetRow))
268   Записывает в Item->WidgetRow значение DataStorage->AddRow(DataStorage->FindTable(FName("Editor_WidgetTable")))
270   Вызывает DataStorage->AddColumn<FTypedElementRowReferenceColumn>(Item->WidgetRow, FTypedElementRowReferenceColumn { .Row = Item->Row })
275   Если (Item->ColumnTypes.Num() && Item->WidgetConstructor->GetAdditionalColumnsList().Contains(FTypedElementScriptStructTypeInfoColumn::StaticStruct()))
280     Вызывает DataStorage->AddColumn(Item->WidgetRow, FTypedElementScriptStructTypeInfoColumn { .TypeInfo = Item->ColumnTypes[0] })
287 Объявляет — static const FMetaData EmptyMetaData;
288 Если (ColumnName == SRowDetails::NameColumn)
290   Объявляет — FComboMetaDataView<FGenericMetaDataView, FColumnsMetaDataView> MetaDataView = FComboMetaDataView(FGenericMetaDataView(RowDetails->GetNameMetaData() ? *RowDetails->GetNameMetaData() : EmptyMetaData)) .Next(FColumnsMetaDataView(RowDetails->GetColumnMetaData()));
294   Объявляет — STextBlock::FArguments Args = STextBlock::FArguments();
295   Если (const FString* const* FontStyle = MetaDataView.FindForColumnsOrGeneric(Item->ColumnTypes, "Font").TryGetExact<const FString*>())
297     Записывает в Args._Font значение FAppStyle::Get().GetFontStyle(FName(**FontStyle))
300   Возвращает SArgumentNew(Args, STextBlock) .Text(Item->WidgetConstructor->CreateWidgetDisplayNameText(DataStorage, Item->WidgetRow))
303 Иначе
303   Если (ColumnName == SRowDetails::DataColumn)
305     Объявляет — FComboMetaDataView<FGenericMetaDataView, FColumnsMetaDataView> MetaDataView = FComboMetaDataView(FGenericMetaDataView(RowDetails->GetDataMetaData() ? *RowDetails->GetDataMetaData() : EmptyMetaData)) .Next(FColumnsMetaDataView(RowDetails->GetColumnMetaData()));
309     Объявляет — const TSharedPtr<SWidget> Widget = RowDetails->GetDataStorageUi()->ConstructWidget(Item->WidgetRow, *(Item->WidgetConstructor), MetaDataView);
310     Возвращает Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget
312   Иначе
314     Возвращает SNew(STextBlock) .Text(LOCTEXT("InvalidColumnType", "Invalid Column Type"))
```

<a id="sym-240002"></a>

## UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn::__anonf198e7a20802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 257 · function

```
UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn::__anonf198e7a20802()
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [RowDetails, RelatedRow]
258 Вызывает RowDetails->NotifyRelatedRowSelected(RelatedRow)
259 Возвращает FReply::Handled()
```

<a id="sym-240003"></a>

## UE::Editor::DataStorage::SRowDetails::NotifyRelatedRowSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 319 · function

```
void UE::Editor::DataStorage::SRowDetails::NotifyRelatedRowSelected(RowHandle Row)
```

Передаёт управление OnRelatedRowSelectedDelegate.ExecuteIfBound с аргументами Row. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает OnRelatedRowSelectedDelegate.ExecuteIfBound(Row)
```

<a id="sym-240004"></a>

## UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 325 · function

```
UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem(const FName & InItemName,const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumnTypes,IUiProvider::FWidgetConstructorPtr InWidgetConstructor,RowHandle InRow)
```

AST · строки 325–332

```
327 Инициализирует — : Name(InItemName) , ColumnTypes(InColumnTypes) , WidgetConstructor(MoveTemp(InWidgetConstructor)) , Row(InRow)
331 Пустое тело функции.
```

<a id="sym-240005"></a>

## UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetails.cpp, строка 334 · function

```
UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem(const FName & InRelationName,RowHandle InRow,RowHandle InRelatedRow)
```

AST · строки 334–339

```
335 Инициализирует — : Name(InRelationName) , Row(InRow) , RelatedRow(InRelatedRow)
338 Пустое тело функции.
```

<a id="sym-240006"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 11 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::Construct(const FArguments & InArgs)
```

AST · строки 11–34

```
13 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(Breadcrumbs, SBreadcrumbTrail<RowHandle>) .OnCrumbClicked(this, &SRowDetailsNavigator::OnBreadcrumbClicked) .GetCrumbButtonContent_Lambda([](RowHandle Row, const FTextBlockStyle* TextStyle) -> TSharedRef<SWidget> { return SNew(STextBlock) .TextStyle(TextStyle) .Text(FText::FromString(FString::Printf(TEXT("Row %llu"), Row))); }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PanelSwitcher, SWidgetSwitcher) ] ]
```

<a id="sym-240007"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::Construct::__anon319677ad0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::SRowDetailsNavigator::Construct::__anon319677ad0102(RowHandle Row, const FTextBlockStyle* TextStyle)
```

Лямбда AST · строки 22–26

```
21 Захват лямбды — []
23 Возвращает SNew(STextBlock) .TextStyle(TextStyle) .Text(FText::FromString(FString::Printf(TEXT("Row %llu"), Row)))
```

<a id="sym-240008"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::SetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 36 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::SetRow(RowHandle Row)
```

AST · строки 36–47

```
38 Вызывает TruncateStack(0)
40 Объявляет — TSharedRef<SRowDetails> Panel = CreatePanel();
41 Вызывает PanelStack.Add(Panel)
42 Операция — PanelSwitcher->AddSlot()[Panel]
43 Вызывает PanelSwitcher->SetActiveWidgetIndex(0)
45 Вызывает Panel->SetRow(Row)
46 Вызывает Breadcrumbs->PushCrumb(FText::FromString(FString::Printf(TEXT("Row %llu"), Row)), Row)
```

<a id="sym-240009"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::ClearRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 49 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::ClearRow()
```

Передаёт управление TruncateStack с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает TruncateStack(0)
```

<a id="sym-240010"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::NavigateTo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 54 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::NavigateTo(RowHandle Row)
```

AST · строки 54–65

```
56 Объявляет — TSharedRef<SRowDetails> Panel = CreatePanel();
57 Вызывает PanelStack.Add(Panel)
58 Операция — PanelSwitcher->AddSlot()[Panel]
60 Объявляет — const int32 NewIndex = PanelStack.Num() - 1;
61 Вызывает PanelSwitcher->SetActiveWidgetIndex(NewIndex)
63 Вызывает Panel->SetRow(Row)
64 Вызывает Breadcrumbs->PushCrumb(FText::FromString(FString::Printf(TEXT("Row %llu"), Row)), Row)
```

<a id="sym-240011"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::OnBreadcrumbClicked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 67 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::OnBreadcrumbClicked(const RowHandle & Row)
```

AST · строки 67–78

```
71 Объявляет — const int32 TargetCount = Breadcrumbs->NumCrumbs();
72 Вызывает TruncateStack(TargetCount)
74 Если (TargetCount > 0)
76   Вызывает PanelSwitcher->SetActiveWidgetIndex(TargetCount - 1)
```

<a id="sym-240012"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 80 · function

```
TSharedRef<SRowDetails> UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel()
```

AST · строки 80–87

```
82 Возвращает SNew(SRowDetails) .OnRelatedRowSelected_Lambda([this](RowHandle RelatedRow) { NavigateTo(RelatedRow); })
```

<a id="sym-240013"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel::__anon319677ad0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 84 · function

```
UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel::__anon319677ad0202(RowHandle RelatedRow)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Вызывает NavigateTo(RelatedRow)
```

<a id="sym-240014"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::TruncateStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/SRowDetailsNavigator.cpp, строка 89 · function

```
void UE::Editor::DataStorage::SRowDetailsNavigator::TruncateStack(int32 KeepCount)
```

AST · строки 89–101

```
91 Цикл с условием — while (PanelStack.Num() > KeepCount)
93   Вызывает PanelSwitcher->RemoveSlot(PanelStack.Last().ToSharedRef())
94   Вызывает PanelStack.Pop()
97 Если (KeepCount == 0)
99   Вызывает Breadcrumbs->ClearCrumbs()
```

<a id="sym-240015"></a>

## UE::Editor::DataStorage::STedsFilterBar::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 15 · function

```
void UE::Editor::DataStorage::STedsFilterBar::Construct(const FArguments & InArgs)
```

AST · строки 15–55

```
17 Объявляет — using namespace DataStorage::QueryStack;
19 Записывает в OnPostFiltersChanged значение InArgs._OnPostFiltersChanged
20 Записывает в CommonSectionFilters значение InArgs._CommonSectionFilters
22 Объявляет — typename SBasicFilterBar<FTedsRowHandle&>::FArguments Args;
23 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
24 Записывает в Args._FilterBarLayout значение InArgs._FilterBarLayout
25 Записывает в Args._FilterPillStyle значение InArgs._FilterPillStyle
26 Записывает в Args._UseSectionsForCategories значение InArgs._UseSectionsForCategories
28 Объявляет — TSharedRef<STedsFilterBar> STedsFilterBarRef = SharedThis(this);
29 Записывает в Storage значение GetMutableDataStorageFeature<DataStorage::ICoreProvider>(StorageFeatureName)
31 Записывает в OtherFiltersCategory значение MakeShared<FFilterCategory>(LOCTEXT("OtherFilters", "Other Filters"), LOCTEXT("OtherFiltersToolTip", "Other Filters"))
32 Перебор — for (const TSharedPtr<FTedsFilter>& Filter : InArgs._Filters)
34   Если (Filter)
36     Если (!Filter->GetCategory())
38       Вызывает Filter->SetCategory(OtherFiltersCategory)
40     Вызывает Filter->SetTedsFilterBar(STedsFilterBarRef)
41     Вызывает Args._CustomFilters.Add(Filter.ToSharedRef())
45 Если (ensureMsgf(InArgs._OutFilteredNode && InArgs._InFilterableRowNode, TEXT("In the TEDSFilterBar, a valid Row Node must be passed in to search on and a valid Out Node pointer must be given")))
47   Записывает в InFilterableRowNode значение InArgs._InFilterableRowNode
48   Записывает в OutFilteredNode значение InArgs._OutFilteredNode
49   Вызывает check(OutFilteredNode)
51   Вызывает RecompileQueries()
54 Вызывает SBasicFilterBar<FTedsRowHandle&>::Construct(Args)
```

<a id="sym-240016"></a>

## UE::Editor::DataStorage::STedsFilterBar::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 57 · function

```
void UE::Editor::DataStorage::STedsFilterBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 57–64

```
59 Вызывает SBasicFilterBar<FTedsRowHandle&>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
60 Если (bMarkDirty)
62   Вызывает RecompileQueries()
```

<a id="sym-240017"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 66 · function

```
TSharedPtr<FTedsFilter> UE::Editor::DataStorage::STedsFilterBar::AddFilter(const TSharedPtr<FTedsFilter> InFilter)
```

AST · строки 66–87

```
68 Если (ensureMsgf(InFilter, TEXT("The given TedsFilter was invalid and cannot be added.")))
70   Если (!InFilter->GetCategory())
72     Вызывает InFilter->SetCategory(OtherFiltersCategory)
75   Если (const TSharedPtr<FFilterBase<FTedsRowHandle&>> FoundFilter = GetFilter(InFilter->GetName()))
78     Вызывает DeleteFilter(InFilter->GetIdentifier())
81   Вызывает InFilter->SetTedsFilterBar(SharedThis(this))
83   Вызывает SBasicFilterBar<FTedsRowHandle&>::AddFilter(InFilter.ToSharedRef())
84   Возвращает InFilter
86 Возвращает nullptr
```

<a id="sym-240018"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 89 · function

```
void UE::Editor::DataStorage::STedsFilterBar::AddFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters)
```

AST · строки 89–95

```
91 Перебор — for (const TSharedPtr<FTedsFilter>& FilterData : InFilters)
93   Вызывает AddFilter(FilterData)
```

<a id="sym-240019"></a>

## UE::Editor::DataStorage::STedsFilterBar::DeleteFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 97 · function

```
void UE::Editor::DataStorage::STedsFilterBar::DeleteFilter(const FName & InFilterName)
```

AST · строки 97–111

```
99 Если (const TSharedPtr<FFilterBase<FTedsRowHandle&>> FilterToRemove = GetFilter(InFilterName.ToString()))
102   Если (IsFilterActive(FilterToRemove.ToSharedRef()))
104     Вызывает RemoveExternalQuery(InFilterName)
105     Вызывает RemoveExternalQueryFunction(InFilterName)
106     Вызывает RemoveClassQueryFunction(InFilterName)
108   Вызывает RemoveFilter(FilterToRemove.ToSharedRef())
109   Вызывает AllFrontendFilters.Remove(FilterToRemove.ToSharedRef())
```

<a id="sym-240020"></a>

## UE::Editor::DataStorage::STedsFilterBar::DeleteAllFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 113 · function

```
void UE::Editor::DataStorage::STedsFilterBar::DeleteAllFilters()
```

AST · строки 113–123

```
116 Вызывает ExternalQueries.Empty()
117 Вызывает ExternalQueryFunctions.Empty()
118 Вызывает ClassFilters.Empty()
120 Вызывает RemoveAllFilters()
121 Вызывает AllFilterCategories.Empty()
122 Вызывает AllFrontendFilters.Empty()
```

<a id="sym-240021"></a>

## UE::Editor::DataStorage::STedsFilterBar::SetCommonFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 125 · function

```
void UE::Editor::DataStorage::STedsFilterBar::SetCommonFilters(const TArray<FName> & InFilters)
```

Выполняет присваивание CommonSectionFilters из InFilters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в CommonSectionFilters значение InFilters
```

<a id="sym-240022"></a>

## UE::Editor::DataStorage::STedsFilterBar::ReplaceFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 130 · function

```
void UE::Editor::DataStorage::STedsFilterBar::ReplaceFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters,const bool bPersistFilterStates)
```

AST · строки 130–161

```
134 Объявляет — TMap<FString, bool> PreviousFilterStates;
135 Если (bPersistFilterStates)
137   Перебор — for(const TSharedRef<SFilter>& FilterOnBar : Filters)
139     Вызывает PreviousFilterStates.Add(FilterOnBar->GetFilterName(), FilterOnBar->IsEnabled())
143 Вызывает DeleteAllFilters()
146 Перебор — for (const TSharedPtr<FTedsFilter>& Filter : InFilters)
148   Если (const TSharedPtr<FTedsFilter> NewFilter = AddFilter(Filter))
150     Если (const bool* FilterState = PreviousFilterStates.Find(NewFilter->GetName()))
152       Объявляет — const TSharedRef<SFilter> AddedFilter = AddFilterToBar(NewFilter.ToSharedRef());
153       Если (*FilterState)
155         Вызывает AddedFilter->SetEnabled(true)
156         Вызывает SetFrontendFilterActive(NewFilter.ToSharedRef(), true)
```

<a id="sym-240023"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateAddFilterMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 163 · function

```
void UE::Editor::DataStorage::STedsFilterBar::PopulateAddFilterMenu(UToolMenu * InMenu)
```

AST · строки 163–167

```
165 Вызывает PopulateCommonFilterSections(InMenu)
166 Вызывает PopulateCustomFilters(InMenu)
```

<a id="sym-240024"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 169 · function

```
void UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections(UToolMenu * InMenu)
```

AST · строки 169–209

```
171 Объявляет — FToolMenuSection& ActionSection = InMenu->AddSection("FilterBarResetFilters");
172 Вызывает ActionSection.AddMenuEntry( "ResetFilters", LOCTEXT("FilterListResetFilters", "Reset Filters"), LOCTEXT("FilterListResetToolTip", "Resets current pinned filters"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault"), FUIAction( FExecuteAction::CreateSP(this, &STedsFilterBar::OnResetFilters), FCanExecuteAction::CreateLambda([this]() { return HasAnyFilters(); }) ) )
183 Если (CommonSectionFilters.IsEmpty())
185   Вызывает ActionSection.AddSeparator("TedsActionsFiltersSeparator")
187 Иначе
189   Объявляет — FToolMenuSection& CommonFiltersSection = InMenu->AddSection("FilterBarCommonFilters", LOCTEXT("TedsFilterBarCommonFiltersSection", "Common Filters"));
190   Перебор — for(const FName& CommonFilter : CommonSectionFilters)
192     Если (const TSharedPtr<FFilterBase<FTedsRowHandle&>>& FrontendFilter = GetFilter(CommonFilter.ToString()))
194       Вызывает CommonFiltersSection.AddMenuEntry( NAME_None, FrontendFilter->GetDisplayName(), FrontendFilter->GetToolTipText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), FrontendFilter->GetIconName()), FUIAction( FExecuteAction::CreateSP(this, &STedsFilterBar::FrontendFilterClicked, FrontendFilter.ToSharedRef()), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STedsFilterBar::IsFrontendFilterInUse, FrontendFilter.ToSharedRef())), EUserInterfaceActionType::ToggleButton )
207   Вызывает CommonFiltersSection.AddSeparator("TedsCommonFiltersSeparator")
```

<a id="sym-240025"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections::__anonab6e272f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 179 · function

```
UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections::__anonab6e272f0102()
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Возвращает HasAnyFilters()
```

<a id="sym-240026"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateCustomFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 211 · function

```
void UE::Editor::DataStorage::STedsFilterBar::PopulateCustomFilters(UToolMenu * InMenu)
```

AST · строки 211–243

```
213 Если (bUseSectionsForCategories)
216   Перебор — for (const TSharedPtr<FFilterCategory>& Category : AllFilterCategories)
218     Объявляет — FToolMenuSection& Section = InMenu->AddSection(*Category->Title.ToString(), Category->Title);
219     Вызывает CreateOtherFiltersMenuCategory(Section, Category)
222 Иначе
224   Объявляет — FToolMenuSection& Section = InMenu->AddSection("TEDSFilterBarMainSection");
227   Перебор — for (const TSharedPtr<FFilterCategory>& Category : AllFilterCategories)
229     Вызывает Section.AddSubMenu( NAME_None, Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &STedsFilterBar::CreateOtherFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP(this, &STedsFilterBar::FrontendFilterCategoryClicked, Category), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &STedsFilterBar::IsFrontendFilterCategoryChecked, Category) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-240027"></a>

## UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 245 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu()
```

AST · строки 245–267

```
247 Объявляет — static const FName FilterMenuName = "TedsFilterMenu.FilterMenu";
248 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
250   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
251   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
252   Записывает в Menu->bCloseSelfOnly значение true
254   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); } }))
263 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
264 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateSP(this, &STedsFilterBar::PopulateAddFilterMenu)
265 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
266 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-240028"></a>

## UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu::__anonab6e272f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 255 · function

```
UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu::__anonab6e272f0202(UToolMenu* InMenu)
```

Лямбда AST · строки 255–260

```
254 Захват лямбды — []
256 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
258   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-240029"></a>

## UE::Editor::DataStorage::STedsFilterBar::RecompileQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 269 · function

```
void UE::Editor::DataStorage::STedsFilterBar::RecompileQueries()
```

AST · строки 269–323

```
271 Объявляет — using namespace DataStorage::Queries;
272 Объявляет — using namespace DataStorage::QueryStack;
274 Если (!ExternalQueries.IsEmpty())
276   Объявляет — TArray<TSharedPtr<IQueryNode>> QueryNodes;
277   Перебор — for (const TPair<FName, TSharedPtr<IQueryNode>>& ExternalQuery : ExternalQueries)
279     Вызывает QueryNodes.Add(ExternalQuery.Value)
281   Объявляет — const TSharedPtr<IQueryNode> CombinedQueryNode = MakeShared<FQueryMergeNode>(*Storage, QueryNodes);
282   Записывает в CombinedRowCollectorNode значение MakeShared<FRowQueryResultsNode>(*Storage, CombinedQueryNode, FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
283   Объявляет — const TSharedPtr<QueryStack::IRowNode> TemporaryFilterNodesArray[2] = {CombinedRowCollectorNode, InFilterableRowNode};
285   Записывает в CombinedQueryFilterRowNode значение MakeShared<FRowMergeNode>(TemporaryFilterNodesArray, FRowMergeNode::EMergeApproach::Repeating)
287 Иначе
289   Записывает в CombinedQueryFilterRowNode значение InFilterableRowNode
292 Вызывает FilterNodes.Empty()
293 Записывает в CompositeFilterNode значение CombinedQueryFilterRowNode
295 Перебор — for (const TPair<FName, TConstQueryFunction<bool>>& ExternalQueryFunction : ExternalQueryFunctions)
297   Объявляет — const TSharedPtr<FRowFilterNode> FilterNode = MakeShared<FRowFilterNode>(Storage, CompositeFilterNode, ExternalQueryFunction.Value);
298   Вызывает FilterNodes.Add(FilterNode)
299   Записывает в CompositeFilterNode значение FilterNode
302 Вызывает ClassFilterNodes.Empty()
304 Если (!ClassFilters.IsEmpty())
306   Перебор — for (const TPair<FName, TConstQueryFunction<bool>>& ClassFilter : ClassFilters)
308     Вызывает ClassFilterNodes.Add(MakeShared<FRowFilterNode>(Storage, InFilterableRowNode, ClassFilter.Value))
311   Записывает в CombinedClassFilterRowNode значение MakeShared<FRowMergeNode>(ClassFilterNodes, FRowMergeNode::EMergeApproach::Unique)
312   Объявляет — const TSharedPtr<QueryStack::IRowNode> TemporaryCombinedClassFilterNodes[2] = {CombinedClassFilterRowNode, InFilterableRowNode};
314   Записывает в *OutFilteredNode значение MakeShared<FRowMergeNode>(TemporaryCombinedClassFilterNodes, FRowMergeNode::EMergeApproach::Repeating)
316 Иначе
318   Записывает в *OutFilteredNode значение MoveTemp(CompositeFilterNode)
321 Вызывает OnPostFiltersChanged.ExecuteIfBound()
322 Записывает в bMarkDirty значение false
```

<a id="sym-240030"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 325 · function

```
void UE::Editor::DataStorage::STedsFilterBar::AddExternalQuery(const FName & QueryName,const QueryHandle & InQueryHandle)
```

AST · строки 325–332

```
327 Если (ensureMsgf(InQueryHandle != InvalidQueryHandle, TEXT("An Invalid Query Handle cannot be used for a TEDS Filter")))
329   Вызывает ExternalQueries.Emplace(QueryName, MakeShared<DataStorage::QueryStack::FQueryHandleNode>(InQueryHandle))
331 Записывает в bMarkDirty значение true
```

<a id="sym-240031"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 334 · function

```
void UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQuery(const FName & QueryName)
```

AST · строки 334–338

```
336 Вызывает ExternalQueries.Remove(QueryName)
337 Записывает в bMarkDirty значение true
```

<a id="sym-240032"></a>

## UE::Editor::DataStorage::STedsFilterBar::AppendExternalQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 340 · function

```
void UE::Editor::DataStorage::STedsFilterBar::AppendExternalQueries(FQueryDescription & OutQuery)
```

AST · строки 340–347

```
342 Перебор — for(const TPair<FName, TSharedPtr<QueryStack::IQueryNode>>& ExternalQuery : ExternalQueries)
344   Вызывает DataStorage::Queries::MergeQueries(OutQuery, Storage->GetQueryDescription(ExternalQuery.Value->GetQuery()))
346 Записывает в bMarkDirty значение true
```

<a id="sym-240033"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 349 · function

```
void UE::Editor::DataStorage::STedsFilterBar::AddExternalQueryFunction(const FName & QueryName,const DataStorage::Queries::TConstQueryFunction<bool> & InQueryFunction)
```

AST · строки 349–354

```
352 Вызывает ExternalQueryFunctions.Emplace(QueryName, InQueryFunction)
353 Записывает в bMarkDirty значение true
```

<a id="sym-240034"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 356 · function

```
void UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQueryFunction(const FName & QueryName)
```

AST · строки 356–360

```
358 Вызывает ExternalQueryFunctions.Remove(QueryName)
359 Записывает в bMarkDirty значение true
```

<a id="sym-240035"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 362 · function

```
void UE::Editor::DataStorage::STedsFilterBar::AddClassQueryFunction(const FName & ClassName,const Queries::TConstQueryFunction<bool> & InClassQueryFunction)
```

AST · строки 362–366

```
364 Вызывает ClassFilters.Emplace(ClassName, InClassQueryFunction)
365 Записывает в bMarkDirty значение true
```

<a id="sym-240036"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsFilterBar.cpp, строка 368 · function

```
void UE::Editor::DataStorage::STedsFilterBar::RemoveClassQueryFunction(const FName & ClassName)
```

AST · строки 368–372

```
370 Вызывает ClassFilters.Remove(ClassName)
371 Записывает в bMarkDirty значение true
```

<a id="sym-240037"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SHierarchyViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 24 · function

```
UE::Editor::DataStorage::SHierarchyViewer::SHierarchyViewer()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-240038"></a>

## UE::Editor::DataStorage::SHierarchyViewer::~SHierarchyViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 28 · function

```
UE::Editor::DataStorage::SHierarchyViewer::~SHierarchyViewer()
```

AST · строки 28–41

```
30 Если (TedsWidget.IsValid() && Model.IsValid())
32   Если (bPersistUIRowsOnClose)
34     Вызывает TableViewerUtils::DeactivateAllTableViewerUIRows(Model->GetDataStorageInterface(), TedsWidget->GetRowHandle())
36   Иначе
38     Вызывает TableViewerUtils::RemoveAllTableViewerUIRows(Model->GetDataStorageInterface(), TedsWidget->GetRowHandle())
```

<a id="sym-240039"></a>

## UE::Editor::DataStorage::SHierarchyViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 43 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::Construct(const FArguments & InArgs,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyInterface)
```

AST · строки 43–128

```
47 Записывает в HierarchyInterface значение MoveTemp(InHierarchyInterface)
48 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
49 Записывает в bPersistUIRowsOnClose значение InArgs._PersistUIRowsOnClose
50 Записывает в GetCustomTableViewerRowMapping значение InArgs._GetCustomTableViewerRowMapping
51 Записывает в bExpandNewRows значение InArgs._ExpandNewRows
52 Записывает в EmptyRowsMessage значение InArgs._EmptyRowsMessage
53 Записывает в bShowWires значение InArgs._ShowWires
55 Объявляет — IUiProvider::FPurposeID CellWidgetPurpose = InArgs._CellWidgetPurpose;
57 Объявляет — IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
59 Если (!ensureMsgf(StorageUi, TEXT("Cannot use SHierarchyViewer without TEDS UI being initialized")))
61   Завершает вызов без значения
64 Если (!CellWidgetPurpose.IsSet())
66   Записывает в CellWidgetPurpose значение StorageUi->GetGeneralWidgetPurposeID()
69 Объявляет — IUiProvider::FPurposeID HeaderWidgetPurpose = InArgs._HeaderWidgetPurpose;
71 Если (!HeaderWidgetPurpose.IsSet())
73   Записывает в HeaderWidgetPurpose значение IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID()
76 Записывает в Model значение MakeShared<FTedsTableViewerModel>(FTedsTableViewerModel::FArguments{ .RowQueryStack = InArgs._AllNodeProvider, .RequestedColumns = InArgs._Columns, .GenericMetaData = InArgs._GenericMetaData, .ColumnMetaData = InArgs._ColumnMetaData, .CellWidgetPurpose = CellWidgetPurpose, .HeaderWidgetPurpose = HeaderWidgetPurpose, .IsItemVisibleDelegate = FTedsTableViewerModel::FIsItemVisible::CreateSP(this, &SHierarchyViewer::IsItemVisible), .PrimaryColumn = InArgs._PrimaryColumn, .bShowHiddenRows = InArgs._ShowHiddenRows })
88 Записывает в TopLevelRowsNode значение MakeShared<QueryStack::FTopLevelRowsNode>(Model->GetDataStorageInterface(), HierarchyInterface, Model->GetRowNode())
90 Записывает в ExecutorInstanceName значение FName("TableViewerModel", InstanceCounter++)
91 Записывает в QueryStackExecutor значение QueryStack::FExplicitUpdateExecutor(ExecutorInstanceName, TopLevelRowsNode)
93 Вызывает SetTableViewerIdentifier(InArgs._TableViewerIdentifier)
95 Записывает в HeaderRowWidget значение SNew( SHeaderRow ) .CanSelectGeneratedColumn(InArgs._CanSelectGeneratedColumn)
98 Записывает в TedsWidget значение StorageUi->CreateContainerTedsWidget(InvalidRowHandle)
100 Операция — ChildSlot [ TedsWidget->AsWidget() ]
105 Вызывает AddWidgetColumns()
107 Записывает в TreeView значение SNew(STedsTreeView, STedsTreeView::FOnGetParent::CreateSP(this, &SHierarchyViewer::GetParentRow), GetWidgetRowHandle()) .HeaderRow(HeaderRowWidget) .TopLevelRowsSource(&TopLevelRows) .RowsSource(&Model->GetItems()) .OnGenerateRow(this, &SHierarchyViewer::MakeTableRowWidget) .OnExpansionChanged(this, &SHierarchyViewer::OnExpansionChanged) .OnSetExpansionRecursive(this, &SHierarchyViewer::OnSetExpansionRecursive) .OnSelectionChanged(this, &SHierarchyViewer::OnListSelectionChanged) .SelectionMode(InArgs._ListSelectionMode) .AllowInvisibleItemSelection(InArgs._AllowInvisibleItemSelection)
118 Вызывает CreateInternalWidget()
121 Вызывает Model->ForEachColumn([this](const TSharedRef<FTedsTableViewerColumn>& Column) { HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn()); })
127 Вызывает Model->GetOnModelChanged().AddRaw(this, &SHierarchyViewer::OnModelChanged)
```

<a id="sym-240040"></a>

## UE::Editor::DataStorage::SHierarchyViewer::Construct::__anon7b209b650102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 122 · function

```
UE::Editor::DataStorage::SHierarchyViewer::Construct::__anon7b209b650102(const TSharedRef<FTedsTableViewerColumn>& Column)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn())
```

<a id="sym-240041"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 130 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnModelChanged()
```

AST · строки 130–191

```
132 Вызывает TopLevelRows.Empty()
136 Вызывает QueryStackExecutor.Update()
138 Объявляет — FRowHandleArrayView Rows(TopLevelRowsNode->GetRows());
141 Объявляет — TSet<FTedsRowHandle> SeenRoots;
142 Вызывает SeenRoots.Reserve(Rows.Num())
143 Перебор — for(const RowHandle RowHandle : Rows)
145   Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = RowHandle };
146   Объявляет — bool bAlreadySeen = false;
147   Вызывает SeenRoots.Add(TedsRowHandle, &bAlreadySeen)
148   Если (!bAlreadySeen)
150     Вызывает TopLevelRows.Add(TedsRowHandle)
154 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
156   Если (!Rows.IsEmpty())
158     Вызывает DataStorage->AddColumn(GetWidgetRowHandle(), FHierarchyViewerRootColumn{.Root = Rows[0]})
160   Иначе
162     Вызывает DataStorage->RemoveColumn<FHierarchyViewerRootColumn>(GetWidgetRowHandle())
167 Если (!bModelInitialized)
169   Если (const TSharedPtr<QueryStack::IRowNode> RowNode = Model->GetRowNode())
171     Если (RowNode->GetRevision() != QueryStack::INode::UninitializedRevisionId)
173       Вызывает InitializeAllTableViewerUIRows()
174       Записывает в bModelInitialized значение true
177     Если (bExpansionStateChangeRequested.IsSet())
179       Объявляет — FRowHandleArrayView AllRows = RowNode->GetRows();
180       Если (AllRows.Num())
182         Вызывает SetExpansionState_Internal(AllRows, bExpansionStateChangeRequested.GetValue())
183         Вызывает bExpansionStateChangeRequested.Reset()
189 Вызывает TreeView->RequestListRefresh()
190 Вызывает CreateInternalWidget()
```

<a id="sym-240042"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetExpansionState_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 193 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetExpansionState_Internal(FRowHandleArrayView Rows,bool bExpanded) const
```

AST · строки 193–200

```
195 Перебор — for (RowHandle Row : Rows)
197   Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
198   Вызывает TreeView->SetItemExpansion(TedsRowHandle, bExpanded)
```

<a id="sym-240043"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 202 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 202–208

```
204 Если (DropHandler)
206   Вызывает DropHandler->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-240044"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 210 · function

```
FReply UE::Editor::DataStorage::SHierarchyViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 210–213

```
212 Возвращает DropHandler ? DropHandler->OnDragOver(MyGeometry, DragDropEvent) : FReply::Unhandled()
```

<a id="sym-240045"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 215 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 215–226

```
217 Если (DropHandler)
219   Вызывает DropHandler->OnDragLeave(DragDropEvent)
222 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
224   Вызывает DataStorage->RemoveColumn<FTableViewerDropInfoColumn>(GetWidgetRowHandle())
```

<a id="sym-240046"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 228 · function

```
FReply UE::Editor::DataStorage::SHierarchyViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 228–236

```
230 Объявляет — FReply Reply = DropHandler ? DropHandler->OnDrop(MyGeometry, DragDropEvent) : FReply::Unhandled();
231 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
233   Вызывает DataStorage->RemoveColumn<FTableViewerDropInfoColumn>(GetWidgetRowHandle())
235 Возвращает Reply
```

<a id="sym-240047"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 238 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::AddWidgetColumns()
```

AST · строки 238–254

```
240 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
242   Объявляет — const RowHandle WidgetRowHandle = GetWidgetRowHandle();
244   Если (DataStorage->IsRowAvailable(WidgetRowHandle))
248     Вызывает DataStorage->AddColumns<FTableViewerTag, FHideRowFromUITag, FWidgetContextMenuColumn, FWidgetRowScrolledIntoView, FWidgetDoubleClickedColumn, FTableViewerSelectionChangedColumn, FTableViewerRenameSelectionColumn>(WidgetRowHandle)
250     Вызывает DataStorage->AddColumn(WidgetRowHandle, FTableViewerReferenceColumn{.TableViewerWeak = SharedThis(this)})
251     Вызывает DataStorage->AddColumn(WidgetRowHandle, FHierarchyViewerDataColumn{.HierarchyData = HierarchyInterface})
```

<a id="sym-240048"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetParentRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 256 · function

```
TableViewerItemPtr UE::Editor::DataStorage::SHierarchyViewer::GetParentRow(TableViewerItemPtr InItem) const
```

AST · строки 256–271

```
258 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
262   Если (TopLevelRows.Contains(InItem) || !HierarchyInterface)
264     Возвращает FTedsRowHandle(InvalidRowHandle)
267   Возвращает FTedsRowHandle(HierarchyInterface->GetParent(*Storage, InItem))
270 Возвращает FTedsRowHandle(InvalidRowHandle)
```

<a id="sym-240049"></a>

## UE::Editor::DataStorage::SHierarchyViewer::CreateInternalWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 273 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::CreateInternalWidget()
```

AST · строки 273–306

```
275 Объявляет — TSharedPtr<SWidget> ContentWidget;
278 Если (Model->GetRowCount() == 0 && EmptyRowsMessage.IsSet())
280   Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EmptyRowsMessage) ]
289 Иначе
289   Если (Model->GetColumnCount() == 0)
291     Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EmptyTableViewerColumnsText", "No columns found to display.")) ]
300   Иначе
302     Записывает в ContentWidget значение TreeView.ToSharedRef()
305 Вызывает TedsWidget->SetContent(ContentWidget.ToSharedRef())
```

<a id="sym-240050"></a>

## UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 308 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets()
```

AST · строки 308–317

```
310 Вызывает HeaderRowWidget->ClearColumns()
311 Вызывает Model->ForEachColumn([this](const TSharedRef<FTedsTableViewerColumn>& Column) { HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn()); })
316 Вызывает CreateInternalWidget()
```

<a id="sym-240051"></a>

## UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets::__anon7b209b650202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 312 · function

```
UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets::__anon7b209b650202(const TSharedRef<FTedsTableViewerColumn>& Column)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn())
```

<a id="sym-240052"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnExpansionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 319 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnExpansionChanged(TableViewerItemPtr Item,bool bExpanded) const
```

AST · строки 319–337

```
321 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
323   Объявляет — FMapKey MappingKey;
324   Вызывает GetTableViewerRowMapping(TableViewerIdentifier, Item.RowHandle, MappingKey)
325   Если (const RowHandle UIRow = Storage->LookupMappedRow(TableViewerUIRowMappingDomain, MappingKey); Storage->IsRowAvailable(UIRow))
327     Если (bExpanded)
329       Вызывает Storage->AddColumns<FExpandedInUITag>(UIRow)
331     Иначе
333       Вызывает Storage->RemoveColumns<FExpandedInUITag>(UIRow)
```

<a id="sym-240053"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 339 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive(TableViewerItemPtr Item,bool bExpanded) const
```

AST · строки 339–352

```
341 Если (const ICoreProvider* Storage = Model->GetDataStorageInterface(); Storage != nullptr && HierarchyInterface.IsValid())
343   Объявляет — TArray<RowHandle> ChildRowsToSet;
344   Вызывает HierarchyInterface->WalkDepthFirst(*Storage, Item.RowHandle, [&ChildRowsToSet](const ICoreProvider&, RowHandle, const RowHandle Target) { ChildRowsToSet.Add(Target); })
350   Вызывает SetExpansionState_Internal(FRowHandleArrayView(ChildRowsToSet, FRowHandleArrayView::EFlags::IsUnique), bExpanded)
```

<a id="sym-240054"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive::__anon7b209b650302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 346 · function

```
UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive::__anon7b209b650302(const ICoreProvider&, RowHandle, const RowHandle Target)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [&ChildRowsToSet]
347 Вызывает ChildRowsToSet.Add(Target)
```

<a id="sym-240055"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 354 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 354–372

```
356 Если (OnSelectionChanged.IsBound())
358   Вызывает OnSelectionChanged.Execute(Item, SelectInfo)
362 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
364   Если (FTableViewerSelectionChangedColumn* Column = Storage->GetColumn<FTableViewerSelectionChangedColumn>(GetWidgetRowHandle()))
366     Если (Column->OnSelectionChanged)
368       Вызывает Column->OnSelectionChanged->Broadcast()
```

<a id="sym-240056"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 374 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

AST · строки 374–381

```
376 Вызывает Model->SetQueryStack(InRowQueryStack)
377 Записывает в TopLevelRowsNode значение MakeShared<QueryStack::FTopLevelRowsNode>(Model->GetDataStorageInterface(), HierarchyInterface, Model->GetRowNode())
378 Записывает в QueryStackExecutor значение QueryStack::FExplicitUpdateExecutor(ExecutorInstanceName, TopLevelRowsNode)
379 Вызывает QueryStackExecutor.Update()
380 Вызывает OnModelChanged()
```

<a id="sym-240057"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 383 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

AST · строки 383–387

```
385 Вызывает Model->SetColumns(InColumns)
386 Вызывает RefreshColumnWidgets()
```

<a id="sym-240058"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 389 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

AST · строки 389–410

```
394 Если (bModelInitialized && TedsWidget.IsValid() && Model.IsValid())
397   Вызывает TableViewerUtils::RemoveAllTableViewerUIRows(Model->GetDataStorageInterface(), GetWidgetRowHandle())
400 Записывает в TableViewerIdentifier значение NewIdentifier.IsNone() ? FName("TEDSHierarchyViewerID", InstanceCounter) : NewIdentifier
405 Если (bModelInitialized)
408   Вызывает InitializeAllTableViewerUIRows()
```

<a id="sym-240059"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 412 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

AST · строки 412–416

```
414 Вызывает Model->AddCustomRowWidget(InColumn)
415 Вызывает RefreshColumnWidgets()
```

<a id="sym-240060"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 418 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

AST · строки 418–427

```
420 Объявляет — TArray<TableViewerItemPtr> SelectedRows;
421 Вызывает TreeView->GetSelectedItems(SelectedRows)
423 Перебор — for(TableViewerItemPtr& Row : SelectedRows)
425   Вызывает InCallback(Row)
```

<a id="sym-240061"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 429 · function

```
RowHandle UE::Editor::DataStorage::SHierarchyViewer::GetWidgetRowHandle() const
```

Возвращает результат TedsWidget->GetRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает TedsWidget->GetRowHandle()
```

<a id="sym-240062"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 434 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

AST · строки 434–438

```
436 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
437 Вызывает TreeView->SetItemSelection(TedsRowHandle, bSelected, SelectInfo)
```

<a id="sym-240063"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 440 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::ScrollIntoView(RowHandle Row) const
```

AST · строки 440–444

```
442 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
443 Вызывает TreeView->RequestScrollIntoView(TedsRowHandle)
```

<a id="sym-240064"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 446 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::ClearSelection() const
```

Передаёт управление TreeView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает TreeView->ClearSelection()
```

<a id="sym-240065"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 451 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::SHierarchyViewer::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает AsShared()
```

<a id="sym-240066"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 456 · function

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsSelected(RowHandle InRow) const
```

AST · строки 456–460

```
458 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = InRow };
459 Возвращает TreeView->IsItemSelected(TedsRowHandle)
```

<a id="sym-240067"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 462 · function

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsSelectedExclusively(RowHandle InRow) const
```

AST · строки 462–465

```
464 Возвращает IsSelected(InRow) && TreeView->GetNumItemsSelected() == 1
```

<a id="sym-240068"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ExpandAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 467 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::ExpandAll() const
```

AST · строки 467–478

```
470 Если (!bModelInitialized)
472   Записывает в bExpansionStateChangeRequested значение true
474 Иначе
474   Если (TSharedPtr<QueryStack::IRowNode> RowNode = Model->GetRowNode())
476     Вызывает SetExpansionState_Internal(RowNode->GetRows(), true)
```

<a id="sym-240069"></a>

## UE::Editor::DataStorage::SHierarchyViewer::CollapseAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 480 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::CollapseAll() const
```

AST · строки 480–491

```
483 Если (!bModelInitialized)
485   Записывает в bExpansionStateChangeRequested значение false
487 Иначе
487   Если (TSharedPtr<QueryStack::IRowNode> RowNode = Model->GetRowNode())
489     Вызывает SetExpansionState_Internal(RowNode->GetRows(), false)
```

<a id="sym-240070"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ExpandWithParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 493 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::ExpandWithParents(RowHandle Row)
```

AST · строки 493–504

```
495 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
496 Объявляет — int32 SanityCheckCount = 0;
497 Объявляет — constexpr int32 SANITY_CHECK_LIMIT = 1000;
499 Цикл с условием — while (TedsRowHandle.IsValid() && ensure(SanityCheckCount++ < SANITY_CHECK_LIMIT))
501   Вызывает TreeView->SetItemExpansion(TedsRowHandle, true)
502   Записывает в TedsRowHandle значение GetParentRow(TedsRowHandle)
```

<a id="sym-240071"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 506 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

AST · строки 506–509

```
508 Записывает в DropHandler значение MoveTemp(InDropHandler)
```

<a id="sym-240072"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 511 · function

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

Возвращает результат TreeView->IsItemVisible с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает TreeView->IsItemVisible(InItem)
```

<a id="sym-240073"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetTableViewerRowMapping

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 516 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::GetTableViewerRowMapping(const FName & InTableViewerIdentifier,const RowHandle InRow,FMapKey & OutMapKey) const
```

AST · строки 516–527

```
518 Если (GetCustomTableViewerRowMapping.IsBound())
520   Вызывает GetCustomTableViewerRowMapping.Execute(InTableViewerIdentifier, InRow, OutMapKey)
521   Если (OutMapKey.IsSet())
523     Завершает вызов без значения
526 Вызывает TableViewerUtils::CreateRowMappingKey(InTableViewerIdentifier, InRow, OutMapKey)
```

<a id="sym-240074"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddOrFindTableViewerUIRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 529 · function

```
RowHandle UE::Editor::DataStorage::SHierarchyViewer::AddOrFindTableViewerUIRow(const TableViewerItemPtr InItem) const
```

AST · строки 529–568

```
531 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
533   Объявляет — FMapKey MappingKey;
534   Вызывает GetTableViewerRowMapping(TableViewerIdentifier, InItem.RowHandle, MappingKey)
536   Если (const RowHandle ExistingRow = Storage->LookupMappedRow(TableViewerUIRowMappingDomain, MappingKey); Storage->IsRowAvailable(ExistingRow))
538     Если (Storage->HasColumns<FExpandedInUITag>(ExistingRow) && !TreeView->IsItemExpanded(InItem))
540       Вызывает TreeView->SetItemExpansion(InItem, true)
542     Вызывает Storage->RemoveColumns<FTedsTableViewerInactiveRowTag>(ExistingRow)
543     Возвращает ExistingRow
545   Иначе
547     Объявляет — const RowHandle AddedRow = Storage->AddRow(Storage->FindTable(TableViewerUtils::GetRowWidgetTableName()));
549     Вызывает Storage->SetParentRow(Storage->FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName()), AddedRow, GetWidgetRowHandle())
550     Вызывает Storage->MapRow(TableViewerUIRowMappingDomain, MappingKey, AddedRow)
552     Объявляет — const bool bIsItemExpandedInTree = TreeView->IsItemExpanded(InItem);
553     Если (bIsItemExpandedInTree != bExpandNewRows)
556       Вызывает TreeView->SetItemExpansion(InItem, bExpandNewRows)
558     Иначе
558       Если (bIsItemExpandedInTree && bExpandNewRows)
560         Вызывает Storage->AddColumns<FExpandedInUITag>(AddedRow)
563     Возвращает AddedRow
567 Возвращает InvalidRowHandle
```

<a id="sym-240075"></a>

## UE::Editor::DataStorage::SHierarchyViewer::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 570 · function

```
void UE::Editor::DataStorage::SHierarchyViewer::InitializeAllTableViewerUIRows() const
```

AST · строки 570–579

```
572 Вызывает TableViewerUtils::InitializeAllTableViewerUIRows( Model->GetDataStorageInterface(), Model->GetItems(), TableViewerUtils::FGetTableViewerRowMapping::CreateSP(this, &SHierarchyViewer::GetTableViewerRowMapping), TableViewerIdentifier, GetWidgetRowHandle(), true)
```

<a id="sym-240076"></a>

## UE::Editor::DataStorage::SHierarchyViewer::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsHierarchyViewer.cpp, строка 581 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::SHierarchyViewer::MakeTableRowWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 581–591

```
583 Объявляет — const RowHandle TableViewerRowUIRow = AddOrFindTableViewerUIRow(InItem);
585 Возвращает SNew(SHierarchyViewerRow, OwnerTable, Model.ToSharedRef(), SharedThis(this)) .Padding(FMargin(0)) .WidgetRowHandle(TableViewerRowUIRow == InvalidRowHandle ? GetWidgetRowHandle() : TableViewerRowUIRow) .TableViewerWidgetRowHandle(GetWidgetRowHandle()) .ShowWires(bShowWires) .Item(InItem)
```

<a id="sym-240077"></a>

## UE::Editor::DataStorage::STedsSearchBox::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsSearchBox.cpp, строка 20 · function

```
void UE::Editor::DataStorage::STedsSearchBox::Construct(const FArguments & InArgs)
```

AST · строки 20–83

```
22 Объявляет — using namespace UE::Editor::DataStorage::Queries;
24 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(UE::Editor::DataStorage::StorageFeatureName);
25 Если (!ensureMsgf(Storage, TEXT("Cannot create a TEDS search widget before TEDS is initialized")))
27   Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("TedsSearchErrorText", "No valid editor data storage available.")) ]
32   Завершает вызов без значения
35 Если (InArgs._OutSearchNode)
37   Если (InArgs._InSearchableQueryNode)
39     Объявляет — TSharedRef<QueryStack::FQuerySearchNode> NewSearchNode = MakeShared<QueryStack::FQuerySearchNode>( *Storage, InArgs._InSearchableQueryNode.ToSharedRef(), InArgs._InSearchableQueryFlags);
43     Вызывает SearchNode.Emplace<TSharedRef<QueryStack::FQuerySearchNode>>(NewSearchNode)
44     Записывает в *InArgs._OutSearchNode значение MoveTemp(NewSearchNode)
46   Иначе
46     Если (InArgs._InSearchableRowNode)
48       Объявляет — TSharedPtr<QueryStack::FRowFilterNode> NewSearchNode = MakeShared<QueryStack::FRowFilterNode>(Storage, InArgs._InSearchableRowNode, [Widget = AsWeak()](TConstQueryContext<SingleRowInfo> Context, const FTypedElementLabelColumn& LabelColumn) { if (TSharedPtr<SWidget> WidgetPtr = Widget.Pin()) { STedsSearchBox& SearchBox = *static_cast<STedsSearchBox*>(WidgetPtr.Get()); if (!SearchBox.SearchText.IsEmpty()) { TArray<FString> SearchTokens; SearchBox.SearchText.ToString().ParseIntoArrayWS(SearchTokens); const FString Label = LabelColumn.Label; for (const FString& SearchToken : SearchTokens) { if (Label.IsEmpty() || !Label.Contains(SearchToken, ESearchCase::Type::IgnoreCase)) { return false; } } } } return true; });
72       Вызывает SearchNode.Emplace<TSharedPtr<QueryStack::FRowFilterNode>>(NewSearchNode)
73       Записывает в *InArgs._OutSearchNode значение MoveTemp(NewSearchNode)
77 Операция — ChildSlot [ SNew(SSearchBox) .OnTextChanged(this, &STedsSearchBox::OnTextChanged) .DelayChangeNotificationsWhileTyping(false) ]
```

<a id="sym-240078"></a>

## UE::Editor::DataStorage::STedsSearchBox::Construct::__anon29ecda330102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsSearchBox.cpp, строка 50 · function

```
UE::Editor::DataStorage::STedsSearchBox::Construct::__anon29ecda330102(TConstQueryContext<SingleRowInfo> Context, const FTypedElementLabelColumn& LabelColumn)
```

Лямбда AST · строки 50–70

```
49 Захват лямбды — [Widget = AsWeak()]
51 Если (TSharedPtr<SWidget> WidgetPtr = Widget.Pin())
53   Объявляет — STedsSearchBox& SearchBox = *static_cast<STedsSearchBox*>(WidgetPtr.Get());
54   Если (!SearchBox.SearchText.IsEmpty())
56     Объявляет — TArray<FString> SearchTokens;
57     Вызывает SearchBox.SearchText.ToString().ParseIntoArrayWS(SearchTokens)
58     Объявляет — const FString Label = LabelColumn.Label;
60     Перебор — for (const FString& SearchToken : SearchTokens)
62       Если (Label.IsEmpty() || !Label.Contains(SearchToken, ESearchCase::Type::IgnoreCase))
64         Возвращает false
69 Возвращает true
```

<a id="sym-240079"></a>

## UE::Editor::DataStorage::STedsSearchBox::OnTextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsSearchBox.cpp, строка 85 · function

```
void UE::Editor::DataStorage::STedsSearchBox::OnTextChanged(const FText & InSearchText)
```

AST · строки 85–118

```
87 Записывает в SearchText значение InSearchText
89 Операция — struct FVisitor { void operator()(const TSharedPtr<QueryStack::FRowFilterNode>& Node) { if (Node) { Node->ForceRefresh(); } } void operator()(const TSharedPtr<QueryStack::FQuerySearchNode>& Node) { if (Node) { if (This->SearchText.IsEmpty()) { Node->ClearSearch(); } else { Node->StartSearch(This->SearchText.ToString()); } } } STedsSearchBox* This; }
117 Вызывает Visit(FVisitor{ .This = this }, SearchNode)
```

<a id="sym-240080"></a>

## UE::Editor::DataStorage::STedsSearchBox::OnTextChanged::FVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsSearchBox.cpp, строка 91 · function

```
void UE::Editor::DataStorage::STedsSearchBox::OnTextChanged::FVisitor::operator ()(const TSharedPtr<QueryStack::FRowFilterNode> & Node)
```

AST · строки 91–97

```
93 Если (Node)
95   Вызывает Node->ForceRefresh()
```

<a id="sym-240081"></a>

## UE::Editor::DataStorage::STedsSearchBox::OnTextChanged::FVisitor::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsSearchBox.cpp, строка 99 · function

```
void UE::Editor::DataStorage::STedsSearchBox::OnTextChanged::FVisitor::operator ()(const TSharedPtr<QueryStack::FQuerySearchNode> & Node)
```

AST · строки 99–112

```
101 Если (Node)
103   Если (This->SearchText.IsEmpty())
105     Вызывает Node->ClearSearch()
107   Иначе
109     Вызывает Node->StartSearch(This->SearchText.ToString())
```

<a id="sym-240082"></a>

## UE::Editor::DataStorage::STedsTableViewer::STedsTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 22 · function

```
UE::Editor::DataStorage::STedsTableViewer::STedsTableViewer()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-240083"></a>

## UE::Editor::DataStorage::STedsTableViewer::~STedsTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 26 · function

```
UE::Editor::DataStorage::STedsTableViewer::~STedsTableViewer()
```

AST · строки 26–39

```
28 Если (TedsWidget.IsValid() && Model.IsValid())
30   Если (bPersistUIRowsOnClose)
32     Вызывает TableViewerUtils::DeactivateAllTableViewerUIRows(Model->GetDataStorageInterface(), TedsWidget->GetRowHandle())
34   Иначе
36     Вызывает TableViewerUtils::RemoveAllTableViewerUIRows(Model->GetDataStorageInterface(), TedsWidget->GetRowHandle())
```

<a id="sym-240084"></a>

## UE::Editor::DataStorage::STedsTableViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 41 · function

```
void UE::Editor::DataStorage::STedsTableViewer::Construct(const FArguments & InArgs)
```

AST · строки 41–121

```
43 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
44 Записывает в GetCustomTableViewerRowMapping значение InArgs._GetCustomTableViewerRowMapping
45 Записывает в bPersistUIRowsOnClose значение InArgs._PersistUIRowsOnClose
46 Записывает в EmptyRowsMessage значение InArgs._EmptyRowsMessage
47 Записывает в ItemHeight значение InArgs._ItemHeight
48 Записывает в ItemPadding значение InArgs._ItemPadding
50 Объявляет — IUiProvider::FPurposeID CellWidgetPurpose = InArgs._CellWidgetPurpose;
52 Объявляет — IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
54 Если (!ensureMsgf(StorageUi, TEXT("Cannot use STedsTableViewer without TEDS UI being initialized")))
56   Завершает вызов без значения
59 Если (!CellWidgetPurpose.IsSet())
61   Записывает в CellWidgetPurpose значение StorageUi->GetGeneralWidgetPurposeID()
64 Объявляет — IUiProvider::FPurposeID HeaderWidgetPurpose = InArgs._HeaderWidgetPurpose;
66 Если (!HeaderWidgetPurpose.IsSet())
68   Записывает в HeaderWidgetPurpose значение IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID()
71 Записывает в Model значение MakeShared<FTedsTableViewerModel>(FTedsTableViewerModel::FArguments{ .RowQueryStack = InArgs._QueryStack, .RequestedColumns = InArgs._Columns, .GenericMetaData = InArgs._GenericMetaData, .ColumnMetaData = InArgs._ColumnMetaData, .CellWidgetPurpose = CellWidgetPurpose, .HeaderWidgetPurpose = HeaderWidgetPurpose, .IsItemVisibleDelegate = FTedsTableViewerModel::FIsItemVisible::CreateSP(this, &STedsTableViewer::IsItemVisible), .PrimaryColumn = InArgs._PrimaryColumn, .bShowHiddenRows = InArgs._ShowHiddenRows })
83 Операция — InstanceCounter++
84 Вызывает SetTableViewerIdentifier(InArgs._TableViewerIdentifier)
86 Записывает в HeaderRowWidget значение SNew( SHeaderRow ) .CanSelectGeneratedColumn(InArgs._CanSelectGeneratedColumn)
89 Записывает в TedsWidget значение StorageUi->CreateContainerTedsWidget(InvalidRowHandle)
91 Операция — ChildSlot [ TedsWidget->AsWidget() ]
96 Вызывает AddWidgetColumns()
99 Объявляет — FAttributeBinder Binder(TedsWidget->GetRowHandle());
101 Записывает в ListView значение SNew(SListView<TableViewerItemPtr>) .HeaderRow(HeaderRowWidget) .ListItemsSource(&Model->GetItems()) .OnGenerateRow(this, &STedsTableViewer::MakeTableRowWidget) .OnSelectionChanged(this, &STedsTableViewer::OnListSelectionChanged) .SelectionMode(InArgs._ListSelectionMode) .OnContextMenuOpening(Binder.BindEvent(&FWidgetContextMenuColumn::OnContextMenuOpening)) .OnItemScrolledIntoView(Binder.BindEvent(&FWidgetRowScrolledIntoView::OnItemScrolledIntoView)) .OnMouseButtonDoubleClick(Binder.BindEvent(&FWidgetDoubleClickedColumn::OnMouseButtonDoubleClick))
111 Вызывает CreateInternalWidget()
114 Вызывает Model->ForEachColumn([this](const TSharedRef<FTedsTableViewerColumn>& Column) { HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn()); })
120 Вызывает Model->GetOnModelChanged().AddRaw(this, &STedsTableViewer::OnModelChanged)
```

<a id="sym-240085"></a>

## UE::Editor::DataStorage::STedsTableViewer::Construct::__anonb31843ee0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 115 · function

```
UE::Editor::DataStorage::STedsTableViewer::Construct::__anonb31843ee0102(const TSharedRef<FTedsTableViewerColumn>& Column)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn())
```

<a id="sym-240086"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 123 · function

```
void UE::Editor::DataStorage::STedsTableViewer::OnModelChanged()
```

AST · строки 123–140

```
126 Если (!bModelInitialized)
128   Если (const TSharedPtr<QueryStack::IRowNode> RowNode = Model->GetRowNode())
130     Если (RowNode->GetRevision() != QueryStack::INode::UninitializedRevisionId)
132       Вызывает InitializeAllTableViewerUIRows()
133       Записывает в bModelInitialized значение true
138 Вызывает ListView->RequestListRefresh()
139 Вызывает CreateInternalWidget()
```

<a id="sym-240087"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 142 · function

```
void UE::Editor::DataStorage::STedsTableViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 142–148

```
144 Если (DropHandler)
146   Вызывает DropHandler->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-240088"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 150 · function

```
FReply UE::Editor::DataStorage::STedsTableViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 150–153

```
152 Возвращает DropHandler ? DropHandler->OnDragOver(MyGeometry, DragDropEvent) : FReply::Unhandled()
```

<a id="sym-240089"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 155 · function

```
void UE::Editor::DataStorage::STedsTableViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 155–166

```
157 Если (DropHandler)
159   Вызывает DropHandler->OnDragLeave(DragDropEvent)
162 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
164   Вызывает DataStorage->RemoveColumn<FTableViewerDropInfoColumn>(GetWidgetRowHandle())
```

<a id="sym-240090"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 168 · function

```
FReply UE::Editor::DataStorage::STedsTableViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 168–176

```
170 Объявляет — FReply Reply = DropHandler ? DropHandler->OnDrop(MyGeometry, DragDropEvent) : FReply::Unhandled();
171 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
173   Вызывает DataStorage->RemoveColumn<FTableViewerDropInfoColumn>(GetWidgetRowHandle())
175 Возвращает Reply
```

<a id="sym-240091"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 178 · function

```
void UE::Editor::DataStorage::STedsTableViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

AST · строки 178–181

```
180 Записывает в DropHandler значение MoveTemp(InDropHandler)
```

<a id="sym-240092"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 183 · function

```
void UE::Editor::DataStorage::STedsTableViewer::AddWidgetColumns()
```

AST · строки 183–200

```
185 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
187   Объявляет — const RowHandle WidgetRowHandle = TedsWidget->GetRowHandle();
189   Если (DataStorage->IsRowAvailable(WidgetRowHandle))
192     Вызывает DataStorage->AddColumn(WidgetRowHandle, FHideRowFromUITag::StaticStruct())
195     Вызывает DataStorage->AddColumns<FTableViewerTag, FWidgetContextMenuColumn, FWidgetRowScrolledIntoView, FWidgetDoubleClickedColumn, FTableViewerSelectionChangedColumn, FTableViewerRenameSelectionColumn>(WidgetRowHandle)
197     Вызывает DataStorage->AddColumn(WidgetRowHandle, FTableViewerReferenceColumn{.TableViewerWeak = SharedThis(this)})
```

<a id="sym-240093"></a>

## UE::Editor::DataStorage::STedsTableViewer::CreateInternalWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 202 · function

```
void UE::Editor::DataStorage::STedsTableViewer::CreateInternalWidget()
```

AST · строки 202–235

```
204 Объявляет — TSharedPtr<SWidget> ContentWidget;
207 Если (Model->GetRowCount() == 0 && EmptyRowsMessage.IsSet())
209   Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EmptyRowsMessage) ]
218 Иначе
218   Если (Model->GetColumnCount() == 0)
220     Записывает в ContentWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EmptyTableViewerColumnsText", "No columns found to display.")) ]
229   Иначе
231     Записывает в ContentWidget значение ListView.ToSharedRef()
234 Вызывает TedsWidget->SetContent(ContentWidget.ToSharedRef())
```

<a id="sym-240094"></a>

## UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 237 · function

```
void UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets()
```

AST · строки 237–246

```
239 Вызывает HeaderRowWidget->ClearColumns()
240 Вызывает Model->ForEachColumn([this](const TSharedRef<FTedsTableViewerColumn>& Column) { HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn()); })
245 Вызывает CreateInternalWidget()
```

<a id="sym-240095"></a>

## UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets::__anonb31843ee0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 241 · function

```
UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets::__anonb31843ee0202(const TSharedRef<FTedsTableViewerColumn>& Column)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn())
```

<a id="sym-240096"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 247 · function

```
void UE::Editor::DataStorage::STedsTableViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 247–265

```
249 Если (OnSelectionChanged.IsBound())
251   Вызывает OnSelectionChanged.Execute(Item, SelectInfo)
255 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
257   Если (FTableViewerSelectionChangedColumn* Column = Storage->GetColumn<FTableViewerSelectionChangedColumn>(GetWidgetRowHandle()))
259     Если (Column->OnSelectionChanged)
261       Вызывает Column->OnSelectionChanged->Broadcast()
```

<a id="sym-240097"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 267 · function

```
void UE::Editor::DataStorage::STedsTableViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

AST · строки 267–288

```
272 Если (bModelInitialized && TedsWidget.IsValid() && Model.IsValid())
275   Вызывает TableViewerUtils::RemoveAllTableViewerUIRows(Model->GetDataStorageInterface(), GetWidgetRowHandle())
278 Записывает в TableViewerIdentifier значение NewIdentifier.IsNone() ? FName("TEDSTableViewerID", InstanceCounter) : NewIdentifier
283 Если (bModelInitialized)
286   Вызывает InitializeAllTableViewerUIRows()
```

<a id="sym-240098"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 290 · function

```
void UE::Editor::DataStorage::STedsTableViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

Передаёт управление Model->SetQueryStack с аргументами InRowQueryStack. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Model->SetQueryStack(InRowQueryStack)
```

<a id="sym-240099"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 295 · function

```
void UE::Editor::DataStorage::STedsTableViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

AST · строки 295–299

```
297 Вызывает Model->SetColumns(InColumns)
298 Вызывает RefreshColumnWidgets()
```

<a id="sym-240100"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 301 · function

```
void UE::Editor::DataStorage::STedsTableViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

AST · строки 301–305

```
303 Вызывает Model->AddCustomRowWidget(InColumn)
304 Вызывает RefreshColumnWidgets()
```

<a id="sym-240101"></a>

## UE::Editor::DataStorage::STedsTableViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 307 · function

```
void UE::Editor::DataStorage::STedsTableViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

AST · строки 307–316

```
309 Объявляет — TArray<TableViewerItemPtr> SelectedRows;
310 Вызывает ListView->GetSelectedItems(SelectedRows)
312 Перебор — for(TableViewerItemPtr& Row : SelectedRows)
314   Вызывает InCallback(Row)
```

<a id="sym-240102"></a>

## UE::Editor::DataStorage::STedsTableViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 318 · function

```
RowHandle UE::Editor::DataStorage::STedsTableViewer::GetWidgetRowHandle() const
```

Возвращает результат TedsWidget->GetRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает TedsWidget->GetRowHandle()
```

<a id="sym-240103"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 323 · function

```
void UE::Editor::DataStorage::STedsTableViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

AST · строки 323–327

```
325 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
326 Вызывает ListView->SetItemSelection(TedsRowHandle, bSelected, SelectInfo)
```

<a id="sym-240104"></a>

## UE::Editor::DataStorage::STedsTableViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 329 · function

```
void UE::Editor::DataStorage::STedsTableViewer::ScrollIntoView(RowHandle Row) const
```

AST · строки 329–333

```
331 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
332 Вызывает ListView->RequestScrollIntoView(TedsRowHandle)
```

<a id="sym-240105"></a>

## UE::Editor::DataStorage::STedsTableViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 335 · function

```
void UE::Editor::DataStorage::STedsTableViewer::ClearSelection() const
```

Передаёт управление ListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает ListView->ClearSelection()
```

<a id="sym-240106"></a>

## UE::Editor::DataStorage::STedsTableViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 340 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTableViewer::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает AsShared()
```

<a id="sym-240107"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 345 · function

```
bool UE::Editor::DataStorage::STedsTableViewer::IsSelected(RowHandle InRow) const
```

AST · строки 345–349

```
347 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = InRow };
348 Возвращает ListView->IsItemSelected(TedsRowHandle)
```

<a id="sym-240108"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 351 · function

```
bool UE::Editor::DataStorage::STedsTableViewer::IsSelectedExclusively(RowHandle InRow) const
```

AST · строки 351–354

```
353 Возвращает IsSelected(InRow) && ListView->GetNumItemsSelected() == 1
```

<a id="sym-240109"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 356 · function

```
bool UE::Editor::DataStorage::STedsTableViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

Возвращает результат ListView->IsItemVisible с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает ListView->IsItemVisible(InItem)
```

<a id="sym-240110"></a>

## UE::Editor::DataStorage::STedsTableViewer::GetTableViewerRowMapping

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 361 · function

```
void UE::Editor::DataStorage::STedsTableViewer::GetTableViewerRowMapping(const FName & InTableViewerIdentifier,const RowHandle InRow,FMapKey & OutMapKey) const
```

AST · строки 361–372

```
363 Если (GetCustomTableViewerRowMapping.IsBound())
365   Вызывает GetCustomTableViewerRowMapping.Execute(InTableViewerIdentifier, InRow, OutMapKey)
366   Если (OutMapKey.IsSet())
368     Завершает вызов без значения
371 Вызывает TableViewerUtils::CreateRowMappingKey(InTableViewerIdentifier, InRow, OutMapKey)
```

<a id="sym-240111"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddOrFindTableViewerUIRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 374 · function

```
RowHandle UE::Editor::DataStorage::STedsTableViewer::AddOrFindTableViewerUIRow(const TableViewerItemPtr InItem) const
```

AST · строки 374–398

```
376 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
378   Объявляет — FMapKey MappingKey;
379   Вызывает GetTableViewerRowMapping(TableViewerIdentifier, InItem.RowHandle, MappingKey)
381   Если (const RowHandle ExistingRow = Storage->LookupMappedRow(TableViewerUIRowMappingDomain, MappingKey); Storage->IsRowAvailable(ExistingRow))
383     Вызывает Storage->RemoveColumns<FTedsTableViewerInactiveRowTag>(ExistingRow)
384     Возвращает ExistingRow
386   Иначе
388     Объявляет — const RowHandle AddedRow = Storage->AddRow(Storage->FindTable(TableViewerUtils::GetRowWidgetTableName()));
390     Вызывает Storage->SetParentRow(Storage->FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName()), AddedRow, GetWidgetRowHandle())
391     Вызывает Storage->MapRow(TableViewerUIRowMappingDomain, MappingKey, AddedRow)
393     Возвращает AddedRow
397 Возвращает InvalidRowHandle
```

<a id="sym-240112"></a>

## UE::Editor::DataStorage::STedsTableViewer::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 400 · function

```
void UE::Editor::DataStorage::STedsTableViewer::InitializeAllTableViewerUIRows() const
```

AST · строки 400–408

```
402 Вызывает TableViewerUtils::InitializeAllTableViewerUIRows( Model->GetDataStorageInterface(), Model->GetItems(), TableViewerUtils::FGetTableViewerRowMapping::CreateSP(this, &STedsTableViewer::GetTableViewerRowMapping), TableViewerIdentifier, GetWidgetRowHandle())
```

<a id="sym-240113"></a>

## UE::Editor::DataStorage::STedsTableViewer::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewer.cpp, строка 410 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::STedsTableViewer::MakeTableRowWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 410–420

```
412 Объявляет — const RowHandle TableViewerRowUIRow = AddOrFindTableViewerUIRow(InItem);
414 Возвращает SNew(STedsTableViewerRow, OwnerTable, Model.ToSharedRef(), SharedThis(this)) .ItemHeight(ItemHeight) .Padding(ItemPadding) .WidgetRowHandle(TableViewerRowUIRow) .TableViewerWidgetRowHandle(GetWidgetRowHandle()) .Item(InItem)
```

<a id="sym-240114"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 19 · function

```
void UE::Editor::DataStorage::STedsTableViewerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,TSharedRef<FTedsTableViewerModel> InTableViewerModel,TWeakPtr<const ITableViewer> InTableViewer)
```

AST · строки 19–38

```
21 Записывает в Item значение InArgs._Item
22 Записывает в TableViewerModel значение MoveTemp(InTableViewerModel)
23 Записывает в WeakTableViewer значение MoveTemp(InTableViewer)
24 Записывает в WidgetRowHandle значение InArgs._WidgetRowHandle
25 Записывает в TableViewerWidgetRowHandle значение InArgs._TableViewerWidgetRowHandle
26 Записывает в ItemHeight значение InArgs._ItemHeight
27 Записывает в bShowWires значение InArgs._ShowWires
29 Объявляет — const auto Args = FSuperRowType::FArguments() .Padding(InArgs._Padding) .ShowWires(bShowWires) .OnDragDetected(this, &STedsTableViewerRow::HandleOnDragDetected) .OnDragEnter(this, &STedsTableViewerRow::HandleOnDragEnter) .OnDragLeave(this, &STedsTableViewerRow::HandleOnDragLeave) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
37 Вызывает SMultiColumnTableRow<TableViewerItemPtr>::Construct(Args, MoveTemp(OwnerTableView))
```

<a id="sym-240115"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 40 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 40–63

```
42 Если (TSharedPtr<FTedsTableViewerColumn> Column = TableViewerModel->GetColumn(ColumnName))
45   Объявляет — auto WidgetRowSetupDelegate = [this] (ICoreProvider& InStorage, const RowHandle& InUIRowHandle) { SetupWidgetColumns(InStorage, InUIRowHandle); };
50   Если (TSharedPtr<SWidget> RowWidget = Column->ConstructRowWidget(Item, WidgetRowSetupDelegate))
52     Возвращает SNew(SBox) .HeightOverride(this, &STedsTableViewerRow::GetCurrentItemHeight) .MinDesiredHeight(20.f) .VAlign(VAlign_Center) [ RowWidget.ToSharedRef() ]
62 Возвращает SNullWidget::NullWidget
```

<a id="sym-240116"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn::__anon10e286660102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 46 · function

```
UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn::__anon10e286660102(ICoreProvider& InStorage, const RowHandle& InUIRowHandle)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Вызывает SetupWidgetColumns(InStorage, InUIRowHandle)
```

<a id="sym-240117"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::SetupWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 65 · function

```
void UE::Editor::DataStorage::STedsTableViewerRow::SetupWidgetColumns(ICoreProvider & InStorage,const RowHandle & InUIRowHandle)
```

AST · строки 65–73

```
67 Объявляет — const FHierarchyHandle WidgetHierarchy = InStorage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName());
68 Вызывает InStorage.SetParentRow(WidgetHierarchy, InUIRowHandle, WidgetRowHandle)
72 Вызывает InStorage.AddColumn(InUIRowHandle, FExternalWidgetSelectionColumn { .IsSelected = MakeShared<FIsSelected>(FIsSelected::CreateSP(this, &STedsTableViewerRow::IsSelected))})
```

<a id="sym-240118"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::GetCurrentItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 75 · function

```
FOptionalSize UE::Editor::DataStorage::STedsTableViewerRow::GetCurrentItemHeight() const
```

AST · строки 75–78

```
77 Возвращает ItemHeight.IsSet() ? ItemHeight.Get() : FOptionalSize()
```

<a id="sym-240119"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 80 · function

```
FReply UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 80–105

```
82 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
84   Если (TSharedPtr<const ITableViewer> Viewer = WeakTableViewer.Pin())
87     Если (ICoreProvider* Storage = TableViewerModel->GetDataStorageInterface())
89       Вызывает Storage->AddColumn(TableViewerWidgetRowHandle, FTableViewerDropInfoColumn{.DropTarget = InvalidRowHandle})
92     Объявляет — FRowHandleArray Rows;
93     Вызывает Viewer->ForEachSelectedRow([&Rows](RowHandle Row) { Rows.Add(Row); })
98     Объявляет — TSharedRef<Widgets::FTedsDragDropOp> Operation = Widgets::FTedsDragDropOp::New(MoveTemp(Rows));
99     Возвращает FReply::Handled().BeginDragDrop(Operation)
104 Возвращает FReply::Unhandled()
```

<a id="sym-240120"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected::__anon10e286660202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 94 · function

```
UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected::__anon10e286660202(RowHandle Row)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&Rows]
95 Вызывает Rows.Add(Row)
```

<a id="sym-240121"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 107 · function

```
void UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 107–115

```
111 Если (ICoreProvider* Storage = TableViewerModel->GetDataStorageInterface())
113   Вызывает Storage->AddColumn(TableViewerWidgetRowHandle, FTableViewerDropInfoColumn{.DropTarget = Item})
```

<a id="sym-240122"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 117 · function

```
void UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 117–128

```
121 Если (ICoreProvider* Storage = TableViewerModel->GetDataStorageInterface())
123   Если (FTableViewerDropInfoColumn* DropInfoColumn = Storage->GetColumn<FTableViewerDropInfoColumn>(TableViewerWidgetRowHandle))
125     Записывает в DropInfoColumn->DropTarget значение InvalidRowHandle
```

<a id="sym-240123"></a>

## UE::Editor::DataStorage::SHierarchyViewerRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTableViewerRow.cpp, строка 130 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::SHierarchyViewerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 130–164

```
132 Объявляет — TSharedRef<SWidget> ActualWidget = STedsTableViewerRow::GenerateWidgetForColumn(ColumnName);
134 Объявляет — FName PrimaryColumName = TableViewerModel->GetPrimaryColumnName();
136 Объявляет — bool bShowExpanderArrow = PrimaryColumName.IsNone() ? TableViewerModel->GetColumnIndex(ColumnName) == 0 // If there was no primary column specified, the expander shows up on the leftmost column : PrimaryColumName == ColumnName;
141 Если (bShowExpanderArrow)
143   Возвращает SNew(SBox) .MinDesiredHeight(20.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) .ShouldDrawWires(bShowWires) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ ActualWidget ] ]
163 Возвращает ActualWidget
```

<a id="sym-240124"></a>

## UE::Editor::DataStorage::STedsTileViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 21 · function

```
void UE::Editor::DataStorage::STedsTileViewer::Construct(const FArguments & InArgs)
```

AST · строки 21–94

```
23 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
24 Записывает в WidgetPurpose значение InArgs._WidgetPurpose
25 Записывает в Columns значение InArgs._Columns
26 Записывает в TableRowStyle значение InArgs._TileStyle
27 Записывает в TilePadding значение InArgs._TilePadding
31 Если (!WidgetPurpose.IsSet())
33   Если (IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName))
35     Записывает в WidgetPurpose значение StorageUi->GetGeneralWidgetPurposeID()
42 Объявляет — IUiProvider::FPurposeID DummyPurpose;
43 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> DummyColumns;
44 Объявляет — TArray<TSharedPtr<FColumnMetaData>> DummyColumnMetaData;
46 Записывает в Model значение MakeShared<FTedsTableViewerModel>(FTedsTableViewerModel::FArguments{ .RowQueryStack = InArgs._QueryStack, .RequestedColumns = DummyColumns, .ColumnMetaData = DummyColumnMetaData, .CellWidgetPurpose = DummyPurpose, .HeaderWidgetPurpose = DummyPurpose, .IsItemVisibleDelegate = FTedsTableViewerModel::FIsItemVisible::CreateSP(this, &STedsTileViewer::IsItemVisible), .bShowHiddenRows = InArgs._ShowHiddenRows })
56 Объявляет — IUiProvider* StorageUi = Model->GetDataStorageUiProvider();
58 Если (ensure(StorageUi))
60   Записывает в TedsWidget значение StorageUi->CreateContainerTedsWidget(InvalidRowHandle)
62   Операция — ChildSlot [ TedsWidget->AsWidget() ]
68 Вызывает AddWidgetColumns()
71 Объявляет — FAttributeBinder Binder(TedsWidget->GetRowHandle());
73 Записывает в TileView значение SNew(STileView<TableViewerItemPtr>) .ItemAlignment(InArgs._ItemAlignment) .ListItemsSource(&Model->GetItems()) .OnGenerateTile(this, &STedsTileViewer::MakeTileWidget) .OnSelectionChanged(this, &STedsTileViewer::OnListSelectionChanged) .ItemWidth(InArgs._ItemWidth) .ItemHeight(InArgs._ItemHeight) .SelectionMode(InArgs._SelectionMode) .OnContextMenuOpening(Binder.BindEvent(&FWidgetContextMenuColumn::OnContextMenuOpening)) .OnItemScrolledIntoView(Binder.BindEvent(&FWidgetRowScrolledIntoView::OnItemScrolledIntoView)) .OnMouseButtonDoubleClick(Binder.BindEvent(&FWidgetDoubleClickedColumn::OnMouseButtonDoubleClick))
85 Вызывает TedsWidget->SetContent(TileView.ToSharedRef())
88 Вызывает Model->GetOnModelChanged().AddLambda([this]() { TileView->RequestListRefresh(); })
93 Вызывает CreateTileWidgetConstructor()
```

<a id="sym-240125"></a>

## UE::Editor::DataStorage::STedsTileViewer::Construct::__anon022899940102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 89 · function

```
UE::Editor::DataStorage::STedsTileViewer::Construct::__anon022899940102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Вызывает TileView->RequestListRefresh()
```

<a id="sym-240126"></a>

## UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 96 · function

```
void UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor()
```

AST · строки 96–131

```
99 Вызывает Model->SetColumns(TArray<TWeakObjectPtr<const UScriptStruct>>())
103 Объявляет — TSharedPtr<FTedsTableViewerColumn> Column;
105 Объявляет — auto AssignWidgetToColumn = [&Column](IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InMatchedColumns) { TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(InMatchedColumns); Column = MakeShared<FTedsTableViewerColumn>(TEXT("TileView"), WidgetConstructor, MatchedColumnsCopy); return false; };
112 Если (IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName))
114   Объявляет — RowHandle WidgetPurposeRow = StorageUi->FindPurpose(WidgetPurpose);
116   Если (Columns.IsEmpty())
118     Вызывает StorageUi->CreateWidgetConstructors(WidgetPurposeRow, FMetaDataView(), AssignWidgetToColumn)
120   Иначе
122     Вызывает StorageUi->CreateWidgetConstructors(WidgetPurposeRow, IUiProvider::EMatchApproach::ExactMatch, Columns, FMetaDataView(), AssignWidgetToColumn)
127 Если (Column)
129   Вызывает Model->AddCustomRowWidget(Column.ToSharedRef())
```

<a id="sym-240127"></a>

## UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor::__anon022899940202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 106 · function

```
UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor::__anon022899940202(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InMatchedColumns)
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — [&Column]
107 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> MatchedColumnsCopy(InMatchedColumns);
108 Записывает в Column значение MakeShared<FTedsTableViewerColumn>(TEXT("TileView"), WidgetConstructor, MatchedColumnsCopy)
109 Возвращает false
```

<a id="sym-240128"></a>

## UE::Editor::DataStorage::STedsTileViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 133 · function

```
void UE::Editor::DataStorage::STedsTileViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

AST · строки 133–142

```
135 Объявляет — TArray<TableViewerItemPtr> SelectedRows;
136 Вызывает TileView->GetSelectedItems(SelectedRows)
138 Перебор — for(TableViewerItemPtr& Row : SelectedRows)
140   Вызывает InCallback(Row)
```

<a id="sym-240129"></a>

## UE::Editor::DataStorage::STedsTileViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 144 · function

```
RowHandle UE::Editor::DataStorage::STedsTileViewer::GetWidgetRowHandle() const
```

Возвращает результат TedsWidget->GetRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает TedsWidget->GetRowHandle()
```

<a id="sym-240130"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 149 · function

```
void UE::Editor::DataStorage::STedsTileViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

AST · строки 149–154

```
151 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
152 Вызывает TileView->SetItemSelection(TedsRowHandle, bSelected, SelectInfo)
```

<a id="sym-240131"></a>

## UE::Editor::DataStorage::STedsTileViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 156 · function

```
void UE::Editor::DataStorage::STedsTileViewer::ScrollIntoView(RowHandle Row) const
```

AST · строки 156–160

```
158 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = Row };
159 Вызывает TileView->RequestScrollIntoView(TedsRowHandle)
```

<a id="sym-240132"></a>

## UE::Editor::DataStorage::STedsTileViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 162 · function

```
void UE::Editor::DataStorage::STedsTileViewer::ClearSelection() const
```

Передаёт управление TileView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает TileView->ClearSelection()
```

<a id="sym-240133"></a>

## UE::Editor::DataStorage::STedsTileViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 167 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTileViewer::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает AsShared()
```

<a id="sym-240134"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 172 · function

```
bool UE::Editor::DataStorage::STedsTileViewer::IsSelected(RowHandle InRow) const
```

AST · строки 172–176

```
174 Объявляет — FTedsRowHandle TedsRowHandle{ .RowHandle = InRow };
175 Возвращает TileView->IsItemSelected(TedsRowHandle)
```

<a id="sym-240135"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 178 · function

```
bool UE::Editor::DataStorage::STedsTileViewer::IsSelectedExclusively(RowHandle InRow) const
```

AST · строки 178–181

```
180 Возвращает IsSelected(InRow) && TileView->GetNumItemsSelected() == 1
```

<a id="sym-240136"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 183 · function

```
void UE::Editor::DataStorage::STedsTileViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

AST · строки 183–186

```
184 Пустое тело функции.
```

<a id="sym-240137"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 188 · function

```
void UE::Editor::DataStorage::STedsTileViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

Передаёт управление Model->SetQueryStack с аргументами InRowQueryStack. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает Model->SetQueryStack(InRowQueryStack)
```

<a id="sym-240138"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 193 · function

```
void UE::Editor::DataStorage::STedsTileViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

AST · строки 193–198

```
196 Записывает в Columns значение InColumns
197 Вызывает CreateTileWidgetConstructor()
```

<a id="sym-240139"></a>

## UE::Editor::DataStorage::STedsTileViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 200 · function

```
void UE::Editor::DataStorage::STedsTileViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

AST · строки 200–204

```
203 Вызывает ensureMsgf(false, TEXT("Adding custom columns is currently not supported in the Tile Viewer!"))
```

<a id="sym-240140"></a>

## UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 206 · function

```
TSharedRef<ITableRow> UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 206–230

```
209 Объявляет — TSharedPtr<SWidget> RowWidget = SNullWidget::NullWidget;
211 Если (TSharedPtr<FTedsTableViewerColumn> Column = Model->GetColumn("TileView"))
213   Записывает в RowWidget значение Column->ConstructRowWidget(InItem, [&](ICoreProvider& DataStorage, const RowHandle& WidgetRow) { FHierarchyHandle WidgetHierarchy = DataStorage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName()); DataStorage.SetParentRow(WidgetHierarchy, WidgetRow, GetWidgetRowHandle()); DataStorage.AddColumn(WidgetRow, FExternalWidgetSelectionColumn{ .IsSelected = MakeShared<FIsSelected>(FIsSelected::CreateSP(this, &STedsTileViewer::IsSelected, InItem.RowHandle)) }); DataStorage.AddColumn(WidgetRow, FExternalWidgetExclusiveSelectionColumn{ .IsSelectedExclusively = MakeShared<FIsSelected>(FIsSelected::CreateSP(this, &STedsTileViewer::IsSelectedExclusively, InItem.RowHandle)) }); })
223 Возвращает SNew(STableRow<TableViewerItemPtr>, OwnerTable) .Padding(TilePadding) .Style(TableRowStyle) .Cursor(bAllowDragging ? EMouseCursor::GrabHand : EMouseCursor::Default) [ RowWidget.ToSharedRef() ]
```

<a id="sym-240141"></a>

## UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget::__anon022899940302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 215 · function

```
UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget::__anon022899940302(ICoreProvider& DataStorage, const RowHandle& WidgetRow)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [&]
216 Объявляет — FHierarchyHandle WidgetHierarchy = DataStorage.FindHierarchyByName(TableViewerUtils::GetWidgetHierarchyName());
217 Вызывает DataStorage.SetParentRow(WidgetHierarchy, WidgetRow, GetWidgetRowHandle())
218 Вызывает DataStorage.AddColumn(WidgetRow, FExternalWidgetSelectionColumn{ .IsSelected = MakeShared<FIsSelected>(FIsSelected::CreateSP(this, &STedsTileViewer::IsSelected, InItem.RowHandle)) })
219 Вызывает DataStorage.AddColumn(WidgetRow, FExternalWidgetExclusiveSelectionColumn{ .IsSelectedExclusively = MakeShared<FIsSelected>(FIsSelected::CreateSP(this, &STedsTileViewer::IsSelectedExclusively, InItem.RowHandle)) })
```

<a id="sym-240142"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 232 · function

```
bool UE::Editor::DataStorage::STedsTileViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

Возвращает результат TileView->IsItemVisible с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает TileView->IsItemVisible(InItem)
```

<a id="sym-240143"></a>

## UE::Editor::DataStorage::STedsTileViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 237 · function

```
void UE::Editor::DataStorage::STedsTileViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 237–255

```
239 Если (OnSelectionChanged.IsBound())
241   Вызывает OnSelectionChanged.Execute(Item)
245 Если (ICoreProvider* Storage = Model->GetDataStorageInterface())
247   Если (FTableViewerSelectionChangedColumn* Column = Storage->GetColumn<FTableViewerSelectionChangedColumn>(GetWidgetRowHandle()))
249     Если (Column->OnSelectionChanged)
251       Вызывает Column->OnSelectionChanged->Broadcast()
```

<a id="sym-240144"></a>

## UE::Editor::DataStorage::STedsTileViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTileViewer.cpp, строка 257 · function

```
void UE::Editor::DataStorage::STedsTileViewer::AddWidgetColumns()
```

AST · строки 257–275

```
259 Если (ICoreProvider* DataStorage = Model->GetDataStorageInterface())
261   Объявляет — const RowHandle WidgetRowHandle = TedsWidget->GetRowHandle();
263   Если (DataStorage->IsRowAvailable(WidgetRowHandle))
266     Вызывает DataStorage->AddColumn(WidgetRowHandle, FHideRowFromUITag::StaticStruct())
269     Вызывает DataStorage->AddColumns<FTableViewerTag, FWidgetContextMenuColumn, FWidgetRowScrolledIntoView, FWidgetDoubleClickedColumn, FTableViewerSelectionChangedColumn, FTableViewerRenameSelectionColumn>(WidgetRowHandle)
271     Вызывает DataStorage->AddColumn(WidgetRowHandle, FTableViewerReferenceColumn{.TableViewerWeak = SharedThis(this)})
```

<a id="sym-240145"></a>

## UE::Editor::DataStorage::STedsTreeView::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.cpp, строка 10 · function

```
void UE::Editor::DataStorage::STedsTreeView::Construct(const FArguments & InArgs,const FOnGetParent & InOnGetParent,RowHandle InWidgetRow)
```

AST · строки 10–35

```
12 Вызывает checkf(InOnGetParent.IsBound(), TEXT("Must provide FOnGetParent delegate."))
13 Вызывает checkf(InArgs._RowsSource, TEXT("Must provide a source for the rows to be displayed."))
15 Записывает в OnGetParent значение InOnGetParent
16 Записывает в RowsSource значение InArgs._RowsSource
17 Записывает в WidgetRow значение InWidgetRow
20 Объявляет — FAttributeBinder Binder(WidgetRow);
22 Вызывает STreeView::Construct(STreeView<TableViewerItemPtr>::FArguments() .HeaderRow(InArgs._HeaderRow) .TreeItemsSource( InArgs._TopLevelRowsSource) .OnGenerateRow(InArgs._OnGenerateRow) .OnExpansionChanged(InArgs._OnExpansionChanged) .OnSetExpansionRecursive(InArgs._OnSetExpansionRecursive) .OnSelectionChanged(InArgs._OnSelectionChanged) .SelectionMode(InArgs._SelectionMode) .OnContextMenuOpening(Binder.BindEvent(&FWidgetContextMenuColumn::OnContextMenuOpening)) .OnItemScrolledIntoView(Binder.BindEvent(&FWidgetRowScrolledIntoView::OnItemScrolledIntoView)) .OnMouseButtonDoubleClick(Binder.BindEvent(&FWidgetDoubleClickedColumn::OnMouseButtonDoubleClick)) .OnGetChildren(this, &STedsTreeView::GetChildren_Internal) .AllowInvisibleItemSelection(InArgs._AllowInvisibleItemSelection))
```

<a id="sym-240146"></a>

## UE::Editor::DataStorage::STedsTreeView::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.cpp, строка 37 · function

```
void UE::Editor::DataStorage::STedsTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 37–51

```
39 Если (bDirty)
41   Вызывает UpdateTreeMap()
45   Вызывает STreeView<TableViewerItemPtr>::RequestListRefresh()
46   Записывает в bDirty значение false
49 Вызывает STreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-240147"></a>

## UE::Editor::DataStorage::STedsTreeView::RequestListRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.cpp, строка 53 · function

```
void UE::Editor::DataStorage::STedsTreeView::RequestListRefresh()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bDirty значение true
```

<a id="sym-240148"></a>

## UE::Editor::DataStorage::STedsTreeView::UpdateTreeMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.cpp, строка 58 · function

```
void UE::Editor::DataStorage::STedsTreeView::UpdateTreeMap()
```

AST · строки 58–94

```
65 Вызывает TreeMap.Empty()
67 Объявляет — const TArrayView<const TableViewerItemPtr> ItemsSourceRef(*RowsSource);
70 Объявляет — TSet<TableViewerItemPtr> Handled;
71 Объявляет — const TArrayView<const TableViewerItemPtr> RootItems = GetRootItems();
72 Вызывает Handled.Reserve(RootItems.Num() + ItemsSourceRef.Num())
73 Перебор — for (const TableViewerItemPtr& Root : RootItems)
75   Вызывает Handled.Add(Root)
79 Перебор — for (TableViewerItemPtr Item : ItemsSourceRef)
81   Объявляет — bool bAlreadyHandled = false;
82   Вызывает Handled.Add(Item, &bAlreadyHandled)
83   Если (bAlreadyHandled)
86     Переходит к следующей итерации — continue;
89   Если (TableViewerItemPtr Parent = OnGetParent.Execute(Item); Parent.IsValid() && Parent != Item)
91     Вызывает TreeMap.FindOrAdd(Parent).Add(Item)
```

<a id="sym-240149"></a>

## UE::Editor::DataStorage::STedsTreeView::GetChildren_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.cpp, строка 96 · function

```
void UE::Editor::DataStorage::STedsTreeView::GetChildren_Internal(TableViewerItemPtr InParent,TArray<TableViewerItemPtr> & OutChildren)
```

AST · строки 96–103

```
99 Если (TArray<TableViewerItemPtr>* FoundArray = TreeMap.Find(InParent))
101   Записывает в OutChildren значение *FoundArray
```

<a id="sym-240150"></a>

## UE::Editor::DataStorage::STedsTreeView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 18 · function

```
UE::Editor::DataStorage::STedsTreeView::DECLARE_DELEGATE_RetVal_OneParam(TableViewerItemPtr,FOnGetParent,TableViewerItemPtr)
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-240151"></a>

## UE::Editor::DataStorage::STedsTreeView::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 23 · prototype

```
UE::Editor::DataStorage::STedsTreeView::SLATE_ARGUMENT(const TArray<TableViewerItemPtr> *,RowsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
All the rows that can be displayed by the widget
```

<a id="sym-240152"></a>

## UE::Editor::DataStorage::STedsTreeView::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 49 · prototype

```
UE::Editor::DataStorage::STedsTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-240153"></a>

## UE::Editor::DataStorage::STedsTreeView::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 53 · prototype

```
void UE::Editor::DataStorage::STedsTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0241.md#sym-240146)

<a id="sym-240154"></a>

## UE::Editor::DataStorage::STedsTreeView::RequestListRefresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 54 · prototype

```
void UE::Editor::DataStorage::STedsTreeView::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0241.md#sym-240147)

<a id="sym-240155"></a>

## UE::Editor::DataStorage::STedsTreeView::UpdateTreeMap

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 59 · prototype

```
void UE::Editor::DataStorage::STedsTreeView::UpdateTreeMap()
```

[Разбор связанной реализации](symbols-0241.md#sym-240148)

Комментарий исходника

```
Update the internal tree map used to contain the hierarchy
```

<a id="sym-240156"></a>

## UE::Editor::DataStorage::STedsTreeView::GetChildren_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/STedsTreeView.h, строка 62 · prototype

```
void UE::Editor::DataStorage::STedsTreeView::GetChildren_Internal(TableViewerItemPtr InParent,TArray<TableViewerItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0241.md#sym-240149)

Комментарий исходника

```
For a given row, get all the children
```

<a id="sym-240157"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::FTableViewerWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 11 · function

```
UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::FTableViewerWidgetDropHandler(TWeakPtr<ITableViewer> InTableViewer,TWeakObjectPtr<UTypedElementSelectionSet> InSelectionSet)
```

AST · строки 11–15

```
12 Инициализирует — : FWidgetDropHandler(MoveTemp(InSelectionSet)) , TableViewer(MoveTemp(InTableViewer))
14 Пустое тело функции.
```

<a id="sym-240158"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::~FTableViewerWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 17 · function

```
UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::~FTableViewerWidgetDropHandler()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-240159"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 21 · function

```
FWidgetDropHandler::EUpdateParameters UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::UpdateParameters(ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

AST · строки 21–33

```
24 Объявляет — RowHandle TargetRow = GetDropTarget(Storage);
26 Объявляет — bool bTargetRowChanged = LastTargetRow != TargetRow;
27 Записывает в LastTargetRow значение TargetRow
28 Если (bTargetRowChanged)
30   Возвращает EUpdateParameters::ResetOperations
32 Возвращает FWidgetDropHandler::UpdateParameters(Storage, Geometry, InputEvent)
```

<a id="sym-240160"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 35 · function

```
void UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::SetRowsFromParameters(ICoreProvider & Storage,FRowHandleArrayView Rows) const
```

AST · строки 35–42

```
37 Перебор — for (RowHandle Row : Rows)
39   Вызывает Storage.AddColumn(Row, Operations::FDropTargetColumn{ .Value = LastTargetRow })
41 Вызывает FWidgetDropHandler::SetRowsFromParameters(Storage, Rows)
```

<a id="sym-240161"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::GetDropTarget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 44 · function

```
RowHandle UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::GetDropTarget(ICoreProvider & Storage) const
```

AST · строки 44–66

```
46 Если (TSharedPtr<ITableViewer> TableViewerPtr = TableViewer.Pin())
48   Объявляет — RowHandle TableViewerRow = TableViewerPtr->GetWidgetRowHandle();
51   Если (FTableViewerDropInfoColumn* DropInfoColumn = Storage.GetColumn<FTableViewerDropInfoColumn>(TableViewerRow))
53     Если (Storage.IsRowAvailable(DropInfoColumn->DropTarget))
55       Возвращает DropInfoColumn->DropTarget
59   Если (FHierarchyViewerRootColumn* RootColumn = Storage.GetColumn<FHierarchyViewerRootColumn>(TableViewerRow))
61     Возвращает RootColumn->Root
65 Возвращает InvalidRowHandle
```

<a id="sym-240162"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/TableViewerWidgetDropHandler.cpp, строка 68 · function

```
void UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::Stop(ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

AST · строки 68–73

```
70 Записывает в LastTargetRow значение InvalidRowHandle
72 Вызывает FWidgetDropHandler::Stop(Storage, DropSystem)
```

<a id="sym-240163"></a>

## UUObjectLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/UObjectLabelWidget.cpp, строка 19 · function

```
void UUObjectLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 19–26

```
22 Объявляет — using namespace UE::Editor::DataStorage::Queries;
23 Вызывает DataStorageUi.RegisterWidgetFactory<FUObjectLabelWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() && TColumn<FTypedElementUObjectColumn>())
```

<a id="sym-240164"></a>

## FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/UObjectLabelWidget.cpp, строка 28 · function

```
FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor()
```

AST · строки 28–31

```
29 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
30 Пустое тело функции.
```

<a id="sym-240165"></a>

## FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/UObjectLabelWidget.cpp, строка 33 · function

```
FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 33–36

```
34 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
35 Пустое тело функции.
```

<a id="sym-240166"></a>

## FUObjectLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Private/Widgets/UObjectLabelWidget.cpp, строка 38 · function

```
TSharedPtr<SWidget> FUObjectLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 38–77

```
42 Объявляет — using namespace UE::Editor::DataStorage;
43 Если (DataStorage->IsRowAvailable(TargetRow))
45   Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
48   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(TableViewerUtils::GetIconForRow(DataStorage, TargetRow)) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(5.0f, 0.0f)) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(Binder.BindText(&FTypedElementLabelColumn::Label)) .ToolTipText(Binder.BindText(&FTypedElementLabelColumn::Label)) ]
70 Иначе
72   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
```

<a id="sym-240167"></a>

## UE::Editor::DataStorage::IHierarchyViewerDataInterface::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 20 · prototype

```
UE::Editor::DataStorage::IHierarchyViewerDataInterface::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParentChanged,RowHandle)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParentChanged,RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-240168"></a>

## UE::Editor::DataStorage::IHierarchyViewerDataInterface::~IHierarchyViewerDataInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 22 · prototype

```
UE::Editor::DataStorage::IHierarchyViewerDataInterface::~IHierarchyViewerDataInterface()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240169"></a>

## UE::Editor::DataStorage::IHierarchyViewerDataInterface::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 23 · prototype

```
RowHandle UE::Editor::DataStorage::IHierarchyViewerDataInterface::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240170"></a>

## UE::Editor::DataStorage::IHierarchyViewerDataInterface::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 24 · prototype

```
void UE::Editor::DataStorage::IHierarchyViewerDataInterface::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder=ICoreProvider::ETraversalOrder::PreOrder) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240171"></a>

## UE::Editor::DataStorage::IHierarchyViewerDataInterface::OnHierarchyChangedEvent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 27 · function

```
FOnParentChanged & UE::Editor::DataStorage::IHierarchyViewerDataInterface::OnHierarchyChangedEvent()
```

Границы Ctags · строки 27–30

```
29 Возвращает ParentChangedEvent
```

<a id="sym-240172"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::FHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 40 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyViewerData::FHierarchyViewerData(ICoreProvider & Storage,FHierarchyHandle InHierarchyHandle)
```

[Разбор связанной реализации](symbols-0240.md#sym-239798)

<a id="sym-240173"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::~FHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 41 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyViewerData::~FHierarchyViewerData()
```

[Разбор связанной реализации](symbols-0240.md#sym-239799)

<a id="sym-240174"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 42 · prototype

```
UE_API RowHandle UE::Editor::DataStorage::FHierarchyViewerData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239800)

<a id="sym-240175"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 43 · prototype

```
UE_API void UE::Editor::DataStorage::FHierarchyViewerData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder=ICoreProvider::ETraversalOrder::PreOrder) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239801)

<a id="sym-240176"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 45 · prototype

```
UE_API FHierarchyHandle UE::Editor::DataStorage::FHierarchyViewerData::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239802)

<a id="sym-240177"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 48 · prototype

```
void UE::Editor::DataStorage::FHierarchyViewerData::RegisterQueries(ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239803)

<a id="sym-240178"></a>

## UE::Editor::DataStorage::FHierarchyViewerData::UnRegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 49 · prototype

```
void UE::Editor::DataStorage::FHierarchyViewerData::UnRegisterQueries(ICoreProvider & Storage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239806)

<a id="sym-240179"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 61 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyViewerMultiData::FHierarchyViewerMultiData(ICoreProvider & Storage,TArray<FHierarchyHandle> OrderedHierarchyHandles)
```

[Разбор связанной реализации](symbols-0240.md#sym-239807)

<a id="sym-240180"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 63 · prototype

```
UE_API RowHandle UE::Editor::DataStorage::FHierarchyViewerMultiData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239809)

Комментарий исходника

```
Returns the first parent it finds among the list of hierarchies
```

<a id="sym-240181"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 65 · prototype

```
UE_API void UE::Editor::DataStorage::FHierarchyViewerMultiData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder=ICoreProvider::ETraversalOrder::PreOrder) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239810)

Комментарий исходника

```
Does a DFS of each hierarchy one-by-one. If a child is encountered multiple times in different hierarchies, it is only reported in the first instance
```

<a id="sym-240182"></a>

## UE::Editor::DataStorage::FHierarchyViewerMultiData::ForEachHierarchyData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 69 · prototype

```
UE_API void UE::Editor::DataStorage::FHierarchyViewerMultiData::ForEachHierarchyData(TFunctionRef<bool (const TSharedRef<FHierarchyViewerData> &)> VisitFn) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239812)

Комментарий исходника

```
Iterate over each contained hierarchy data. The callback can return false to terminate iteration early
```

<a id="sym-240183"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::FRelationTypeHierarchyViewerData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 81 · prototype

```
UE_API UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::FRelationTypeHierarchyViewerData(RelationTypeHandle InRelationType)
```

[Разбор связанной реализации](symbols-0240.md#sym-239813)

<a id="sym-240184"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::GetParent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 82 · prototype

```
UE_API RowHandle UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::GetParent(const ICoreProvider & Storage,RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239814)

<a id="sym-240185"></a>

## UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/HierarchyViewerIntefaces.h, строка 83 · prototype

```
UE_API void UE::Editor::DataStorage::FRelationTypeHierarchyViewerData::WalkDepthFirst(const ICoreProvider & Storage,RowHandle InRow,ICoreProvider::FHierarchyIterationCallback VisitFn,ICoreProvider::ETraversalOrder TraversalOrder=ICoreProvider::ETraversalOrder::PreOrder) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239815)

<a id="sym-240186"></a>

## UE::Editor::DataStorage::ITableViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 20 · prototype

```
void UE::Editor::DataStorage::ITableViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240187"></a>

## UE::Editor::DataStorage::ITableViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 23 · prototype

```
RowHandle UE::Editor::DataStorage::ITableViewer::GetWidgetRowHandle() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240188"></a>

## UE::Editor::DataStorage::ITableViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 26 · prototype

```
void UE::Editor::DataStorage::ITableViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240189"></a>

## UE::Editor::DataStorage::ITableViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 29 · prototype

```
void UE::Editor::DataStorage::ITableViewer::ScrollIntoView(RowHandle Row) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240190"></a>

## UE::Editor::DataStorage::ITableViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 32 · prototype

```
void UE::Editor::DataStorage::ITableViewer::ClearSelection() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240191"></a>

## UE::Editor::DataStorage::ITableViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::ITableViewer::AsWidget()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240192"></a>

## UE::Editor::DataStorage::ITableViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 38 · prototype

```
bool UE::Editor::DataStorage::ITableViewer::IsSelected(RowHandle InRow) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240193"></a>

## UE::Editor::DataStorage::ITableViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 41 · prototype

```
bool UE::Editor::DataStorage::ITableViewer::IsSelectedExclusively(RowHandle InRow) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240194"></a>

## UE::Editor::DataStorage::ITableViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 45 · prototype

```
void UE::Editor::DataStorage::ITableViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InRowWidgetFactory)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240195"></a>

## UE::Editor::DataStorage::ITableViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 48 · prototype

```
void UE::Editor::DataStorage::ITableViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240196"></a>

## UE::Editor::DataStorage::ITableViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 51 · prototype

```
void UE::Editor::DataStorage::ITableViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240197"></a>

## UE::Editor::DataStorage::ITableViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 54 · prototype

```
void UE::Editor::DataStorage::ITableViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-240198"></a>

## UE::Editor::DataStorage::ITableViewer::~ITableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/ITedsTableViewer.h, строка 56 · prototype

```
UE::Editor::DataStorage::ITableViewer::~ITableViewer()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240199"></a>

## UE::Editor::DataStorage::FTedsFilter::ActiveStateChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.h, строка 23 · prototype

```
UE_API void UE::Editor::DataStorage::FTedsFilter::ActiveStateChanged(bool bActive)
```

[Разбор связанной реализации](symbols-0240.md#sym-239848)

Комментарий исходника

```
Notification that the filter became active or inactive
```

<a id="sym-240200"></a>

## UE::Editor::DataStorage::FTedsFilter::PassesFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.h, строка 26 · prototype

```
UE_API bool UE::Editor::DataStorage::FTedsFilter::PassesFilter(FTedsRowHandle & InItem) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239849)

Комментарий исходника

```
Returns whether the specified Item passes the Filter's restrictions
```

<a id="sym-240201"></a>

## UE::Editor::DataStorage::FTedsFilter::SetTedsFilterBar

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.h, строка 30 · prototype

```
UE_API void UE::Editor::DataStorage::FTedsFilter::SetTedsFilterBar(const TSharedPtr<STedsFilterBar> & InTedsFilterBar)
```

[Разбор связанной реализации](symbols-0240.md#sym-239847)

Комментарий исходника

```
Sets a TedsFilterBar to be used by this Filter
```

<a id="sym-240202"></a>

## UE::Editor::DataStorage::CheckValidFilterQueryHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 21 · function

```
bool UE::Editor::DataStorage::CheckValidFilterQueryHandle(const QueryHandle & InQueryHandle)
```

AST · строки 21–32

```
24 Объявляет — DataStorage::ICoreProvider* Storage = GetMutableDataStorageFeature<DataStorage::ICoreProvider>(StorageFeatureName);
25 Если (ensureMsgf(Storage, TEXT("TEDS must be initialized before TEDS Filters")))
27   Объявляет — const EQueryCallbackType QueryHandleCallbackType = Storage->GetQueryDescription(InQueryHandle).Callback.Type;
28   Возвращает ensureMsgf(QueryHandleCallbackType == EQueryCallbackType::None || QueryHandleCallbackType == EQueryCallbackType::Processor, TEXT("TEDS Filters cannot accept Observer Query Handles."))
31 Возвращает false
```

<a id="sym-240203"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 48 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const QueryHandle & InFilterQuery,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0241.md#sym-240224)

Комментарий исходника

```
Constructor for a TEDS Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterToolTip Tooltip to describe the function of the Filter
@param InFilterIconName Name of an icon in the App Style Set to display in the Add Filter Menu
@param InCategory Group to place the filter in the Add Filter Menu
@param InFilterQuery QueryHandle of a registered query to filter for (must be the same syntax as any other Query used in the viewer)
@param bActiveByDefault Whether this filter should be active by default and can be implemented per-inherited filter type
```

<a id="sym-240204"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 58 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const QueryHandle & InFilterQuery,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0241.md#sym-240225)

Комментарий исходника

```
Constructor for a TEDS Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterQuery QueryHandle of a registered query to filter for (must be the same syntax as any other Query used in the viewer)
@param bActiveByDefault Whether this filter should be active by default and can be implemented per-inherited filter type
```

<a id="sym-240205"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 70 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const Queries::TConstQueryFunction<bool> & InFilterQuery,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0241.md#sym-240226)

Комментарий исходника

```
Constructor for a TEDS Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterToolTip Tooltip to describe the function of the Filter
@param InFilterIconName Name of an icon in the App Style Set to display in the Add Filter Menu
@param InCategory Group to place the filter in the Add Filter Menu
@param InFilterQuery QueryFunction to filter for, Batching should be used for improved performance if possible
@param bActiveByDefault Whether this filter should be active by default and can be implemented per-inherited filter type
```

<a id="sym-240206"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 80 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const Queries::TConstQueryFunction<bool> & InFilterQuery,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0241.md#sym-240227)

Комментарий исходника

```
Constructor for a TEDS Filter
@param InFilterName FName Identifier of the Filter
@param InFilterDisplayName Display Name to show on the Add Filter Menu and toggle button
@param InFilterQuery QueryFunction to filter for, Batching should be used for improved performance if possible
@param bActiveByDefault Whether this filter should be active by default and can be implemented per-inherited filter type
```

<a id="sym-240207"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 98 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,FilterFunction && InFilterQuery,const bool bActiveByDefault=false)
```

AST · строки 98–108

```
100 Инициализирует — : FTedsFilterBase( InFilterName, InFilterDisplayName, InFilterToolTip, InFilterIconName, InCategory, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(InFilterQuery)), bActiveByDefault)
108 Пустое тело функции.
```

<a id="sym-240208"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 122 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,FilterFunction && InFilterQuery,const bool bActiveByDefault=false)
```

AST · строки 122–131

```
123 Инициализирует — : FTedsFilterBase( InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, Queries::BuildConstQueryFunction<bool>(Forward<FilterFunction>(InFilterQuery)), bActiveByDefault)
131 Пустое тело функции.
```

<a id="sym-240209"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 139 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const UClass * InClass,const TSharedPtr<FFilterCategory> & InCategory=nullptr,const bool bActiveByDefault=false)
```

[Разбор связанной реализации](symbols-0241.md#sym-240228)

Комментарий исходника

```
Constructor for a TEDS Class Filter
@param InClass UClass to filter for on the TypeInfo Column
@param InCategory Group to place the filter in the Add Filter Menu
@param bActiveByDefault Whether this filter should be active by default and can be implemented per-inherited filter type
```

<a id="sym-240210"></a>

## UE::Editor::DataStorage::FTedsFilterBase::~FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 141 · prototype

```
UE::Editor::DataStorage::FTedsFilterBase::~FTedsFilterBase()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240211"></a>

## UE::Editor::DataStorage::FTedsFilterBase::SetCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 143 · prototype

```
void UE::Editor::DataStorage::FTedsFilterBase::SetCategory(const TSharedPtr<FFilterCategory> & InCategory)
```

[Разбор связанной реализации](symbols-0241.md#sym-240231)

<a id="sym-240212"></a>

## UE::Editor::DataStorage::FTedsFilterBase::IsClassFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 145 · function

```
bool UE::Editor::DataStorage::FTedsFilterBase::IsClassFilter() const
```

AST · строки 145–145

```
145 Возвращает bIsClassFilter
```

<a id="sym-240213"></a>

## UE::Editor::DataStorage::FTedsFilterBase::IsActiveByDefault

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 147 · function

```
bool UE::Editor::DataStorage::FTedsFilterBase::IsActiveByDefault() const
```

AST · строки 147–147

```
147 Возвращает bActiveByDefault
```

<a id="sym-240214"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 149 · function

```
FName UE::Editor::DataStorage::FTedsFilterBase::GetIdentifier() const
```

AST · строки 149–149

```
149 Возвращает FilterName
```

<a id="sym-240215"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 152 · prototype

```
FString UE::Editor::DataStorage::FTedsFilterBase::GetName() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240232)

Комментарий исходника

```
Returns the system name for this filter
```

<a id="sym-240216"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 155 · prototype

```
FText UE::Editor::DataStorage::FTedsFilterBase::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240233)

Комментарий исходника

```
Returns the human-readable name for this filter
```

<a id="sym-240217"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetToolTipText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 158 · prototype

```
FText UE::Editor::DataStorage::FTedsFilterBase::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240234)

Комментарий исходника

```
Returns the tooltip for this filter, shown in the filters menu
```

<a id="sym-240218"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 161 · prototype

```
FLinearColor UE::Editor::DataStorage::FTedsFilterBase::GetColor() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240235)

Комментарий исходника

```
Returns the color this filter button will be when displayed as a button
```

<a id="sym-240219"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetIconName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 164 · prototype

```
FName UE::Editor::DataStorage::FTedsFilterBase::GetIconName() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240236)

Комментарий исходника

```
Returns the name of the icon to use in menu entries
```

<a id="sym-240220"></a>

## UE::Editor::DataStorage::FTedsFilterBase::IsInverseFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 167 · prototype

```
bool UE::Editor::DataStorage::FTedsFilterBase::IsInverseFilter() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240237)

Комментарий исходника

```
If true, the filter will be active in the FilterBar when it is inactive in the UI (i.e the filter pill is grayed out)
```

<a id="sym-240221"></a>

## UE::Editor::DataStorage::FTedsFilterBase::ModifyContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 170 · prototype

```
void UE::Editor::DataStorage::FTedsFilterBase::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0241.md#sym-240238)

Комментарий исходника

```
Called when the right-click context menu is being built for this filter
```

<a id="sym-240222"></a>

## UE::Editor::DataStorage::FTedsFilterBase::SaveSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 173 · prototype

```
void UE::Editor::DataStorage::FTedsFilterBase::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240239)

Комментарий исходника

```
Can be overriden for custom FilterBar subclasses to save settings, currently not implemented in any generic Filter Bar
```

<a id="sym-240223"></a>

## UE::Editor::DataStorage::FTedsFilterBase::LoadSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 176 · prototype

```
void UE::Editor::DataStorage::FTedsFilterBase::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-0241.md#sym-240240)

Комментарий исходника

```
Can be overridden for custom FilterBar subclasses to load settings, currently not implemented in any generic Filter Bar
```

<a id="sym-240224"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 191 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const QueryHandle & InFilterQuery,const bool bActiveByDefault)
```

AST · строки 191–202

```
193 Инициализирует — : FFilterBase<FilterType>(InCategory) , FilterName(InFilterName) , FilterDisplayName(InFilterDisplayName) , FilterToolTip(InFilterToolTip) , FilterIconName(InFilterIconName) , bIsClassFilter(false) , bActiveByDefault(bActiveByDefault)
201 Вызывает FilterQuery.Set<QueryHandle>(CheckValidFilterQueryHandle(InFilterQuery) ? InFilterQuery : InvalidQueryHandle)
```

<a id="sym-240225"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 205 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const QueryHandle & InFilterQuery,const bool bActiveByDefault)
```

AST · строки 205–208

```
206 Инициализирует — : FTedsFilterBase(InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, InFilterQuery, bActiveByDefault)
208 Пустое тело функции.
```

<a id="sym-240226"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 211 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const FText & InFilterToolTip,const FName & InFilterIconName,const TSharedPtr<FFilterCategory> & InCategory,const Queries::TConstQueryFunction<bool> & InFilterQuery,const bool bActiveByDefault)
```

AST · строки 211–223

```
214 Инициализирует — : FFilterBase<FilterType>(InCategory) , FilterName(InFilterName) , FilterDisplayName(InFilterDisplayName) , FilterToolTip(InFilterToolTip) , FilterIconName(InFilterIconName) , bIsClassFilter(false) , bActiveByDefault(bActiveByDefault)
222 Вызывает FilterQuery.Set<Queries::TConstQueryFunction<bool>>(InFilterQuery)
```

<a id="sym-240227"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 226 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const FName & InFilterName,const FText & InFilterDisplayName,const Queries::TConstQueryFunction<bool> & InFilterQuery,const bool bActiveByDefault)
```

AST · строки 226–230

```
228 Инициализирует — : FTedsFilterBase(InFilterName, InFilterDisplayName, FText::FromString(InFilterName.ToString()), FName(), nullptr, InFilterQuery, bActiveByDefault)
230 Пустое тело функции.
```

<a id="sym-240228"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 233 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase(const UClass * InClass,const TSharedPtr<FFilterCategory> & InCategory,const bool bActiveByDefault)
```

AST · строки 233–251

```
234 Инициализирует — : FFilterBase<FilterType>(InCategory) , FilterName(InClass->GetFName()) , FilterDisplayName(InClass->GetDisplayNameText()) , FilterToolTip(FText::Format(LOCTEXT("FilterClassTooltip", "Filter by {0}"), InClass->GetDisplayNameText())) , FilterIconName(FSlateIconFinder::FindIconForClass(InClass).GetStyleName()) , bIsClassFilter(true) , bActiveByDefault(bActiveByDefault)
242 Объявляет — using namespace UE::Editor::DataStorage::Queries;
243 Вызывает FilterQuery.Set<TConstQueryFunction<bool>>( Queries::BuildConstQueryFunction<bool>([InClass](TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementClassTypeInfoColumn> TypeInfoColumns) { Context.ForEachRow([&Result, InClass](RowHandle Row, const FTypedElementClassTypeInfoColumn& TypeInfoColumn) { Result.Add(Row, TypeInfoColumn.TypeInfo->IsChildOf(InClass)); }, TypeInfoColumns); }))
```

<a id="sym-240229"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase::__anon8b9d2d450102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 245 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase::__anon8b9d2d450102(TConstQueryContext<RowBatchInfo> Context, TResult<bool>& Result, TConstBatch<FTypedElementClassTypeInfoColumn> TypeInfoColumns)
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — [InClass]
246 Вызывает Context.ForEachRow([&Result, InClass](RowHandle Row, const FTypedElementClassTypeInfoColumn& TypeInfoColumn) { Result.Add(Row, TypeInfoColumn.TypeInfo->IsChildOf(InClass)); }, TypeInfoColumns)
```

<a id="sym-240230"></a>

## UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase::__anon8b9d2d450102::__anon8b9d2d450202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 247 · function

```
UE::Editor::DataStorage::FTedsFilterBase::FTedsFilterBase::__anon8b9d2d450102::__anon8b9d2d450202(RowHandle Row, const FTypedElementClassTypeInfoColumn& TypeInfoColumn)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&Result, InClass]
248 Вызывает Result.Add(Row, TypeInfoColumn.TypeInfo->IsChildOf(InClass))
```

<a id="sym-240231"></a>

## UE::Editor::DataStorage::FTedsFilterBase::SetCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 254 · function

```
void UE::Editor::DataStorage::FTedsFilterBase::SetCategory(const TSharedPtr<FFilterCategory> & InCategory)
```

AST · строки 254–257

```
256 Записывает в FFilterBase<FilterType>::FilterCategory значение InCategory
```

<a id="sym-240232"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 260 · function

```
FString UE::Editor::DataStorage::FTedsFilterBase::GetName() const
```

Возвращает результат FilterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FilterName.ToString()
```

<a id="sym-240233"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 266 · function

```
FText UE::Editor::DataStorage::FTedsFilterBase::GetDisplayName() const
```

AST · строки 266–269

```
268 Возвращает FilterDisplayName
```

<a id="sym-240234"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetToolTipText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 272 · function

```
FText UE::Editor::DataStorage::FTedsFilterBase::GetToolTipText() const
```

AST · строки 272–275

```
274 Возвращает FilterToolTip
```

<a id="sym-240235"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 278 · function

```
FLinearColor UE::Editor::DataStorage::FTedsFilterBase::GetColor() const
```

Возвращает результат FLinearColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FLinearColor()
```

<a id="sym-240236"></a>

## UE::Editor::DataStorage::FTedsFilterBase::GetIconName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 284 · function

```
FName UE::Editor::DataStorage::FTedsFilterBase::GetIconName() const
```

AST · строки 284–287

```
286 Возвращает FilterIconName
```

<a id="sym-240237"></a>

## UE::Editor::DataStorage::FTedsFilterBase::IsInverseFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 290 · function

```
bool UE::Editor::DataStorage::FTedsFilterBase::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 290–293

```
292 Возвращает false
```

<a id="sym-240238"></a>

## UE::Editor::DataStorage::FTedsFilterBase::ModifyContextMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 296 · function

```
void UE::Editor::DataStorage::FTedsFilterBase::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 296–297

```
297 Пустое тело функции.
```

<a id="sym-240239"></a>

## UE::Editor::DataStorage::FTedsFilterBase::SaveSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 300 · function

```
void UE::Editor::DataStorage::FTedsFilterBase::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 300–301

```
301 Пустое тело функции.
```

<a id="sym-240240"></a>

## UE::Editor::DataStorage::FTedsFilterBase::LoadSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsFilter.inl, строка 304 · function

```
void UE::Editor::DataStorage::FTedsFilterBase::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 304–305

```
305 Пустое тело функции.
```

<a id="sym-240241"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 30 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsRowVisible,const RowHandle)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsRowVisible,const RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-240242"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::FTedsTableViewerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 32 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerColumn::FTedsTableViewerColumn(const FName & ColumnName,const IUiProvider::FWidgetConstructorPtr & InCellWidgetConstructor,const TArray<TWeakObjectPtr<const UScriptStruct>> & InMatchedColumns={},const IUiProvider::FWidgetConstructorPtr & InHeaderWidgetConstructor=nullptr,const FMetaData & MetaData=FMetaData (),const TArray<TSharedPtr<FColumnMetaData>> & ColumnMetaData={})
```

[Разбор связанной реализации](symbols-0240.md#sym-239850)

<a id="sym-240243"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::~FTedsTableViewerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 40 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerColumn::~FTedsTableViewerColumn()
```

[Разбор связанной реализации](symbols-0240.md#sym-239851)

<a id="sym-240244"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 42 · prototype

```
TSharedPtr<SWidget> UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructRowWidget(RowHandle InRowHandle,TFunction<void (ICoreProvider &,const RowHandle &)> WidgetRowSetupDelegate=nullptr) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239852)

<a id="sym-240245"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructHeaderRowColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 45 · prototype

```
SHeaderRow::FColumn::FArguments UE::Editor::DataStorage::FTedsTableViewerColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0240.md#sym-239853)

<a id="sym-240246"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 47 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::Tick()
```

[Разбор связанной реализации](symbols-0240.md#sym-239854)

<a id="sym-240247"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetIsRowVisibleDelegate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 49 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetIsRowVisibleDelegate(FIsRowVisible InIsRowVisibleDelegate)
```

[Разбор связанной реализации](symbols-0240.md#sym-239855)

<a id="sym-240248"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetColumnName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 52 · prototype

```
FName UE::Editor::DataStorage::FTedsTableViewerColumn::GetColumnName() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239870)

<a id="sym-240249"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetMatchedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 54 · prototype

```
TConstArrayView<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::FTedsTableViewerColumn::GetMatchedColumns() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239871)

<a id="sym-240250"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 56 · prototype

```
ICoreProvider * UE::Editor::DataStorage::FTedsTableViewerColumn::GetStorage() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239872)

<a id="sym-240251"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_FourParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 59 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_FourParams(FOnSort,FName ColumnName,TSharedPtr<const FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSort,FName ColumnName,TSharedPtr<const FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-240252"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_RetVal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 62 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerColumn::DECLARE_DELEGATE_RetVal(bool,FIsSorting)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsSorting). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-240253"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::OnGetSearchStringCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 70 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::OnGetSearchStringCallback(const RowHandle & InRowHandle,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-0240.md#sym-239856)

<a id="sym-240254"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetInitialSortMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 71 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetInitialSortMode(EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0240.md#sym-239858)

<a id="sym-240255"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::SetSortDelegates

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 72 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::SetSortDelegates(FSortHandler InSortDelegates)
```

[Разбор связанной реализации](symbols-0240.md#sym-239859)

<a id="sym-240256"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::HasSortInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 73 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::HasSortInfo() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239857)

<a id="sym-240257"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::ClearSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 74 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::ClearSort()
```

[Разбор связанной реализации](symbols-0240.md#sym-239860)

<a id="sym-240258"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::OnSortCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 75 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::OnSortCallback(EColumnSortPriority::Type InSortPriority,const FName & InColumnId,EColumnSortMode::Type InSortDirection)
```

[Разбор связанной реализации](symbols-0240.md#sym-239878)

<a id="sym-240259"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 76 · prototype

```
FComboMetaDataView<FGenericMetaDataView,FColumnsMetaDataView> UE::Editor::DataStorage::FTedsTableViewerColumn::GetMetaData() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239869)

<a id="sym-240260"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 80 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::RegisterQueries()
```

[Разбор связанной реализации](symbols-0240.md#sym-239861)

<a id="sym-240261"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UnRegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 81 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::UnRegisterQueries()
```

[Разбор связанной реализации](symbols-0240.md#sym-239864)

<a id="sym-240262"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 82 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::IsRowVisible(const RowHandle InRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239865)

<a id="sym-240263"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 83 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerColumn::UpdateWidgets()
```

[Разбор связанной реализации](symbols-0240.md#sym-239866)

<a id="sym-240264"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortMode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 87 · prototype

```
EColumnSortMode::Type UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortMode() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239873)

<a id="sym-240265"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortPriority

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 88 · prototype

```
EColumnSortPriority::Type UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortPriority() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239874)

<a id="sym-240266"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 89 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerColumn::IsSorting() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239875)

<a id="sym-240267"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortTextVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 90 · prototype

```
EVisibility UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortTextVisibility() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239876)

<a id="sym-240268"></a>

## UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerColumn.h, строка 91 · prototype

```
FText UE::Editor::DataStorage::FTedsTableViewerColumn::GetSortText() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239877)

<a id="sym-240269"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 38 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerModel::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsItemVisible,TableViewerItemPtr)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsItemVisible,TableViewerItemPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-240270"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 39 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerModel::DECLARE_MULTICAST_DELEGATE(FOnModelChanged)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModelChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-240271"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::FTedsTableViewerModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 54 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerModel::FTedsTableViewerModel(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0240.md#sym-239879)

<a id="sym-240272"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::~FTedsTableViewerModel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 56 · prototype

```
UE::Editor::DataStorage::FTedsTableViewerModel::~FTedsTableViewerModel()
```

[Разбор связанной реализации](symbols-0240.md#sym-239880)

<a id="sym-240273"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetItems

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 59 · prototype

```
const TArray<TableViewerItemPtr> & UE::Editor::DataStorage::FTedsTableViewerModel::GetItems() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239887)

Комментарий исходника

```
Get the items this table viewer is viewing
```

<a id="sym-240274"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetRowCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 62 · prototype

```
uint64 UE::Editor::DataStorage::FTedsTableViewerModel::GetRowCount() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239888)

Комментарий исходника

```
Get the number of rows currently being observed
```

<a id="sym-240275"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnCount

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 65 · prototype

```
uint64 UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnCount() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239889)

Комментарий исходника

```
Get the number of columns being displayed
```

<a id="sym-240276"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 68 · prototype

```
TSharedPtr<FTedsTableViewerColumn> UE::Editor::DataStorage::FTedsTableViewerModel::GetColumn(const FName & ColumnName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239890)

Комментарий исходника

```
Get a specific column that the table viewer is displaying by name
```

<a id="sym-240277"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 71 · prototype

```
int32 UE::Editor::DataStorage::FTedsTableViewerModel::GetColumnIndex(const FName & ColumnName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239892)

Комментарий исходника

```
Get the index of a column by name (INDEX_NONE if column doesn't exist)
```

<a id="sym-240278"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::ForEachColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 74 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::ForEachColumn(const TFunctionRef<void (const TSharedRef<FTedsTableViewerColumn> &)> & Delegate) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239894)

Комментарий исходника

```
Execute a delegate for each column in the model
```

<a id="sym-240279"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetOnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 77 · prototype

```
FOnModelChanged & UE::Editor::DataStorage::FTedsTableViewerModel::GetOnModelChanged()
```

[Разбор связанной реализации](symbols-0240.md#sym-239895)

Комментарий исходника

```
Delegate when the item list changes
```

<a id="sym-240280"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 80 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::SetQueryStack(const TSharedPtr<QueryStack::IRowNode> & InRowQueryStack,bool bUpdateExecutor=true)
```

[Разбор связанной реализации](symbols-0240.md#sym-239896)

Комментарий исходника

```
Clear the current QueryStack being displayed, set it to the given node, and recreate the sorting nodes
```

<a id="sym-240281"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 83 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

[Разбор связанной реализации](symbols-0240.md#sym-239898)

Комментарий исходника

```
Clear the current list of columns being displayed and set it to the given list
```

<a id="sym-240282"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 86 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0240.md#sym-239899)

Комментарий исходника

```
Add a custom row widget to display in the table viewer, that doesn't necessarily map to a Teds column
```

<a id="sym-240283"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageInterface

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 88 · prototype

```
ICoreProvider * UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageInterface() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239900)

<a id="sym-240284"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageUiProvider

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 90 · prototype

```
IUiProvider * UE::Editor::DataStorage::FTedsTableViewerModel::GetDataStorageUiProvider() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239901)

<a id="sym-240285"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetRowNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 93 · prototype

```
TSharedPtr<QueryStack::IRowNode> UE::Editor::DataStorage::FTedsTableViewerModel::GetRowNode() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239882)

Комментарий исходника

```
Get the bottom-most row node used in the query stack for this model
```

<a id="sym-240286"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GetPrimaryColumnName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 96 · prototype

```
FName UE::Editor::DataStorage::FTedsTableViewerModel::GetPrimaryColumnName() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239883)

Комментарий исходника

```
The FName of the primary UI column (matches the column name in the underlying slate widgets)
```

<a id="sym-240287"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 101 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::GenerateColumns()
```

[Разбор связанной реализации](symbols-0240.md#sym-239902)

Комментарий исходника

```
Generate the actual columns to display in the UI using TEDS UI
```

<a id="sym-240288"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::IsRowVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 104 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::IsRowVisible(RowHandle InRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239904)

Комментарий исходника

```
Check if the given row is currently visible in the UI
```

<a id="sym-240289"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::OnSort

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 106 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::OnSort(FName ColumnName,TSharedPtr<const FColumnSorterInterface> ColumnSorter,EColumnSortMode::Type Direction,EColumnSortPriority::Type Priority)
```

[Разбор связанной реализации](symbols-0240.md#sym-239905)

<a id="sym-240290"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::IsSorting

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 108 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::IsSorting() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239906)

<a id="sym-240291"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 110 · prototype

```
bool UE::Editor::DataStorage::FTedsTableViewerModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0240.md#sym-239886)

<a id="sym-240292"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::Refresh

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 112 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::Refresh()
```

[Разбор связанной реализации](symbols-0240.md#sym-239881)

<a id="sym-240293"></a>

## UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerModel.h, строка 114 · prototype

```
void UE::Editor::DataStorage::FTedsTableViewerModel::ValidateRequestedColumns()
```

[Разбор связанной реализации](symbols-0240.md#sym-239884)

<a id="sym-240294"></a>

## UE::Editor::DataStorage::TableViewerUtils::DECLARE_DELEGATE_ThreeParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 27 · prototype

```
UE::Editor::DataStorage::TableViewerUtils::DECLARE_DELEGATE_ThreeParams(FGetTableViewerRowMapping,const FName &,const RowHandle,FMapKey &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetTableViewerRowMapping,const FName &,const RowHandle,FMapKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-240295"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 29 · prototype

```
FName UE::Editor::DataStorage::TableViewerUtils::GetWidgetTableName()
```

[Разбор связанной реализации](symbols-0240.md#sym-239910)

<a id="sym-240296"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetWidgetHierarchyName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 33 · prototype

```
FName UE::Editor::DataStorage::TableViewerUtils::GetWidgetHierarchyName()
```

[Разбор связанной реализации](symbols-0240.md#sym-239911)

Комментарий исходника

```
Get the name of the widget hierarchy for table viewer widgets
This hierarchy currently contains the relationship between the row containing the table viewer itself and individual cell widgets in that table viewer
```

<a id="sym-240297"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetRowWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 35 · prototype

```
FName UE::Editor::DataStorage::TableViewerUtils::GetRowWidgetTableName()
```

[Разбор связанной реализации](symbols-0240.md#sym-239912)

<a id="sym-240298"></a>

## UE::Editor::DataStorage::TableViewerUtils::FindLongestMatchingName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 38 · prototype

```
FName UE::Editor::DataStorage::TableViewerUtils::FindLongestMatchingName(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,int32 DefaultNameIndex)
```

[Разбор связанной реализации](symbols-0240.md#sym-239913)

Комментарий исходника

```
Find the longest matching common column name given a list of columns
```

<a id="sym-240299"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 41 · prototype

```
IUiProvider::FWidgetConstructorPtr UE::Editor::DataStorage::TableViewerUtils::CreateHeaderWidgetConstructor(IUiProvider & StorageUi,const FMetaDataView & InMetaData,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,RowHandle PurposeRow)
```

[Разбор связанной реализации](symbols-0240.md#sym-239915)

Комментарий исходника

```
Create a header widget constructor for the given columns
```

<a id="sym-240300"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateVerifiedColumnTypeArray

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 45 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::TableViewerUtils::CreateVerifiedColumnTypeArray(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes)
```

[Разбор связанной реализации](symbols-0240.md#sym-239914)

Комментарий исходника

```
Create a copy of the provided column types array after discarding invalid entries
```

<a id="sym-240301"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetIconForRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 48 · prototype

```
const FSlateBrush * UE::Editor::DataStorage::TableViewerUtils::GetIconForRow(ICoreProvider * DataStorage,RowHandle Row)
```

[Разбор связанной реализации](symbols-0240.md#sym-239917)

Комментарий исходника

```
Scans the row for columns and tries to find the best matching icon.
```

<a id="sym-240302"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 51 · prototype

```
void UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey(const FName & InHierarchyIdentifier,const TableViewerItemPtr InItem,FMapKey & OutMapKey)
```

[Разбор связанной реализации](symbols-0240.md#sym-239919)

Комментарий исходника

```
Creates the default Row Map Key for the Table Row UI Rows
```

<a id="sym-240303"></a>

## UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 54 · prototype

```
void UE::Editor::DataStorage::TableViewerUtils::CreateRowMappingKey(const FName & InHierarchyIdentifier,const RowHandle InItem,FMapKey & OutMapKey)
```

[Разбор связанной реализации](symbols-0240.md#sym-239920)

Комментарий исходника

```
Creates the default Row Map Key for the Table Row UI Rows from the RowHandle directly
```

<a id="sym-240304"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetTableViewerRowUiRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 57 · prototype

```
RowHandle UE::Editor::DataStorage::TableViewerUtils::GetTableViewerRowUiRow(const ICoreProvider * DataStorage,const RowHandle ChildWidgetRow)
```

[Разбор связанной реализации](symbols-0240.md#sym-239921)

Комментарий исходника

```
Walks up the UI Widget Hierarchy until finding the row with the FTableViewerRowTag
```

<a id="sym-240305"></a>

## UE::Editor::DataStorage::TableViewerUtils::GetTableViewerUiRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 60 · prototype

```
RowHandle UE::Editor::DataStorage::TableViewerUtils::GetTableViewerUiRow(const ICoreProvider * DataStorage,const RowHandle ChildWidgetRow)
```

[Разбор связанной реализации](symbols-0240.md#sym-239922)

Комментарий исходника

```
Walks up the UI Widget Hierarchy until finding the row with the FTableViewerTag
```

<a id="sym-240306"></a>

## UE::Editor::DataStorage::TableViewerUtils::RemoveAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 63 · prototype

```
void UE::Editor::DataStorage::TableViewerUtils::RemoveAllTableViewerUIRows(ICoreProvider * DataStorage,const RowHandle TableViewerRowHandle)
```

[Разбор связанной реализации](symbols-0240.md#sym-239925)

Комментарий исходника

```
Finds all the UI Rows for the provided TableViewer and removes the rows
```

<a id="sym-240307"></a>

## UE::Editor::DataStorage::TableViewerUtils::DeactivateAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 66 · prototype

```
void UE::Editor::DataStorage::TableViewerUtils::DeactivateAllTableViewerUIRows(ICoreProvider * DataStorage,const RowHandle TableViewerRowHandle)
```

[Разбор связанной реализации](symbols-0240.md#sym-239926)

Комментарий исходника

```
Finds all the UI Rows for the provided TableViewer and deactivates them (adds the FTedsTableViewerInactiveRowTag)
```

<a id="sym-240308"></a>

## UE::Editor::DataStorage::TableViewerUtils::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 69 · prototype

```
void UE::Editor::DataStorage::TableViewerUtils::InitializeAllTableViewerUIRows(ICoreProvider * DataStorage,const TArray<TableViewerItemPtr> & Items,const FGetTableViewerRowMapping & GetTableViewerRowMapping,const FName & TableViewerIdentifier,const RowHandle TableViewerRowHandle,const bool bAddHierarchyTags=false)
```

[Разбор связанной реализации](symbols-0240.md#sym-239927)

Комментарий исходника

```
Initializes all rows on a TableViewer for a QueryStack
```

<a id="sym-240309"></a>

## UTedsTableViewerFactory::~UTedsTableViewerFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 80 · prototype

```
UTedsTableViewerFactory::~UTedsTableViewerFactory()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240310"></a>

## UTedsTableViewerFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 82 · prototype

```
void UTedsTableViewerFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239928)

<a id="sym-240311"></a>

## UTedsTableViewerFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 83 · prototype

```
void UTedsTableViewerFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239931)

<a id="sym-240312"></a>

## UTedsTableViewerFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TedsTableViewerUtils.h, строка 84 · prototype

```
void UTedsTableViewerFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0240.md#sym-239932)

<a id="sym-240313"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 24 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<FTedsRowHandle> &,TSet<FTedsRowHandle> &,TMap<const U *,FTedsRowHandle> &)
```

AST · строки 24–29

```
28 Пустое тело функции.
```

<a id="sym-240314"></a>

## TListTypeTraits::IsPtrValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 31 · function

```
bool TListTypeTraits::IsPtrValid(const FTedsRowHandle & InPtr)
```

Результат определяет оператор != для левого операнда InPtr и правого операнда UE::Editor::DataStorage::InvalidRowHandle.

AST · строки 31–34

```
33 Возвращает InPtr != UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-240315"></a>

## TListTypeTraits::ResetPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 36 · function

```
void TListTypeTraits::ResetPtr(FTedsRowHandle & InPtr)
```

Выполняет присваивание InPtr из UE::Editor::DataStorage::InvalidRowHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в InPtr значение UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-240316"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 41 · function

```
FTedsRowHandle TListTypeTraits::MakeNullPtr()
```

AST · строки 41–45

```
43 Объявляет — static FTedsRowHandle InvalidRowHandle{ .RowHandle = UE::Editor::DataStorage::InvalidRowHandle };
44 Возвращает InvalidRowHandle
```

<a id="sym-240317"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 47 · function

```
FTedsRowHandle TListTypeTraits::NullableItemTypeConvertToItemType(const FTedsRowHandle & InPtr)
```

AST · строки 47–50

```
49 Возвращает InPtr
```

<a id="sym-240318"></a>

## TListTypeTraits::DebugDump

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 52 · function

```
FString TListTypeTraits::DebugDump(FTedsRowHandle InPtr)
```

AST · строки 52–55

```
54 Возвращает FString::Printf(TEXT("%llu"), InPtr.RowHandle)
```

<a id="sym-240319"></a>

## TListTypeTraits::AddReferencedObjects

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 84 · function

```
void TListTypeTraits::AddReferencedObjects(FReferenceCollector &,TArray<FTedsTableHandle> &,TSet<FTedsTableHandle> &,TMap<const U *,FTedsTableHandle> &)
```

AST · строки 84–89

```
88 Пустое тело функции.
```

<a id="sym-240320"></a>

## TListTypeTraits::IsPtrValid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 91 · function

```
bool TListTypeTraits::IsPtrValid(const FTedsTableHandle & InPtr)
```

Результат определяет оператор != для левого операнда InPtr и правого операнда UE::Editor::DataStorage::InvalidTableHandle.

AST · строки 91–94

```
93 Возвращает InPtr != UE::Editor::DataStorage::InvalidTableHandle
```

<a id="sym-240321"></a>

## TListTypeTraits::ResetPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 96 · function

```
void TListTypeTraits::ResetPtr(FTedsTableHandle & InPtr)
```

Выполняет присваивание InPtr из UE::Editor::DataStorage::InvalidTableHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в InPtr значение UE::Editor::DataStorage::InvalidTableHandle
```

<a id="sym-240322"></a>

## TListTypeTraits::MakeNullPtr

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 101 · function

```
FTedsTableHandle TListTypeTraits::MakeNullPtr()
```

AST · строки 101–105

```
103 Объявляет — static FTedsTableHandle InvalidTableHandle{ .TableHandle = UE::Editor::DataStorage::InvalidTableHandle };
104 Возвращает InvalidTableHandle
```

<a id="sym-240323"></a>

## TListTypeTraits::NullableItemTypeConvertToItemType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 107 · function

```
FTedsTableHandle TListTypeTraits::NullableItemTypeConvertToItemType(const FTedsTableHandle & InPtr)
```

AST · строки 107–110

```
109 Возвращает InPtr
```

<a id="sym-240324"></a>

## TListTypeTraits::DebugDump

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/TypedElementUITypes.h, строка 112 · function

```
FString TListTypeTraits::DebugDump(FTedsTableHandle InPtr)
```

AST · строки 112–115

```
114 Возвращает FString::Printf(TEXT("%llu"), InPtr.TableHandle)
```

<a id="sym-240325"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::FTedsCompositeHierarchyViewerOption

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 34 · prototype

```
UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::FTedsCompositeHierarchyViewerOption(const FText & InSettingTitle,const FText & InSettingTitleToolTip,EOptionCategories InOptionCategory,bool bInActive)
```

[Разбор связанной реализации](symbols-0240.md#sym-239933)

<a id="sym-240326"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::IsActive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 36 · prototype

```
bool UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::IsActive() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239934)

<a id="sym-240327"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::ToggleIsActive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 38 · prototype

```
void UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::ToggleIsActive()
```

[Разбор связанной реализации](symbols-0240.md#sym-239935)

<a id="sym-240328"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::AddMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 40 · prototype

```
void UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::AddMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0240.md#sym-239936)

<a id="sym-240329"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::GetCategory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 42 · prototype

```
EOptionCategories UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::GetCategory() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239937)

<a id="sym-240330"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::DECLARE_EVENT_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 44 · prototype

```
UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::DECLARE_EVENT_OneParam(FTedsCompositeHierarchyViewerOption,FOnToggle,bool)
```

Явное объявление · строки 44–44

```
Объявляет событие. Аргументы объявления — (FTedsCompositeHierarchyViewerOption,FOnToggle,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-240331"></a>

## UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::OnToggle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 45 · function

```
FOnToggle & UE::Editor::DataStorage::FTedsCompositeHierarchyViewerOption::OnToggle()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnToggleEvent
```

<a id="sym-240332"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 75 · function

```
UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SLATE_BEGIN_ARGS(STedsCompositeHierarchyViewer)
```

AST · строки 75–83

```
76 Инициализирует — : _HierarchyViewerArgs() , _EnableSearching(true) , _EnableFiltering(true) , _EnableSettings(true) , _UseSectionsForCategories(false) , _ShowFilteredParentHierarchy(true)
82 Пустое тело функции.
```

<a id="sym-240333"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 116 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

[Разбор связанной реализации](symbols-0240.md#sym-239940)

Комментарий исходника

```
Clear the current QueryStack being displayed, set it to the given node, and recreate the sorting nodes
```

<a id="sym-240334"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 120 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::Construct(const FArguments & InArgs,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyInterface)
```

[Разбор связанной реализации](symbols-0240.md#sym-239938)

<a id="sym-240335"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 123 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

[Разбор связанной реализации](symbols-0240.md#sym-239941)

Комментарий исходника

```
Clear the current list of columns being displayed and set it to the given list
```

<a id="sym-240336"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 126 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

[Разбор связанной реализации](symbols-0240.md#sym-239942)

Комментарий исходника

```
Sets the TableViewer/Hierarchy Identifier (Can be used in case data is dynamic and created post widget init)
```

<a id="sym-240337"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 130 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0240.md#sym-239943)

Комментарий исходника

```
Add a custom per-row widget to the table viewer (that doesn't necessarily map to a TEDS column)
This means a new column for the table viewer
```

<a id="sym-240338"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 133 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239944)

Комментарий исходника

```
Execute the given callback for each row that is selected in the table viewer
```

<a id="sym-240339"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 136 · prototype

```
RowHandle UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetWidgetRowHandle() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239945)

Комментарий исходника

```
Get the row handle for the widget row the table viewer's contents are stored in
```

<a id="sym-240340"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 139 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239946)

Комментарий исходника

```
Select the given row in the table viewer
```

<a id="sym-240341"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 142 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ScrollIntoView(RowHandle Row) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239947)

Комментарий исходника

```
Scroll the given row into view in the table viewer
```

<a id="sym-240342"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 144 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ClearSelection() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239948)

<a id="sym-240343"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 146 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AsWidget()
```

[Разбор связанной реализации](symbols-0240.md#sym-239949)

<a id="sym-240344"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 148 · prototype

```
bool UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelected(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239950)

<a id="sym-240345"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 150 · prototype

```
bool UE::Editor::DataStorage::STedsCompositeHierarchyViewer::IsSelectedExclusively(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239951)

<a id="sym-240346"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 152 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilter(const TSharedPtr<FTedsFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239952)

<a id="sym-240347"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 154 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239953)

<a id="sym-240348"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 156 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteFilter(const FName & InFilterName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239954)

<a id="sym-240349"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteAllFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 158 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::DeleteAllFilters() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239955)

<a id="sym-240350"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetCommonFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 160 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetCommonFilters(const TArray<FName> & InFilters) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239956)

<a id="sym-240351"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ReplaceFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 162 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ReplaceFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters,const bool bPersistFilterStates=true) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239957)

<a id="sym-240352"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 165 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandAll() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239958)

Комментарий исходника

```
Recursively Expand all rows currently present in the viewer
```

<a id="sym-240353"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::CollapseAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 168 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::CollapseAll() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239959)

Комментарий исходника

```
Recursively Collapse all rows currently present in the viewer
```

<a id="sym-240354"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandWithParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 171 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::ExpandWithParents(RowHandle Row)
```

[Разбор связанной реализации](symbols-0240.md#sym-239960)

Комментарий исходника

```
Expand this row, and all its parents
```

<a id="sym-240355"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleShowFilteredParentHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 174 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleShowFilteredParentHierarchy()
```

[Разбор связанной реализации](symbols-0240.md#sym-239964)

Комментарий исходника

```
Menu actions
```

<a id="sym-240356"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleExpandNewRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 175 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::OnToggleExpandNewRows()
```

[Разбор связанной реализации](symbols-0240.md#sym-239965)

<a id="sym-240357"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 178 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

[Разбор связанной реализации](symbols-0240.md#sym-239961)

Комментарий исходника

```
Set a handler that this viewer will forward its drop operations to.
```

<a id="sym-240358"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilteredParentRowsToQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 181 · prototype

```
void UE::Editor::DataStorage::STedsCompositeHierarchyViewer::AddFilteredParentRowsToQueryStack(TSharedPtr<QueryStack::IRowNode> * QueryStack,const TSharedPtr<IHierarchyViewerDataInterface> & HierarchyInterface)
```

[Разбор связанной реализации](symbols-0240.md#sym-239962)

<a id="sym-240359"></a>

## UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetSettingsButtonContent

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/Composite/STedsCompositeHierarchyViewer.h, строка 184 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsCompositeHierarchyViewer::GetSettingsButtonContent()
```

[Разбор связанной реализации](symbols-0240.md#sym-239963)

Комментарий исходника

```
Build a menu of Toggle Buttons from the ShowOptions objects
```

<a id="sym-240360"></a>

## URowForeignKeyWidgetFactory::~URowForeignKeyWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 31 · prototype

```
URowForeignKeyWidgetFactory::~URowForeignKeyWidgetFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240361"></a>

## URowForeignKeyWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 33 · prototype

```
UE_API void URowForeignKeyWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239971)

<a id="sym-240362"></a>

## URowForeignKeyWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 36 · prototype

```
UE_API void URowForeignKeyWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239972)

<a id="sym-240363"></a>

## FRowForeignKeyWidgetConstructor::FRowForeignKeyWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 46 · prototype

```
UE_API FRowForeignKeyWidgetConstructor::FRowForeignKeyWidgetConstructor()
```

[Разбор связанной реализации](symbols-0240.md#sym-239973)

<a id="sym-240364"></a>

## FRowForeignKeyWidgetConstructor::~FRowForeignKeyWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 47 · prototype

```
FRowForeignKeyWidgetConstructor::~FRowForeignKeyWidgetConstructor()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240365"></a>

## FRowForeignKeyWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 50 · prototype

```
UE_API TSharedPtr<SWidget> FRowForeignKeyWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239974)

<a id="sym-240366"></a>

## FRowForeignKeyWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 51 · prototype

```
UE_API bool FRowForeignKeyWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0240.md#sym-239975)

<a id="sym-240367"></a>

## FRowForeignKeyWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowForeignKeyWidget.h, строка 57 · prototype

```
UE_API FText FRowForeignKeyWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239976)

<a id="sym-240368"></a>

## UE::Editor::DataStorage::FRowHandleSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 25 · prototype

```
int32 UE::Editor::DataStorage::FRowHandleSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239977)

<a id="sym-240369"></a>

## UE::Editor::DataStorage::FRowHandleSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 26 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FRowHandleSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239978)

<a id="sym-240370"></a>

## UE::Editor::DataStorage::FRowHandleSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 27 · prototype

```
ESortType UE::Editor::DataStorage::FRowHandleSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239979)

<a id="sym-240371"></a>

## UE::Editor::DataStorage::FRowHandleSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 28 · prototype

```
FText UE::Editor::DataStorage::FRowHandleSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0240.md#sym-239980)

<a id="sym-240372"></a>

## URowHandleWidgetFactory::~URowHandleWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 38 · prototype

```
URowHandleWidgetFactory::~URowHandleWidgetFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240373"></a>

## URowHandleWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 40 · prototype

```
UE_API void URowHandleWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239981)

<a id="sym-240374"></a>

## URowHandleWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 43 · prototype

```
UE_API void URowHandleWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239982)

<a id="sym-240375"></a>

## FRowHandleWidgetConstructor::FRowHandleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 53 · prototype

```
UE_API FRowHandleWidgetConstructor::FRowHandleWidgetConstructor()
```

[Разбор связанной реализации](symbols-0240.md#sym-239983)

<a id="sym-240376"></a>

## FRowHandleWidgetConstructor::~FRowHandleWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 54 · prototype

```
FRowHandleWidgetConstructor::~FRowHandleWidgetConstructor()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240377"></a>

## FRowHandleWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 57 · prototype

```
UE_API TSharedPtr<SWidget> FRowHandleWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239984)

<a id="sym-240378"></a>

## FRowHandleWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 58 · prototype

```
UE_API bool FRowHandleWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0240.md#sym-239985)

<a id="sym-240379"></a>

## FRowHandleWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 64 · prototype

```
UE_API FText FRowHandleWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row=UE::Editor::DataStorage::InvalidRowHandle) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239986)

<a id="sym-240380"></a>

## FRowHandleWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/RowHandleWidget.h, строка 67 · prototype

```
UE_API TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FRowHandleWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0240.md#sym-239987)

<a id="sym-240381"></a>

## UE::Editor::DataStorage::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 19 · prototype

```
UE::Editor::DataStorage::DECLARE_DELEGATE_OneParam(FOnRelatedRowSelected,RowHandle)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRelatedRowSelected,RowHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-240382"></a>

## UE::Editor::DataStorage::FRowDetailsItem::IsRelationItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 39 · function

```
bool UE::Editor::DataStorage::FRowDetailsItem::IsRelationItem() const
```

Результат определяет оператор != для левого операнда RelatedRow и правого операнда InvalidRowHandle.

AST · строки 39–39

```
39 Возвращает RelatedRow != InvalidRowHandle
```

<a id="sym-240383"></a>

## UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 42 · prototype

```
UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem(const FName & InItemName,const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumnTypes,IUiProvider::FWidgetConstructorPtr InWidgetConstructor,RowHandle InRow)
```

[Разбор связанной реализации](symbols-0241.md#sym-240004)

Комментарий исходника

```
Constructor for column items
```

<a id="sym-240384"></a>

## UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 46 · prototype

```
UE::Editor::DataStorage::FRowDetailsItem::FRowDetailsItem(const FName & InRelationName,RowHandle InRow,RowHandle InRelatedRow)
```

[Разбор связанной реализации](symbols-0241.md#sym-240005)

Комментарий исходника

```
Constructor for relation items
```

<a id="sym-240385"></a>

## UE::Editor::DataStorage::SRowDetails::~SRowDetails

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 58 · prototype

```
UE::Editor::DataStorage::SRowDetails::~SRowDetails()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240386"></a>

## UE::Editor::DataStorage::SRowDetails::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 60 · function

```
UE::Editor::DataStorage::SRowDetails::SLATE_BEGIN_ARGS(SRowDetails)
```

AST · строки 60–64

```
61 Инициализирует — : _ShowUnpopulatedColumns(false) , _ShowAllDetails(true) , _SelectionMode(ESelectionMode::Multi)
64 Пустое тело функции.
```

<a id="sym-240387"></a>

## UE::Editor::DataStorage::SRowDetails::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 67 · prototype

```
UE::Editor::DataStorage::SRowDetails::SLATE_ARGUMENT(TArray<TWeakObjectPtr<const UScriptStruct>>,Columns)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
List of Columns to show in order. Leave blank to automatically find all matching columns.
```

<a id="sym-240388"></a>

## UE::Editor::DataStorage::SRowDetails::SetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 98 · prototype

```
UE_API void UE::Editor::DataStorage::SRowDetails::SetRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0240.md#sym-239990)

Комментарий исходника

```
Set the row to view
```

<a id="sym-240389"></a>

## UE::Editor::DataStorage::SRowDetails::ClearRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 101 · prototype

```
UE_API void UE::Editor::DataStorage::SRowDetails::ClearRow()
```

[Разбор связанной реализации](symbols-0240.md#sym-239996)

Комментарий исходника

```
Clear the row to view
```

<a id="sym-240390"></a>

## UE::Editor::DataStorage::SRowDetails::NotifyRelatedRowSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 104 · prototype

```
UE_API void UE::Editor::DataStorage::SRowDetails::NotifyRelatedRowSelected(RowHandle Row)
```

[Разбор связанной реализации](symbols-0241.md#sym-240003)

Комментарий исходника

```
Called by SRowDetailsRow to fire the OnRelatedRowSelected delegate
```

<a id="sym-240391"></a>

## UE::Editor::DataStorage::SRowDetails::GetDataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 106 · function

```
ICoreProvider * UE::Editor::DataStorage::SRowDetails::GetDataStorage() const
```

AST · строки 106–106

```
106 Возвращает DataStorage
```

<a id="sym-240392"></a>

## UE::Editor::DataStorage::SRowDetails::GetDataStorageUi

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 107 · function

```
IUiProvider * UE::Editor::DataStorage::SRowDetails::GetDataStorageUi() const
```

AST · строки 107–107

```
107 Возвращает DataStorageUi
```

<a id="sym-240393"></a>

## UE::Editor::DataStorage::SRowDetails::GetNameMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 108 · function

```
const TSharedPtr<FMetaData> & UE::Editor::DataStorage::SRowDetails::GetNameMetaData() const
```

Границы Ctags · строки 108–108

```
108 Возвращает NameMetaData
```

<a id="sym-240394"></a>

## UE::Editor::DataStorage::SRowDetails::GetDataMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 109 · function

```
const TSharedPtr<FMetaData> & UE::Editor::DataStorage::SRowDetails::GetDataMetaData() const
```

Границы Ctags · строки 109–109

```
109 Возвращает DataMetaData
```

<a id="sym-240395"></a>

## UE::Editor::DataStorage::SRowDetails::GetColumnMetaData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 110 · function

```
const TArray<TSharedPtr<FColumnMetaData>> & UE::Editor::DataStorage::SRowDetails::GetColumnMetaData() const
```

Границы Ctags · строки 110–110

```
110 Возвращает ColumnMetaData
```

<a id="sym-240396"></a>

## UE::Editor::DataStorage::SRowDetails::CreateRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 113 · prototype

```
UE_API TSharedRef<ITableRow> UE::Editor::DataStorage::SRowDetails::CreateRow(RowDetailsItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0240.md#sym-239997)

<a id="sym-240397"></a>

## UE::Editor::DataStorage::SRowDetails::HasItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 114 · prototype

```
bool UE::Editor::DataStorage::SRowDetails::HasItem(const FName & ItemName) const
```

[Разбор связанной реализации](symbols-0240.md#sym-239998)

<a id="sym-240398"></a>

## UE::Editor::DataStorage::SRowDetailsRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 139 · function

```
UE::Editor::DataStorage::SRowDetailsRow::SLATE_BEGIN_ARGS(SRowDetailsRow)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-240399"></a>

## UE::Editor::DataStorage::SRowDetailsRow::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 141 · prototype

```
UE::Editor::DataStorage::SRowDetailsRow::SLATE_ARGUMENT(RowDetailsItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-240400"></a>

## UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetails.h, строка 148 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::SRowDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240001)

<a id="sym-240401"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 24 · function

```
UE::Editor::DataStorage::SRowDetailsNavigator::SLATE_BEGIN_ARGS(SRowDetailsNavigator)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-240402"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 25 · prototype

```
UE::Editor::DataStorage::SRowDetailsNavigator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-240403"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::SetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 30 · prototype

```
UE_API void UE::Editor::DataStorage::SRowDetailsNavigator::SetRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0241.md#sym-240008)

Комментарий исходника

```
Reset the stack and show details for this row.
```

<a id="sym-240404"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::ClearRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 33 · prototype

```
UE_API void UE::Editor::DataStorage::SRowDetailsNavigator::ClearRow()
```

[Разбор связанной реализации](symbols-0241.md#sym-240009)

Комментарий исходника

```
Clear everything.
```

<a id="sym-240405"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::NavigateTo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 37 · prototype

```
void UE::Editor::DataStorage::SRowDetailsNavigator::NavigateTo(RowHandle Row)
```

[Разбор связанной реализации](symbols-0241.md#sym-240010)

Комментарий исходника

```
Push a new panel for the given row.
```

<a id="sym-240406"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::OnBreadcrumbClicked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 40 · prototype

```
void UE::Editor::DataStorage::SRowDetailsNavigator::OnBreadcrumbClicked(const RowHandle & Row)
```

[Разбор связанной реализации](symbols-0241.md#sym-240011)

Комментарий исходника

```
Called when a breadcrumb is clicked; pops panels beyond that point.
```

<a id="sym-240407"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 43 · prototype

```
TSharedRef<SRowDetails> UE::Editor::DataStorage::SRowDetailsNavigator::CreatePanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240012)

Комментарий исходника

```
Create a new SRowDetails wired to NavigateTo.
```

<a id="sym-240408"></a>

## UE::Editor::DataStorage::SRowDetailsNavigator::TruncateStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/SRowDetailsNavigator.h, строка 46 · prototype

```
void UE::Editor::DataStorage::SRowDetailsNavigator::TruncateStack(int32 KeepCount)
```

[Разбор связанной реализации](symbols-0241.md#sym-240014)

Комментарий исходника

```
Remove all panels from index onward.
```

<a id="sym-240409"></a>

## UE::Editor::DataStorage::STedsFilterBar::DECLARE_DELEGATE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 34 · prototype

```
UE::Editor::DataStorage::STedsFilterBar::DECLARE_DELEGATE(FOnPostFiltersChanged)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPostFiltersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-240410"></a>

## UE::Editor::DataStorage::STedsFilterBar::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 37 · function

```
UE::Editor::DataStorage::STedsFilterBar::SLATE_BEGIN_ARGS(STedsFilterBar)
```

AST · строки 37–42

```
38 Инициализирует — : _FilterBarIdentifier(NAME_None) , _FilterBarLayout(EFilterBarLayout::Horizontal) , _FilterPillStyle(EFilterPillStyle::Basic) , _UseSectionsForCategories(false)
42 Пустое тело функции.
```

<a id="sym-240411"></a>

## UE::Editor::DataStorage::STedsFilterBar::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 45 · prototype

```
UE::Editor::DataStorage::STedsFilterBar::SLATE_ARGUMENT(FName,FilterBarIdentifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A unique identifier for this filter bar needed to enable saving settings in the config file
```

<a id="sym-240412"></a>

## UE::Editor::DataStorage::STedsFilterBar::Tick

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 80 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0241.md#sym-240016)

Комментарий исходника

```
Override tick so that filters are only recompiled once if multiple were added at once
```

<a id="sym-240413"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 83 · prototype

```
UE_API TSharedPtr<FTedsFilter> UE::Editor::DataStorage::STedsFilterBar::AddFilter(const TSharedPtr<FTedsFilter> InFilter)
```

[Разбор связанной реализации](symbols-0241.md#sym-240017)

Комментарий исходника

```
Add a new Filter to the menu post-initialization, will overwrite any filters with the same name
```

<a id="sym-240414"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 85 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::AddFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters)
```

[Разбор связанной реализации](symbols-0241.md#sym-240018)

Комментарий исходника

```
Add an array of new Filters to the menu post-initialization, will overwrite any filters with the same name
```

<a id="sym-240415"></a>

## UE::Editor::DataStorage::STedsFilterBar::DeleteFilter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 87 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::DeleteFilter(const FName & InFilterName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240019)

Комментарий исходника

```
Remove a Filter from the menu and remove any place it may be referenced
```

<a id="sym-240416"></a>

## UE::Editor::DataStorage::STedsFilterBar::DeleteAllFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 89 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::DeleteAllFilters()
```

[Разбор связанной реализации](symbols-0241.md#sym-240020)

Комментарий исходника

```
Remove all Filters from the menu and all references
```

<a id="sym-240417"></a>

## UE::Editor::DataStorage::STedsFilterBar::SetCommonFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 91 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::SetCommonFilters(const TArray<FName> & InFilters)
```

[Разбор связанной реализации](symbols-0241.md#sym-240021)

Комментарий исходника

```
Set a new array of Common filters to appear in that section
```

<a id="sym-240418"></a>

## UE::Editor::DataStorage::STedsFilterBar::ReplaceFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 97 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::ReplaceFilters(const TArray<TSharedPtr<FTedsFilter>> & InFilters,const bool bPersistFilterStates=true)
```

[Разбор связанной реализации](symbols-0241.md#sym-240022)

Комментарий исходника

```
Remove all filters and replace them with a new array of filters with an option to persist their state (is pinned & is active) for new
filters with the same FName identifier
```

<a id="sym-240419"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 100 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::AddExternalQuery(const FName & QueryName,const QueryHandle & InQueryHandle)
```

[Разбор связанной реализации](symbols-0241.md#sym-240030)

Комментарий исходника

```
Add an external query description to the FilterBar
```

<a id="sym-240420"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 101 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQuery(const FName & QueryName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240031)

<a id="sym-240421"></a>

## UE::Editor::DataStorage::STedsFilterBar::AppendExternalQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 104 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::AppendExternalQueries(DataStorage::FQueryDescription & OutQuery)
```

Комментарий исходника

```
Append all external queries into the given query description
```

<a id="sym-240422"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 107 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::AddExternalQueryFunction(const FName & QueryName,const Queries::TConstQueryFunction<bool> & InQueryFunction)
```

Комментарий исходника

```
Add an external query function to the FilterBar
```

<a id="sym-240423"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 108 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::RemoveExternalQueryFunction(const FName & QueryName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240034)

<a id="sym-240424"></a>

## UE::Editor::DataStorage::STedsFilterBar::AddClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 111 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::AddClassQueryFunction(const FName & ClassName,const Queries::TConstQueryFunction<bool> & InClassQueryFunction)
```

[Разбор связанной реализации](symbols-0241.md#sym-240035)

Комментарий исходника

```
Add an external class query function to the FilterBar (uses OR)
```

<a id="sym-240425"></a>

## UE::Editor::DataStorage::STedsFilterBar::RemoveClassQueryFunction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 112 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::RemoveClassQueryFunction(const FName & ClassName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240036)

<a id="sym-240426"></a>

## UE::Editor::DataStorage::STedsFilterBar::RecompileQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 115 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::RecompileQueries()
```

[Разбор связанной реализации](symbols-0241.md#sym-240029)

<a id="sym-240427"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateAddFilterMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 117 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::PopulateAddFilterMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0241.md#sym-240023)

<a id="sym-240428"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 118 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::PopulateCommonFilterSections(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0241.md#sym-240024)

<a id="sym-240429"></a>

## UE::Editor::DataStorage::STedsFilterBar::PopulateCustomFilters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 119 · prototype

```
UE_API void UE::Editor::DataStorage::STedsFilterBar::PopulateCustomFilters(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0241.md#sym-240026)

<a id="sym-240430"></a>

## UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsFilterBar.h, строка 122 · prototype

```
UE_API TSharedRef<SWidget> UE::Editor::DataStorage::STedsFilterBar::MakeAddFilterMenu()
```

[Разбор связанной реализации](symbols-0241.md#sym-240027)

<a id="sym-240431"></a>

## UE::Editor::DataStorage::SHierarchyViewer::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 64 · function

```
UE::Editor::DataStorage::SHierarchyViewer::DECLARE_DELEGATE_TwoParams(FOnSelectionChanged,RowHandle,ESelectInfo::Type)
```

Границы Ctags · строки 64–76

```
74 Пустое тело функции.
```

<a id="sym-240432"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 78 · prototype

```
UE::Editor::DataStorage::SHierarchyViewer::SLATE_ARGUMENT(FName,TableViewerIdentifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Unique Name of this TableViewer (Hierarchy)
```

<a id="sym-240433"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SLATE_EVENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 112 · prototype

```
UE::Editor::DataStorage::SHierarchyViewer::SLATE_EVENT(TableViewerUtils::FGetTableViewerRowMapping,GetCustomTableViewerRowMapping)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate called to define a custom row mapping for the Table Viewer Row Widget Rows
Used in cases where you need the UI Rows to persist across RowHandle changes
```

<a id="sym-240434"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 128 · prototype

```
UE::Editor::DataStorage::SHierarchyViewer::SLATE_ARGUMENT(bool,ShowWires)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Whether to show hierarchy lines visually
```

<a id="sym-240435"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SHierarchyViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 136 · prototype

```
UE::Editor::DataStorage::SHierarchyViewer::SHierarchyViewer()
```

[Разбор связанной реализации](symbols-0241.md#sym-240037)

<a id="sym-240436"></a>

## UE::Editor::DataStorage::SHierarchyViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 139 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::Construct(const FArguments & InArgs,TSharedPtr<IHierarchyViewerDataInterface> InHierarchyInterface)
```

[Разбор связанной реализации](symbols-0241.md#sym-240039)

<a id="sym-240437"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 144 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

[Разбор связанной реализации](symbols-0241.md#sym-240056)

Комментарий исходника

```
Clear the current QueryStack being displayed, set it to the given node, and recreate the sorting nodes
```

<a id="sym-240438"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 147 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

[Разбор связанной реализации](symbols-0241.md#sym-240057)

Комментарий исходника

```
Clear the current list of columns being displayed and set it to the given list
```

<a id="sym-240439"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 150 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

[Разбор связанной реализации](symbols-0241.md#sym-240058)

Комментарий исходника

```
Sets the Table Identifier (Can be used in case data is dynamic and created post widget init)
```

<a id="sym-240440"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 154 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0241.md#sym-240059)

Комментарий исходника

```
Add a custom per-row widget to the table viewer (that doesn't necessarily map to a TEDS column)
This means a new column for the hierarchy viewer
```

<a id="sym-240441"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 157 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240060)

Комментарий исходника

```
Execute the given callback for each row that is selected in the table viewer
```

<a id="sym-240442"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 160 · prototype

```
RowHandle UE::Editor::DataStorage::SHierarchyViewer::GetWidgetRowHandle() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240061)

Комментарий исходника

```
Get the row handle for the widget row the table viewer's contents are stored in
```

<a id="sym-240443"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 163 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240062)

Комментарий исходника

```
Select the given row in the table viewer
```

<a id="sym-240444"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 166 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::ScrollIntoView(RowHandle Row) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240063)

Комментарий исходника

```
Scroll the given row into view in the table viewer
```

<a id="sym-240445"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 168 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::ClearSelection() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240064)

<a id="sym-240446"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 170 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::SHierarchyViewer::AsWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240065)

<a id="sym-240447"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 173 · prototype

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsSelected(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240066)

Комментарий исходника

```
Get if a specific row is selected
```

<a id="sym-240448"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 176 · prototype

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsSelectedExclusively(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240067)

Комментарий исходника

```
Get if a specific row is selected exclusively
```

<a id="sym-240449"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ExpandAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 179 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::ExpandAll() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240068)

Комментарий исходника

```
Recursively Expand all rows currently present in the viewer
```

<a id="sym-240450"></a>

## UE::Editor::DataStorage::SHierarchyViewer::CollapseAll

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 182 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::CollapseAll() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240069)

Комментарий исходника

```
Recursively Collapse all rows currently present in the viewer
```

<a id="sym-240451"></a>

## UE::Editor::DataStorage::SHierarchyViewer::ExpandWithParents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 185 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::ExpandWithParents(RowHandle Row)
```

[Разбор связанной реализации](symbols-0241.md#sym-240070)

Комментарий исходника

```
Expand this row and all its parents
```

<a id="sym-240452"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 188 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

[Разбор связанной реализации](symbols-0241.md#sym-240071)

Комментарий исходника

```
Set a handler that this viewer will forward its drop operations to.
```

<a id="sym-240453"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetTableViewerRowMapping

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 192 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::GetTableViewerRowMapping(const FName & InTableViewerIdentifier,const RowHandle InRow,FMapKey & OutMapKey) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240073)

<a id="sym-240454"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddOrFindTableViewerUIRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 194 · prototype

```
RowHandle UE::Editor::DataStorage::SHierarchyViewer::AddOrFindTableViewerUIRow(const TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240074)

<a id="sym-240455"></a>

## UE::Editor::DataStorage::SHierarchyViewer::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 196 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::InitializeAllTableViewerUIRows() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240075)

<a id="sym-240456"></a>

## UE::Editor::DataStorage::SHierarchyViewer::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 198 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::SHierarchyViewer::MakeTableRowWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240076)

<a id="sym-240457"></a>

## UE::Editor::DataStorage::SHierarchyViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 200 · prototype

```
bool UE::Editor::DataStorage::SHierarchyViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240072)

<a id="sym-240458"></a>

## UE::Editor::DataStorage::SHierarchyViewer::CreateInternalWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 202 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::CreateInternalWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240049)

<a id="sym-240459"></a>

## UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 204 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::RefreshColumnWidgets()
```

[Разбор связанной реализации](symbols-0241.md#sym-240050)

<a id="sym-240460"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnExpansionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 206 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnExpansionChanged(TableViewerItemPtr Item,bool bExpanded) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240052)

<a id="sym-240461"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 208 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnSetExpansionRecursive(TableViewerItemPtr Item,bool bExpanded) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240053)

<a id="sym-240462"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 210 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240055)

<a id="sym-240463"></a>

## UE::Editor::DataStorage::SHierarchyViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 212 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::AddWidgetColumns()
```

[Разбор связанной реализации](symbols-0241.md#sym-240047)

<a id="sym-240464"></a>

## UE::Editor::DataStorage::SHierarchyViewer::GetParentRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 214 · prototype

```
TableViewerItemPtr UE::Editor::DataStorage::SHierarchyViewer::GetParentRow(TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240048)

<a id="sym-240465"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 216 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnModelChanged()
```

[Разбор связанной реализации](symbols-0241.md#sym-240041)

<a id="sym-240466"></a>

## UE::Editor::DataStorage::SHierarchyViewer::SetExpansionState_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 218 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::SetExpansionState_Internal(FRowHandleArrayView Rows,bool bExpanded) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240042)

<a id="sym-240467"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 221 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240043)

Комментарий исходника

```
Drag and Drop handlers
```

<a id="sym-240468"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 222 · prototype

```
FReply UE::Editor::DataStorage::SHierarchyViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240044)

<a id="sym-240469"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 223 · prototype

```
void UE::Editor::DataStorage::SHierarchyViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240045)

<a id="sym-240470"></a>

## UE::Editor::DataStorage::SHierarchyViewer::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsHierarchyViewer.h, строка 224 · prototype

```
FReply UE::Editor::DataStorage::SHierarchyViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240046)

<a id="sym-240471"></a>

## UE::Editor::DataStorage::STedsSearchBox::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsSearchBox.h, строка 30 · function

```
UE::Editor::DataStorage::STedsSearchBox::SLATE_BEGIN_ARGS(STedsSearchBox)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-240472"></a>

## UE::Editor::DataStorage::STedsSearchBox::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsSearchBox.h, строка 36 · prototype

```
UE::Editor::DataStorage::STedsSearchBox::SLATE_ARGUMENT(TSharedPtr<QueryStack::IRowNode>,InSearchableRowNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The node provider to search through.
If InSearchableQueryNode is also set, this node will be ignored.
```

<a id="sym-240473"></a>

## UE::Editor::DataStorage::STedsSearchBox::OnTextChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsSearchBox.h, строка 62 · prototype

```
void UE::Editor::DataStorage::STedsSearchBox::OnTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0241.md#sym-240079)

<a id="sym-240474"></a>

## UE::Editor::DataStorage::STedsTableViewer::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 49 · function

```
UE::Editor::DataStorage::STedsTableViewer::DECLARE_DELEGATE_TwoParams(FOnSelectionChanged,RowHandle,ESelectInfo::Type)
```

Границы Ctags · строки 49–60

```
58 Пустое тело функции.
```

<a id="sym-240475"></a>

## UE::Editor::DataStorage::STedsTableViewer::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 63 · prototype

```
UE::Editor::DataStorage::STedsTableViewer::SLATE_ARGUMENT(FName,TableViewerIdentifier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Unique Name of this Table
```

<a id="sym-240476"></a>

## UE::Editor::DataStorage::STedsTableViewer::STedsTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 118 · prototype

```
UE::Editor::DataStorage::STedsTableViewer::STedsTableViewer()
```

[Разбор связанной реализации](symbols-0241.md#sym-240082)

<a id="sym-240477"></a>

## UE::Editor::DataStorage::STedsTableViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 121 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0241.md#sym-240084)

<a id="sym-240478"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 124 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

[Разбор связанной реализации](symbols-0241.md#sym-240097)

Комментарий исходника

```
Sets the Table Identifier (Can be used in case data is dynamic and created post widget init)
```

<a id="sym-240479"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 127 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

[Разбор связанной реализации](symbols-0241.md#sym-240098)

Комментарий исходника

```
Clear the current QueryStack being displayed, set it to the given node, and recreate the sorting nodes
```

<a id="sym-240480"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 130 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

[Разбор связанной реализации](symbols-0241.md#sym-240099)

Комментарий исходника

```
Clear the current list of columns being displayed and set it to the given list
```

<a id="sym-240481"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 134 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0241.md#sym-240100)

Комментарий исходника

```
Add a custom per-row widget to the table viewer (that doesn't necessarily map to a TEDS column)
This means a new column for the table viewer
```

<a id="sym-240482"></a>

## UE::Editor::DataStorage::STedsTableViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 137 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240101)

Комментарий исходника

```
Execute the given callback for each row that is selected in the table viewer
```

<a id="sym-240483"></a>

## UE::Editor::DataStorage::STedsTableViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 140 · prototype

```
RowHandle UE::Editor::DataStorage::STedsTableViewer::GetWidgetRowHandle() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240102)

Комментарий исходника

```
Get the row handle for the widget row the table viewer's contents are stored in
```

<a id="sym-240484"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 143 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240103)

Комментарий исходника

```
Select the given row in the table viewer
```

<a id="sym-240485"></a>

## UE::Editor::DataStorage::STedsTableViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 146 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::ScrollIntoView(RowHandle Row) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240104)

Комментарий исходника

```
Scroll the given row into view in the table viewer
```

<a id="sym-240486"></a>

## UE::Editor::DataStorage::STedsTableViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 148 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::ClearSelection() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240105)

<a id="sym-240487"></a>

## UE::Editor::DataStorage::STedsTableViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 150 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTableViewer::AsWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240106)

<a id="sym-240488"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 152 · prototype

```
bool UE::Editor::DataStorage::STedsTableViewer::IsSelected(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240107)

<a id="sym-240489"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 154 · prototype

```
bool UE::Editor::DataStorage::STedsTableViewer::IsSelectedExclusively(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240108)

<a id="sym-240490"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 157 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240087)

Комментарий исходника

```
Drag and Drop handlers
```

<a id="sym-240491"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragOver

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 158 · prototype

```
FReply UE::Editor::DataStorage::STedsTableViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240088)

<a id="sym-240492"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 159 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240089)

<a id="sym-240493"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnDrop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 160 · prototype

```
FReply UE::Editor::DataStorage::STedsTableViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240090)

<a id="sym-240494"></a>

## UE::Editor::DataStorage::STedsTableViewer::SetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 163 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::SetDropHandler(TUniquePtr<FWidgetDropHandler> InDropHandler)
```

[Разбор связанной реализации](symbols-0241.md#sym-240091)

Комментарий исходника

```
Set a handler that this viewer will forward its drop operations to.
```

<a id="sym-240495"></a>

## UE::Editor::DataStorage::STedsTableViewer::GetTableViewerRowMapping

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 167 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::GetTableViewerRowMapping(const FName & InTableViewerIdentifier,const RowHandle InRow,FMapKey & OutMapKey) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240110)

<a id="sym-240496"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddOrFindTableViewerUIRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 169 · prototype

```
RowHandle UE::Editor::DataStorage::STedsTableViewer::AddOrFindTableViewerUIRow(const TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240111)

<a id="sym-240497"></a>

## UE::Editor::DataStorage::STedsTableViewer::InitializeAllTableViewerUIRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 171 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::InitializeAllTableViewerUIRows() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240112)

<a id="sym-240498"></a>

## UE::Editor::DataStorage::STedsTableViewer::MakeTableRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 173 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::STedsTableViewer::MakeTableRowWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240113)

<a id="sym-240499"></a>

## UE::Editor::DataStorage::STedsTableViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 175 · prototype

```
bool UE::Editor::DataStorage::STedsTableViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240109)

<a id="sym-240500"></a>

## UE::Editor::DataStorage::STedsTableViewer::CreateInternalWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 177 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::CreateInternalWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240093)

<a id="sym-240501"></a>

## UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 179 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::RefreshColumnWidgets()
```

[Разбор связанной реализации](symbols-0241.md#sym-240094)

<a id="sym-240502"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 181 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240096)

<a id="sym-240503"></a>

## UE::Editor::DataStorage::STedsTableViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 183 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::AddWidgetColumns()
```

[Разбор связанной реализации](symbols-0241.md#sym-240092)

<a id="sym-240504"></a>

## UE::Editor::DataStorage::STedsTableViewer::OnModelChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewer.h, строка 185 · prototype

```
void UE::Editor::DataStorage::STedsTableViewer::OnModelChanged()
```

[Разбор связанной реализации](symbols-0241.md#sym-240086)

<a id="sym-240505"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 25 · function

```
UE::Editor::DataStorage::STedsTableViewerRow::SLATE_BEGIN_ARGS(STedsTableViewerRow)
```

AST · строки 25–31

```
26 Инициализирует — : _WidgetRowHandle(InvalidRowHandle) , _TableViewerWidgetRowHandle(InvalidRowHandle) , _Padding(FMargin(0.f, 4.f)) , _ItemHeight() , _ShowWires(false)
31 Пустое тело функции.
```

<a id="sym-240506"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 34 · prototype

```
UE::Editor::DataStorage::STedsTableViewerRow::SLATE_ARGUMENT(TableViewerItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-240507"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTableViewerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240115)

Комментарий исходника

```
Overridden from SMultiColumnTableRow. Generates a widget for this column of the tree row.
```

<a id="sym-240508"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::SetupWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 62 · prototype

```
void UE::Editor::DataStorage::STedsTableViewerRow::SetupWidgetColumns(ICoreProvider & InStorage,const RowHandle & InUIRowHandle)
```

[Разбор связанной реализации](symbols-0241.md#sym-240117)

Комментарий исходника

```
Add some common columns to the widget row for each cell widget created
```

<a id="sym-240509"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::GetCurrentItemHeight

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 66 · prototype

```
FOptionalSize UE::Editor::DataStorage::STedsTableViewerRow::GetCurrentItemHeight() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240118)

Комментарий исходника

```
Get the current ItemHeight as an OptionalSize for the Box HeightOverride
```

<a id="sym-240510"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragEnter

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 69 · prototype

```
void UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240121)

Комментарий исходника

```
Drag & Drop handlers
```

<a id="sym-240511"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragLeave

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 70 · prototype

```
void UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240122)

<a id="sym-240512"></a>

## UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 71 · prototype

```
FReply UE::Editor::DataStorage::STedsTableViewerRow::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240119)

<a id="sym-240513"></a>

## UE::Editor::DataStorage::SHierarchyViewerRow::GenerateWidgetForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTableViewerRow.h, строка 87 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::SHierarchyViewerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240123)

<a id="sym-240514"></a>

## UE::Editor::DataStorage::STedsTileViewer::DECLARE_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 32 · function

```
UE::Editor::DataStorage::STedsTileViewer::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,RowHandle)
```

Границы Ctags · строки 32–45

```
43 Пустое тело функции.
```

<a id="sym-240515"></a>

## UE::Editor::DataStorage::STedsTileViewer::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 84 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0241.md#sym-240124)

<a id="sym-240516"></a>

## UE::Editor::DataStorage::STedsTileViewer::ForEachSelectedRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 87 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::ForEachSelectedRow(TFunctionRef<void (RowHandle)> InCallback) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240128)

Комментарий исходника

```
Execute the given callback for each row that is selected in the table viewer
```

<a id="sym-240517"></a>

## UE::Editor::DataStorage::STedsTileViewer::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 90 · prototype

```
RowHandle UE::Editor::DataStorage::STedsTileViewer::GetWidgetRowHandle() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240129)

Комментарий исходника

```
Get the row handle for the widget row the table viewer's contents are stored in
```

<a id="sym-240518"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 93 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::SetSelection(RowHandle Row,bool bSelected,const ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240130)

Комментарий исходника

```
Select the given row in the table viewer
```

<a id="sym-240519"></a>

## UE::Editor::DataStorage::STedsTileViewer::ScrollIntoView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 96 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::ScrollIntoView(RowHandle Row) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240131)

Комментарий исходника

```
Scroll the given row into view in the table viewer
```

<a id="sym-240520"></a>

## UE::Editor::DataStorage::STedsTileViewer::ClearSelection

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 99 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::ClearSelection() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240132)

Комментарий исходника

```
Deselect all items in the table viewer
```

<a id="sym-240521"></a>

## UE::Editor::DataStorage::STedsTileViewer::AsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 102 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::STedsTileViewer::AsWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240133)

Комментарий исходника

```
Get the table viewer as an SWidget
```

<a id="sym-240522"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsSelected

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 104 · prototype

```
bool UE::Editor::DataStorage::STedsTileViewer::IsSelected(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240134)

<a id="sym-240523"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsSelectedExclusively

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 106 · prototype

```
bool UE::Editor::DataStorage::STedsTileViewer::IsSelectedExclusively(RowHandle InRow) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240135)

<a id="sym-240524"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetTableViewerIdentifier

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 109 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::SetTableViewerIdentifier(const FName & NewIdentifier)
```

[Разбор связанной реализации](symbols-0241.md#sym-240136)

Комментарий исходника

```
Sets the Table Identifier (Can be used in case data is dynamic and created post widget init)
```

<a id="sym-240525"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 112 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::SetQueryStack(TSharedPtr<QueryStack::IRowNode> InRowQueryStack)
```

[Разбор связанной реализации](symbols-0241.md#sym-240137)

Комментарий исходника

```
Clear the current QueryStack being displayed, set it to the given node, and recreate the sorting nodes
```

<a id="sym-240526"></a>

## UE::Editor::DataStorage::STedsTileViewer::SetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 115 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::SetColumns(const TArray<TWeakObjectPtr<const UScriptStruct>> & InColumns)
```

[Разбор связанной реализации](symbols-0241.md#sym-240138)

Комментарий исходника

```
Clear the current list of columns being displayed and set it to the given list
```

<a id="sym-240527"></a>

## UE::Editor::DataStorage::STedsTileViewer::AddCustomRowWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 118 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::AddCustomRowWidget(const TSharedRef<FTedsTableViewerColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0241.md#sym-240139)

Комментарий исходника

```
Add a custom per-row widget to the table viewer (that doesn't necessarily map to a TEDS column)
```

<a id="sym-240528"></a>

## UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 122 · prototype

```
TSharedRef<ITableRow> UE::Editor::DataStorage::STedsTileViewer::MakeTileWidget(TableViewerItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240140)

<a id="sym-240529"></a>

## UE::Editor::DataStorage::STedsTileViewer::IsItemVisible

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 124 · prototype

```
bool UE::Editor::DataStorage::STedsTileViewer::IsItemVisible(TableViewerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240142)

<a id="sym-240530"></a>

## UE::Editor::DataStorage::STedsTileViewer::OnListSelectionChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 126 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::OnListSelectionChanged(TableViewerItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240143)

<a id="sym-240531"></a>

## UE::Editor::DataStorage::STedsTileViewer::AddWidgetColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 128 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::AddWidgetColumns()
```

[Разбор связанной реализации](symbols-0241.md#sym-240144)

<a id="sym-240532"></a>

## UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/STedsTileViewer.h, строка 130 · prototype

```
void UE::Editor::DataStorage::STedsTileViewer::CreateTileWidgetConstructor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240126)

<a id="sym-240533"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::FTableViewerWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 19 · prototype

```
UE_API UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::FTableViewerWidgetDropHandler(TWeakPtr<ITableViewer> InTableViewer,TWeakObjectPtr<UTypedElementSelectionSet> InSelectionSet)
```

[Разбор связанной реализации](symbols-0241.md#sym-240157)

<a id="sym-240534"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::~FTableViewerWidgetDropHandler

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 20 · prototype

```
UE_API UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::~FTableViewerWidgetDropHandler()
```

[Разбор связанной реализации](symbols-0241.md#sym-240158)

<a id="sym-240535"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::UpdateParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 23 · prototype

```
EUpdateParameters UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::UpdateParameters(ICoreProvider & Storage,const FGeometry & Geometry,const FDragDropEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240159)

<a id="sym-240536"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::SetRowsFromParameters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 24 · prototype

```
void UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::SetRowsFromParameters(ICoreProvider & Storage,FRowHandleArrayView Rows) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240160)

<a id="sym-240537"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::Stop

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 25 · prototype

```
void UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::Stop(ICoreProvider & Storage,UDropOperationSystem & DropSystem)
```

[Разбор связанной реализации](symbols-0241.md#sym-240162)

<a id="sym-240538"></a>

## UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::GetDropTarget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/TableViewerWidgetDropHandler.h, строка 27 · prototype

```
RowHandle UE::Editor::DataStorage::Widgets::FTableViewerWidgetDropHandler::GetDropTarget(ICoreProvider & Storage) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240161)

<a id="sym-240539"></a>

## UUObjectLabelWidgetFactory::~UUObjectLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 25 · prototype

```
UUObjectLabelWidgetFactory::~UUObjectLabelWidgetFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240540"></a>

## UUObjectLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 27 · prototype

```
void UUObjectLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240163)

<a id="sym-240541"></a>

## FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 38 · prototype

```
FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240164)

<a id="sym-240542"></a>

## FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 39 · prototype

```
FUObjectLabelWidgetConstructor::FUObjectLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240165)

<a id="sym-240543"></a>

## FUObjectLabelWidgetConstructor::~FUObjectLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 40 · prototype

```
FUObjectLabelWidgetConstructor::~FUObjectLabelWidgetConstructor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240544"></a>

## FUObjectLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/Public/Widgets/UObjectLabelWidget.h, строка 42 · prototype

```
TSharedPtr<SWidget> FUObjectLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240166)

<a id="sym-240545"></a>

## UE::Editor::DataStorage::Internal::UnmanglePropertyName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 33 · function

```
FString UE::Editor::DataStorage::Internal::UnmanglePropertyName(const FName MaybeMangledName,bool & bOutNameWasMangled)
```

AST · строки 33–47

```
35 Объявляет — FString Result = MaybeMangledName.ToString();
36 Если (Result.StartsWith(TEXTVIEW("__verse_0x")))
39   Записывает в Result значение Result.RightChop(19)
40   Записывает в bOutNameWasMangled значение true
42 Иначе
44   Записывает в bOutNameWasMangled значение false
46 Возвращает Result
```

<a id="sym-240546"></a>

## UTypeInfoFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 54 · function

```
void UTypeInfoFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 54–57

```
56 Вызывает DataStorage.OnUpdateCompleted().AddUObject(this, &UTypeInfoFactory::OnDatabaseUpdateCompleted)
```

<a id="sym-240547"></a>

## UTypeInfoFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 59 · function

```
void UTypeInfoFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatability)
```

AST · строки 59–77

```
61 Объявляет — using namespace UE::Editor::DataStorage;
63 Вызывает Super::RegisterTables(DataStorage, DataStorageCompatability)
65 Вызывает DataStorage.RegisterTable({ FTypeInfoTag::StaticStruct(), FTypedElementLabelColumn::StaticStruct(), }, TypeInfo::TypeTableName)
70 Записывает в PropertyTable значение DataStorage.RegisterTable({ FPropertyInfoTag::StaticStruct(), FPropertyNameColumn::StaticStruct(), FPropertyOwnerTypeRowHandleColumn::StaticStruct(), FPropertyTypeNameInfoColumn::StaticStruct(), FPropertyTypeNameColumn::StaticStruct(), }, TypeInfo::PropertyTableName)
```

<a id="sym-240548"></a>

## UTypeInfoFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 79 · function

```
void UTypeInfoFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 79–96

```
81 Объявляет — using namespace UE::Editor::DataStorage;
83 Объявляет — const FHierarchyRegistrationParams ClassHierarchyParams { .Name = TypeInfo::ClassHierarchyName, };
88 Вызывает DataStorage.RegisterHierarchy(ClassHierarchyParams)
90 Объявляет — const FHierarchyRegistrationParams PropertyHierarchyParams { .Name = TypeInfo::PropertyHierarchyName, };
95 Записывает в PropertyHierarchyHandle значение DataStorage.RegisterHierarchy(PropertyHierarchyParams)
```

<a id="sym-240549"></a>

## UTypeInfoFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 98 · function

```
void UTypeInfoFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 98–134

```
100 Объявляет — using namespace UE::Editor::DataStorage;
101 Объявляет — using namespace UE::Editor::DataStorage::Queries;
103 Вызывает DataStorage.RegisterQuery( Select( TEXT("Setup Class Hierarchy Info"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .MakeActivatable(TypeInfo::ClassSetupActionName), [this](IQueryContext& Context, RowHandle Row, const FTypedElementClassTypeInfoColumn& ClassTypeColumn) { if (const UClass* ClassInfo = ClassTypeColumn.TypeInfo.Get()) { const UClass* ParentClass = ClassInfo->GetSuperClass(); RowHandle ParentClassRow = Context.LookupMappedRow(TypeInfo::TypeMappingDomain, FMapKey(ParentClass)); Context.SetParentRow(Row, ParentClassRow); } Context.RemoveColumns(Row, { FTypeInfoRequiresHierarchyUpdateTag::StaticStruct() }); }) .AccessesHierarchy(TypeInfo::ClassHierarchyName) .Where() .All<FTypeInfoRequiresHierarchyUpdateTag>() .Compile())
127 Объявляет — static const auto TedsTypeInfoEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.TypeInfoIntegration.Enable"));
128 Если (TedsTypeInfoEnabledCVar && TedsTypeInfoEnabledCVar->GetBool())
130   Вызывает RefreshAllTypeInfo()
133 Вызывает TypeInfo::FTedsTypeInfoModule::GetChecked().SetTypeInfoFactoryEnabled()
```

<a id="sym-240550"></a>

## UTypeInfoFactory::RegisterQueries::__anon9221a5550102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 109 · function

```
UTypeInfoFactory::RegisterQueries::__anon9221a5550102(IQueryContext& Context, RowHandle Row, const FTypedElementClassTypeInfoColumn& ClassTypeColumn)
```

Лямбда AST · строки 109–120

```
108 Захват лямбды — [this]
110 Если (const UClass* ClassInfo = ClassTypeColumn.TypeInfo.Get())
112   Объявляет — const UClass* ParentClass = ClassInfo->GetSuperClass();
114   Объявляет — RowHandle ParentClassRow = Context.LookupMappedRow(TypeInfo::TypeMappingDomain, FMapKey(ParentClass));
116   Вызывает Context.SetParentRow(Row, ParentClassRow)
119 Вызывает Context.RemoveColumns(Row, { FTypeInfoRequiresHierarchyUpdateTag::StaticStruct() })
```

<a id="sym-240551"></a>

## UTypeInfoFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 136 · function

```
void UTypeInfoFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 136–139

```
138 Вызывает DataStorage.OnUpdateCompleted().RemoveAll(this)
```

<a id="sym-240552"></a>

## UTypeInfoFactory::OnDatabaseUpdateCompleted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 141 · function

```
void UTypeInfoFactory::OnDatabaseUpdateCompleted()
```

AST · строки 141–148

```
143 Если (bRefreshTypeInfoQueued)
145   Вызывает PopulateTypeInfo<UClass>()
146   Записывает в bRefreshTypeInfoQueued значение false
```

<a id="sym-240553"></a>

## UTypeInfoFactory::ClearAllTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 150 · function

```
void UTypeInfoFactory::ClearAllTypeInfo()
```

AST · строки 150–155

```
152 Объявляет — using namespace UE::Editor::DataStorage;
153 Вызывает ClearTypeInfoByTag<FTypeInfoTag>()
154 Вызывает ClearTypeInfoByTag<FPropertyInfoTag>()
```

<a id="sym-240554"></a>

## UTypeInfoFactory::RefreshAllTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 157 · function

```
void UTypeInfoFactory::RefreshAllTypeInfo()
```

AST · строки 157–161

```
159 Вызывает ClearAllTypeInfo()
160 Записывает в bRefreshTypeInfoQueued значение true
```

<a id="sym-240555"></a>

## UTypeInfoFactory::PopulateTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 164 · function

```
void UTypeInfoFactory::PopulateTypeInfo()
```

AST · строки 164–201

```
166 Объявляет — using namespace UE::Editor::DataStorage;
167 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
168 Вызывает checkf(DataStorage, TEXT("Attempted to add type info to Teds with a null DataStorage"))
171 Объявляет — static const auto TedsTypeInfoEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.TypeInfoIntegration.Enable"));
172 Если (TedsTypeInfoEnabledCVar && !TedsTypeInfoEnabledCVar->GetBool())
174   Завершает вызов без значения
177 Объявляет — bool bOnlyAddVerseProperties = CVarTEDSTypeInfoOnlyVerseProperties.GetValueOnGameThread();
179 Объявляет — TMap<Type*, UE::Editor::DataStorage::RowHandle> TypesWithPendingPropertyInfo;
180 Объявляет — UE::Editor::DataStorage::RowHandle OutRowhandle = UE::Editor::DataStorage::InvalidRowHandle;
181 Цикл — for (TObjectIterator<Type> TypeIterator; TypeIterator; ++TypeIterator)
183   Объявляет — Type* CurrentType = *TypeIterator;
184   Если (CurrentType && TryAddTypeInfo(*DataStorage, CurrentType, OutRowhandle))
186     Если (!bOnlyAddVerseProperties || Cast<UVerseClass>(CurrentType))
188       Вызывает TypesWithPendingPropertyInfo.Emplace(CurrentType, OutRowhandle)
194 Перебор — for (const TPair<Type*, UE::Editor::DataStorage::RowHandle> TypeWithPendingPropertyInfo : TypesWithPendingPropertyInfo)
196   Вызывает AddPropertyInfo(*DataStorage, TypeWithPendingPropertyInfo.Value, TypeWithPendingPropertyInfo.Key)
199 Вызывает DataStorage->ActivateQueries(TypeInfo::ClassSetupActionName)
200 Вызывает DataStorage->ActivateQueries(TypeInfo::PostClassSetupActionName)
```

<a id="sym-240556"></a>

## UTypeInfoFactory::TryAddTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 203 · function

```
bool UTypeInfoFactory::TryAddTypeInfo(UE::Editor::DataStorage::ICoreProvider & DataStorage,const UStruct * InTypeInfo,UE::Editor::DataStorage::RowHandle & OutTypeRowHandle)
```

AST · строки 203–260

```
207 Если (UE::IsClassOfInstanceDataObjectClass(InTypeInfo))
209   Возвращает false
212 Объявляет — using namespace UE::Editor::DataStorage;
214 Объявляет — ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
215 Вызывает checkf(Compatibility, TEXT("Attempted to add type info to Teds with a null CompatibilityProvider"))
220 Объявляет — const UClass* ClassInfo = Cast<UClass>(InTypeInfo);
221 Если (ClassInfo && FilterClassInfo(ClassInfo))
223   Если (RowHandle TypeRowHandle = Compatibility->AddCompatibleObject(const_cast<UStruct*>(InTypeInfo)))
225     Вызывает AddCommonColumns(DataStorage, TypeRowHandle, ClassInfo)
226     Вызывает AddClassColumns(DataStorage, TypeRowHandle, ClassInfo)
229     Если (const UVerseClass* VerseClassInfo = Cast<UVerseClass>(ClassInfo))
231       Вызывает AddVerseColumns(DataStorage, TypeRowHandle, VerseClassInfo)
232       Вызывает AddIdoColumns(DataStorage, TypeRowHandle, VerseClassInfo)
235     Вызывает DataStorage.MapRow(TypeInfo::TypeMappingDomain, FMapKey(ClassInfo), TypeRowHandle)
236     Записывает в OutTypeRowHandle значение TypeRowHandle
238     Возвращает true
244 Объявляет — const UScriptStruct* StructData = Cast<UScriptStruct>(InTypeInfo);
245 Если (StructData && FilterStructInfo(StructData))
247   Если (RowHandle TypeRowHandle = Compatibility->AddCompatibleObject(const_cast<UStruct*>(InTypeInfo)))
249     Вызывает AddCommonColumns(DataStorage, TypeRowHandle, StructData)
250     Вызывает AddStructColumns(DataStorage, TypeRowHandle, StructData)
252     Вызывает DataStorage.MapRow(TypeInfo::TypeMappingDomain, FMapKey(StructData), TypeRowHandle)
253     Записывает в OutTypeRowHandle значение TypeRowHandle
255     Возвращает true
259 Возвращает false
```

<a id="sym-240557"></a>

## UTypeInfoFactory::AddPropertyInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 262 · function

```
void UTypeInfoFactory::AddPropertyInfo(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle OwnerTypeRowHandle,const UStruct * InTypeInfo)
```

AST · строки 262–285

```
264 Объявляет — using namespace UE::Editor::DataStorage;
265 Вызывает checkf(InTypeInfo, TEXT("Attempted to add property info row(s) with null TypeInfo"))
269 Цикл — for (TFieldIterator<FProperty> CurrentPropertyIt(InTypeInfo); CurrentPropertyIt; ++CurrentPropertyIt)
271   Если (RowHandle PropertyRowHandle = DataStorage.AddRow(PropertyTable))
275     Вызывает DataStorage.SetParentRow(PropertyHierarchyHandle, PropertyRowHandle, OwnerTypeRowHandle)
277     Если (Cast<UVerseClass>(InTypeInfo))
279       Вызывает DataStorage.AddColumn<FVersePropertyTag>(PropertyRowHandle)
282     Вызывает AddCommonPropertyColumns(DataStorage, OwnerTypeRowHandle, PropertyRowHandle, *CurrentPropertyIt)
```

<a id="sym-240558"></a>

## UTypeInfoFactory::FilterStructInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 287 · function

```
bool UTypeInfoFactory::FilterStructInfo(const UStruct *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–291

```
290 Возвращает false
```

<a id="sym-240559"></a>

## UTypeInfoFactory::FilterClassInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 293 · function

```
bool UTypeInfoFactory::FilterClassInfo(const UClass * ClassInfo)
```

AST · строки 293–308

```
295 Если (!ClassInfo)
297   Возвращает false
300 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
301 Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
302 Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
304 Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
305 Объявляет — const bool bPassesClassViewerFilter = !GlobalClassFilter.IsValid() || GlobalClassFilter->IsClassAllowed(ClassViewerOptions, ClassInfo, ClassFilterFuncs);
307 Возвращает bPassesClassViewerFilter
```

<a id="sym-240560"></a>

## UTypeInfoFactory::AddCommonColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 310 · function

```
void UTypeInfoFactory::AddCommonColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UStruct * InTypeInfo)
```

AST · строки 310–319

```
312 Объявляет — using namespace UE::Editor::DataStorage;
313 Вызывает checkf(InTypeInfo, TEXT("Attempted to add type info columns with null TypeInfo"))
315 Вызывает DataStorage.AddColumn(TypeRowHandle, FTypedElementLabelColumn{ .Label = InTypeInfo->GetDisplayNameText().ToString() })
316 Вызывает DataStorage.AddColumn(TypeRowHandle, FTypeInfoObjectPathColumn{ .ObjectPath = InTypeInfo->GetPathName() })
317 Вызывает DataStorage.AddColumn(TypeRowHandle, FTypeInfoVersePathColumn{ .VersePath = InTypeInfo->GetVersePath().AsText() })
318 Вызывает DataStorage.AddColumns<FTypeInfoTag, FTypeInfoRequiresHierarchyUpdateTag>(TypeRowHandle)
```

<a id="sym-240561"></a>

## UTypeInfoFactory::AddStructColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 321 · function

```
void UTypeInfoFactory::AddStructColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UScriptStruct * InStructInfo)
```

AST · строки 321–328

```
323 Объявляет — using namespace UE::Editor::DataStorage;
324 Вызывает checkf(InStructInfo, TEXT("Attempted to add type info columns with null StructInfo"))
326 Вызывает DataStorage.AddColumn(TypeRowHandle, FTypedElementScriptStructTypeInfoColumn{ .TypeInfo = InStructInfo })
327 Вызывает DataStorage.AddColumn<FStructTypeInfoTag>(TypeRowHandle)
```

<a id="sym-240562"></a>

## UTypeInfoFactory::AddClassColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 330 · function

```
void UTypeInfoFactory::AddClassColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UClass * InClassInfo)
```

AST · строки 330–345

```
332 Объявляет — using namespace UE::Editor::DataStorage;
333 Вызывает checkf(InClassInfo, TEXT("Attempted to add type info columns with null ClassInfo"))
335 Вызывает DataStorage.AddColumn(TypeRowHandle, FTypedElementClassTypeInfoColumn{ .TypeInfo = InClassInfo })
337 Если (InClassInfo->HasAnyClassFlags(CLASS_Interface))
339   Вызывает DataStorage.AddColumns<FClassTypeInfoTag, FTypeInfoInterfaceTag>(TypeRowHandle)
341 Иначе
343   Вызывает DataStorage.AddColumn<FClassTypeInfoTag>(TypeRowHandle)
```

<a id="sym-240563"></a>

## UTypeInfoFactory::AddVerseColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 347 · function

```
void UTypeInfoFactory::AddVerseColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UVerseClass * InVerseTypeInfo)
```

AST · строки 347–362

```
349 Объявляет — using namespace UE::Editor::DataStorage;
350 Вызывает checkf(InVerseTypeInfo, TEXT("Attempted to add type info columns with null VerseTypeInfo"))
352 Вызывает DataStorage.AddColumn<FVerseTypeInfoTag>(TypeRowHandle)
354 Если (InVerseTypeInfo->IsUniversallyAccessible())
356   Вызывает DataStorage.AddColumn<FVerseTypeInfoAccessLevel>(TypeRowHandle, TEXT("Public"))
358 Иначе
358   Если (InVerseTypeInfo->IsEpicInternal())
360     Вызывает DataStorage.AddColumn<FVerseTypeInfoAccessLevel>(TypeRowHandle, TEXT("Epic_Internal"))
```

<a id="sym-240564"></a>

## UTypeInfoFactory::AddIdoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 364 · function

```
void UTypeInfoFactory::AddIdoColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UVerseClass * InVerseTypeInfo)
```

AST · строки 364–400

```
366 Объявляет — using namespace UE::Editor::DataStorage;
369 Вызывает checkf(InVerseTypeInfo, TEXT("Attempted to add type info columns with null VerseTypeInfo"))
372 Если (UE::FPropertyBagRepository::Get().FindFirstInstanceThatNeedsFixup(InVerseTypeInfo) != nullptr)
374   Вызывает DataStorage.AddColumn<FHasUnknownPropertiesTag>(TypeRowHandle)
376   Объявляет — TArray<UObject*> AllInstances;
377   Вызывает GetObjectsOfClass(InVerseTypeInfo, AllInstances, /*bIncludeDerivedClasses =*/ false)
379   Объявляет — uint8 InstanceWithUnknownPropertiesCount = 0;
380   Перебор — for (UObject* Instance : AllInstances)
382     Если (UE::FPropertyBagRepository::Get().RequiresFixup(Instance))
384       Операция — ++InstanceWithUnknownPropertiesCount
388   Объявляет — const FText AlertMessagePattern = NSLOCTEXT("InstanceDataObjectTypes", "UnknownPropertiesAlertMessage", "Unknown properties found in {InstanceCount} {InstanceCount}|plural(one=instance, other=instances).");
391   Объявляет — FFormatNamedArguments AlertMessageArgs;
392   Вызывает AlertMessageArgs.Add(TEXT("InstanceCount"), InstanceWithUnknownPropertiesCount)
394   Объявляет — const FText AlertMessage = FText::Format(AlertMessagePattern, AlertMessageArgs);
396   Объявляет — static FName AlertName("UnknownPropertiesAlert");
398   Вызывает Alerts::AddAlert(DataStorage, TypeRowHandle, AlertName, AlertMessage, Columns::FAlertColumnType::Warning)
```

<a id="sym-240565"></a>

## UTypeInfoFactory::AddCommonPropertyColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 402 · function

```
void UTypeInfoFactory::AddCommonPropertyColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle OwnerTypeRowHandle,UE::Editor::DataStorage::RowHandle PropertyRowHandle,const FProperty * InPropertyInfo)
```

AST · строки 402–429

```
405 Объявляет — using namespace UE::Editor::DataStorage;
407 Вызывает checkf(InPropertyInfo, TEXT("Attempted to add property info columns with null PropertyInfo"))
409 Объявляет — bool bNameWasMangled = false;
410 Объявляет — FString PropertyName = UE::Editor::DataStorage::Internal::UnmanglePropertyName(InPropertyInfo->GetFName(), bNameWasMangled);
412 Объявляет — UE::FPropertyTypeName PropertyTypeNameInfo(InPropertyInfo);
413 Вызывает DataStorage.AddColumn(PropertyRowHandle, FPropertyNameColumn{ .PropertyName = FText::FromString(PropertyName) })
414 Вызывает DataStorage.AddColumn(PropertyRowHandle, FPropertyOwnerTypeRowHandleColumn{ .PropertyOwnerTypeRowHandle = OwnerTypeRowHandle })
415 Вызывает DataStorage.AddColumn(PropertyRowHandle, FPropertyTypeNameInfoColumn{ .PropertyTypeNameInfo = PropertyTypeNameInfo })
417 Если (FFieldClass* PropertyClass = InPropertyInfo->GetClass())
419   Вызывает DataStorage.AddColumn(PropertyRowHandle, FPropertyTypeNameColumn{ .PropertyTypeName = FText::FromString(PropertyTypeNameInfo.GetName().ToString()) })
423 Если (!InPropertyInfo->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
425   Вызывает DataStorage.AddColumn<FPropertyMutableTag>(PropertyRowHandle)
428 Вызывает DataStorage.AddColumn<FPropertyInfoTag>(PropertyRowHandle)
```

<a id="sym-240566"></a>

## UTypeInfoFactory::ClearTypeInfoByTag

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.cpp, строка 432 · function

```
void UTypeInfoFactory::ClearTypeInfoByTag()
```

AST · строки 432–440

```
434 Объявляет — using namespace UE::Editor::DataStorage;
435 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
437 Вызывает checkf(DataStorage, TEXT("Attempted to clear type info from Teds with a null DataStorage"))
439 Вызывает DataStorage->RemoveAllRowsWith<TagToClear>()
```

<a id="sym-240567"></a>

## UTypeInfoFactory::~UTypeInfoFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 39 · prototype

```
UTypeInfoFactory::~UTypeInfoFactory()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240568"></a>

## UTypeInfoFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 42 · prototype

```
void UTypeInfoFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240546)

Комментарий исходника

```
~ Begin UEditorDataStorageFactory interface
```

<a id="sym-240569"></a>

## UTypeInfoFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 43 · prototype

```
void UTypeInfoFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatability)
```

[Разбор связанной реализации](symbols-0241.md#sym-240547)

<a id="sym-240570"></a>

## UTypeInfoFactory::RegisterHierarchies

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 44 · prototype

```
void UTypeInfoFactory::RegisterHierarchies(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240548)

<a id="sym-240571"></a>

## UTypeInfoFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 45 · prototype

```
void UTypeInfoFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240549)

<a id="sym-240572"></a>

## UTypeInfoFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 46 · prototype

```
void UTypeInfoFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240551)

<a id="sym-240573"></a>

## UTypeInfoFactory::ClearAllTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 49 · prototype

```
void UTypeInfoFactory::ClearAllTypeInfo()
```

[Разбор связанной реализации](symbols-0241.md#sym-240553)

<a id="sym-240574"></a>

## UTypeInfoFactory::RefreshAllTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 50 · prototype

```
void UTypeInfoFactory::RefreshAllTypeInfo()
```

[Разбор связанной реализации](symbols-0241.md#sym-240554)

<a id="sym-240575"></a>

## UTypeInfoFactory::OnDatabaseUpdateCompleted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 54 · prototype

```
void UTypeInfoFactory::OnDatabaseUpdateCompleted()
```

[Разбор связанной реализации](symbols-0241.md#sym-240552)

<a id="sym-240576"></a>

## UTypeInfoFactory::PopulateTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 57 · prototype

```
void UTypeInfoFactory::PopulateTypeInfo()
```

[Разбор связанной реализации](symbols-0241.md#sym-240555)

<a id="sym-240577"></a>

## UTypeInfoFactory::ClearTypeInfoByTag

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 60 · prototype

```
void UTypeInfoFactory::ClearTypeInfoByTag()
```

[Разбор связанной реализации](symbols-0241.md#sym-240566)

<a id="sym-240578"></a>

## UTypeInfoFactory::TryAddTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 62 · prototype

```
bool UTypeInfoFactory::TryAddTypeInfo(UE::Editor::DataStorage::ICoreProvider & DataStorage,const UStruct * InTypeInfo,UE::Editor::DataStorage::RowHandle & OutTypeRowHandle)
```

[Разбор связанной реализации](symbols-0241.md#sym-240556)

<a id="sym-240579"></a>

## UTypeInfoFactory::AddPropertyInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 63 · prototype

```
void UTypeInfoFactory::AddPropertyInfo(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle OwnerTypeRowHandle,const UStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240557)

<a id="sym-240580"></a>

## UTypeInfoFactory::FilterStructInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 65 · prototype

```
bool UTypeInfoFactory::FilterStructInfo(const UStruct * StructInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240558)

<a id="sym-240581"></a>

## UTypeInfoFactory::FilterClassInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 66 · prototype

```
bool UTypeInfoFactory::FilterClassInfo(const UClass * ClassInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240559)

<a id="sym-240582"></a>

## UTypeInfoFactory::AddCommonColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 68 · prototype

```
void UTypeInfoFactory::AddCommonColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240560)

<a id="sym-240583"></a>

## UTypeInfoFactory::AddStructColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 69 · prototype

```
void UTypeInfoFactory::AddStructColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UScriptStruct * InStructInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240561)

<a id="sym-240584"></a>

## UTypeInfoFactory::AddClassColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 70 · prototype

```
void UTypeInfoFactory::AddClassColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UClass * InClassInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240562)

<a id="sym-240585"></a>

## UTypeInfoFactory::AddVerseColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 71 · prototype

```
void UTypeInfoFactory::AddVerseColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UVerseClass * InVerseTypeInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240563)

<a id="sym-240586"></a>

## UTypeInfoFactory::AddIdoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 72 · prototype

```
void UTypeInfoFactory::AddIdoColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowHandle,const UVerseClass * InVerseTypeInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240564)

<a id="sym-240587"></a>

## UTypeInfoFactory::AddCommonPropertyColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoFactory.h, строка 74 · prototype

```
void UTypeInfoFactory::AddCommonPropertyColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::RowHandle TypeRowhandle,UE::Editor::DataStorage::RowHandle PropertyRowhandle,const FProperty * InPropertyInfo)
```

[Разбор связанной реализации](symbols-0241.md#sym-240565)

<a id="sym-240588"></a>

## UE::Editor::DataStorage::TypeInfo::Private::__anon729f5e230102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 20 · function

```
UE::Editor::DataStorage::TypeInfo::Private::__anon729f5e230102(IConsoleVariable* Variable)
```

Лямбда AST · строки 20–32

```
19 Захват лямбды — []
21 Объявляет — const bool bIsEnabled = Variable->GetBool();
22 Объявляет — FTedsTypeInfoModule& Module = FTedsTypeInfoModule::GetChecked();
24 Если (bIsEnabled)
26   Вызывает Module.RefreshTypeInfo()
28 Иначе
30   Вызывает Module.FlushTypeInfo()
```

<a id="sym-240589"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 34 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule()
```

AST · строки 34–43

```
36 Вызывает FModuleManager::Get().LoadModule(TEXT("TypedElementFramework"))
37 Вызывает FModuleManager::Get().LoadModule(TEXT("EditorDataStorageHierarchy"))
39 Вызывает UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled().AddLambda([this]() { bDataStorageFeaturesEnabled = true; })
```

<a id="sym-240590"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule::__anon729f5e230202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 40 · function

```
UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule::__anon729f5e230202()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [this]
41 Записывает в bDataStorageFeaturesEnabled значение true
```

<a id="sym-240591"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 45 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-240592"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::Get

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 50 · function

```
FTedsTypeInfoModule * UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::Get()
```

AST · строки 50–53

```
52 Возвращает FModuleManager::Get().LoadModulePtr<FTedsTypeInfoModule>(TEXT("TedsTypeInfo"))
```

<a id="sym-240593"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::GetChecked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 55 · function

```
FTedsTypeInfoModule & UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::GetChecked()
```

Границы Ctags · строки 55–58

```
57 Возвращает FModuleManager::Get().LoadModuleChecked<FTedsTypeInfoModule>(TEXT("TedsTypeInfo"))
```

<a id="sym-240594"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::EnableTedsTypeInfoIntegration

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 60 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::EnableTedsTypeInfoIntegration()
```

AST · строки 60–64

```
62 Вызывает Private::CVarTEDSTypeInfoEnabled.AsVariable()->Set(true)
63 Вызывает RefreshTypeInfo()
```

<a id="sym-240595"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::DisableTedsTypeInfoIntegration

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 66 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::DisableTedsTypeInfoIntegration()
```

AST · строки 66–70

```
68 Вызывает FlushTypeInfo()
69 Вызывает Private::CVarTEDSTypeInfoEnabled.AsVariable()->Set(false)
```

<a id="sym-240596"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::IsTedsTypeInfoIntegrationEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 72 · function

```
bool UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::IsTedsTypeInfoIntegrationEnabled()
```

Возвращает результат Private::CVarTEDSTypeInfoEnabled.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Private::CVarTEDSTypeInfoEnabled.GetValueOnGameThread()
```

<a id="sym-240597"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::FlushTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 77 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::FlushTypeInfo()
```

AST · строки 77–99

```
79 Объявляет — using namespace UE::Editor::DataStorage;
81 Если (!IsTedsTypeInfoIntegrationEnabled())
83   Завершает вызов без значения
86 Если (!bDataStorageFeaturesEnabled || bTypeInfoFactoryEnabled)
88   Завершает вызов без значения
91 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
93 Вызывает ensure(DataStorage)
95 Объявляет — UTypeInfoFactory* TypeInfoFactory = DataStorage->FindFactory<UTypeInfoFactory>();
96 Вызывает ensure(TypeInfoFactory)
98 Вызывает TypeInfoFactory->ClearAllTypeInfo()
```

<a id="sym-240598"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::RefreshTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 101 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::RefreshTypeInfo()
```

AST · строки 101–123

```
103 Объявляет — using namespace UE::Editor::DataStorage;
105 Если (!IsTedsTypeInfoIntegrationEnabled())
107   Завершает вызов без значения
110 Если (!bDataStorageFeaturesEnabled || !bTypeInfoFactoryEnabled)
112   Завершает вызов без значения
115 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
117 Вызывает ensure(DataStorage)
119 Объявляет — UTypeInfoFactory* TypeInfoFactory = DataStorage->FindFactory<UTypeInfoFactory>();
120 Вызывает ensure(TypeInfoFactory)
122 Вызывает TypeInfoFactory->RefreshAllTypeInfo()
```

<a id="sym-240599"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Private/TedsTypeInfoModule.cpp, строка 126 · prototype

```
IMPLEMENT_MODULE(UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule,TedsTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-240600"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 12 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::StartupModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240589)

<a id="sym-240601"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 13 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240591)

<a id="sym-240602"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::Get

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 15 · prototype

```
FTedsTypeInfoModule * UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::Get()
```

[Разбор связанной реализации](symbols-0241.md#sym-240592)

<a id="sym-240603"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::GetChecked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 16 · prototype

```
FTedsTypeInfoModule & UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::GetChecked()
```

[Разбор связанной реализации](symbols-0241.md#sym-240593)

<a id="sym-240604"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::EnableTedsTypeInfoIntegration

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 18 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::EnableTedsTypeInfoIntegration()
```

[Разбор связанной реализации](symbols-0241.md#sym-240594)

<a id="sym-240605"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::DisableTedsTypeInfoIntegration

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 19 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::DisableTedsTypeInfoIntegration()
```

[Разбор связанной реализации](symbols-0241.md#sym-240595)

<a id="sym-240606"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::IsTedsTypeInfoIntegrationEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 20 · prototype

```
bool UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::IsTedsTypeInfoIntegrationEnabled()
```

[Разбор связанной реализации](symbols-0241.md#sym-240596)

<a id="sym-240607"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::RefreshTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 22 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::RefreshTypeInfo()
```

[Разбор связанной реализации](symbols-0241.md#sym-240598)

<a id="sym-240608"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::FlushTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 23 · prototype

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::FlushTypeInfo()
```

[Разбор связанной реализации](symbols-0241.md#sym-240597)

<a id="sym-240609"></a>

## UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::SetTypeInfoFactoryEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/Public/TedsTypeInfoModule.h, строка 25 · function

```
void UE::Editor::DataStorage::TypeInfo::FTedsTypeInfoModule::SetTypeInfoFactoryEnabled()
```

Выполняет присваивание bTypeInfoFactoryEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bTypeInfoFactoryEnabled значение true
```

<a id="sym-240610"></a>

## UTypedElementActorHandleDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 18 · function

```
void UTypedElementActorHandleDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 18–23

```
20 Вызывает Super::PreRegister(DataStorage)
22 Записывает в BridgeEnableDelegateHandle значение UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled().AddUObject(this, &UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled)
```

<a id="sym-240611"></a>

## UTypedElementActorHandleDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 25 · function

```
void UTypedElementActorHandleDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 25–29

```
27 Вызывает UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled().Remove(BridgeEnableDelegateHandle)
28 Вызывает BridgeEnableDelegateHandle.Reset()
```

<a id="sym-240612"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 31 · function

```
void UTypedElementActorHandleDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 31–54

```
33 Вызывает Super::RegisterQueries(DataStorage)
35 Если (UE::Editor::DataStorage::Compatibility::IsTypedElementBridgeEnabled())
37   Вызывает RegisterQuery_ActorHandlePopulate(DataStorage)
38   Вызывает RegisterQuery_ActorComponentHandlePopulate(DataStorage)
41 Объявляет — using namespace UE::Editor::DataStorage::Queries;
42 Записывает в GetAllActorsQuery значение DataStorage.RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn>() .Where() .All<FTypedElementActorTag>() .Compile())
49 Записывает в GetAllActorComponentsQuery значение DataStorage.RegisterQuery( Select() .ReadOnly<FTypedElementUObjectColumn>() .Where(TColumn<FActorComponentTypeTag>()) .Compile())
```

<a id="sym-240613"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 56 · function

```
void UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 56–86

```
58 Объявляет — using namespace UE::Editor::DataStorage::Queries;
60 Если (!ensureMsgf(ActorHandlePopulateQuery == InvalidQueryHandle, TEXT("Already registered query")))
62   Завершает вызов без значения
65 Записывает в ActorHandlePopulateQuery значение DataStorage.RegisterQuery( Select(TEXT("Populate actor typed element handles"), FObserver::OnAdd<FTypedElementUObjectColumn>(), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (UObject* Object = ObjectColumn.Object.Get()) { if (!ensureMsgf(Cast<AActor>(Object), TEXT("AActor cast was unsuccessful despite being in the Actor Table"))) { return; } const FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(static_cast<AActor*>(Object)); Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = Handle }); } }) .Where() .All<FTypedElementActorTag>() .Compile())
```

<a id="sym-240614"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate::__anonc7e43f670102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 69 · function

```
UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate::__anonc7e43f670102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 69–82

```
68 Захват лямбды — []
70 Если (UObject* Object = ObjectColumn.Object.Get())
72   Если (!ensureMsgf(Cast<AActor>(Object), TEXT("AActor cast was unsuccessful despite being in the Actor Table")))
74     Завершает вызов без значения
76   Объявляет — const FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(static_cast<AActor*>(Object));
77   Вызывает Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = Handle })
```

<a id="sym-240615"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 88 · function

```
void UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 88–117

```
90 Объявляет — using namespace UE::Editor::DataStorage::Queries;
92 Если (!ensureMsgf(ActorComponentHandlePopulateQuery == InvalidQueryHandle, TEXT("Already registered query")))
94   Завершает вызов без значения
97 Записывает в ActorComponentHandlePopulateQuery значение DataStorage.RegisterQuery( Select(TEXT("Populate actor component typed element handles"), FObserver::OnAdd<FTypedElementUObjectColumn>(), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (UObject* Object = ObjectColumn.Object.Get()) { if (!ensureMsgf(Cast<UActorComponent>(Object), TEXT("UActorComponent cast was unsuccessful despite being in the Actor Component Table"))) { return; } const FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(static_cast<UActorComponent*>(Object)); Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = Handle }); } }) .Where(TColumn<FActorComponentTypeTag>()) .Compile())
```

<a id="sym-240616"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate::__anonc7e43f670202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 101 · function

```
UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate::__anonc7e43f670202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 101–114

```
100 Захват лямбды — []
102 Если (UObject* Object = ObjectColumn.Object.Get())
104   Если (!ensureMsgf(Cast<UActorComponent>(Object), TEXT("UActorComponent cast was unsuccessful despite being in the Actor Component Table")))
106     Завершает вызов без значения
108   Объявляет — const FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(static_cast<UActorComponent*>(Object));
109   Вызывает Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = Handle })
```

<a id="sym-240617"></a>

## PopulateElementHandles

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 119 · function

```
void PopulateElementHandles(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::QueryHandle Query,TFunctionRef<FTypedElementHandle (const FTypedElementUObjectColumn &)> GetHandle)
```

AST · строки 119–147

```
124 Объявляет — using namespace UE::Editor::DataStorage;
125 Объявляет — using namespace Queries;
127 Объявляет — TArray<RowHandle> RowHandles;
128 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
130 Вызывает DataStorage.RunQuery(Query, CreateDirectQueryCallbackBinding( [&RowHandles, &Objects](IDirectQueryContext& Context, const FTypedElementUObjectColumn* Fragments) { RowHandles.Append(Context.GetRowHandles()); for (const FTypedElementUObjectColumn& Fragment : TConstArrayView<const FTypedElementUObjectColumn>(Fragments, Context.GetRowCount())) { Objects.Add(Fragment.Object); } }))
140 Цикл — for (int32 Index = 0; Index < RowHandles.Num(); ++Index)
142   Если (FTypedElementHandle Handle = GetHandle(FTypedElementUObjectColumn{.Object = Objects[Index]}))
144     Вызывает DataStorage.AddColumn(RowHandles[Index], Compatibility::FTypedElementColumn{.Handle = Handle})
```

<a id="sym-240618"></a>

## PopulateElementHandles::__anonc7e43f670302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 132 · function

```
PopulateElementHandles::__anonc7e43f670302(IDirectQueryContext& Context, const FTypedElementUObjectColumn* Fragments)
```

Лямбда AST · строки 132–138

```
131 Захват лямбды — [&RowHandles, &Objects]
133 Вызывает RowHandles.Append(Context.GetRowHandles())
134 Перебор — for (const FTypedElementUObjectColumn& Fragment : TConstArrayView<const FTypedElementUObjectColumn>(Fragments, Context.GetRowCount()))
136   Вызывает Objects.Add(Fragment.Object)
```

<a id="sym-240619"></a>

## UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 149 · function

```
void UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled(bool bEnabled)
```

AST · строки 149–180

```
151 Объявляет — using namespace UE::Editor::DataStorage;
153 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
155 Если (bEnabled)
157   Вызывает PopulateElementHandles(*DataStorage, GetAllActorsQuery, [](const FTypedElementUObjectColumn& Column) -> FTypedElementHandle { const AActor* Actor = Cast<AActor>(Column.Object); return Actor ? UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor) : FTypedElementHandle{}; })
163   Вызывает RegisterQuery_ActorHandlePopulate(*DataStorage)
165   Вызывает PopulateElementHandles(*DataStorage, GetAllActorComponentsQuery, [](const FTypedElementUObjectColumn& Column) -> FTypedElementHandle { const UActorComponent* Component = Cast<UActorComponent>(Column.Object); return Component ? UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component) : FTypedElementHandle{}; })
171   Вызывает RegisterQuery_ActorComponentHandlePopulate(*DataStorage)
173 Иначе
175   Вызывает DataStorage->UnregisterQuery(ActorHandlePopulateQuery)
176   Вызывает DataStorage->UnregisterQuery(ActorComponentHandlePopulateQuery)
177   Записывает в ActorHandlePopulateQuery значение InvalidQueryHandle
178   Записывает в ActorComponentHandlePopulateQuery значение InvalidQueryHandle
```

<a id="sym-240620"></a>

## UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled::__anonc7e43f670402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 159 · function

```
FTypedElementHandle UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled::__anonc7e43f670402(const FTypedElementUObjectColumn& Column)
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — []
160 Объявляет — const AActor* Actor = Cast<AActor>(Column.Object);
161 Возвращает Actor ? UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor) : FTypedElementHandle{}
```

<a id="sym-240621"></a>

## UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled::__anonc7e43f670502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.cpp, строка 167 · function

```
FTypedElementHandle UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled::__anonc7e43f670502(const FTypedElementUObjectColumn& Column)
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — []
168 Объявляет — const UActorComponent* Component = Cast<UActorComponent>(Column.Object);
169 Возвращает Component ? UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component) : FTypedElementHandle{}
```

<a id="sym-240622"></a>

## UTypedElementActorHandleDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 24 · prototype

```
void UTypedElementActorHandleDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240610)

<a id="sym-240623"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 25 · prototype

```
void UTypedElementActorHandleDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240612)

<a id="sym-240624"></a>

## UTypedElementActorHandleDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 26 · prototype

```
void UTypedElementActorHandleDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240611)

<a id="sym-240625"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 28 · prototype

```
void UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorHandlePopulate(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240613)

<a id="sym-240626"></a>

## UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 29 · prototype

```
void UTypedElementActorHandleDataStorageFactory::RegisterQuery_ActorComponentHandlePopulate(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240615)

<a id="sym-240627"></a>

## UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementActorHandleFactory.h, строка 30 · prototype

```
void UTypedElementActorHandleDataStorageFactory::HandleBridgeEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0241.md#sym-240619)

<a id="sym-240628"></a>

## UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeCapabilities.cpp, строка 10 · function

```
FOnTypedElementBridgeEnabled & UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FOnTypedElementBridgeEnabled OnBridgeEnabled;
13 Возвращает OnBridgeEnabled
```

<a id="sym-240629"></a>

## UE::Editor::DataStorage::Compatibility::IsTypedElementBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeCapabilities.cpp, строка 16 · function

```
bool UE::Editor::DataStorage::Compatibility::IsTypedElementBridgeEnabled()
```

Возвращает результат UTypedElementBridgeDataStorageFactory::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UTypedElementBridgeDataStorageFactory::IsEnabled()
```

<a id="sym-240630"></a>

## FTedsTypedElementBridgeModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeModule.cpp, строка 10 · function

```
void FTedsTypedElementBridgeModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-240631"></a>

## FTedsTypedElementBridgeModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeModule.cpp, строка 14 · function

```
void FTedsTypedElementBridgeModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-240632"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FTedsTypedElementBridgeModule,TedsTypedElementBridge)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-240633"></a>

## UTypedElementBridgeDataStorageFactory::GetOrder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 26 · function

```
uint8 UTypedElementBridgeDataStorageFactory::GetOrder() const
```

AST · строки 26–29

```
28 Возвращает 110
```

<a id="sym-240634"></a>

## UTypedElementBridgeDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 31 · function

```
void UTypedElementBridgeDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 31–35

```
33 Вызывает Super::PreRegister(DataStorage)
34 Записывает в DebugEnabledDelegateHandle значение UE::Editor::DataStorage::Compatibility::Private::CVarBridgeEnabled->OnChangedDelegate().AddUObject(this, &UTypedElementBridgeDataStorageFactory::HandleOnEnabled)
```

<a id="sym-240635"></a>

## UTypedElementBridgeDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 37 · function

```
void UTypedElementBridgeDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 37–44

```
39 Вызывает UE::Editor::DataStorage::Compatibility::Private::CVarBridgeEnabled->OnChangedDelegate().Remove(DebugEnabledDelegateHandle)
40 Вызывает DebugEnabledDelegateHandle.Reset()
41 Вызывает CleanupTypedElementColumns(DataStorage)
43 Вызывает Super::PreShutdown(DataStorage)
```

<a id="sym-240636"></a>

## UTypedElementBridgeDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 46 · function

```
void UTypedElementBridgeDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 46–54

```
48 Вызывает Super::RegisterQueries(DataStorage)
50 Если (IsEnabled())
52   Вызывает RegisterQuery_NewUObject(DataStorage)
```

<a id="sym-240637"></a>

## UTypedElementBridgeDataStorageFactory::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 56 · function

```
bool UTypedElementBridgeDataStorageFactory::IsEnabled()
```

Возвращает результат UE::Editor::DataStorage::Compatibility::Private::CVarBridgeEnabled->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UE::Editor::DataStorage::Compatibility::Private::CVarBridgeEnabled->GetBool()
```

<a id="sym-240638"></a>

## UTypedElementBridgeDataStorageFactory::RegisterQuery_NewUObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 61 · function

```
void UTypedElementBridgeDataStorageFactory::RegisterQuery_NewUObject(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 61–69

```
63 Объявляет — using namespace UE::Editor::DataStorage::Queries;
65 Записывает в RemoveTypedElementRowHandleQuery значение DataStorage.RegisterQuery( Select() .ReadOnly<UE::Editor::DataStorage::Compatibility::FTypedElementColumn>() .Compile())
```

<a id="sym-240639"></a>

## UTypedElementBridgeDataStorageFactory::UnregisterQuery_NewUObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 71 · function

```
void UTypedElementBridgeDataStorageFactory::UnregisterQuery_NewUObject(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Передаёт управление DataStorage.UnregisterQuery с аргументами RemoveTypedElementRowHandleQuery. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает DataStorage.UnregisterQuery(RemoveTypedElementRowHandleQuery)
```

<a id="sym-240640"></a>

## UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 76 · function

```
void UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 76–93

```
78 Объявляет — using namespace UE::Editor::DataStorage::Queries;
82 Объявляет — TArray<RowHandle> Handles;
83 Вызывает DataStorage.RunQuery( RemoveTypedElementRowHandleQuery, CreateDirectQueryCallbackBinding( [&Handles](IDirectQueryContext& Context, const RowHandle*) { Handles.Append(Context.GetRowHandles()); }))
91 Вызывает DataStorage.BatchAddRemoveColumns(TConstArrayView<RowHandle>(Handles), {}, {Compatibility::FTypedElementColumn::StaticStruct()})
```

<a id="sym-240641"></a>

## UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns::__anon344bd0b50102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 87 · function

```
UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns::__anon344bd0b50102(IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [&Handles]
88 Вызывает Handles.Append(Context.GetRowHandles())
```

<a id="sym-240642"></a>

## UTypedElementBridgeDataStorageFactory::HandleOnEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.cpp, строка 95 · function

```
void UTypedElementBridgeDataStorageFactory::HandleOnEnabled(IConsoleVariable * CVar)
```

AST · строки 95–112

```
97 Объявляет — using namespace UE::Editor::DataStorage;
98 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
99 Объявляет — bool bIsEnabled = CVar->GetBool();
101 Если (bIsEnabled)
103   Вызывает RegisterQuery_NewUObject(*DataStorage)
104   Вызывает Compatibility::OnTypedElementBridgeEnabled().Broadcast(bIsEnabled)
106 Иначе
108   Вызывает Compatibility::OnTypedElementBridgeEnabled().Broadcast(bIsEnabled)
109   Вызывает CleanupTypedElementColumns(*DataStorage)
110   Вызывает UnregisterQuery_NewUObject(*DataStorage)
```

<a id="sym-240643"></a>

## UTypedElementBridgeDataStorageFactory::~UTypedElementBridgeDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 21 · prototype

```
UTypedElementBridgeDataStorageFactory::~UTypedElementBridgeDataStorageFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240644"></a>

## UTypedElementBridgeDataStorageFactory::GetOrder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 22 · prototype

```
uint8 UTypedElementBridgeDataStorageFactory::GetOrder() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240633)

<a id="sym-240645"></a>

## UTypedElementBridgeDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 23 · prototype

```
void UTypedElementBridgeDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240634)

<a id="sym-240646"></a>

## UTypedElementBridgeDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 24 · prototype

```
void UTypedElementBridgeDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240635)

<a id="sym-240647"></a>

## UTypedElementBridgeDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 25 · prototype

```
void UTypedElementBridgeDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240636)

<a id="sym-240648"></a>

## UTypedElementBridgeDataStorageFactory::IsEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 27 · prototype

```
bool UTypedElementBridgeDataStorageFactory::IsEnabled()
```

[Разбор связанной реализации](symbols-0241.md#sym-240637)

<a id="sym-240649"></a>

## UTypedElementBridgeDataStorageFactory::RegisterQuery_NewUObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 30 · prototype

```
void UTypedElementBridgeDataStorageFactory::RegisterQuery_NewUObject(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240638)

<a id="sym-240650"></a>

## UTypedElementBridgeDataStorageFactory::UnregisterQuery_NewUObject

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 31 · prototype

```
void UTypedElementBridgeDataStorageFactory::UnregisterQuery_NewUObject(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240639)

<a id="sym-240651"></a>

## UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 32 · prototype

```
void UTypedElementBridgeDataStorageFactory::CleanupTypedElementColumns(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240640)

<a id="sym-240652"></a>

## UTypedElementBridgeDataStorageFactory::HandleOnEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Private/TedsTypedElementBridge/TedsTypedElementBridgeQueries.h, строка 33 · prototype

```
void UTypedElementBridgeDataStorageFactory::HandleOnEnabled(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0241.md#sym-240642)

<a id="sym-240653"></a>

## UE::Editor::DataStorage::Compatibility::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Public/TedsTypedElementBridge/TedsTypedElementBridgeCapabilities.h, строка 9 · prototype

```
UE::Editor::DataStorage::Compatibility::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTypedElementBridgeEnabled,bool)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTypedElementBridgeEnabled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-240654"></a>

## UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Public/TedsTypedElementBridge/TedsTypedElementBridgeCapabilities.h, строка 11 · prototype

```
FOnTypedElementBridgeEnabled & UE::Editor::DataStorage::Compatibility::OnTypedElementBridgeEnabled()
```

[Разбор связанной реализации](symbols-0241.md#sym-240628)

<a id="sym-240655"></a>

## UE::Editor::DataStorage::Compatibility::IsTypedElementBridgeEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/Public/TedsTypedElementBridge/TedsTypedElementBridgeCapabilities.h, строка 12 · prototype

```
bool UE::Editor::DataStorage::Compatibility::IsTypedElementBridgeEnabled()
```

[Разбор связанной реализации](symbols-0241.md#sym-240629)

<a id="sym-240656"></a>

## FUnifiedFavoritesModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/UnifiedFavoritesModule.cpp, строка 10 · function

```
void FUnifiedFavoritesModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-240657"></a>

## FUnifiedFavoritesModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/UnifiedFavoritesModule.cpp, строка 14 · function

```
void FUnifiedFavoritesModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-240658"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/UnifiedFavoritesModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FUnifiedFavoritesModule,UnifiedFavorites)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-240659"></a>

## FOutlinerFavoriteHeaderConstructor::FOutlinerFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.cpp, строка 21 · function

```
FOutlinerFavoriteHeaderConstructor::FOutlinerFavoriteHeaderConstructor()
```

AST · строки 21–24

```
22 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
23 Пустое тело функции.
```

<a id="sym-240660"></a>

## FOutlinerFavoriteHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.cpp, строка 26 · function

```
TSharedPtr<SWidget> FOutlinerFavoriteHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 26–51

```
33 Объявляет — using namespace UE::Editor::DataStorage;
34 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
40 Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .HeightOverride(18.f) .WidthOverride(18.f) [ SNew(SImage) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .Image(FAppStyle::Get().GetBrush("Icons.Star")) .ToolTipText(LOCTEXT("OutlinerFavoriteHeaderTooltip", "Favorite")) ]
```

<a id="sym-240661"></a>

## UUnifiedFavoritesOutlinerFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.cpp, строка 57 · function

```
void UUnifiedFavoritesOutlinerFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 57–67

```
60 Объявляет — using namespace UE::Editor::DataStorage;
61 Объявляет — using namespace UE::Editor::DataStorage::Queries;
63 Объявляет — FConditions OutlinerColumns = TColumn<FFavoriteTag>() || TColumn<FTypedElementUObjectColumn>() || TColumn<FFolderTag>();
65 Вызывает DataStorageUi.RegisterWidgetFactory<FOutlinerFavoriteHeaderConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Header", NAME_None).GeneratePurposeID()), OutlinerColumns)
```

<a id="sym-240662"></a>

## FOutlinerFavoriteHeaderConstructor::FOutlinerFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.h, строка 17 · prototype

```
FOutlinerFavoriteHeaderConstructor::FOutlinerFavoriteHeaderConstructor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240659)

<a id="sym-240663"></a>

## FOutlinerFavoriteHeaderConstructor::~FOutlinerFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.h, строка 18 · prototype

```
FOutlinerFavoriteHeaderConstructor::~FOutlinerFavoriteHeaderConstructor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240664"></a>

## FOutlinerFavoriteHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.h, строка 20 · prototype

```
TSharedPtr<SWidget> FOutlinerFavoriteHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240660)

<a id="sym-240665"></a>

## UUnifiedFavoritesOutlinerFactory::~UUnifiedFavoritesOutlinerFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.h, строка 35 · prototype

```
UUnifiedFavoritesOutlinerFactory::~UUnifiedFavoritesOutlinerFactory()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240666"></a>

## UUnifiedFavoritesOutlinerFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesOutlinerWidget.h, строка 37 · prototype

```
void UUnifiedFavoritesOutlinerFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240661)

<a id="sym-240667"></a>

## UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 30 · function

```
int32 UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 30–33

```
32 Возвращает 0
```

<a id="sym-240668"></a>

## UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 35 · function

```
FPrefixInfo UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 35–38

```
37 Возвращает CreateSortPrefix(ByteIndex, static_cast<int32>(!Storage.HasColumns<FFavoriteTag>(Row)))
```

<a id="sym-240669"></a>

## UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 40 · function

```
ESortType UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::GetSortType() const
```

AST · строки 40–43

```
42 Возвращает ESortType::FixedSize64
```

<a id="sym-240670"></a>

## UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 45 · function

```
FText UE::Editor::DataStorage::Private::FFavoriteWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "FavoriteWidgetSorter", "Favorite Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("FavoriteWidgetSorter", "Favorite Sorter")
```

<a id="sym-240671"></a>

## UE::Editor::DataStorage::Private::MakeFavoritesWidgetContainer

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 55 · function

```
TSharedRef<SWidget> UE::Editor::DataStorage::Private::MakeFavoritesWidgetContainer(const TSharedRef<SWidget> & FavoritesWidget)
```

AST · строки 55–65

```
57 Возвращает SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .HeightOverride(18.f) .WidthOverride(18.f) [ FavoritesWidget ]
```

<a id="sym-240672"></a>

## FTableFavoriteHeaderConstructor::FTableFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 72 · function

```
FTableFavoriteHeaderConstructor::FTableFavoriteHeaderConstructor()
```

AST · строки 72–75

```
73 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
74 Пустое тело функции.
```

<a id="sym-240673"></a>

## FTableFavoriteHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 77 · function

```
TSharedPtr<SWidget> FTableFavoriteHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 77–94

```
81 Объявляет — using namespace UE::Editor::DataStorage;
82 Вызывает DataStorage->AddColumn(WidgetRow, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
88 Возвращает Private::MakeFavoritesWidgetContainer( SNew(SImage) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) .Image(FAppStyle::Get().GetBrush("Icons.Star")) .ToolTipText(LOCTEXT("TableFavoriteHeaderTooltip", "Favorite")) )
```

<a id="sym-240674"></a>

## FTableFavoriteWidgetConstructor::FTableFavoriteWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 100 · function

```
FTableFavoriteWidgetConstructor::FTableFavoriteWidgetConstructor()
```

AST · строки 100–103

```
101 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
102 Пустое тело функции.
```

<a id="sym-240675"></a>

## FTableFavoriteWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 105 · function

```
TSharedPtr<SWidget> FTableFavoriteWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 105–124

```
113 Объявляет — using namespace UE::Editor::DataStorage;
114 Если (!DataStorage->IsRowAvailable(TargetRow))
116   Возвращает SNew(STextBlock) .Text(LOCTEXT("MissingRowReferenceColumn", "Unable to retrieve row reference."))
120 Возвращает Private::MakeFavoritesWidgetContainer( SNew(SUnifiedFavoritesWidget, DataStorage) .RowHandle(TargetRow) )
```

<a id="sym-240676"></a>

## FTableFavoriteWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 126 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTableFavoriteWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 126–135

```
130 Объявляет — using namespace UE::Editor::DataStorage;
131 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<Private::FFavoriteWidgetSorter>() })
```

<a id="sym-240677"></a>

## UUnifiedFavoritesTableFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.cpp, строка 141 · function

```
void UUnifiedFavoritesTableFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 141–152

```
144 Объявляет — using namespace UE::Editor::DataStorage;
145 Объявляет — using namespace UE::Editor::DataStorage::Queries;
148 Объявляет — FConditions OutlinerColumns = TColumn<FFavoriteTag>() || TColumn<FTypedElementUObjectColumn>() || TColumn<FFolderTag>();
150 Вызывает DataStorageUi.RegisterWidgetFactory<FTableFavoriteWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("SceneOutliner", "Cell", NAME_None).GeneratePurposeID()), OutlinerColumns)
```

<a id="sym-240678"></a>

## FTableFavoriteWidgetConstructor::FTableFavoriteWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 20 · prototype

```
FTableFavoriteWidgetConstructor::FTableFavoriteWidgetConstructor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240674)

<a id="sym-240679"></a>

## FTableFavoriteWidgetConstructor::~FTableFavoriteWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 21 · prototype

```
FTableFavoriteWidgetConstructor::~FTableFavoriteWidgetConstructor()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240680"></a>

## FTableFavoriteWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 23 · prototype

```
TSharedPtr<SWidget> FTableFavoriteWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240675)

<a id="sym-240681"></a>

## FTableFavoriteWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 29 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTableFavoriteWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240676)

<a id="sym-240682"></a>

## FTableFavoriteHeaderConstructor::FTableFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 40 · prototype

```
FTableFavoriteHeaderConstructor::FTableFavoriteHeaderConstructor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240672)

<a id="sym-240683"></a>

## FTableFavoriteHeaderConstructor::~FTableFavoriteHeaderConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 41 · prototype

```
FTableFavoriteHeaderConstructor::~FTableFavoriteHeaderConstructor()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240684"></a>

## FTableFavoriteHeaderConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 43 · prototype

```
TSharedPtr<SWidget> FTableFavoriteHeaderConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240673)

<a id="sym-240685"></a>

## UUnifiedFavoritesTableFactory::~UUnifiedFavoritesTableFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 61 · prototype

```
UUnifiedFavoritesTableFactory::~UUnifiedFavoritesTableFactory()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240686"></a>

## UUnifiedFavoritesTableFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesTableWidget.h, строка 63 · prototype

```
void UUnifiedFavoritesTableFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240677)

<a id="sym-240687"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 9 · function

```
void UE::Editor::DataStorage::SUnifiedFavoritesWidget::Construct(const FArguments & InArgs,ICoreProvider * InDataStorage)
```

AST · строки 9–26

```
11 Вызывает check(InDataStorage)
12 Записывает в DataStorage значение InDataStorage
13 Записывает в TargetRow значение InArgs._RowHandle
15 Записывает в FavoriteBrush значение FAppStyle::GetBrush("Icons.Star")
16 Записывает в NotFavoriteBrush значение FAppStyle::GetBrush("PropertyWindow.Favorites_Disabled")
18 Записывает в ActiveColor значение InArgs._ActiveColor
19 Записывает в NotActiveColor значение InArgs._NotActiveColor
21 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &SUnifiedFavoritesWidget::GetForegroundColor) .Image(this, &SUnifiedFavoritesWidget::GetBrush) )
```

<a id="sym-240688"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsFavorite

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 29 · function

```
bool UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsFavorite() const
```

AST · строки 29–32

```
31 Возвращает DataStorage->HasColumns<FFavoriteTag>(TargetRow)
```

<a id="sym-240689"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::ToggleFavorite

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 35 · function

```
void UE::Editor::DataStorage::SUnifiedFavoritesWidget::ToggleFavorite() const
```

AST · строки 35–52

```
37 Если (!IsInteractable())
39   Завершает вызов без значения
42 Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(TargetRow)
44 Если (DataStorage->HasColumns<FFavoriteTag>(TargetRow))
46   Вызывает DataStorage->RemoveColumn<FFavoriteTag>(TargetRow)
48 Иначе
50   Вызывает DataStorage->AddColumn<FFavoriteTag>(TargetRow)
```

<a id="sym-240690"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsInteractable

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 54 · function

```
bool UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsInteractable() const
```

Возвращает результат DataStorage->IsRowAvailable с аргументами TargetRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает DataStorage->IsRowAvailable(TargetRow)
```

<a id="sym-240691"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::SetTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 59 · function

```
void UE::Editor::DataStorage::SUnifiedFavoritesWidget::SetTargetRow(RowHandle InTargetRow)
```

Выполняет присваивание TargetRow из InTargetRow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в TargetRow значение InTargetRow
```

<a id="sym-240692"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 64 · function

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::HandleClick() const
```

AST · строки 64–74

```
66 Если (!IsEnabled())
68   Возвращает FReply::Unhandled()
71 Вызывает ToggleFavorite()
73 Возвращает FReply::Handled()
```

<a id="sym-240693"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 76 · function

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает HandleClick()
```

<a id="sym-240694"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 81 · function

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 81–89

```
83 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
85   Возвращает HandleClick()
88 Возвращает FReply::Unhandled()
```

<a id="sym-240695"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonUp

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 91 · function

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–99

```
93 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
95   Возвращает FReply::Handled()
98 Возвращает FReply::Unhandled()
```

<a id="sym-240696"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetBrush

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 101 · function

```
const FSlateBrush * UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetBrush() const
```

AST · строки 101–104

```
103 Возвращает IsFavorite() ? FavoriteBrush : NotFavoriteBrush
```

<a id="sym-240697"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.cpp, строка 106 · function

```
FSlateColor UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetForegroundColor() const
```

AST · строки 106–127

```
108 Если (!IsInteractable())
110   Возвращает FLinearColor::Transparent
113 Если (!IsFavorite() && !IsHovered())
115   Возвращает NotActiveColor
118 Объявляет — FLinearColor Color = ActiveColor.GetSpecifiedColor();
120 Если (IsHovered())
122   Объявляет — constexpr float Darken = .8f;
123   Обновляет Color операцией *= с Darken
126 Возвращает Color
```

<a id="sym-240698"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 15 · function

```
UE::Editor::DataStorage::SUnifiedFavoritesWidget::SLATE_BEGIN_ARGS(SUnifiedFavoritesWidget)
```

AST · строки 15–19

```
15 Инициализирует — : _ActiveColor(FAppStyle::Get().GetSlateColor("Colors.Foreground")), _NotActiveColor(FAppStyle::Get().GetSlateColor("Colors.Transparent"))
18 Пустое тело функции.
```

<a id="sym-240699"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 20 · prototype

```
UE::Editor::DataStorage::SUnifiedFavoritesWidget::SLATE_ARGUMENT(FSlateColor,ActiveColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-240700"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsInteractable

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 28 · prototype

```
bool UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsInteractable() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240690)

<a id="sym-240701"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::SetTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 31 · prototype

```
void UE::Editor::DataStorage::SUnifiedFavoritesWidget::SetTargetRow(RowHandle InTargetRow)
```

[Разбор связанной реализации](symbols-0241.md#sym-240691)

Комментарий исходника

```
Directly sets the resolved target row (called by the mapping resolution processor).
```

<a id="sym-240702"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsFavorite

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 34 · prototype

```
bool UE::Editor::DataStorage::SUnifiedFavoritesWidget::IsFavorite() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240688)

<a id="sym-240703"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::ToggleFavorite

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 36 · prototype

```
void UE::Editor::DataStorage::SUnifiedFavoritesWidget::ToggleFavorite() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240689)

<a id="sym-240704"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::HandleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 38 · prototype

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::HandleClick() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240692)

<a id="sym-240705"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDoubleClick

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 40 · prototype

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240693)

<a id="sym-240706"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDown

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 42 · prototype

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240694)

<a id="sym-240707"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonUp

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 44 · prototype

```
FReply UE::Editor::DataStorage::SUnifiedFavoritesWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0241.md#sym-240695)

<a id="sym-240708"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetForegroundColor

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 46 · prototype

```
FSlateColor UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240697)

<a id="sym-240709"></a>

## UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetBrush

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/Private/Widgets/UnifiedFavoritesWidget.h, строка 48 · prototype

```
const FSlateBrush * UE::Editor::DataStorage::SUnifiedFavoritesWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240696)

<a id="sym-240710"></a>

## UE::Editor::CrashDiagnostics::Private::__anonf3bec45d0102

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 32 · function

```
UE::Editor::CrashDiagnostics::Private::__anonf3bec45d0102()
```

Лямбда AST · строки 32–44

```
31 Захват лямбды — []
33 Объявляет — using namespace UE::Editor::DataStorage;
34 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
36   Если (FCrashDiagnosticsModule* Module = FCrashDiagnosticsModule::Get())
38     Вызывает DataStorage->RemoveAllRowsWith<FEditorCrashGUIDColumn>()
39     Вызывает GConfig->LoadFile(UCrashDiagnosticsSettings::StaticClass()->GetConfigName())
40     Вызывает Module->LoadCrashDiagnosticsSettings()
41     Вызывает Module->AddCrashesToDataStorage(*DataStorage)
```

<a id="sym-240711"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::StartupModule

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 52 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::StartupModule()
```

AST · строки 52–57

```
54 Объявляет — using namespace UE::Editor::DataStorage;
56 Вызывает FEditorDelegates::OnEditorInitialized.AddRaw(this, &FCrashDiagnosticsModule::OnEditorInitialized)
```

<a id="sym-240712"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::ShutdownModule

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 59 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::ShutdownModule()
```

Передаёт управление FEditorDelegates::OnEditorInitialized.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FEditorDelegates::OnEditorInitialized.RemoveAll(this)
```

<a id="sym-240713"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 64 · function

```
TArray<TSharedRef<FPrimaryCrashProperties>> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes()
```

AST · строки 64–126

```
66 Объявляет — TArray<TSharedRef<FPrimaryCrashProperties>> Crashes;
68 Объявляет — const FString CrashFolder = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Crashes"));
69 Если (!FPaths::DirectoryExists(CrashFolder))
71   Возвращает Crashes
74 Вызывает IFileManager::Get().IterateDirectory(*CrashFolder, [&Crashes](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { const FPlatformErrorReport ErrorReport(FilenameOrDirectory); FString Filename; // CrashContext.runtime-xml has the precedence over the WER if (ErrorReport.FindFirstReportFileWithExtension(Filename, FGenericCrashContext::CrashContextExtension)) { const bool bIsReadOnly = true; Crashes.Add(MakeShared<FCrashContext>(FilenameOrDirectory / Filename, bIsReadOnly)); } else if (ErrorReport.FindFirstReportFileWithExtension(Filename, TEXT(".xml"))) { const bool bIsReadOnly = true; Crashes.Add(MakeShared<FCrashWERContext>(FilenameOrDirectory / Filename, bIsReadOnly)); } } return true; } )
97 Ветка препроцессора — #if 0 // FCrashProperties do not load by default. Uncomment this for debugging
98   Перебор — for (TSharedRef<FPrimaryCrashProperties>& Crash : Crashes)
100     Вызывает Crash->EngineModeEx.AsString()
101     Вызывает Crash->PlatformFullName.AsString()
102     Вызывает Crash->CommandLine.AsString()
103     Вызывает Crash->UserName.AsString()
104     Вызывает Crash->LoginId.AsString()
105     Вызывает Crash->EpicAccountId.AsString()
106     Вызывает Crash->GameSessionID.AsString()
107     Вызывает Crash->CallStack.AsString()
108     Вызывает Crash->PCallStack.AsString()
109     Вызывает Crash->PCallStackHashProperty.AsString()
110     Вызывает Crash->SourceContext.AsString()
111     Вызывает Crash->Modules.AsString()
112     Вызывает Crash->UserDescription.AsString()
113     Вызывает Crash->UserActivityHint.AsString()
114     Вызывает Crash->ErrorMessage.AsString()
115     Вызывает Crash->FullCrashDumpLocation.AsString()
116     Вызывает Crash->TimeOfCrash.AsInt64()
117     Вызывает Crash->bAllowToBeContacted.AsBool()
118     Вызывает Crash->CrashReporterMessage.AsString()
119     Вызывает Crash->PlatformCallbackResult.AsInt64()
120     Вызывает Crash->CrashReportClientVersion.AsString()
121     Вызывает Crash->CPUBrand.AsString()
125 Возвращает Crashes
```

<a id="sym-240714"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes::__anonf3bec45d0202

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 76 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes::__anonf3bec45d0202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 76–94

```
75 Захват лямбды — [&Crashes]
77 Если (bIsDirectory)
79   Объявляет — const FPlatformErrorReport ErrorReport(FilenameOrDirectory);
80   Объявляет — FString Filename;
82   Если (ErrorReport.FindFirstReportFileWithExtension(Filename, FGenericCrashContext::CrashContextExtension))
84     Объявляет — const bool bIsReadOnly = true;
85     Вызывает Crashes.Add(MakeShared<FCrashContext>(FilenameOrDirectory / Filename, bIsReadOnly))
87   Иначе
87     Если (ErrorReport.FindFirstReportFileWithExtension(Filename, TEXT(".xml")))
89       Объявляет — const bool bIsReadOnly = true;
90       Вызывает Crashes.Add(MakeShared<FCrashWERContext>(FilenameOrDirectory / Filename, bIsReadOnly))
93 Возвращает true
```

<a id="sym-240715"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 128 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 128–132

```
130 Объявляет — const TArray<TSharedRef<FPrimaryCrashProperties>> Crashes = RetrieveSavedCrashes();
131 Вызывает AddCrashesToDataStorage(DataStorage, Crashes)
```

<a id="sym-240716"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 134 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage(UE::Editor::DataStorage::ICoreProvider & DataStorage,const TArray<TSharedRef<FPrimaryCrashProperties>> & Crashes)
```

AST · строки 134–230

```
136 Объявляет — using namespace UE::Editor::DataStorage;
137 Объявляет — using namespace UE::Editor::CrashDiagnostics;
140 Объявляет — TableHandle CrashTable = DataStorage.FindTable(DataTableName);
141 Вызывает check(CrashTable != InvalidTableHandle)
143 Объявляет — bool bHadCrashLastSession = false;
144 Перебор — for (const TSharedRef<FPrimaryCrashProperties>& Crash : Crashes)
146   Объявляет — FMapKey Key = FMapKey(Crash->CrashGUID);
147   Объявляет — RowHandle Row = DataStorage.LookupMappedRow(MappingDomain, Key);
148   Объявляет — FDateTime CrashTime(Crash->TimeOfCrash.AsInt64());
150   Если (!DataStorage.IsRowAvailable(Row))
152     Записывает в Row значение DataStorage.AddRow(CrashTable)
154     Объявляет — FString Folder = FPaths::GetPath(Crash->GetXmlFilepath());
155     Объявляет — const FPlatformErrorReport ErrorReport(Folder);
156     Объявляет — FEditorCrashFileReportsColumn CrashReports{ .XmlFilePath = Crash->GetXmlFilepath(), .ReportFilePaths = ErrorReport.GetFilesToUpload() };
158     Если (FString Filename; ErrorReport.FindFirstReportFileWithExtension(Filename, TEXT(".log")))
160       Записывает в CrashReports.LogFilePath значение ErrorReport.GetReportDirectory() / MoveTemp(Filename)
163     Вызывает DataStorage.AddColumn<FEditorCrashFileReportsColumn>(Row, MoveTemp(CrashReports))
164     Вызывает DataStorage.AddColumn<FEditorCrashGUIDColumn>(Row, { .CrashGUID = Crash->CrashGUID })
165     Вызывает DataStorage.AddColumn<FEditorCrashTimeColumn>(Row, { .TimeOfCrash = CrashTime, .TimeOfCrashString = FText::AsDateTime(CrashTime, EDateTimeStyle::Default, EDateTimeStyle::Default, FText::GetInvariantTimeZone()) })
169     Вызывает DataStorage.AddColumn<FEditorCrashTypeColumn>(Row, { .CrashType = Crash->CrashType })
170     Если (FString ErrorMessage = Crash->ErrorMessage.AsString().TrimStartAndEnd(); !ErrorMessage.IsEmpty())
172       Вызывает DataStorage.AddColumn<FEditorCrashErrorMessageColumn>(Row, { .ErrorMessage = MoveTemp(ErrorMessage) })
174     Если (FString CallStack = Crash->CallStack.AsString().TrimStartAndEnd(); !CallStack.IsEmpty())
176       Вызывает DataStorage.AddColumn<FEditorCrashCallStackColumn>(Row, { .CallStack = MoveTemp(CallStack) })
178     Если (FString SourceContext = Crash->SourceContext.AsString().TrimStartAndEnd(); !SourceContext.IsEmpty())
180       Вызывает DataStorage.AddColumn<FEditorCrashSourceContextColumn>(Row, { .SourceContext = MoveTemp(SourceContext) })
182     Если (FString UserActivity = Crash->UserActivityHint.AsString().TrimStartAndEnd(); !UserActivity.IsEmpty())
184       Вызывает DataStorage.AddColumn<FEditorCrashUserActivityHintColumn>(Row, { .UserActivityHint = MoveTemp(UserActivity) })
186     Если (Crash->bIsEnsure)
188       Вызывает DataStorage.AddColumn<FEditorCrashIsEnsureTag>(Row)
190     Если (Crash->bIsOOM)
192       Вызывает DataStorage.AddColumn<FEditorCrashIsOOMTag>(Row)
195     Если (PreviousSessionStartTime != FDateTime() && CrashTime > PreviousSessionStartTime)
197       Записывает в bHadCrashLastSession значение true
198       Если (!DataStorage.HasColumns<FEditorCrashIsNewTag>(Row))
200         Вызывает DataStorage.AddColumn<FEditorCrashIsNewTag>(Row)
204     Вызывает DataStorage.MapRow(MappingDomain, Key, Row)
210 Объявляет — TableHandle GlobalTable = DataStorage.FindTable(GlobalTableName);
211 Вызывает check(GlobalTable != InvalidTableHandle)
213 Объявляет — const FMapKey StateKey(LastSessionCrashStateRowKey);
214 Объявляет — RowHandle StateRow = DataStorage.LookupMappedRow(MappingDomain, StateKey);
215 Если (!DataStorage.IsRowAvailable(StateRow))
217   Записывает в StateRow значение DataStorage.AddRow(GlobalTable)
218   Вызывает DataStorage.MapRow(MappingDomain, StateKey, StateRow)
221 Если (bHadCrashLastSession && !DataStorage.HasColumns<FEditorCrashLastSessionTag>(StateRow))
223   Вызывает DataStorage.AddColumn<FEditorCrashLastSessionTag>(StateRow)
224   Вызывает DataStorage.AddColumn<FEditorPerformanceWarningColumn>(StateRow, { .Instigator = FName("CrashDiagnostics"), .Message = LOCTEXT("LastSessionCrashWarning", "The editor crashed in the previous session.") })
```

<a id="sym-240717"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 232 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync()
```

AST · строки 232–267

```
234 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, []() { TArray<TSharedRef<FPrimaryCrashProperties>> Crashes = RetrieveSavedCrashes(); AsyncTask(ENamedThreads::GameThread, [Crashes = MoveTemp(Crashes)]() mutable { using namespace UE::Editor::DataStorage; using namespace UE::Editor::CrashDiagnostics; ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); FCrashDiagnosticsModule* CrashDiagnosticsModule = Get(); if (!CrashDiagnosticsModule || !DataStorage) { return; } TPromise<FDelegateHandle> HandlePromise; TSharedFuture<FDelegateHandle> FutureHandle = HandlePromise.GetFuture().Share(); FDelegateHandle Handle = DataStorage->OnUpdate().AddLambda([Crashes = MoveTemp(Crashes), FutureHandle]() { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (DataStorage) { if (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get()) { CrashDiagnosticsModule->AddCrashesToDataStorage(*DataStorage, Crashes); } DataStorage->OnUpdate().Remove(FutureHandle.Get()); } }); HandlePromise.SetValue(Handle); }); })
```

<a id="sym-240718"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 235 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302()
```

Лямбда AST · строки 235–266

```
234 Захват лямбды — []
236 Объявляет — TArray<TSharedRef<FPrimaryCrashProperties>> Crashes = RetrieveSavedCrashes();
238 Вызывает AsyncTask(ENamedThreads::GameThread, [Crashes = MoveTemp(Crashes)]() mutable { using namespace UE::Editor::DataStorage; using namespace UE::Editor::CrashDiagnostics; ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); FCrashDiagnosticsModule* CrashDiagnosticsModule = Get(); if (!CrashDiagnosticsModule || !DataStorage) { return; } TPromise<FDelegateHandle> HandlePromise; TSharedFuture<FDelegateHandle> FutureHandle = HandlePromise.GetFuture().Share(); FDelegateHandle Handle = DataStorage->OnUpdate().AddLambda([Crashes = MoveTemp(Crashes), FutureHandle]() { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (DataStorage) { if (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get()) { CrashDiagnosticsModule->AddCrashesToDataStorage(*DataStorage, Crashes); } DataStorage->OnUpdate().Remove(FutureHandle.Get()); } }); HandlePromise.SetValue(Handle); })
```

<a id="sym-240719"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302::__anonf3bec45d0402

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 239 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302::__anonf3bec45d0402()
```

Лямбда AST · строки 239–265

```
238 Захват лямбды — [Crashes = MoveTemp(Crashes)]
240 Объявляет — using namespace UE::Editor::DataStorage;
241 Объявляет — using namespace UE::Editor::CrashDiagnostics;
243 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
244 Объявляет — FCrashDiagnosticsModule* CrashDiagnosticsModule = Get();
245 Если (!CrashDiagnosticsModule || !DataStorage)
247   Завершает вызов без значения
250 Объявляет — TPromise<FDelegateHandle> HandlePromise;
251 Объявляет — TSharedFuture<FDelegateHandle> FutureHandle = HandlePromise.GetFuture().Share();
252 Объявляет — FDelegateHandle Handle = DataStorage->OnUpdate().AddLambda([Crashes = MoveTemp(Crashes), FutureHandle]() { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (DataStorage) { if (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get()) { CrashDiagnosticsModule->AddCrashesToDataStorage(*DataStorage, Crashes); } DataStorage->OnUpdate().Remove(FutureHandle.Get()); } });
264 Вызывает HandlePromise.SetValue(Handle)
```

<a id="sym-240720"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302::__anonf3bec45d0402::__anonf3bec45d0502

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 253 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync::__anonf3bec45d0302::__anonf3bec45d0402::__anonf3bec45d0502()
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [Crashes = MoveTemp(Crashes), FutureHandle]
254 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
255 Если (DataStorage)
257   Если (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get())
259     Вызывает CrashDiagnosticsModule->AddCrashesToDataStorage(*DataStorage, Crashes)
261   Вызывает DataStorage->OnUpdate().Remove(FutureHandle.Get())
```

<a id="sym-240721"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::LoadCrashDiagnosticsSettings

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 269 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::LoadCrashDiagnosticsSettings()
```

AST · строки 269–274

```
271 Объявляет — UCrashDiagnosticsSettings* Settings = GetMutableDefault<UCrashDiagnosticsSettings>();
272 Вызывает Settings->LoadConfig()
273 Записывает в PreviousSessionStartTime значение Settings->LastSessionStartTime
```

<a id="sym-240722"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::SaveCrashDiagnosticsSettings

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 276 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::SaveCrashDiagnosticsSettings()
```

AST · строки 276–279

```
278 Вызывает GetMutableDefault<UCrashDiagnosticsSettings>()->SaveConfig()
```

<a id="sym-240723"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasCrashedLastSession

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 281 · function

```
bool UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasCrashedLastSession() const
```

AST · строки 281–295

```
283 Объявляет — using namespace UE::Editor::DataStorage;
284 Объявляет — using namespace UE::Editor::DataStorage::Queries;
285 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
286 Если (!DataStorage)
288   Возвращает false
291 Объявляет — const UTedsEditorCrashDataStorageFactory* Factory = DataStorage->FindFactory<UTedsEditorCrashDataStorageFactory>();
292 Объявляет — const QueryHandle Handle = ensure(Factory) ? Factory->GetHasCrashedLastSessionQueryHandle() : InvalidQueryHandle;
293 Объявляет — const FQueryResult Result = Handle != InvalidQueryHandle ? DataStorage->RunQuery(Handle) : FQueryResult();
294 Возвращает Result.Count > 0
```

<a id="sym-240724"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasUnreadCrashes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 297 · function

```
bool UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasUnreadCrashes() const
```

AST · строки 297–311

```
299 Объявляет — using namespace UE::Editor::DataStorage;
300 Объявляет — using namespace UE::Editor::DataStorage::Queries;
301 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
302 Если (!DataStorage)
304   Возвращает false
307 Объявляет — const UTedsEditorCrashDataStorageFactory* Factory = DataStorage->FindFactory<UTedsEditorCrashDataStorageFactory>();
308 Объявляет — const QueryHandle Handle = ensure(Factory) ? Factory->GetHasUnreadCrashesQueryHandle() : InvalidQueryHandle;
309 Объявляет — const FQueryResult Result = Handle != InvalidQueryHandle ? DataStorage->RunQuery(Handle) : FQueryResult();
310 Возвращает Result.Count > 0
```

<a id="sym-240725"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::CreateCrashLogPanel

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 313 · function

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::CreateCrashLogPanel()
```

Возвращает результат SNew с аргументами UE::Editor::CrashDiagnostics::SEditorCrashesPanel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает SNew(UE::Editor::CrashDiagnostics::SEditorCrashesPanel)
```

<a id="sym-240726"></a>

## UE::Editor::CrashDiagnostics::FindFirstDescendant

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 319 · function

```
TSharedPtr<T> UE::Editor::CrashDiagnostics::FindFirstDescendant(const TSharedRef<SWidget> & Root,FName RealWidgetClassName=NAME_None)
```

AST · строки 319–336

```
321 Если (Root->GetType() == (RealWidgetClassName.IsNone() ? T::StaticWidgetClass().GetWidgetType() : RealWidgetClassName))
323   Возвращает StaticCastSharedRef<T>(Root)
325 Если (FChildren* Children = Root->GetChildren())
327   Цикл — for (int32 i = 0; i < Children->Num(); ++i)
329     Если (TSharedPtr<T> Result = FindFirstDescendant<T>(Children->GetChildAt(i), RealWidgetClassName))
331       Возвращает Result
335 Возвращает nullptr
```

<a id="sym-240727"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 338 · function

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge(TSharedRef<SWidget> InWidget)
```

AST · строки 338–357

```
340 Объявляет — FCrashDiagnosticsModule* Module = Get();
341 Если (!Module)
343   Возвращает InWidget
347 Объявляет — TSharedPtr<SLayeredImage> LayeredImage = FindFirstDescendant<SLayeredImage>(InWidget, "SLayeredImage");
348 Если (LayeredImage)
350   Вызывает LayeredImage->AddLayer(TAttribute<const FSlateBrush*>::CreateLambda([]() { const FCrashDiagnosticsModule* Module = Get(); return Module ? Module->GetUnreadBadgeIcon() : nullptr; }))
356 Возвращает InWidget
```

<a id="sym-240728"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge::__anonf3bec45d0602

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 351 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge::__anonf3bec45d0602()
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — []
352 Объявляет — const FCrashDiagnosticsModule* Module = Get();
353 Возвращает Module ? Module->GetUnreadBadgeIcon() : nullptr
```

<a id="sym-240729"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetUnreadBadgeIcon

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 359 · function

```
const FSlateBrush * UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetUnreadBadgeIcon() const
```

AST · строки 359–362

```
361 Возвращает HasUnreadCrashes() ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-240730"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 364 · function

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized(double TimeToInitializeEditor)
```

AST · строки 364–395

```
366 Вызывает LoadCrashDiagnosticsSettings()
368 Объявляет — UCrashDiagnosticsSettings* Settings = GetMutableDefault<UCrashDiagnosticsSettings>();
369 Записывает в Settings->LastSessionStartTime значение FDateTime::UtcNow()
370 Вызывает Settings->SaveConfig()
374 Объявляет — using namespace UE::Editor::DataStorage;
375 Объявляет — auto StartupOperations = []() { if (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get()) { CrashDiagnosticsModule->AddCrashesToDataStorageAsync(); } };
383 Если (AreEditorDataStorageFeaturesEnabled())
385   Вызывает StartupOperations()
387 Иначе
389   Вызывает OnEditorDataStorageFeaturesEnabled().AddLambda([StartupOperations = MoveTemp(StartupOperations)]() { StartupOperations(); })
```

<a id="sym-240731"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized::__anonf3bec45d0702

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 376 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized::__anonf3bec45d0702()
```

Лямбда AST · строки 376–381

```
375 Захват лямбды — []
377 Если (FCrashDiagnosticsModule* CrashDiagnosticsModule = Get())
379   Вызывает CrashDiagnosticsModule->AddCrashesToDataStorageAsync()
```

<a id="sym-240732"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized::__anonf3bec45d0802

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/CrashDiagnosticsModule.cpp, строка 390 · function

```
UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized::__anonf3bec45d0802()
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [StartupOperations = MoveTemp(StartupOperations)]
391 Вызывает StartupOperations()
```

<a id="sym-240733"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::Construct

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 34 · function

```
void UE::Editor::CrashDiagnostics::SEditorCrashesPanel::Construct(const FArguments & InArgs)
```

AST · строки 34–52

```
36 Объявляет — using namespace UE::Editor::DataStorage;
37 Объявляет — using namespace UE::Editor::DataStorage::Queries;
39 Операция — this->ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() [ CreateTableWidget() ] + SSplitter::Slot() [ CreateDetailsWidget() ] ]
```

<a id="sym-240734"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateTableWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 54 · function

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateTableWidget()
```

AST · строки 54–140

```
56 Объявляет — using namespace UE::Editor::DataStorage;
57 Объявляет — using namespace UE::Editor::DataStorage::Queries;
59 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
60 Вызывает check(DataStorage)
61 Объявляет — TSharedRef<QueryStack::FQueryNode> QueryNode = MakeShared<QueryStack::FQueryNode>(*DataStorage, Select() .ReadOnly< FEditorCrashGUIDColumn, FEditorCrashTimeColumn, FEditorCrashErrorMessageColumn, FEditorCrashTypeColumn >() .Where() .None<FEditorCrashIsEnsureTag>() .Compile());
73 Записывает в SearchBox значение SNew(STedsSearchBox) .InSearchableQueryNode(QueryNode) .InSearchableQueryFlags(QueryStack::FQuerySearchNode::ESyncActions::RefreshOnUpdate) .OutSearchNode(&SearchNode)
78 Объявляет — TSharedPtr<FMetaData> GenericMetaData = MakeShared<FMetaData>();
79 Вызывает GenericMetaData->AddOrSetMutableData("bUseDisplayNameTooltip", true)
80 Объявляет — TSharedPtr<FColumnMetaData> ColumnMetaData = MakeShared<FColumnMetaData>(FEditorCrashTimeColumn::StaticStruct(), FColumnMetaData::EFlags::None);
81 Вызывает ColumnMetaData->AddOrSetMutableData("bColumnInitialSortIsAscending", false)
83 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5, 5, 5, 0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SearchBox.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .HasDownArrow(false) .OnGetMenuContent(this, &SEditorCrashesPanel::CreateSettingsMenuWidget) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .Padding(0, 5, 0, 0) .AutoHeight() [ SNew(STedsTableViewer) .QueryStack(SearchNode) .HeaderWidgetPurpose(UTedsEditorCrashDataStorageFactory::GetHeaderRowPurposeID()) .CellWidgetPurpose(UTedsEditorCrashDataStorageFactory::GetTableRowPurposeID()) .OnSelectionChanged(this, &SEditorCrashesPanel::OnSelectionChanged) .PrimaryColumn(FEditorCrashTimeColumn::StaticStruct()) .GenericMetaData(GenericMetaData) .ColumnMetaData({MoveTemp(ColumnMetaData)}) .Columns({ FEditorCrashTimeColumn::StaticStruct(), FEditorCrashTypeColumn::StaticStruct(), FEditorCrashErrorMessageColumn::StaticStruct(), }) ] ] ]
```

<a id="sym-240735"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateDetailsWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 142 · function

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateDetailsWidget()
```

AST · строки 142–209

```
144 Объявляет — using namespace UE::Editor::DataStorage;
146 Объявляет — static const TArray<TWeakObjectPtr<const UScriptStruct>> Rows = { FEditorCrashGUIDColumn::StaticStruct(), FEditorCrashTimeColumn::StaticStruct(), FEditorCrashTypeColumn::StaticStruct(), FEditorCrashFileReportsColumn::StaticStruct(), FEditorCrashErrorMessageColumn::StaticStruct(), FEditorCrashUserActivityHintColumn::StaticStruct(), FEditorCrashCallStackColumn::StaticStruct(), FEditorCrashSourceContextColumn::StaticStruct(), };
157 Объявляет — TSharedRef<FMetaData> NameMetaData = MakeShared<FMetaData>();
158 Вызывает NameMetaData->AddOrSetMutableData("Font", TEXT("NormalFontBold"))
159 Объявляет — TSharedRef<FMetaData> DataMetaData = MakeShared<FMetaData>();
160 Вызывает DataMetaData->AddOrSetMutableData("bUseEditableText", true)
162 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MinHeight(20.f) [ SNew(SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableColumnHeaderStyle>("TableView.Header.Column").NormalBrush) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("DetailsTitle", "Details")) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row").EvenRowBackgroundBrush) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .Padding(4.0f) [ SAssignNew(CrashRowDetails, SRowDetails) .SelectionMode(ESelectionMode::None) .Columns(Rows) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(SRowDetails::NameColumn) .ManualWidth(100.f) + SHeaderRow::Column(SRowDetails::DataColumn) ) .RowPadding(FMargin(0.f, 3.f)) .NameMetaData(NameMetaData) .DataMetaData(DataMetaData) ] ] ]
```

<a id="sym-240736"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateSettingsMenuWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 211 · function

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateSettingsMenuWidget()
```

AST · строки 211–234

```
213 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
214 Если (!ToolMenus)
216   Возвращает SNullWidget::NullWidget
219 Объявляет — UToolMenu* SettingsMenu = ToolMenus->FindMenu(SettingsMenuName);
221 Если (!SettingsMenu)
223   Записывает в SettingsMenu значение RegisterSettingsMenu()
226 Если (SettingsMenu)
228   Возвращает ToolMenus->GenerateWidget(SettingsMenu)
230 Иначе
232   Возвращает SNullWidget::NullWidget
```

<a id="sym-240737"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 236 · function

```
void UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged(UE::Editor::DataStorage::RowHandle RowHandle,ESelectInfo::Type SelectionType)
```

AST · строки 236–269

```
238 Записывает в SelectedRowHandle значение RowHandle
239 Вызывает CrashRowDetails->SetRow(RowHandle)
241 Если (NewCrashTimer)
243   Вызывает UnRegisterActiveTimer(NewCrashTimer.ToSharedRef())
244   Вызывает NewCrashTimer.Reset()
247 Объявляет — using namespace UE::Editor::DataStorage;
248 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
250 Если (!ensure(DataStorage) || !DataStorage->IsRowAssigned(RowHandle))
252   Завершает вызов без значения
255 Если (DataStorage->HasColumns(RowHandle, TArray{FEditorCrashIsNewTag::StaticStruct()}))
257   Записывает в NewCrashTimer значение RegisterActiveTimer(MarkAsReadDelaySeconds, FWidgetActiveTimerDelegate::CreateLambda( [this, RowHandle](double InCurrentTime, float InDeltaTime) { ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (SelectedRowHandle == RowHandle && DataStorage) { DataStorage->RemoveColumn(RowHandle, FEditorCrashIsNewTag::StaticStruct()); } NewCrashTimer.Reset(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-240738"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged::__anoned5be2010102

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 259 · function

```
UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged::__anoned5be2010102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 259–267

```
258 Захват лямбды — [this, RowHandle]
260 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
261 Если (SelectedRowHandle == RowHandle && DataStorage)
263   Вызывает DataStorage->RemoveColumn(RowHandle, FEditorCrashIsNewTag::StaticStruct())
265 Вызывает NewCrashTimer.Reset()
266 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-240739"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 271 · function

```
UToolMenu * UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu()
```

AST · строки 271–298

```
273 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
274 Если (!ToolMenus)
276   Возвращает nullptr
279 Объявляет — UToolMenu* SettingsMenu = ToolMenus->RegisterMenu(SettingsMenuName);
281 Объявляет — FToolMenuSection& SettingsMenuSection = SettingsMenu->AddSection("Settings", LOCTEXT("Settings", "Settings"));
283 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("AllSettings", LOCTEXT("OpenSettingsText", "More Editor Performance Settings..."), LOCTEXT("OpenSettingsToolTip", "Open the Editor Performance Settings Tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "EditorPerformanceSettings"); }), FCanExecuteAction() )))
296 Возвращает SettingsMenu
```

<a id="sym-240740"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu::__anoned5be2010202

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.cpp, строка 290 · function

```
UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu::__anoned5be2010202()
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — []
291 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "EditorPerformanceSettings")
```

<a id="sym-240741"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 30 · function

```
UE::Editor::CrashDiagnostics::SEditorCrashesPanel::SLATE_BEGIN_ARGS(SEditorCrashesPanel)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-240742"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::SLATE_END_ARGS

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 31 · prototype

```
UE::Editor::CrashDiagnostics::SEditorCrashesPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-240743"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateTableWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateTableWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240734)

<a id="sym-240744"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateDetailsWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateDetailsWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240735)

<a id="sym-240745"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateSettingsMenuWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::SEditorCrashesPanel::CreateSettingsMenuWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240736)

<a id="sym-240746"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 40 · prototype

```
void UE::Editor::CrashDiagnostics::SEditorCrashesPanel::OnSelectionChanged(UE::Editor::DataStorage::RowHandle RowHandle,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0241.md#sym-240737)

<a id="sym-240747"></a>

## UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SEditorCrashesPanel.h, строка 42 · prototype

```
UToolMenu * UE::Editor::CrashDiagnostics::SEditorCrashesPanel::RegisterSettingsMenu()
```

[Разбор связанной реализации](symbols-0241.md#sym-240739)

<a id="sym-240748"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::Construct

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.cpp, строка 14 · function

```
void UE::Editor::CrashDiagnostics::SFileHyperlink::Construct(const FArguments & InArgs,const FString & InPath)
```

AST · строки 14–29

```
16 Записывает в FullPath значение FPaths::ConvertRelativePathToFull(InPath)
17 Записывает в OpenAction значение InArgs._OpenAction
19 Операция — ChildSlot .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text(InArgs._TextOverride.IsSet() ? InArgs._TextOverride : FText::FromString(FPaths::GetCleanFilename(FullPath))) .ToolTipText( this, &SFileHyperlink::GetToolTipText) .OnNavigate(this, &SFileHyperlink::Open) ]
```

<a id="sym-240749"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::GetAction

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.cpp, строка 31 · function

```
SFileHyperlink::EOpenAction UE::Editor::CrashDiagnostics::SFileHyperlink::GetAction() const
```

AST · строки 31–59

```
33 Если (OpenAction == EOpenAction::None)
35   Возвращает EOpenAction::None
38 Объявляет — EOpenAction Action = EOpenAction::None;
39 Если (FPaths::FileExists(FullPath))
41   Если (OpenAction == EOpenAction::Auto || OpenAction == EOpenAction::OpenFileApplication)
43     Записывает в Action значение EOpenAction::OpenFileApplication
45   Иначе
45     Если (OpenAction == EOpenAction::OpenFolder)
47       Записывает в Action значение EOpenAction::OpenFolder
50 Иначе
50   Если (FPaths::DirectoryExists(FullPath))
52     Если (OpenAction == EOpenAction::Auto || OpenAction == EOpenAction::OpenFolder || OpenAction == EOpenAction::OpenFileApplication)
54       Записывает в Action значение EOpenAction::OpenFolder
58 Возвращает Action
```

<a id="sym-240750"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::Open

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.cpp, строка 61 · function

```
void UE::Editor::CrashDiagnostics::SFileHyperlink::Open() const
```

AST · строки 61–80

```
63 Объявляет — EOpenAction Action = GetAction();
64 Если (Action == EOpenAction::None)
66   Завершает вызов без значения
69 Если (Action == EOpenAction::OpenFileApplication)
71   Если (!FPlatformProcess::LaunchFileInDefaultExternalApplication(*FullPath))
73     Записывает в Action значение EOpenAction::OpenFolder
76 Если (Action == EOpenAction::OpenFolder)
78   Вызывает FPlatformProcess::ExploreFolder(*FullPath)
```

<a id="sym-240751"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::GetToolTipText

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.cpp, строка 82 · function

```
FText UE::Editor::CrashDiagnostics::SFileHyperlink::GetToolTipText() const
```

AST · строки 82–96

```
84 Объявляет — const EOpenAction Action = GetAction();
85 Если (Action == EOpenAction::None)
87   Возвращает FText::FromString(FullPath)
90 Возвращает FText::Format( Action == EOpenAction::OpenFileApplication ? LOCTEXT("OpenFileInDefaultApplication", "Open file in default application\n{0}") : LOCTEXT("OpenFolder", "Open folder\n{0}"), FText::FromString(FullPath) )
```

<a id="sym-240752"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 20 · function

```
UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_BEGIN_ARGS(SFileHyperlink)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-240753"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_ATTRIBUTE

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 22 · function

```
UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_ATTRIBUTE(FText,TextOverride)
```

Текст тела в диапазоне Ctags · строки 22–23

```
23 Строка реализации — EOpenAction::Auto
```

<a id="sym-240754"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_END_ARGS

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 24 · prototype

```
UE::Editor::CrashDiagnostics::SFileHyperlink::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-240755"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::GetAction

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 29 · prototype

```
EOpenAction UE::Editor::CrashDiagnostics::SFileHyperlink::GetAction() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240749)

<a id="sym-240756"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::Open

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 31 · prototype

```
void UE::Editor::CrashDiagnostics::SFileHyperlink::Open() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240750)

<a id="sym-240757"></a>

## UE::Editor::CrashDiagnostics::SFileHyperlink::GetToolTipText

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/SFileHyperlink.h, строка 33 · prototype

```
FText UE::Editor::CrashDiagnostics::SFileHyperlink::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240751)

<a id="sym-240758"></a>

## FEditorCrashGUIDWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 25 · function

```
TSharedPtr<SWidget> FEditorCrashGUIDWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 25–50

```
32 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
34 Объявляет — const FEditorCrashGUIDColumn* CrashGUID = DataStorage->GetColumn<FEditorCrashGUIDColumn>(TargetRow);
35 Объявляет — const FEditorCrashFileReportsColumn* FileReports = DataStorage->GetColumn<FEditorCrashFileReportsColumn>(TargetRow);
36 Если (!ensure(CrashGUID) || !ensure(FileReports))
38   Возвращает SNullWidget::NullWidget
41 Объявляет — using namespace UE::Editor::CrashDiagnostics;
42 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SFileHyperlink, FileReports->GetCrashReportFolder()) .TextOverride(Binder.BindText(&FEditorCrashGUIDColumn::CrashGUID)) .OpenAction(SFileHyperlink::EOpenAction::OpenFolder) ]
```

<a id="sym-240759"></a>

## FEditorCrashTimeWidgetSorter::GetShortName

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 60 · function

```
FText FEditorCrashTimeWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "FEditorCrashTimeWidgetSorter", "Editor Crash Time Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("FEditorCrashTimeWidgetSorter", "Editor Crash Time Sorter")
```

<a id="sym-240760"></a>

## FEditorCrashTimeWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 65 · function

```
UE::Editor::DataStorage::FPrefixInfo FEditorCrashTimeWidgetSorter::CalculatePrefix(const FEditorCrashTimeColumn & Column,uint32 ByteIndex) const
```

AST · строки 65–68

```
67 Возвращает UE::Editor::DataStorage::CreateSortPrefix(ByteIndex, Column.TimeOfCrash.GetTicks())
```

<a id="sym-240761"></a>

## FEditorCrashTimeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 72 · function

```
TSharedPtr<SWidget> FEditorCrashTimeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 72–109

```
79 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
81 Объявляет — const FEditorCrashTimeColumn* CrashTime = DataStorage->GetColumn<FEditorCrashTimeColumn>(TargetRow);
82 Если (!ensure(CrashTime))
84   Возвращает SNullWidget::NullWidget
87 Объявляет — TSharedPtr<SWidget> Widget;
88 Объявляет — TAttribute<FText> TextAttribute = Binder.BindData(&FEditorCrashTimeColumn::TimeOfCrashString);
90 Объявляет — const bool* bUseEditableText = Arguments.FindForColumnOrGeneric<FEditorCrashTimeColumn>("bUseEditableText").TryGetExact<bool>();
91 Если (bUseEditableText && (*bUseEditableText))
93   Записывает в Widget значение SNew(SEditableText) .IsReadOnly(true) .Text(MoveTemp(TextAttribute))
97 Иначе
99   Записывает в Widget значение SNew(STextBlock) .Text(MoveTemp(TextAttribute))
103 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ Widget.ToSharedRef() ]
```

<a id="sym-240762"></a>

## FEditorCrashTimeWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 111 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FEditorCrashTimeWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 111–121

```
116 Объявляет — using namespace UE::Editor::DataStorage;
117 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FEditorCrashTimeWidgetSorter>() })
```

<a id="sym-240763"></a>

## FEditorCrashTimeTableRowWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 128 · function

```
TSharedPtr<SWidget> FEditorCrashTimeTableRowWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 128–162

```
130 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
132 Объявляет — const FEditorCrashTimeColumn* CrashTime = DataStorage->GetColumn<FEditorCrashTimeColumn>(TargetRow);
133 Объявляет — const FEditorCrashGUIDColumn* CrashGUID = DataStorage->GetColumn<FEditorCrashGUIDColumn>(TargetRow);
134 Если (!ensure(CrashTime) || !ensure(CrashGUID))
136   Возвращает SNullWidget::NullWidget
139 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Font_Lambda([DataStorage, TargetRow]() { const bool IsNewCrash = DataStorage->HasColumns(TargetRow, TArray{FEditorCrashIsNewTag::StaticStruct()}); return IsNewCrash ? FAppStyle::Get().GetFontStyle("NormalFontBold") : FAppStyle::Get().GetFontStyle("NormalText"); }) .Text(Binder.BindData(&FEditorCrashTimeColumn::TimeOfCrashString, [DataStorage, TargetRow](const FText& InTimeOfCrash) mutable { const bool IsNewCrash = DataStorage->HasColumns(TargetRow, TArray{FEditorCrashIsNewTag::StaticStruct()}); return FText::Format(LOCTEXT("NewFmt", "{0}{1}"), IsNewCrash ? INVTEXT("*") : FText::GetEmpty(), InTimeOfCrash ); })) .ToolTipText(Binder.BindText(&FEditorCrashGUIDColumn::CrashGUID)) ]
```

<a id="sym-240764"></a>

## FEditorCrashTimeTableRowWidgetConstructor::CreateWidget::__anon124add340102

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 145 · function

```
FEditorCrashTimeTableRowWidgetConstructor::CreateWidget::__anon124add340102()
```

Лямбда AST · строки 145–150

```
144 Захват лямбды — [DataStorage, TargetRow]
146 Объявляет — const bool IsNewCrash = DataStorage->HasColumns(TargetRow, TArray{FEditorCrashIsNewTag::StaticStruct()});
147 Возвращает IsNewCrash ? FAppStyle::Get().GetFontStyle("NormalFontBold") : FAppStyle::Get().GetFontStyle("NormalText")
```

<a id="sym-240765"></a>

## FEditorCrashTimeTableRowWidgetConstructor::CreateWidget::__anon124add340202

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 152 · function

```
FEditorCrashTimeTableRowWidgetConstructor::CreateWidget::__anon124add340202(const FText& InTimeOfCrash)
```

Лямбда AST · строки 152–159

```
151 Захват лямбды — [DataStorage, TargetRow]
153 Объявляет — const bool IsNewCrash = DataStorage->HasColumns(TargetRow, TArray{FEditorCrashIsNewTag::StaticStruct()});
155 Возвращает FText::Format(LOCTEXT("NewFmt", "{0}{1}"), IsNewCrash ? INVTEXT("*") : FText::GetEmpty(), InTimeOfCrash )
```

<a id="sym-240766"></a>

## FEditorCrashTimeTableRowWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 164 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FEditorCrashTimeTableRowWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 164–171

```
166 Объявляет — using namespace UE::Editor::DataStorage;
167 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FEditorCrashTimeWidgetSorter>() })
```

<a id="sym-240767"></a>

## FEditorCrashErrorMessageWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 178 · function

```
TSharedPtr<SWidget> FEditorCrashErrorMessageWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 178–194

```
180 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
182 Объявляет — const FEditorCrashErrorMessageColumn* ErrorMessage = DataStorage->GetColumn<FEditorCrashErrorMessageColumn>(TargetRow);
183 Если (!ensure(ErrorMessage))
185   Возвращает SNullWidget::NullWidget
188 Возвращает SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Style(UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle()) .BackgroundColor(FStyleColors::Background) .Padding(FMargin(3.0f, 0.f)) .Text(Binder.BindText(&FEditorCrashErrorMessageColumn::ErrorMessage))
```

<a id="sym-240768"></a>

## FEditorCrashErrorMessageCompactWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 196 · function

```
TSharedPtr<SWidget> FEditorCrashErrorMessageCompactWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 196–234

```
203 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
205 Объявляет — const FEditorCrashErrorMessageColumn* ErrorMessage = DataStorage->GetColumn<FEditorCrashErrorMessageColumn>(TargetRow);
206 Если (!ensure(ErrorMessage))
208   Возвращает SNullWidget::NullWidget
211 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .MaxWidth(0.f) .AutoWidth() [ SNew(STextBlock) // The goal of this empty TextBlock is to give this HBox a height of 1 line of text ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SBox) .HeightOverride(0.f) // This will make the Text below take only one line with ellipsis [ SNew(STextBlock) .Text(Binder.BindText(&FEditorCrashErrorMessageColumn::ErrorMessage)) .OverflowPolicy(ETextOverflowPolicy::MultilineEllipsis) .ToolTipText(Binder.BindText(&FEditorCrashErrorMessageColumn::ErrorMessage)) ] ]
```

<a id="sym-240769"></a>

## FEditorCrashTypeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 241 · function

```
TSharedPtr<SWidget> FEditorCrashTypeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 241–281

```
248 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
250 Объявляет — const FEditorCrashTypeColumn* CrashType = DataStorage->GetColumn<FEditorCrashTypeColumn>(TargetRow);
251 Если (!ensure(CrashType))
253   Возвращает SNullWidget::NullWidget
256 Объявляет — TSharedPtr<SWidget> Widget;
257 Объявляет — TAttribute<FText> TextAttribute = Binder.BindData(&FEditorCrashTypeColumn::CrashType, [](const FString& InCrashType) mutable { return FText::FromString(FName::NameToDisplayString(InCrashType, false)); });
262 Объявляет — const bool* bUseEditableText = Arguments.FindForColumnOrGeneric<FEditorCrashTypeColumn>("bUseEditableText").TryGetExact<bool>();
263 Если (bUseEditableText && (*bUseEditableText))
265   Записывает в Widget значение SNew(SEditableText) .IsReadOnly(true) .Text(MoveTemp(TextAttribute))
269 Иначе
271   Записывает в Widget значение SNew(STextBlock) .Text(MoveTemp(TextAttribute))
275 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ Widget.ToSharedRef() ]
```

<a id="sym-240770"></a>

## FEditorCrashTypeWidgetConstructor::CreateWidget::__anon124add340302

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 258 · function

```
FEditorCrashTypeWidgetConstructor::CreateWidget::__anon124add340302(const FString& InCrashType)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — []
259 Возвращает FText::FromString(FName::NameToDisplayString(InCrashType, false))
```

<a id="sym-240771"></a>

## FEditorCrashFileReportsWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 288 · function

```
TSharedPtr<SWidget> FEditorCrashFileReportsWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 288–317

```
290 Объявляет — using namespace UE::Editor::CrashDiagnostics;
292 Объявляет — const FEditorCrashFileReportsColumn* FileReports = DataStorage->GetColumn<FEditorCrashFileReportsColumn>(TargetRow);
293 Если (!ensure(FileReports))
295   Возвращает SNullWidget::NullWidget
298 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
299 Перебор — for (const FString& ReportFileName : FileReports->ReportFilePaths)
301   Операция — VerticalBox->AddSlot() .Padding(0.f, 0.f, 0.f, 3.f) [ SNew(SFileHyperlink, ReportFileName) .OpenAction(SFileHyperlink::EOpenAction::OpenFileApplication) ]
309 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ MoveTemp(VerticalBox) ]
```

<a id="sym-240772"></a>

## FEditorCrashCallStackWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 324 · function

```
TSharedPtr<SWidget> FEditorCrashCallStackWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 324–340

```
326 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
328 Объявляет — const FEditorCrashCallStackColumn* CallStack = DataStorage->GetColumn<FEditorCrashCallStackColumn>(TargetRow);
329 Если (!ensure(CallStack))
331   Возвращает SNullWidget::NullWidget
334 Возвращает SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Style(UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle()) .BackgroundColor(FStyleColors::Background) .Padding(FMargin(3.0f, 0.f)) .Text(Binder.BindText(&FEditorCrashCallStackColumn::CallStack))
```

<a id="sym-240773"></a>

## FEditorCrashSourceContextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 347 · function

```
TSharedPtr<SWidget> FEditorCrashSourceContextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 347–363

```
349 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
351 Объявляет — const FEditorCrashSourceContextColumn* SourceContext = DataStorage->GetColumn<FEditorCrashSourceContextColumn>(TargetRow);
352 Если (!ensure(SourceContext))
354   Возвращает SNullWidget::NullWidget
357 Возвращает SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Style(UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle()) .BackgroundColor(FStyleColors::Background) .Padding(FMargin(2.0f, 0.f)) .Text(Binder.BindText(&FEditorCrashSourceContextColumn::SourceContext))
```

<a id="sym-240774"></a>

## FEditorCrashUserActivityHintWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 370 · function

```
TSharedPtr<SWidget> FEditorCrashUserActivityHintWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 370–402

```
372 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
374 Объявляет — const FEditorCrashUserActivityHintColumn* ActivityHint = DataStorage->GetColumn<FEditorCrashUserActivityHintColumn>(TargetRow);
375 Если (!ensure(ActivityHint))
377   Возвращает SNullWidget::NullWidget
380 Объявляет — TSharedPtr<SWidget> Widget;
381 Объявляет — TAttribute<FText> TextAttribute = Binder.BindText(&FEditorCrashUserActivityHintColumn::UserActivityHint);
383 Объявляет — const bool* bUseEditableText = Arguments.FindForColumnOrGeneric<FEditorCrashUserActivityHintColumn>("bUseEditableText").TryGetExact<bool>();
384 Если (bUseEditableText && (*bUseEditableText))
386   Записывает в Widget значение SNew(SEditableText) .IsReadOnly(true) .Text(MoveTemp(TextAttribute))
390 Иначе
392   Записывает в Widget значение SNew(STextBlock) .Text(MoveTemp(TextAttribute))
396 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ Widget.ToSharedRef() ]
```

<a id="sym-240775"></a>

## FEditorCrashTimeHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 409 · function

```
TSharedPtr<SWidget> FEditorCrashTimeHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 409–413

```
411 Возвращает SNew(STextBlock) .Text(FEditorCrashTimeColumn::StaticStruct()->GetDisplayNameText())
```

<a id="sym-240776"></a>

## FEditorCrashTimeHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 415 · function

```
bool FEditorCrashTimeHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 415–423

```
417 Вызывает DataStorage->AddColumn(Row, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Manual, .Width = 200.0f })
422 Возвращает true
```

<a id="sym-240777"></a>

## FEditorCrashTypeHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 430 · function

```
TSharedPtr<SWidget> FEditorCrashTypeHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 430–434

```
432 Возвращает SNew(STextBlock) .Text(FEditorCrashTypeColumn::StaticStruct()->GetDisplayNameText())
```

<a id="sym-240778"></a>

## FEditorCrashTypeHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.cpp, строка 436 · function

```
bool FEditorCrashTypeHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 436–444

```
438 Вызывает DataStorage->AddColumn(Row, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Manual, .Width = 150.0f })
443 Возвращает true
```

<a id="sym-240779"></a>

## FEditorCrashGUIDWidgetConstructor::FEditorCrashGUIDWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 21 · function

```
FEditorCrashGUIDWidgetConstructor::FEditorCrashGUIDWidgetConstructor()
```

AST · строки 21–24

```
22 Инициализирует — : Super(StaticStruct())
23 Пустое тело функции.
```

<a id="sym-240780"></a>

## FEditorCrashGUIDWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 26 · prototype

```
TSharedPtr<SWidget> FEditorCrashGUIDWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240758)

<a id="sym-240781"></a>

## FEditorCrashTimeWidgetConstructor::FEditorCrashTimeWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 41 · function

```
FEditorCrashTimeWidgetConstructor::FEditorCrashTimeWidgetConstructor()
```

AST · строки 41–44

```
42 Инициализирует — : Super(StaticStruct())
43 Пустое тело функции.
```

<a id="sym-240782"></a>

## FEditorCrashTimeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 46 · prototype

```
TSharedPtr<SWidget> FEditorCrashTimeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240761)

<a id="sym-240783"></a>

## FEditorCrashTimeWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 53 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FEditorCrashTimeWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240762)

<a id="sym-240784"></a>

## FEditorCrashTimeTableRowWidgetConstructor::FEditorCrashTimeTableRowWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 65 · function

```
FEditorCrashTimeTableRowWidgetConstructor::FEditorCrashTimeTableRowWidgetConstructor()
```

AST · строки 65–68

```
66 Инициализирует — : Super(StaticStruct())
67 Пустое тело функции.
```

<a id="sym-240785"></a>

## FEditorCrashTimeTableRowWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 70 · prototype

```
TSharedPtr<SWidget> FEditorCrashTimeTableRowWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240763)

<a id="sym-240786"></a>

## FEditorCrashTimeTableRowWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 77 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FEditorCrashTimeTableRowWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240766)

<a id="sym-240787"></a>

## FEditorCrashErrorMessageWidgetConstructor::FEditorCrashErrorMessageWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 90 · function

```
FEditorCrashErrorMessageWidgetConstructor::FEditorCrashErrorMessageWidgetConstructor()
```

AST · строки 90–93

```
91 Инициализирует — : Super(StaticStruct())
92 Пустое тело функции.
```

<a id="sym-240788"></a>

## FEditorCrashErrorMessageWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 95 · prototype

```
TSharedPtr<SWidget> FEditorCrashErrorMessageWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240767)

<a id="sym-240789"></a>

## FEditorCrashErrorMessageCompactWidgetConstructor::FEditorCrashErrorMessageCompactWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 109 · function

```
FEditorCrashErrorMessageCompactWidgetConstructor::FEditorCrashErrorMessageCompactWidgetConstructor()
```

AST · строки 109–112

```
110 Инициализирует — : Super(StaticStruct())
111 Пустое тело функции.
```

<a id="sym-240790"></a>

## FEditorCrashErrorMessageCompactWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 114 · prototype

```
TSharedPtr<SWidget> FEditorCrashErrorMessageCompactWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240768)

<a id="sym-240791"></a>

## FEditorCrashTypeWidgetConstructor::FEditorCrashTypeWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 129 · function

```
FEditorCrashTypeWidgetConstructor::FEditorCrashTypeWidgetConstructor()
```

AST · строки 129–132

```
130 Инициализирует — : Super(StaticStruct())
131 Пустое тело функции.
```

<a id="sym-240792"></a>

## FEditorCrashTypeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 134 · prototype

```
TSharedPtr<SWidget> FEditorCrashTypeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240769)

<a id="sym-240793"></a>

## FEditorCrashFileReportsWidgetConstructor::FEditorCrashFileReportsWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 149 · function

```
FEditorCrashFileReportsWidgetConstructor::FEditorCrashFileReportsWidgetConstructor()
```

AST · строки 149–152

```
150 Инициализирует — : Super(StaticStruct())
151 Пустое тело функции.
```

<a id="sym-240794"></a>

## FEditorCrashFileReportsWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 154 · prototype

```
TSharedPtr<SWidget> FEditorCrashFileReportsWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240771)

<a id="sym-240795"></a>

## FEditorCrashCallStackWidgetConstructor::FEditorCrashCallStackWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 169 · function

```
FEditorCrashCallStackWidgetConstructor::FEditorCrashCallStackWidgetConstructor()
```

AST · строки 169–172

```
170 Инициализирует — : Super(StaticStruct())
171 Пустое тело функции.
```

<a id="sym-240796"></a>

## FEditorCrashCallStackWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 174 · prototype

```
TSharedPtr<SWidget> FEditorCrashCallStackWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240772)

<a id="sym-240797"></a>

## FEditorCrashSourceContextWidgetConstructor::FEditorCrashSourceContextWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 189 · function

```
FEditorCrashSourceContextWidgetConstructor::FEditorCrashSourceContextWidgetConstructor()
```

AST · строки 189–192

```
190 Инициализирует — : Super(StaticStruct())
191 Пустое тело функции.
```

<a id="sym-240798"></a>

## FEditorCrashSourceContextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 194 · prototype

```
TSharedPtr<SWidget> FEditorCrashSourceContextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240773)

<a id="sym-240799"></a>

## FEditorCrashUserActivityHintWidgetConstructor::FEditorCrashUserActivityHintWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 209 · function

```
FEditorCrashUserActivityHintWidgetConstructor::FEditorCrashUserActivityHintWidgetConstructor()
```

AST · строки 209–212

```
210 Инициализирует — : Super(StaticStruct())
211 Пустое тело функции.
```

<a id="sym-240800"></a>

## FEditorCrashUserActivityHintWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 214 · prototype

```
TSharedPtr<SWidget> FEditorCrashUserActivityHintWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240774)

<a id="sym-240801"></a>

## FEditorCrashTimeHeaderWidgetConstructor::FEditorCrashTimeHeaderWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 233 · function

```
FEditorCrashTimeHeaderWidgetConstructor::FEditorCrashTimeHeaderWidgetConstructor()
```

AST · строки 233–236

```
234 Инициализирует — : Super(StaticStruct())
235 Пустое тело функции.
```

<a id="sym-240802"></a>

## FEditorCrashTimeHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 239 · prototype

```
TSharedPtr<SWidget> FEditorCrashTimeHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240775)

<a id="sym-240803"></a>

## FEditorCrashTimeHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 240 · prototype

```
bool FEditorCrashTimeHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0241.md#sym-240776)

<a id="sym-240804"></a>

## FEditorCrashTypeHeaderWidgetConstructor::FEditorCrashTypeHeaderWidgetConstructor

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 254 · function

```
FEditorCrashTypeHeaderWidgetConstructor::FEditorCrashTypeHeaderWidgetConstructor()
```

AST · строки 254–257

```
255 Инициализирует — : Super(StaticStruct())
256 Пустое тело функции.
```

<a id="sym-240805"></a>

## FEditorCrashTypeHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 260 · prototype

```
TSharedPtr<SWidget> FEditorCrashTypeHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0241.md#sym-240777)

<a id="sym-240806"></a>

## FEditorCrashTypeHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsCrashColumnWidgets.h, строка 261 · prototype

```
bool FEditorCrashTypeHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0241.md#sym-240778)

<a id="sym-240807"></a>

## UTedsEditorCrashDataStorageFactory::GetTableRowPurpose

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 15 · function

```
const UE::Editor::DataStorage::IUiProvider::FPurposeInfo & UTedsEditorCrashDataStorageFactory::GetTableRowPurpose()
```

Границы Ctags · строки 15–24

```
17 Объявляет — using namespace UE::Editor::DataStorage;
18 Объявляет — static IUiProvider::FPurposeInfo Purpose( "CrashDiagnostics", "Cell", "TableRow", IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("CompactPurposeDescription", "Purpose to display widgets compactly in a table. (ex: show only one line for multiline texts)"), GetGeneralPurposeID());
23 Возвращает Purpose
```

<a id="sym-240808"></a>

## UTedsEditorCrashDataStorageFactory::GetGeneralPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 26 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetGeneralPurposeID()
```

AST с фрагментами · строки 26–32

```
28 Объявляет — using namespace UE::Editor::DataStorage;
29 Объявляет — IUiProvider* DataStorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
30 Вызывает check(DataStorageUi)
31 Возвращает DataStorageUi->GetGeneralWidgetPurposeID()
```

<a id="sym-240809"></a>

## UTedsEditorCrashDataStorageFactory::GetTableRowPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 34 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetTableRowPurposeID()
```

AST · строки 34–37

```
36 Возвращает GetTableRowPurpose().GeneratePurposeID()
```

<a id="sym-240810"></a>

## UTedsEditorCrashDataStorageFactory::GetHeaderRowPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 39 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetHeaderRowPurposeID()
```

AST · строки 39–44

```
41 Объявляет — using namespace UE::Editor::DataStorage;
42 Объявляет — static IUiProvider::FPurposeInfo HeaderPurpose("General", "Header", NAME_None);
43 Возвращает HeaderPurpose.GeneratePurposeID()
```

<a id="sym-240811"></a>

## UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 46 · function

```
FEditableTextBoxStyle * UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle()
```

AST · строки 46–51

```
48 Объявляет — static FEditableTextBoxStyle Style = FEditableTextBoxStyle(FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .SetBackgroundImageReadOnly(FSlateNoResource());
50 Возвращает &Style
```

<a id="sym-240812"></a>

## UTedsEditorCrashDataStorageFactory::RegisterTables

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 53 · function

```
void UTedsEditorCrashDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 53–63

```
55 Вызывает DataStorage.RegisterTable< FEditorCrashGUIDColumn, FEditorCrashTimeColumn, FEditorCrashTypeColumn, FEditorCrashFileReportsColumn >(UE::Editor::CrashDiagnostics::DataTableName)
62 Вызывает DataStorage.RegisterTable(UE::Editor::CrashDiagnostics::GlobalTableName)
```

<a id="sym-240813"></a>

## UTedsEditorCrashDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 65 · function

```
void UTedsEditorCrashDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 65–81

```
67 Объявляет — using namespace UE::Editor::DataStorage;
68 Объявляет — using namespace UE::Editor::DataStorage::Queries;
70 Записывает в HasCrashedLastSessionQueryHandle значение DataStorage.RegisterQuery( Count() .Where() .Any<FEditorCrashLastSessionTag>() .Compile())
76 Записывает в HasUnreadCrashesQueryHandle значение DataStorage.RegisterQuery( Count() .Where() .Any<FEditorCrashIsNewTag>() .Compile())
```

<a id="sym-240814"></a>

## UTedsEditorCrashDataStorageFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 83 · function

```
void UTedsEditorCrashDataStorageFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 83–86

```
85 Вызывает DataStorageUi.RegisterWidgetPurpose(GetTableRowPurpose())
```

<a id="sym-240815"></a>

## UTedsEditorCrashDataStorageFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.cpp, строка 88 · function

```
void UTedsEditorCrashDataStorageFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 88–175

```
92 Объявляет — using namespace UE::Editor::DataStorage::Queries;
99 Объявляет — const IUiProvider::FPurposeID PurposeID = GetGeneralPurposeID();
101 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashGUIDWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashGUIDColumn>() )
106 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashFileReportsWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashFileReportsColumn>() )
111 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashTimeWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashTimeColumn>() )
116 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashErrorMessageWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashErrorMessageColumn>() )
121 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashTypeWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashTypeColumn>() )
126 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashCallStackWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashCallStackColumn>() )
131 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashSourceContextWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashSourceContextColumn>() )
136 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashUserActivityHintWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashUserActivityHintColumn>() )
147 Объявляет — const IUiProvider::FPurposeID PurposeID = GetTableRowPurposeID();
149 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashTimeTableRowWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashTimeColumn>() )
154 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashErrorMessageCompactWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashErrorMessageColumn>() )
165 Объявляет — const IUiProvider::FPurposeID PurposeID = GetHeaderRowPurposeID();
167 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashTimeHeaderWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashTimeColumn>())
171 Вызывает DataStorageUi.RegisterWidgetFactory<FEditorCrashTypeHeaderWidgetConstructor>( DataStorageUi.FindPurpose(PurposeID), TColumn<FEditorCrashTypeColumn>())
```

<a id="sym-240816"></a>

## UTedsEditorCrashDataStorageFactory::~UTedsEditorCrashDataStorageFactory

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 18 · prototype

```
UTedsEditorCrashDataStorageFactory::~UTedsEditorCrashDataStorageFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-240817"></a>

## UTedsEditorCrashDataStorageFactory::GetTableRowPurpose

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 20 · prototype

```
const UE::Editor::DataStorage::IUiProvider::FPurposeInfo & UTedsEditorCrashDataStorageFactory::GetTableRowPurpose()
```

[Разбор связанной реализации](symbols-0241.md#sym-240807)

<a id="sym-240818"></a>

## UTedsEditorCrashDataStorageFactory::GetGeneralPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 21 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetGeneralPurposeID()
```

[Разбор связанной реализации](symbols-0241.md#sym-240808)

<a id="sym-240819"></a>

## UTedsEditorCrashDataStorageFactory::GetTableRowPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 22 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetTableRowPurposeID()
```

[Разбор связанной реализации](symbols-0241.md#sym-240809)

<a id="sym-240820"></a>

## UTedsEditorCrashDataStorageFactory::GetHeaderRowPurposeID

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 23 · prototype

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UTedsEditorCrashDataStorageFactory::GetHeaderRowPurposeID()
```

[Разбор связанной реализации](symbols-0241.md#sym-240810)

<a id="sym-240821"></a>

## UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 25 · prototype

```
FEditableTextBoxStyle * UTedsEditorCrashDataStorageFactory::GetReadOnlyTextBoxStyle()
```

[Разбор связанной реализации](symbols-0241.md#sym-240811)

<a id="sym-240822"></a>

## UTedsEditorCrashDataStorageFactory::RegisterTables

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 27 · prototype

```
void UTedsEditorCrashDataStorageFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240812)

<a id="sym-240823"></a>

## UTedsEditorCrashDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 28 · prototype

```
void UTedsEditorCrashDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240813)

<a id="sym-240824"></a>

## UTedsEditorCrashDataStorageFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 29 · prototype

```
void UTedsEditorCrashDataStorageFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240814)

<a id="sym-240825"></a>

## UTedsEditorCrashDataStorageFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 30 · prototype

```
void UTedsEditorCrashDataStorageFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240815)

<a id="sym-240826"></a>

## UTedsEditorCrashDataStorageFactory::GetHasCrashedLastSessionQueryHandle

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 34 · function

```
UE::Editor::DataStorage::QueryHandle UTedsEditorCrashDataStorageFactory::GetHasCrashedLastSessionQueryHandle() const
```

AST · строки 34–37

```
36 Возвращает HasCrashedLastSessionQueryHandle
```

<a id="sym-240827"></a>

## UTedsEditorCrashDataStorageFactory::GetHasUnreadCrashesQueryHandle

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Private/TedsEditorCrashDataStorageFactory.h, строка 38 · function

```
UE::Editor::DataStorage::QueryHandle UTedsEditorCrashDataStorageFactory::GetHasUnreadCrashesQueryHandle() const
```

AST · строки 38–41

```
40 Возвращает HasUnreadCrashesQueryHandle
```

<a id="sym-240828"></a>

## FEditorCrashFileReportsColumn::GetCrashReportFolder

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/Columns/TedsCrashColumns.h, строка 33 · function

```
FString FEditorCrashFileReportsColumn::GetCrashReportFolder() const
```

Возвращает результат FPaths::GetPath с аргументами XmlFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FPaths::GetPath(XmlFilePath)
```

<a id="sym-240829"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetChecked

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 24 · function

```
FCrashDiagnosticsModule & UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetChecked()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::GetModuleChecked<FCrashDiagnosticsModule>("CrashDiagnostics")
```

<a id="sym-240830"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::Get

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 28 · function

```
FCrashDiagnosticsModule * UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::Get()
```

AST · строки 28–31

```
30 Возвращает FModuleManager::GetModulePtr<FCrashDiagnosticsModule>("CrashDiagnostics")
```

<a id="sym-240831"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::StartupModule

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 33 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240711)

<a id="sym-240832"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::ShutdownModule

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 34 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240712)

<a id="sym-240833"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 39 · prototype

```
TArray<TSharedRef<FPrimaryCrashProperties>> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::RetrieveSavedCrashes()
```

[Разбор связанной реализации](symbols-0241.md#sym-240713)

Комментарий исходника

```
Retrieve the crash data from the Saved directory
```

<a id="sym-240834"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 44 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240715)

Комментарий исходника

```
Add the crashes to the given DataStorage. See TedsCrashColumns.h
```

<a id="sym-240835"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 45 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorage(UE::Editor::DataStorage::ICoreProvider & DataStorage,const TArray<TSharedRef<FPrimaryCrashProperties>> & Crashes)
```

[Разбор связанной реализации](symbols-0241.md#sym-240716)

<a id="sym-240836"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 51 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::AddCrashesToDataStorageAsync()
```

[Разбор связанной реализации](symbols-0241.md#sym-240717)

Комментарий исходника

```
Add the crashes asynchronously to the default DataStorage.
This function will call RetrieveSavedCrashes on a background thread before calling AddCrashesToDataStorage on the GT.
```

<a id="sym-240837"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::LoadCrashDiagnosticsSettings

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 53 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::LoadCrashDiagnosticsSettings()
```

[Разбор связанной реализации](symbols-0241.md#sym-240721)

<a id="sym-240838"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::SaveCrashDiagnosticsSettings

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 54 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::SaveCrashDiagnosticsSettings()
```

[Разбор связанной реализации](symbols-0241.md#sym-240722)

<a id="sym-240839"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasCrashedLastSession

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 56 · prototype

```
bool UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasCrashedLastSession() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240723)

<a id="sym-240840"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasUnreadCrashes

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 57 · prototype

```
bool UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::HasUnreadCrashes() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240724)

<a id="sym-240841"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::CreateCrashLogPanel

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 59 · prototype

```
UE_API TSharedRef<SWidget> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::CreateCrashLogPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240725)

<a id="sym-240842"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::DecorateButtonWithUnreadBadge(TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0241.md#sym-240727)

Комментарий исходника

```
Function used for a GetDecoratedButtonDelegate that will add a badge to the first found SLayeredImage.
This badge will only show if there are unread crashes.
```

<a id="sym-240843"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetUnreadBadgeIcon

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 65 · prototype

```
const FSlateBrush * UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::GetUnreadBadgeIcon() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240729)

<a id="sym-240844"></a>

## UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/Public/CrashDiagnosticsModule.h, строка 68 · prototype

```
void UE::Editor::CrashDiagnostics::FCrashDiagnosticsModule::OnEditorInitialized(double TimeToInitializeEditor)
```

[Разбор связанной реализации](symbols-0241.md#sym-240730)

<a id="sym-240845"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FEditorPerformanceModule,EditorPerformance)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-240846"></a>

## FEditorPerformanceModule::StartupModule

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 141 · function

```
void FEditorPerformanceModule::StartupModule()
```

Передаёт управление InitializeKPIs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает InitializeKPIs()
```

<a id="sym-240847"></a>

## FEditorPerformanceModule::ShutdownModule

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 146 · function

```
void FEditorPerformanceModule::ShutdownModule()
```

AST · строки 146–150

```
148 Вызывает TerminateEditor()
149 Вызывает TerminateKPIs()
```

<a id="sym-240848"></a>

## FEditorPerformanceModule::InitializeEditor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 152 · function

```
void FEditorPerformanceModule::InitializeEditor()
```

AST · строки 152–208

```
154 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
156 Вызывает FEditorDiagnosticsCommands::Register()
158 Объявляет — constexpr bool bLoop = true;
160 Объявляет — FTimerDelegate HighFrequencyUpdateDelegate;
161 Вызывает HighFrequencyUpdateDelegate.BindRaw(this, &FEditorPerformanceModule::UpdateKPIsHighFrequency)
162 Вызывает GEditor->GetTimerManager()->SetTimer(HighFrequencyUpdateTimerHandle, HighFrequencyUpdateDelegate, HighFrequencyUpdateIntervalSeconds, bLoop)
164 Объявляет — FTimerDelegate LowFrequencyUpdateDelegate;
165 Вызывает LowFrequencyUpdateDelegate.BindRaw(this, &FEditorPerformanceModule::UpdateKPIsLowFrequency)
166 Вызывает GEditor->GetTimerManager()->SetTimer(LowFrequencyUpdateTimerHandle, LowFrequencyUpdateDelegate, LowFrequencyUpdateIntervalSeconds, bLoop)
168 Объявляет — FTimerDelegate HitchSamplerDelegate;
169 Вызывает HitchSamplerDelegate.BindRaw(this, &FEditorPerformanceModule::HitchSamplerCallback)
170 Вызывает GEditor->GetTimerManager()->SetTimer(HitchSamplerTimerHandle, HitchSamplerDelegate, HitchSamplerIntervalSeconds, true)
172 Объявляет — const FSlateIcon PerformanceReportIcon(FAppStyle::GetAppStyleSetName(), "EditorPerformance.Report.Panel");
174 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(EditorDiagnosticsTabName, FOnSpawnTab::CreateRaw(this, &FEditorPerformanceModule::CreatePerformanceReportTab)) .SetDisplayName(LOCTEXT("EditorDiagnosticsTabTitle", "Editor Diagnostics")) .SetTooltipText(LOCTEXT("EditorDiagnosticsTabToolTipText", "Opens the Editor Diagnostics tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory()) .SetIcon(PerformanceReportIcon)
180 Ветка препроцессора — #if WITH_RELOAD
182   Если (IsReloadActive() && FSlateApplication::IsInitialized())
184     Вызывает ShowPerformanceReportTab()
188 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.StatusBar.ToolBar");
190 Если (Menu != nullptr)
193   Объявляет — FToolMenuSection& EditorPerfSection = Menu->AddSection("EditorPerf", FText::GetEmpty(), FToolMenuInsert("Insights", EToolMenuInsertType::Before));
194   Вызывает EditorPerfSection.AddEntry(FToolMenuEntry::InitWidget("EditorPerformanceStatusBar", CreateStatusBarWidget(), FText::GetEmpty(), true, false))
198 Если (EditorPerformanceSettings && EditorPerformanceSettings->bEnableExperimentalFeatures)
200   Записывает в CloudDDCLatencyKPI значение KPIRegistry.DeclareKPIValue(CacheCategoryName, CacheCategoryText, CloudDDCLatencyKPIName, CloudDDCLatencyKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Milliseconds)
201   Записывает в CloudDDCReadSpeedKPI значение KPIRegistry.DeclareKPIValue(CacheCategoryName, CacheCategoryText, CloudDDCReadSpeedKPIName, CloudDDCReadSpeedKPIText, 100.0, NoSetLimit, FKPIValue::GreaterThan, FKPIValue::MegaBitsPerSecond)
202   Записывает в EditorStallRateKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorStallRateKPIName, EditorStallRateKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Percent)
203   Записывает в PIEStallRateKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, PIEStallRateKPIName, PIEStallRateKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Percent)
207 Вызывает UpdateKPIsLowFrequency()
```

<a id="sym-240849"></a>

## FEditorPerformanceModule::TerminateEditor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 210 · function

```
void FEditorPerformanceModule::TerminateEditor()
```

AST · строки 210–230

```
212 Если (FSlateApplication::IsInitialized())
214   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(EditorDiagnosticsTabName)
216   Если (PerformanceReportTab.IsValid())
218     Вызывает PerformanceReportTab.Pin()->RequestCloseTab()
222 Если (GEditor)
224   Вызывает GEditor->GetTimerManager()->ClearTimer(HighFrequencyUpdateTimerHandle)
225   Вызывает GEditor->GetTimerManager()->ClearTimer(LowFrequencyUpdateTimerHandle)
226   Вызывает GEditor->GetTimerManager()->ClearTimer(HitchSamplerTimerHandle)
229 Вызывает FEditorDiagnosticsCommands::Unregister()
```

<a id="sym-240850"></a>

## FEditorPerformanceModule::CreateStatusBarWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 232 · function

```
TSharedRef<SWidget> FEditorPerformanceModule::CreateStatusBarWidget()
```

Возвращает результат SNew с аргументами SEditorPerformanceStatusBarWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает SNew(SEditorPerformanceStatusBarWidget)
```

<a id="sym-240851"></a>

## FEditorPerformanceModule::CreatePerformanceReportTab

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 237 · function

```
TSharedRef<SDockTab> FEditorPerformanceModule::CreatePerformanceReportTab(const FSpawnTabArgs & Args)
```

AST · строки 237–240

```
239 Возвращает SNew(SEditorDiagnosticsTab).TabRole(ETabRole::NomadTab)
```

<a id="sym-240852"></a>

## FEditorPerformanceModule::ShowPerformanceReportTab

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 242 · function

```
void FEditorPerformanceModule::ShowPerformanceReportTab()
```

AST · строки 242–245

```
244 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(EditorDiagnosticsTabName))
```

<a id="sym-240853"></a>

## FEditorPerformanceModule::InitializeKPIs

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 247 · function

```
void FEditorPerformanceModule::InitializeKPIs()
```

AST · строки 247–491

```
251 Записывает в EditorBootKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorBootKPIName, EditorBootKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
252 Обновляет EditorInitializeKPI операцией = //KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorInitializeKPIName, EditorInitializeKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes); с EditorLoadMapKPI = KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorLoadMapKPIName, EditorLoadMapKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
254 Записывает в EditorAssetRegistryScanKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorAssetRegistryScanKPIName, EditorAssetRegistryScanKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
255 Записывает в EditorPluginCountKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorPluginCountKPIName, EditorPluginCountKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Decimal)
256 Записывает в EditorHitchRateKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, EditorHitchRateKPIName, EditorHitchRateKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Percent)
257 Записывает в TotalTimeToEditorKPI значение KPIRegistry.DeclareKPIValue(EditorCategoryName, EditorCategoryText, TotalTimeToEditorKPIName, TotalTimeToEditorKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
258 Объявляет — FKPIValue DynamicInvalidationKPIValue = FKPIValue(EditorCategoryName, EditorCategoryText, DynamicInvalidationKPIName, DynamicInvalidationKPIText, FKPIValue::ESeverity::Major, 0.0, DynamicInvalidationKPILimit, FKPIValue::GreaterThanOrEqual, FKPIValue::Custom);
260 Вызывает DynamicInvalidationKPIValue.CustomDisplayValueGetter.BindRaw(this, &FEditorPerformanceModule::GetDynamicInvalidationDisplayValue)
261 Записывает в DynamicInvalidationKPI значение KPIRegistry.DeclareKPIValue(MoveTemp(DynamicInvalidationKPIValue))
265 Записывает в PIEFirstTransitionKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, PIEFirstTransitionKPIName, PIEFirstTransitionKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
266 Записывает в PIETransitionKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, PIETransitionKPIName, PIETransitionKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
267 Записывает в PIEShutdownKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, PIEShutdownKPIName, PIEShutdownKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
268 Записывает в PIEHitchRateKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, PIEHitchRateKPIName, PIEHitchRateKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Percent)
269 Записывает в TotalTimeToPIEKPI значение KPIRegistry.DeclareKPIValue(PIECategoryName, PIECategoryText, TotalTimeToPIEKPIName, TotalTimeToPIEKPIText, 0.0, NoSetLimit, FKPIValue::LessThan, FKPIValue::Minutes)
273 Записывает в LocalDDCEfficiencyKPI значение KPIRegistry.DeclareKPIValue(CacheCategoryName, CacheCategoryText, LocalDDCEfficiencyKPIName, LocalDDCEfficiencyKPIText, 100.0, LocalDDCEfficiencyKPILimit, FKPIValue::GreaterThan, FKPIValue::Percent)
274 Записывает в VirtualAssetEfficiencyKPI значение KPIRegistry.DeclareKPIValue(CacheCategoryName, CacheCategoryText, VirtualAssetEfficiencyKPIName, VirtualAssetEfficiencyKPIText, 100.0, VirtualAssetEfficiencyKPILimit, FKPIValue::GreaterThan, FKPIValue::Percent)
278 Записывает в AvailableMemoryKPI значение KPIRegistry.DeclareKPIValue(MemoryCategoryName, MemoryCategoryText, AvailableMemoryKPIName, AvailableMemoryKPIText, 128.0, NoSetLimit, FKPIValue::GreaterThanOrEqual, FKPIValue::GigaBytes)
280 Объявляет — FKPIValue MemoryPressureKPIValue = FKPIValue(MemoryCategoryName, MemoryCategoryText, MemoryPressureKPIName, MemoryPressureKPIText, FKPIValue::ESeverity::Critical, (int)FGenericPlatformMemoryStats::EMemoryPressureStatus::Nominal, MemoryPressureKPILimit, FKPIValue::LessThan, FKPIValue::Custom);
283 Вызывает MemoryPressureKPIValue.CustomDisplayValueGetter.BindRaw(this, &FEditorPerformanceModule::GetMemoryPressureDisplayValue)
285 Записывает в MemoryPressureKPI значение KPIRegistry.DeclareKPIValue(MoveTemp(MemoryPressureKPIValue))
289 Объявляет — FKPIValue EngineDirFreeSpaceKPIValue = FKPIValue(DiskCategoryName, DiskCategoryText, EngineDirFreeSpaceKPIName, EngineDirFreeSpaceKPIText, FKPIValue::ESeverity::Critical, 0.0, 5.0, FKPIValue::GreaterThanOrEqual, FKPIValue::GigaBytes);
291 Записывает в EngineDirFreeSpaceKPI значение KPIRegistry.DeclareKPIValue(EngineDirFreeSpaceKPIValue)
293 Объявляет — FKPIValue ProjectDirFreeSpaceKPIValue = FKPIValue(DiskCategoryName, DiskCategoryText, ProjectDirFreeSpaceKPIName, ProjectDirFreeSpaceKPIText, FKPIValue::ESeverity::Critical, 0.0, 5.0, FKPIValue::GreaterThanOrEqual, FKPIValue::GigaBytes);
295 Записывает в ProjectDirFreeSpaceKPI значение KPIRegistry.DeclareKPIValue(ProjectDirFreeSpaceKPIValue)
297 Объявляет — FKPIValue UserDirFreeSpaceKPIValue = FKPIValue(DiskCategoryName, DiskCategoryText, UserDirFreeSpaceKPIName, UserDirFreeSpaceKPIText, FKPIValue::ESeverity::Critical, 0.0, 1.0, FKPIValue::GreaterThanOrEqual, FKPIValue::GigaBytes);
299 Записывает в UserDirFreeSpaceKPI значение KPIRegistry.DeclareKPIValue(UserDirFreeSpaceKPIValue)
301 Объявляет — const FText FreeSpaceHint = LOCTEXT("FreeSpaceHintMessage", "{0} has limited free space.\n\nTo avoid potential problems, please consider freeing up at least {1} GB.");
302 Вызывает KPIRegistry.DeclareKPIHint(EngineDirFreeSpaceKPI, FText::Format(FreeSpaceHint, FText::FromString(FPaths::ConvertRelativePathToFull(FPlatformProcess::BaseDir())), EngineDirFreeSpaceKPIValue.ThresholdValue.Get(5.0)))
303 Вызывает KPIRegistry.DeclareKPIHint(ProjectDirFreeSpaceKPI, FText::Format(FreeSpaceHint, FText::FromString(FPaths::ConvertRelativePathToFull(FPlatformMisc::ProjectDir())), ProjectDirFreeSpaceKPIValue.ThresholdValue.Get(5.0)))
304 Вызывает KPIRegistry.DeclareKPIHint(UserDirFreeSpaceKPI, FText::Format(FreeSpaceHint, FText::FromString(FPaths::ConvertRelativePathToFull(FPlatformProcess::UserDir())), UserDirFreeSpaceKPIValue.ThresholdValue.Get(1.0)))
308 Вызывает KPIRegistry.DeclareKPIHint(EditorBootKPI, LOCTEXT("EditorBootHintMessage", "The Editor boot time is slow.\nCheck you have enabled a Game Feature Plugin profile for your project and that the expected local cache efficiency is met.\nIf you are booting the Editor in the background then disable the Use Less CPU in Background option in the settings."))
309 Вызывает KPIRegistry.DeclareKPIHint(TotalTimeToEditorKPI, LOCTEXT("EditorStartupHintMessage", "The Editor start-up time is slow.\nCheck you have enabled a Game Feature Plugin profile for your project and that the expected local cache efficiency is met.\nIf you are booting the Editor in the background then disable the Use Less CPU in Background option in the settings."))
310 Вызывает KPIRegistry.DeclareKPIHint(EditorPluginCountKPI, LOCTEXT("EditorPluginHintMessage", "The Editor is loading more plugins than expected and this will affect Editor start-up performance.\nCheck you have enabled a Game Feature Plugin profile for your project."))
312 Вызывает KPIRegistry.DeclareKPIHint(PIETransitionKPI, LOCTEXT("PIETransitionHintMessage", "The Editor transition to PIE is slow.\nCheck that the expected local cache efficiency is met.\nIf you are transitioning to PIE with the Editor in the background then disable the Use Less CPU in Background option in the settings."))
314 Вызывает KPIRegistry.DeclareKPIHint(LocalDDCEfficiencyKPI, LOCTEXT("LocalCacheEfficiencyHintMessage", "The Editor will not perform well if the local cache efficiency has not yet met the expected value.\nIf this is the first time you have booted the Editor after a sync then this is to be expected."), TEXT("using-derived-data-cache-in-unreal-engine"))
316 Вызывает KPIRegistry.DeclareKPIHint(AvailableMemoryKPI, LOCTEXT("LowAvailableMemoryHintMessage", "Your hardware is running low on memory.\nTry closing applications that are no longer needed to recover available memory."))
317 Вызывает KPIRegistry.DeclareKPIHint(MemoryPressureKPI, LOCTEXT("MemoryPressureHintMessage", "Your system is running low on memory.\nTry closing applications that are no longer needed to recover available memory."))
319 Вызывает KPIRegistry.DeclareKPIHint(DynamicInvalidationKPI, LOCTEXT("DynamicInvalidationHintMessage", "Some Dynamic Invalidation Panels contain widgets that do not support invalidation."))
322 Вызывает KPIRegistry.LoadKPIProfiles(TEXT("EditorPerformance.Profile"), GEditorIni)
325 Цикл — for (FKPIProfiles::TConstIterator It(KPIRegistry.GetKPIProfiles()); It; ++It)
327   Объявляет — const FKPIProfile& Profile = It->Value;
329   Если (Profile.MapName.IsEmpty())
331     Записывает в KPIProfileName значение It->Key
332     Вызывает KPIRegistry.ApplyKPIProfile(It->Value)
336 Записывает в EditorState значение EEditorState::Editor_Boot
339 Вызывает FEditorDelegates::OnEditorBoot.AddLambda([this](double TimeToBootEditor ) { EditorBootTime = (float)TimeToBootEditor; KPIRegistry.SetKPIValue(EditorBootKPI, EditorBootTime); EditorState = EEditorState::Editor_Initialize; })
346 Вызывает FEditorDelegates::OnEditorInitialized.AddLambda([this](double TimeToInitializeEditor) { EditorStartUpTime = (float)TimeToInitializeEditor-EditorLoadMapTime; KPIRegistry.SetKPIValue(EditorInitializeKPI, EditorStartUpTime-EditorBootTime ); KPIRegistry.SetKPIValue(TotalTimeToEditorKPI, EditorStartUpTime); InitializeEditor(); EditorState = EEditorState::Editor_Interact; })
358 Вызывает FEditorDelegates::OnMapLoad.AddLambda([this](const FString& MapName, FCanLoadMap& OutCanLoadMap) { LoadMapStartTime = FDateTime::UtcNow(); IsLoadingMap = true; })
364 Вызывает FEditorDelegates::OnMapOpened.AddLambda([this](const FString& MapName, bool Unused) { IsLoadingMap = false; if (MapName.Len() > 0) { EditorMapName = FPaths::GetBaseFilename(MapName); EditorLoadMapTime = float((FDateTime::UtcNow() - LoadMapStartTime).GetTotalSeconds()); KPIRegistry.SetKPIValue(EditorLoadMapKPI, EditorLoadMapTime); // Apply any profile that matches the currently loaded map for (FKPIProfiles::TConstIterator It(KPIRegistry.GetKPIProfiles()); It; ++It) { const FKPIProfile& Profile = It->Value; if (Profile.MapName == EditorMapName) { KPIProfileName = It->Key; KPIRegistry.ApplyKPIProfile(It->Value); } } } })
389 Вызывает FEditorDelegates::StartPIE.AddLambda([this](bool) { PIEStartTime = FDateTime::UtcNow(); EditorState = EEditorState::PIE_Startup; })
395 Вызывает FWorldDelegates::OnPIEReady.AddLambda([this](UGameInstance* GameInstance) { const float PIETransitionTime = float((FDateTime::UtcNow() - PIEStartTime).GetTotalSeconds()); if (IsFirstTimeToPIE) { BootToPIETime = EditorStartUpTime + EditorLoadMapTime + PIETransitionTime; KPIRegistry.SetKPIValue(TotalTimeToPIEKPI, BootToPIETime); KPIRegistry.SetKPIValue(PIEFirstTransitionKPI, PIETransitionTime); } else { KPIRegistry.SetKPIValue(PIETransitionKPI, PIETransitionTime); } EditorState = EEditorState::PIE_Interact; IsFirstTimeToPIE = false; })
415 Вызывает FEditorDelegates::EndPIE.AddLambda([this](bool) { PIEEndTime = FDateTime::UtcNow(); EditorState = EEditorState::PIE_Shutdown; })
421 Вызывает FEditorDelegates::ShutdownPIE.AddLambda([this](bool) { const float PIEShutdownTime = float((FDateTime::UtcNow() - PIEEndTime).GetTotalSeconds()); KPIRegistry.SetKPIValue(PIEShutdownKPI, PIEShutdownTime); EditorState = EEditorState::Editor_Interact; })
428 Вызывает FModuleManager::Get().OnModulesChanged().AddLambda([this](FName ModuleName, EModuleChangeReason ChangeReason) { switch ( ChangeReason ) { default: { break; } case EModuleChangeReason::ModuleLoaded: { TotalPluginCount++; // Hook into Asset Registry Scan callbacks as as soon as it is loaded if (ModuleName == TEXT("AssetRegistry")) { FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")); AssetRegistryModule.Get().OnScanStarted().AddLambda([this]() { if (EditorAssetRegistryScanCount == 0) { AssetRegistryScanStartTime = FDateTime::UtcNow(); } FPlatformAtomics::InterlockedIncrement(&EditorAssetRegistryScanCount); }); AssetRegistryModule.Get().OnScanEnded().AddLambda([this]() { FPlatformAtomics::InterlockedDecrement(&EditorAssetRegistryScanCount); if (EditorAssetRegistryScanCount == 0) { EditorAssetRegistryScanTime = float((FDateTime::UtcNow() - AssetRegistryScanStartTime).GetTotalSeconds()); } }); } break; } case EModuleChangeReason::ModuleUnloaded: { TotalPluginCount--; break; } } })
478 Ветка препроцессора — #if STALL_DETECTOR
480   Вызывает UE::FStallDetector::StallDetected.AddLambda([this](const UE::FStallDetectedParams& Params) { FPlatformAtomics::InterlockedIncrement(&StallDetectedCount); })
485   Вызывает UE::FStallDetector::StallCompleted.AddLambda([this](const UE::FStallCompletedParams& Params) { FPlatformAtomics::InterlockedDecrement(&StallDetectedCount); })
```

<a id="sym-240854"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0102

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 340 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0102(double TimeToBootEditor )
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [this]
341 Записывает в EditorBootTime значение (float)TimeToBootEditor
342 Вызывает KPIRegistry.SetKPIValue(EditorBootKPI, EditorBootTime)
343 Записывает в EditorState значение EEditorState::Editor_Initialize
```

<a id="sym-240855"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0202

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 347 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0202(double TimeToInitializeEditor)
```

Лямбда AST · строки 347–356

```
346 Захват лямбды — [this]
348 Записывает в EditorStartUpTime значение (float)TimeToInitializeEditor-EditorLoadMapTime
350 Вызывает KPIRegistry.SetKPIValue(EditorInitializeKPI, EditorStartUpTime-EditorBootTime )
351 Вызывает KPIRegistry.SetKPIValue(TotalTimeToEditorKPI, EditorStartUpTime)
353 Вызывает InitializeEditor()
355 Записывает в EditorState значение EEditorState::Editor_Interact
```

<a id="sym-240856"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0302

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 359 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0302(const FString& MapName, FCanLoadMap& OutCanLoadMap)
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [this]
360 Записывает в LoadMapStartTime значение FDateTime::UtcNow()
361 Записывает в IsLoadingMap значение true
```

<a id="sym-240857"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0402

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 365 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0402(const FString& MapName, bool Unused)
```

Лямбда AST · строки 365–387

```
364 Захват лямбды — [this]
366 Записывает в IsLoadingMap значение false
368 Если (MapName.Len() > 0)
370   Записывает в EditorMapName значение FPaths::GetBaseFilename(MapName)
372   Записывает в EditorLoadMapTime значение float((FDateTime::UtcNow() - LoadMapStartTime).GetTotalSeconds())
373   Вызывает KPIRegistry.SetKPIValue(EditorLoadMapKPI, EditorLoadMapTime)
376   Цикл — for (FKPIProfiles::TConstIterator It(KPIRegistry.GetKPIProfiles()); It; ++It)
378     Объявляет — const FKPIProfile& Profile = It->Value;
380     Если (Profile.MapName == EditorMapName)
382       Записывает в KPIProfileName значение It->Key
383       Вызывает KPIRegistry.ApplyKPIProfile(It->Value)
```

<a id="sym-240858"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0502

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 390 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0502(bool)
```

Лямбда AST · строки 390–393

```
389 Захват лямбды — [this]
391 Записывает в PIEStartTime значение FDateTime::UtcNow()
392 Записывает в EditorState значение EEditorState::PIE_Startup
```

<a id="sym-240859"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0602

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 396 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0602(UGameInstance* GameInstance)
```

Лямбда AST · строки 396–413

```
395 Захват лямбды — [this]
397 Объявляет — const float PIETransitionTime = float((FDateTime::UtcNow() - PIEStartTime).GetTotalSeconds());
399 Если (IsFirstTimeToPIE)
401   Записывает в BootToPIETime значение EditorStartUpTime + EditorLoadMapTime + PIETransitionTime
402   Вызывает KPIRegistry.SetKPIValue(TotalTimeToPIEKPI, BootToPIETime)
404   Вызывает KPIRegistry.SetKPIValue(PIEFirstTransitionKPI, PIETransitionTime)
406 Иначе
408   Вызывает KPIRegistry.SetKPIValue(PIETransitionKPI, PIETransitionTime)
411 Записывает в EditorState значение EEditorState::PIE_Interact
412 Записывает в IsFirstTimeToPIE значение false
```

<a id="sym-240860"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0702

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 416 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0702(bool)
```

Лямбда AST · строки 416–419

```
415 Захват лямбды — [this]
417 Записывает в PIEEndTime значение FDateTime::UtcNow()
418 Записывает в EditorState значение EEditorState::PIE_Shutdown
```

<a id="sym-240861"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0802

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 422 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0802(bool)
```

Лямбда AST · строки 422–426

```
421 Захват лямбды — [this]
423 Объявляет — const float PIEShutdownTime = float((FDateTime::UtcNow() - PIEEndTime).GetTotalSeconds());
424 Вызывает KPIRegistry.SetKPIValue(PIEShutdownKPI, PIEShutdownTime)
425 Записывает в EditorState значение EEditorState::Editor_Interact
```

<a id="sym-240862"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 429 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902(FName ModuleName, EModuleChangeReason ChangeReason)
```

Лямбда AST · строки 429–476

```
428 Захват лямбды — [this]
430 Выбор ветви — switch ( ChangeReason )
432   Ветка default
434     Выходит из ближайшего цикла или switch — break;
437   Ветка EModuleChangeReason::ModuleLoaded
439     Операция — TotalPluginCount++
442     Если (ModuleName == TEXT("AssetRegistry"))
444       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
446       Вызывает AssetRegistryModule.Get().OnScanStarted().AddLambda([this]() { if (EditorAssetRegistryScanCount == 0) { AssetRegistryScanStartTime = FDateTime::UtcNow(); } FPlatformAtomics::InterlockedIncrement(&EditorAssetRegistryScanCount); })
456       Вызывает AssetRegistryModule.Get().OnScanEnded().AddLambda([this]() { FPlatformAtomics::InterlockedDecrement(&EditorAssetRegistryScanCount); if (EditorAssetRegistryScanCount == 0) { EditorAssetRegistryScanTime = float((FDateTime::UtcNow() - AssetRegistryScanStartTime).GetTotalSeconds()); } })
467     Выходит из ближайшего цикла или switch — break;
470   Ветка EModuleChangeReason::ModuleUnloaded
472     Операция — TotalPluginCount--
473     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-240863"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902::__anone4ded67d0a02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 447 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902::__anone4ded67d0a02()
```

Лямбда AST · строки 447–454

```
446 Захват лямбды — [this]
448 Если (EditorAssetRegistryScanCount == 0)
450   Записывает в AssetRegistryScanStartTime значение FDateTime::UtcNow()
453 Вызывает FPlatformAtomics::InterlockedIncrement(&EditorAssetRegistryScanCount)
```

<a id="sym-240864"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902::__anone4ded67d0b02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 457 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0902::__anone4ded67d0b02()
```

Лямбда AST · строки 457–464

```
456 Захват лямбды — [this]
458 Вызывает FPlatformAtomics::InterlockedDecrement(&EditorAssetRegistryScanCount)
460 Если (EditorAssetRegistryScanCount == 0)
462   Записывает в EditorAssetRegistryScanTime значение float((FDateTime::UtcNow() - AssetRegistryScanStartTime).GetTotalSeconds())
```

<a id="sym-240865"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0c02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 481 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0c02(const UE::FStallDetectedParams& Params)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — [this]
482 Вызывает FPlatformAtomics::InterlockedIncrement(&StallDetectedCount)
```

<a id="sym-240866"></a>

## FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0d02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 486 · function

```
FEditorPerformanceModule::InitializeKPIs::__anone4ded67d0d02(const UE::FStallCompletedParams& Params)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [this]
487 Вызывает FPlatformAtomics::InterlockedDecrement(&StallDetectedCount)
```

<a id="sym-240867"></a>

## FEditorPerformanceModule::HitchSamplerCallback

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 495 · function

```
void FEditorPerformanceModule::HitchSamplerCallback()
```

AST · строки 495–537

```
497 Объявляет — static uint32 SampleCount = 0;
498 Объявляет — static uint32 HitchCount = 0;
499 Объявляет — static uint32 StallCount = 0;
501 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
503 Если (EditorPerformanceSettings && EditorPerformanceSettings->bEnableEditorPeformanceTool == false)
505   Завершает вызов без значения
509 Если (FApp::HasFocus())
511   Если (GAverageFPS < MinFPSForHitching)
514     Операция — HitchCount++
518 Если (StallDetectedCount > 0)
521   Операция — StallCount++
524 Операция — SampleCount++
527 Если (SampleCount > MinSamplesForHitching)
529   Записывает в HitchRate значение 100.0f * (float)HitchCount / (float)SampleCount
530   Записывает в HitchCount значение 0
532   Записывает в StallRate значение 100.0f * (float)StallCount / (float)SampleCount
533   Записывает в StallCount значение 0
535   Записывает в SampleCount значение 0
```

<a id="sym-240868"></a>

## FEditorPerformanceModule::UpdateKPIsHighFrequency

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 539 · function

```
void FEditorPerformanceModule::UpdateKPIsHighFrequency()
```

AST · строки 539–792

```
541 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
543 Если (EditorPerformanceSettings && EditorPerformanceSettings->bEnableEditorPeformanceTool == false)
545   Завершает вызов без значения
549 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
550 Вызывает KPIRegistry.SetKPIValue(AvailableMemoryKPI, static_cast<float>(MemoryStats.AvailablePhysical) / (1024.0f * 1024.0f * 1024.0f))
551 Вызывает KPIRegistry.SetKPIValue(MemoryPressureKPI, static_cast<float>(MemoryStats.GetMemoryPressureStatus()))
554 Вызывает KPIRegistry.SetKPIValue(EditorPluginCountKPI, (float)TotalPluginCount)
556 Если (EditorAssetRegistryScanCount > 0)
559   Записывает в EditorAssetRegistryScanTime значение float((FDateTime::UtcNow() - AssetRegistryScanStartTime).GetTotalSeconds())
562 Вызывает KPIRegistry.SetKPIValue(EditorAssetRegistryScanKPI, EditorAssetRegistryScanTime)
565 Объявляет — FDerivedDataCacheSummaryStats SummaryStats;
566 Вызывает GatherDerivedDataCacheSummaryStats(SummaryStats)
568 Объявляет — int64 TotalCloudGetHits = 0;
569 Объявляет — int64 LocalGetHitsMisses = 0;
570 Объявляет — float CloudLatency = 0.0;
571 Объявляет — float CloudReadSpeed = 0.0;
573 Перебор — for (const FDerivedDataCacheSummaryStat& Stat : SummaryStats.Stats)
575   Если (Stat.Key == TEXT("CloudGetHits"))
577     Записывает в TotalCloudGetHits значение FCString::Atoi(*Stat.Value)
579   Иначе
579     Если (Stat.Key == TEXT("CloudLatency"))
581       Записывает в CloudLatency значение FCString::Atof(*Stat.Value)
583     Иначе
583       Если (Stat.Key == TEXT("CloudReadSpeed"))
585         Записывает в CloudReadSpeed значение FCString::Atof(*Stat.Value) * 8.0f
587       Иначе
587         Если (Stat.Key == TEXT("TotalGetHitPct"))
589           Объявляет — const float Value = FCString::Atof(*Stat.Value) * 100.0f;
591           Если (Value > 0.0f)
593             Вызывает KPIRegistry.SetKPIValue(TotalDDCEfficiencyKPI, Value)
596         Иначе
596           Если (Stat.Key == TEXT("LocalGetHitPct"))
598             Объявляет — const float Value = FCString::Atof(*Stat.Value) * 100.0f;
600             Если (Value > 0.0f)
602               Вызывает KPIRegistry.SetKPIValue(LocalDDCEfficiencyKPI, Value)
605           Иначе
605             Если (Stat.Key == TEXT("LocalGetMisses"))
607               Записывает в LocalGetHitsMisses значение FCString::Atoi(*Stat.Value)
612 Если (UE::Virtualization::IVirtualizationSystem::Get().IsEnabled())
614   Объявляет — TArray<UE::Virtualization::FBackendStats> BackEndStatsList = UE::Virtualization::IVirtualizationSystem::Get().GetBackendStatistics();
616   Объявляет — int64 CacheBackEndPullCount = 0;
617   Объявляет — int64 PersistentBackEndPullCount = 0;
619   Перебор — for (const UE::Virtualization::FBackendStats& BackEndStats : BackEndStatsList)
621     Выбор ветви — switch (BackEndStats.Type)
623       Ветка UE::Virtualization::EStorageType::Persistent
625         Обновляет PersistentBackEndPullCount операцией += с BackEndStats.PayloadActivity.Pull.PayloadCount
626         Выходит из ближайшего цикла или switch — break;
629       Ветка default
630       Ветка UE::Virtualization::EStorageType::Cache
632         Обновляет CacheBackEndPullCount операцией += с BackEndStats.PayloadActivity.Pull.PayloadCount
633         Выходит из ближайшего цикла или switch — break;
638   Объявляет — const int64 TotalBackEndPullCount = CacheBackEndPullCount+PersistentBackEndPullCount;
640   Если (TotalBackEndPullCount > 0)
643     Объявляет — const float VirtualAssetsEfficiency = 100.0f * float(CacheBackEndPullCount) / float(TotalBackEndPullCount);
644     Вызывает KPIRegistry.SetKPIValue(VirtualAssetEfficiencyKPI, VirtualAssetsEfficiency)
649 Объявляет — const int64 MinimalCloudGetHits = 10;
650 Объявляет — static int64 ElapsedCloudCacheHits = 0;
651 Объявляет — static int64 PreviousTotalCloudGetHits = 0;
652 Объявляет — static float AverageCloudLatency = 0;
653 Объявляет — static float AverageCloudReadSpeed = 0;
655 Записывает в ElapsedCloudCacheHits значение TotalCloudGetHits - PreviousTotalCloudGetHits
656 Записывает в PreviousTotalCloudGetHits значение TotalCloudGetHits
658 Если (TotalCloudGetHits < MinimalCloudGetHits)
660   Вызывает KPIRegistry.InvalidateKPIValue(CloudDDCLatencyKPI)
661   Вызывает KPIRegistry.InvalidateKPIValue(CloudDDCReadSpeedKPI)
663 Иначе
665   Вызывает KPIRegistry.SetKPIValue(CloudDDCLatencyKPI, CloudLatency)
666   Вызывает KPIRegistry.SetKPIValue(CloudDDCReadSpeedKPI, CloudReadSpeed)
670 Если (EditorState == EEditorState::Editor_Interact)
672   Вызывает KPIRegistry.SetKPIValue(EditorHitchRateKPI, HitchRate)
673   Вызывает KPIRegistry.SetKPIValue(EditorStallRateKPI, StallRate)
676 Если (EditorState == EEditorState::PIE_Interact)
678   Вызывает KPIRegistry.SetKPIValue(PIEHitchRateKPI, HitchRate)
679   Вызывает KPIRegistry.SetKPIValue(PIEStallRateKPI, StallRate)
682 Ветка препроцессора — #if WITH_SLATE_DEBUGGING && UE_SLATE_WITH_DYNAMIC_INVALIDATION
684   Объявляет — static IConsoleVariable* DynamicInvalidationOptionsVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.DynamicInvalidation.Options"));
685   Вызывает ensure(DynamicInvalidationOptionsVar)
686   Объявляет — const int32 DynamicInvalidationOptions = DynamicInvalidationOptionsVar ? DynamicInvalidationOptionsVar->GetInt() : 0;
688   Объявляет — const int NoPanels = FSlateDebugging::GetNoInvalidationPanels();
689   Объявляет — const int NoDynPanels = FSlateDebugging::GetNoDynamicInvalidationPanels();
690   Объявляет — const int NoDynPanelsSupportingInvalidation = FSlateDebugging::GetNoDynamicInvalidationPanelsSupportingInvalidation();
692   Если (DynamicInvalidationOptions == 0)
694     Вызывает KPIRegistry.InvalidateKPIValue(DynamicInvalidationKPI)
696   Иначе
696     Если (DynamicInvalidationOptions == 1 && NoPanels > 0)
698       Вызывает KPIRegistry.SetKPIValue(DynamicInvalidationKPI, 1.0)
700     Иначе
700       Если (DynamicInvalidationOptions > 1 && NoDynPanels > 0)
702         Вызывает KPIRegistry.SetKPIValue(DynamicInvalidationKPI, (float)NoDynPanelsSupportingInvalidation / (float)NoDynPanels)
704       Иначе
706         Вызывает KPIRegistry.InvalidateKPIValue(DynamicInvalidationKPI)
709   Ветка препроцессора — #else
710     Вызывает KPIRegistry.InvalidateKPIValue(DynamicInvalidationKPI)
713 Вызывает DebugForceKPIIntoBadStateIfNeeded()
715 Объявляет — static TArray<FGuid, TInlineAllocator<4>> RecordedKPIEvents;
717 Объявляет — const TArray<FGuid, TInlineAllocator<4>> RecordedKPIEventsBefore = RecordedKPIEvents;
720 Цикл — for (FKPIValues::TConstIterator It(GetKPIRegistry().GetKPIValues()); It; ++It)
722   Объявляет — const FKPIValue& KPIValue = It->Value;
724   Если (KPIValue.GetState() == FKPIValue::Bad)
726     Если (RecordedKPIEvents.Find(KPIValue.Id) == INDEX_NONE)
729       Если (EditorPerformanceSettings)
731         Если (EditorPerformanceSettings->bEnableSnapshots)
734           Вызывает RecordInsightsSnapshot(KPIValue)
737         Если (EditorPerformanceSettings->bEnableTelemetry)
740           Вызывает RecordTelemetryEvent(KPIValue)
745       Вызывает RecordedKPIEvents.Emplace(KPIValue.Id)
748   Иначе
751     Вызывает RecordedKPIEvents.Remove(KPIValue.Id)
756 Объявляет — bool bTedsColumnsChanged;
758 Объявляет — using namespace UE::Editor::DataStorage;
759 Объявляет — using namespace UE::Editor::DataStorage::Queries;
761 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
762 Объявляет — const UTedsEditorPerformanceFactory* Factory = DataStorage ? DataStorage->FindFactory<UTedsEditorPerformanceFactory>() : nullptr;
764 Объявляет — static TSet<FGuid> PreviousTedsColumnIds;
765 Объявляет — TSet<FGuid> CurrentTedsColumnIds;
767 Если (Factory)
769   Вызывает DataStorage->RunQuery(Factory->GetDiagnosticCriticalQueryHandle(), CreateDirectQueryCallbackBinding( [&CurrentTedsColumnIds](IDirectQueryContext& Context, const FEditorPerformanceCriticalColumn& Column) { CurrentTedsColumnIds.Add(Column.Id); }))
775   Вызывает DataStorage->RunQuery(Factory->GetDiagnosticWarningQueryHandle(), CreateDirectQueryCallbackBinding( [&CurrentTedsColumnIds](IDirectQueryContext& Context, const FEditorPerformanceWarningColumn& Column) { CurrentTedsColumnIds.Add(Column.Id); }))
782 Записывает в bTedsColumnsChanged значение PreviousTedsColumnIds.Num() != CurrentTedsColumnIds.Num() || CurrentTedsColumnIds.Difference(PreviousTedsColumnIds).Num() > 0
785 Записывает в PreviousTedsColumnIds значение MoveTemp(CurrentTedsColumnIds)
788 Если (RecordedKPIEventsBefore != RecordedKPIEvents || bTedsColumnsChanged)
790   Вызывает OnPerformanceStateChanged.Broadcast()
```

<a id="sym-240869"></a>

## FEditorPerformanceModule::UpdateKPIsHighFrequency::__anone4ded67d0e02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 771 · function

```
FEditorPerformanceModule::UpdateKPIsHighFrequency::__anone4ded67d0e02(IDirectQueryContext& Context, const FEditorPerformanceCriticalColumn& Column)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [&CurrentTedsColumnIds]
772 Вызывает CurrentTedsColumnIds.Add(Column.Id)
```

<a id="sym-240870"></a>

## FEditorPerformanceModule::UpdateKPIsHighFrequency::__anone4ded67d0f02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 777 · function

```
FEditorPerformanceModule::UpdateKPIsHighFrequency::__anone4ded67d0f02(IDirectQueryContext& Context, const FEditorPerformanceWarningColumn& Column)
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [&CurrentTedsColumnIds]
778 Вызывает CurrentTedsColumnIds.Add(Column.Id)
```

<a id="sym-240871"></a>

## FEditorPerformanceModule::UpdateKPIsLowFrequency

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 794 · function

```
void FEditorPerformanceModule::UpdateKPIsLowFrequency()
```

AST · строки 794–825

```
796 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
798 Если (EditorPerformanceSettings && EditorPerformanceSettings->bEnableEditorPeformanceTool == false)
800   Завершает вызов без значения
805 Объявляет — uint64 TotalDiskSpace = 0;
806 Объявляет — uint64 FreeDiskSpace = 0;
808 Если (FPlatformMisc::GetDiskTotalAndFreeSpace(FPlatformProcess::BaseDir(), TotalDiskSpace, FreeDiskSpace))
810   Вызывает KPIRegistry.SetKPIValue(EngineDirFreeSpaceKPI, static_cast<float>(FreeDiskSpace) / (1024.f * 1024.f * 1024.f))
813 Если (FPlatformMisc::GetDiskTotalAndFreeSpace(FPlatformMisc::ProjectDir(), TotalDiskSpace, FreeDiskSpace))
815   Вызывает KPIRegistry.SetKPIValue(ProjectDirFreeSpaceKPI, static_cast<float>(FreeDiskSpace) / (1024.f * 1024.f * 1024.f))
818 Если (FPlatformMisc::GetDiskTotalAndFreeSpace(FPlatformProcess::UserDir(), TotalDiskSpace, FreeDiskSpace))
820   Вызывает KPIRegistry.SetKPIValue(UserDirFreeSpaceKPI, static_cast<float>(FreeDiskSpace) / (1024.f * 1024.f * 1024.f))
824 Вызывает DebugForceKPIIntoBadStateIfNeeded()
```

<a id="sym-240872"></a>

## FEditorPerformanceModule::DebugForceKPIIntoBadStateIfNeeded

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 827 · function

```
void FEditorPerformanceModule::DebugForceKPIIntoBadStateIfNeeded()
```

AST · строки 827–842

```
829 Если (!GForceBadKPIState.IsEmpty())
831   Цикл — for (FKPIValues::TConstIterator KPIValueIt(GetKPIRegistry().GetKPIValues()); KPIValueIt; ++KPIValueIt)
833     Объявляет — const FKPIValue& KPIValue = KPIValueIt->Value;
835     Если (KPIValue.Path == FName(GForceBadKPIState))
837       Записывает в const_cast<FKPIValue&>(KPIValue).State значение FKPIValue::Bad
838       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-240873"></a>

## FEditorPerformanceModule::GetMemoryPressureDisplayValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 844 · function

```
FText FEditorPerformanceModule::GetMemoryPressureDisplayValue(const float InValue) const
```

AST · строки 844–855

```
846 Выбор ветви — switch (FGenericPlatformMemoryStats::EMemoryPressureStatus(InValue))
848   Ветка FGenericPlatformMemoryStats::EMemoryPressureStatus::Warning
849     Возвращает LOCTEXT("MemoryPressureWarning", "Warning")
850   Ветка FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical
851     Возвращает LOCTEXT("MemoryPressureCritical", "Critical")
852   Ветка default
853     Возвращает LOCTEXT("MemoryPressureNormal", "Normal")
```

<a id="sym-240874"></a>

## FEditorPerformanceModule::GetDynamicInvalidationDisplayValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 857 · function

```
FText FEditorPerformanceModule::GetDynamicInvalidationDisplayValue(const float InValue) const
```

AST · строки 857–887

```
859 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
860   Объявляет — static IConsoleVariable* DynamicInvalidationOptionsVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.DynamicInvalidation.Options"));
861   Вызывает ensure(DynamicInvalidationOptionsVar)
862   Объявляет — const int32 DynamicInvalidationOptions = DynamicInvalidationOptionsVar ? DynamicInvalidationOptionsVar->GetInt() : 0;
864   Если (DynamicInvalidationOptions == 0)
866     Возвращает LOCTEXT("DynamicInvalidationDisabled", "Disabled")
869   Объявляет — const FText Percent = InValue < 0 ? FText::FromString("...") : FText::AsPercent(InValue);
870   Если (DynamicInvalidationOptions == 1)
872     Возвращает FText::Format(LOCTEXT("DynamicInvalidationForcedStatic", "{0} (Forced Static)"), Percent)
874   Иначе
874     Если (DynamicInvalidationOptions == 2)
876       Возвращает Percent
878     Иначе
878       Если (DynamicInvalidationOptions == 3)
880         Возвращает FText::Format(LOCTEXT("DynamicInvalidationForcedDynamic", "{0} (Forced Dynamic)"), Percent)
883   Возвращает LOCTEXT("DynamicInvalidationUnknown", "Unknown")
884   Ветка препроцессора — #else
885     Возвращает LOCTEXT("DynamicInvalidationDisabled", "Disabled")
```

<a id="sym-240875"></a>

## FEditorPerformanceModule::IsHotLocalCacheCase

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 889 · function

```
bool FEditorPerformanceModule::IsHotLocalCacheCase() const
```

AST · строки 889–899

```
891 Объявляет — FKPIValue KPIValue;
893 Если (KPIRegistry.GetKPIValue(LocalDDCEfficiencyKPI, KPIValue))
895   Возвращает KPIValue.GetState()==FKPIValue::Good
898 Возвращает false
```

<a id="sym-240876"></a>

## FEditorPerformanceModule::RecordInsightsSnapshot

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 901 · function

```
bool FEditorPerformanceModule::RecordInsightsSnapshot(const FKPIValue & KPIValue)
```

AST · строки 901–924

```
903 Объявляет — const uint32 MaxKPITraceCount = 10;
906 Объявляет — FString FileName = FString::Printf( TEXT("%s_%d.utrace"), *KPIValue.Path.ToString(), KPIValue.FailureCount % MaxKPITraceCount);
907 Объявляет — FString FolderPath = FPaths::ProjectSavedDir() / TEXT("EditorPerformance");
910 Объявляет — FString FilePath = FolderPath / FileName;
913 Если (FPaths::FileExists(FilePath))
915   Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*FilePath))
918     Возвращает false
923 Возвращает FTraceAuxiliary::WriteSnapshot(*FilePath)
```

<a id="sym-240877"></a>

## FEditorPerformanceModule::RecordTelemetryEvent

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 926 · function

```
bool FEditorPerformanceModule::RecordTelemetryEvent(const FKPIValue & KPIValue)
```

AST · строки 926–954

```
929 Если (FStudioTelemetry::IsAvailable())
931   Объявляет — const int SchemaVersion = 2;
932   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
934   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
935   Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
936   Вызывает Attributes.Emplace(TEXT("DDC_IsHotLocalCache"), IsHotLocalCacheCase())
937   Вызывает Attributes.Emplace(TEXT("KPI_Name"), *KPIValue.Name.ToString())
938   Вызывает Attributes.Emplace(TEXT("KPI_Category"), *KPIValue.Category.ToString())
939   Вызывает Attributes.Emplace(TEXT("KPI_CurrentValue"), KPIValue.CurrentValue)
940   Вызывает Attributes.Emplace(TEXT("KPI_DisplayType"), *FKPIValue::GetDisplayTypeAsString(KPIValue.DisplayType))
941   Вызывает Attributes.Emplace(TEXT("KPI_Profile"), KPIProfileName)
943   Если (KPIValue.ThresholdValue)
945     Вызывает Attributes.Emplace(TEXT("KPI_ThresholdValue"), KPIValue.ThresholdValue.GetValue())
948   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Performance.Warning"), Attributes)
950   Возвращает true
953 Возвращает false
```

<a id="sym-240878"></a>

## FEditorPerformanceModule::TerminateKPIs

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 956 · function

```
void FEditorPerformanceModule::TerminateKPIs()
```

AST · строки 956–958

```
957 Пустое тело функции.
```

<a id="sym-240879"></a>

## FEditorPerformanceModule::GetKPIRegistry

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 960 · function

```
const FKPIRegistry & FEditorPerformanceModule::GetKPIRegistry() const
```

Границы Ctags · строки 960–963

```
962 Возвращает KPIRegistry
```

<a id="sym-240880"></a>

## FEditorPerformanceModule::GetKPIProfileName

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 965 · function

```
const FString & FEditorPerformanceModule::GetKPIProfileName() const
```

Границы Ctags · строки 965–968

```
967 Возвращает KPIProfileName
```

<a id="sym-240881"></a>

## FEditorPerformanceModule::GetEditorState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/EditorPerformanceModule.cpp, строка 970 · function

```
FEditorPerformanceModule::EEditorState FEditorPerformanceModule::GetEditorState() const
```

AST · строки 970–973

```
972 Возвращает EditorState
```

<a id="sym-240882"></a>

## FKPIValue::GetState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 6 · function

```
FKPIValue::EState FKPIValue::GetState() const
```

AST · строки 6–9

```
8 Возвращает State
```

<a id="sym-240883"></a>

## FKPIValue::UpdateState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 11 · function

```
void FKPIValue::UpdateState()
```

AST · строки 11–53

```
13 Если (!ThresholdValue)
15   Записывает в State значение EState::Good
16   Завершает вызов без значения
19 Объявляет — EState PreviousState = State;
21 Выбор ветви — switch (Compare)
23   Ветка default
24   Ветка FKPIValue::LessThan
26     Записывает в State значение CurrentValue < ThresholdValue.GetValue() ? FKPIValue::Good : FKPIValue::Bad
27     Выходит из ближайшего цикла или switch — break;
30   Ветка FKPIValue::LessThanOrEqual
32     Записывает в State значение CurrentValue <= ThresholdValue.GetValue() ? FKPIValue::Good : FKPIValue::Bad
33     Выходит из ближайшего цикла или switch — break;
36   Ветка FKPIValue::GreaterThan
38     Записывает в State значение CurrentValue > ThresholdValue.GetValue() ? FKPIValue::Good : FKPIValue::Bad
39     Выходит из ближайшего цикла или switch — break;
42   Ветка FKPIValue::GreaterThanOrEqual
44     Записывает в State значение CurrentValue >= ThresholdValue.GetValue() ? FKPIValue::Good : FKPIValue::Bad
45     Выходит из ближайшего цикла или switch — break;
49 Если (PreviousState != State && State == FKPIValue::Bad)
51   Операция — FailureCount++
```

<a id="sym-240884"></a>

## FKPIValue::SetValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 55 · function

```
void FKPIValue::SetValue(float Value)
```

AST · строки 55–60

```
57 Записывает в CurrentValue значение Value
59 Вызывает UpdateState()
```

<a id="sym-240885"></a>

## FKPIValue::GetComparisonAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 63 · function

```
FString FKPIValue::GetComparisonAsString(FKPIValue::ECompare Compare)
```

AST · строки 63–88

```
65 Выбор ветви — switch (Compare)
67   Ветка default
68   Ветка ECompare::LessThan
70     Возвращает TEXT("<")
73   Ветка ECompare::LessThanOrEqual
75     Возвращает TEXT("<=")
78   Ветка ECompare::GreaterThan
80     Возвращает TEXT(">")
83   Ветка ECompare::GreaterThanOrEqual
85     Возвращает TEXT(">=")
```

<a id="sym-240886"></a>

## FKPIValue::GetComparisonAsPrettyString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 90 · function

```
FString FKPIValue::GetComparisonAsPrettyString(FKPIValue::ECompare Compare)
```

AST · строки 90–115

```
92 Выбор ветви — switch (Compare)
94   Ветка default
95   Ветка ECompare::LessThan
97     Возвращает TEXT("less than")
100   Ветка ECompare::LessThanOrEqual
102     Возвращает TEXT("less than or equal")
105   Ветка ECompare::GreaterThan
107     Возвращает TEXT("greater than")
110   Ветка ECompare::GreaterThanOrEqual
112     Возвращает TEXT("greater than or equal")
```

<a id="sym-240887"></a>

## FKPIValue::GetDisplayTypeAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 117 · function

```
FString FKPIValue::GetDisplayTypeAsString(FKPIValue::EDisplayType DisplayType)
```

AST · строки 117–167

```
119 Выбор ветви — switch (DisplayType)
121   Ветка default
122   Ветка EDisplayType::Decimal
124     Возвращает TEXT("Decimal")
127   Ветка EDisplayType::Minutes
129     Возвращает TEXT("Minutes")
132   Ветка EDisplayType::Seconds
134     Возвращает TEXT("Seconds")
137   Ветка EDisplayType::Milliseconds
139     Возвращает TEXT("Milliseconds")
142   Ветка EDisplayType::Bytes
144     Возвращает TEXT("Bytes")
147   Ветка EDisplayType::MegaBytes
149     Возвращает TEXT("MegaBytes")
152   Ветка EDisplayType::GigaBytes
154     Возвращает TEXT("GigaBytes")
157   Ветка EDisplayType::MegaBitsPerSecond
159     Возвращает TEXT("MegaBitsPerSecond")
162   Ветка EDisplayType::Percent
164     Возвращает TEXT("Percent")
```

<a id="sym-240888"></a>

## FKPIValue::GetValueAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 170 · function

```
FString FKPIValue::GetValueAsString(float Value,FKPIValue::EDisplayType DisplayType,const FGetCustomDisplayValue & CustomDisplayValueGetter)
```

AST · строки 170–243

```
172 Выбор ветви — switch (DisplayType)
174   Ветка default
176     Возвращает FString::Printf(TEXT("%.2f"), Value)
179   Ветка EDisplayType::Number
181     Возвращает FString::Printf(TEXT("%d"), (int)Value)
184   Ветка EDisplayType::Decimal
186     Возвращает FString::Printf(TEXT("%.0f"), Value)
189   Ветка EDisplayType::Minutes
191     Объявляет — const float Minutes = FMath::Floor(Value / 60.0f);
192     Объявляет — const float Seconds = FMath::Modulo(Value, 60.0f);
193     Возвращает (Minutes > 0.0)? FString::Printf(TEXT("%.0fm %2.0fs"), Minutes, Seconds) : FString::Printf(TEXT("%2.2fs"), Seconds)
196   Ветка EDisplayType::Seconds
198     Возвращает FString::Printf(TEXT("%.2fs"), Value)
201   Ветка EDisplayType::Milliseconds
203     Возвращает FString::Printf(TEXT("%.2fms"), Value)
206   Ветка EDisplayType::Bytes
208     Возвращает FString::Printf(TEXT("%.2fB"), Value)
211   Ветка EDisplayType::MegaBytes
213     Возвращает FString::Printf(TEXT("%.2fMB"), Value)
216   Ветка EDisplayType::GigaBytes
218     Возвращает FString::Printf(TEXT("%.2fGB"), Value)
221   Ветка EDisplayType::MegaBitsPerSecond
223     Возвращает FString::Printf(TEXT("%.2fMbps"), Value)
226   Ветка EDisplayType::Percent
228     Возвращает FString::Printf(TEXT("%.2f%%"), Value)
231   Ветка EDisplayType::Custom
233     Если (CustomDisplayValueGetter.IsBound())
235       Возвращает CustomDisplayValueGetter.Execute(Value).ToString()
237     Иначе
239       Возвращает FString()
```

<a id="sym-240889"></a>

## FKPIRegistry::DeclareKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 245 · function

```
FGuid FKPIRegistry::DeclareKPIValue(const FName Category,const FText DisplayCategory,const FName Name,const FText DisplayName,float InitialValue,TOptional<float> ThresholdValue,FKPIValue::ECompare Compare,FKPIValue::EDisplayType Type)
```

AST · строки 245–248

```
247 Возвращает DeclareKPIValue(FKPIValue(Category, DisplayCategory, Name, DisplayName, FKPIValue::ESeverity::Minor, InitialValue, ThresholdValue, Compare, Type, FKPIValue::EState::NotSet))
```

<a id="sym-240890"></a>

## FKPIRegistry::DeclareKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 250 · function

```
FGuid FKPIRegistry::DeclareKPIValue(const FKPIValue & Value)
```

AST · строки 250–258

```
252 Если (Values.Find(Value.Id) == nullptr)
254   Вызывает Values.Emplace(Value.Id, Value)
255   Возвращает Value.Id
257 Возвращает FGuid()
```

<a id="sym-240891"></a>

## FKPIRegistry::DeclareKPIHint

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 260 · function

```
bool FKPIRegistry::DeclareKPIHint(FGuid Id,const FText & HintMessage,const FString & DocumentationLink)
```

AST · строки 260–285

```
262 Если (Values.Find(Id) != nullptr)
264   Объявляет — FKPIHint NewKPIHint;
266   Записывает в NewKPIHint.Id значение Id
267   Записывает в NewKPIHint.Message значение HintMessage
268   Записывает в NewKPIHint.DocumentationLink значение DocumentationLink
270   Объявляет — FKPIHint* KPIHint = Hints.Find(Id);
272   Если (KPIHint != nullptr)
274     Записывает в *KPIHint значение NewKPIHint
275     Возвращает true
277   Иначе
279     Вызывает Hints.Emplace(Id, NewKPIHint)
280     Возвращает true
284 Возвращает false
```

<a id="sym-240892"></a>

## FKPIRegistry::InvalidateKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 288 · function

```
bool FKPIRegistry::InvalidateKPIValue(FGuid Id)
```

AST · строки 288–299

```
290 Объявляет — FKPIValue* ExistingValue = Values.Find(Id);
292 Если (ExistingValue != nullptr)
294   Записывает в ExistingValue->State значение FKPIValue::NotSet
295   Возвращает true
298 Возвращает false
```

<a id="sym-240893"></a>

## FKPIRegistry::SetKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 304 · function

```
bool FKPIRegistry::SetKPIValue(FGuid Id,float CurrentValue)
```

AST · строки 304–315

```
306 Объявляет — FKPIValue* ExistingValue = Values.Find(Id);
308 Если (ExistingValue != nullptr)
310   Вызывает ExistingValue->SetValue(CurrentValue)
311   Возвращает true
314 Возвращает false
```

<a id="sym-240894"></a>

## FKPIRegistry::SetKPIThreshold

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 317 · function

```
bool FKPIRegistry::SetKPIThreshold(FGuid Id,float ThresholdValue)
```

AST · строки 317–328

```
319 Объявляет — FKPIValue* ExistingValue = Values.Find(Id);
321 Если (ExistingValue != nullptr)
323   Записывает в ExistingValue->ThresholdValue значение ThresholdValue
324   Возвращает true
327 Возвращает false
```

<a id="sym-240895"></a>

## FKPIRegistry::GetKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 330 · function

```
bool FKPIRegistry::GetKPIValue(FGuid Id,FKPIValue & Result) const
```

AST · строки 330–341

```
332 Объявляет — const FKPIValue* ExistingValue = Values.Find(Id);
334 Если (ExistingValue != nullptr)
336   Записывает в Result значение *ExistingValue
337   Возвращает true
340 Возвращает false
```

<a id="sym-240896"></a>

## FKPIRegistry::GetKPIHint

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 343 · function

```
bool FKPIRegistry::GetKPIHint(FGuid Id,FKPIHint & Result) const
```

AST · строки 343–354

```
345 Объявляет — const FKPIHint* Hint = Hints.Find(Id);
347 Если (Hint != nullptr)
349   Записывает в Result значение *Hint
350   Возвращает true
353 Возвращает false
```

<a id="sym-240897"></a>

## FKPIRegistry::GetKPIValues

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 356 · function

```
const TMap<FGuid,FKPIValue> & FKPIRegistry::GetKPIValues() const
```

Границы Ctags · строки 356–359

```
358 Возвращает Values
```

<a id="sym-240898"></a>

## FKPIRegistry::GetKPIProfiles

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 361 · function

```
const FKPIProfiles & FKPIRegistry::GetKPIProfiles() const
```

Границы Ctags · строки 361–364

```
363 Возвращает Profiles
```

<a id="sym-240899"></a>

## FKPIRegistry::LoadKPIHints

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 366 · function

```
void FKPIRegistry::LoadKPIHints(const FString & HintSectionName,const FString & FileName)
```

AST · строки 366–392

```
367 Пустое тело функции.
```

<a id="sym-240900"></a>

## FKPIRegistry::LoadKPIProfiles

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 394 · function

```
void FKPIRegistry::LoadKPIProfiles(const FString & ProfileSectionName,const FString & FileName)
```

AST · строки 394–433

```
396 Объявляет — TArray<FString> SectionNames;
398 Если (GConfig->GetSectionNames(FileName, SectionNames))
400   Перебор — for (const FString& SectionName : SectionNames)
402     Если (SectionName.Find(ProfileSectionName) != INDEX_NONE)
404       Объявляет — FString ProfileName;
405       Объявляет — FString MapName;
407       Объявляет — FKPIProfile Profile;
409       Если (GConfig->GetString(*SectionName, TEXT("ProfileName"), ProfileName, FileName))
411         Если (GConfig->GetString(*SectionName, TEXT("MapName"), Profile.MapName, FileName))
416         Цикл — for (FKPIValues::TConstIterator It(GetKPIValues()); It; ++It)
418           Объявляет — const FKPIValue &KPIValue = It->Value;
420           Объявляет — float ThresholdValue;
422           Если (GConfig->GetFloat(*SectionName, *It->Value.Path.ToString(), ThresholdValue, FileName))
424             Вызывает Profile.Thresholds.Emplace(It->Key, ThresholdValue)
428         Вызывает Profiles.Emplace(ProfileName, Profile)
```

<a id="sym-240901"></a>

## FKPIRegistry::ApplyKPIProfile

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/KPIValue.cpp, строка 435 · function

```
bool FKPIRegistry::ApplyKPIProfile(const FKPIProfile & KPIProfile)
```

AST · строки 435–445

```
437 Объявляет — bool Result = true;
439 Цикл — for (FKPIThesholds::TConstIterator It(KPIProfile.Thresholds); It; ++It)
441   Обновляет Result операцией &= с SetKPIThreshold(It->Key, It->Value)
444 Возвращает Result
```

<a id="sym-240902"></a>

## FEditorDiagnosticsCommands::FEditorDiagnosticsCommands

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 21 · function

```
FEditorDiagnosticsCommands::FEditorDiagnosticsCommands()
```

AST · строки 21–29

```
22 Инициализирует — : TCommands<FEditorDiagnosticsCommands>( TEXT("EditorDiagnostics"), NSLOCTEXT("Contexts", "EditorDiagnostics", "Editor Diagnostics"), NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
28 Пустое тело функции.
```

<a id="sym-240903"></a>

## FEditorDiagnosticsCommands::RegisterCommands

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 31 · function

```
void FEditorDiagnosticsCommands::RegisterCommands()
```

AST · строки 31–36

```
33 Вызывает UI_COMMAND(SetShowActivityMonitor, "Activity", "Displays the activity monitor", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(SetShowStalls, "Stalls", "Displays the stalls log", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(SetShowCrashes, "Crashes", "Displays the crashes log", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-240904"></a>

## SEditorDiagnosticsTab::Construct

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 38 · function

```
void SEditorDiagnosticsTab::Construct(const FArguments & InArgs)
```

AST · строки 38–78

```
40 Вызывает SDockTab::Construct(InArgs)
42 Объявляет — TSharedRef<SBorder> ContentBorderRef = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel));
47 Записывает в ContentBorder значение ContentBorderRef
49 Объявляет — TSharedRef<SWidget> Splitter = SNew(SBox) .Padding(2.f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) +SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MinDesiredWidth(64.f) [ CreateToolBar() ] ] ] +SSplitter::Slot() .SizeRule(SSplitter::FractionOfParent) [ ContentBorderRef ] ];
77 Вызывает SetContent(Splitter)
```

<a id="sym-240905"></a>

## SEditorDiagnosticsTab::CreateToolBar

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 80 · function

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateToolBar()
```

AST · строки 80–140

```
82 Объявляет — TSharedRef<FUICommandList> ToolBarCommandList = MakeShared<FUICommandList>();
84 Объявляет — bool bIsActivityMonitorAvailable = false;
86 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
87 Если (EditorPerformanceSettings && EditorPerformanceSettings->bEnableEditorPeformanceTool)
89   Записывает в bIsActivityMonitorAvailable значение true
91   Объявляет — TWeakPtr<FUICommandInfo> ShowActivityMonitorCommand = FEditorDiagnosticsCommands::Get().SetShowActivityMonitor;
93   Вызывает ToolBarCommandList->MapAction(FEditorDiagnosticsCommands::Get().SetShowActivityMonitor, FExecuteAction::CreateRaw(this, &SEditorDiagnosticsTab::SetShowActivityMonitor), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, ShowActivityMonitorCommand] () { return SelectedCommand == ShowActivityMonitorCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }))
102 Объявляет — TWeakPtr<FUICommandInfo> ShowStallsCommand = FEditorDiagnosticsCommands::Get().SetShowStalls;
103 Вызывает ToolBarCommandList->MapAction(FEditorDiagnosticsCommands::Get().SetShowStalls, FExecuteAction::CreateRaw(this, &SEditorDiagnosticsTab::SetShowStalls), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, ShowStallsCommand] () { return SelectedCommand == ShowStallsCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }))
111 Объявляет — TWeakPtr<FUICommandInfo> ShowCrashesCommand = FEditorDiagnosticsCommands::Get().SetShowCrashes;
112 Вызывает ToolBarCommandList->MapAction(FEditorDiagnosticsCommands::Get().SetShowCrashes, FExecuteAction::CreateRaw(this, &SEditorDiagnosticsTab::SetShowCrashes), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, ShowCrashesCommand] () { return SelectedCommand == ShowCrashesCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }))
120 Объявляет — constexpr bool bForceSmallIcons = true;
121 Объявляет — FVerticalToolBarBuilder ToolBarBuilder = FVerticalToolBarBuilder(ToolBarCommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), bForceSmallIcons);
122 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Visible)
124 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), "CategoryDrivenContentBuilderToolbarWithLabels")
126 Если (bIsActivityMonitorAvailable)
128   Вызывает ToolBarBuilder.AddToolBarButton(FEditorDiagnosticsCommands::Get().SetShowActivityMonitor)
129   Вызывает SetShowActivityMonitor()
131 Иначе
133   Вызывает SetShowStalls()
136 Вызывает ToolBarBuilder.AddToolBarButton(FEditorDiagnosticsCommands::Get().SetShowStalls)
137 Вызывает ToolBarBuilder.AddToolBarButton(FEditorDiagnosticsCommands::Get().SetShowCrashes)
139 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-240906"></a>

## SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870102

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 97 · function

```
SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870102()
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this, ShowActivityMonitorCommand]
98 Возвращает SelectedCommand == ShowActivityMonitorCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-240907"></a>

## SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870202

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 107 · function

```
SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870202()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this, ShowStallsCommand]
108 Возвращает SelectedCommand == ShowStallsCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-240908"></a>

## SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870302

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 116 · function

```
SEditorDiagnosticsTab::CreateToolBar::__anonb232e4870302()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, ShowCrashesCommand]
117 Возвращает SelectedCommand == ShowCrashesCommand ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-240909"></a>

## SEditorDiagnosticsTab::CreateActivityMonitorPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 142 · function

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateActivityMonitorPanel()
```

Возвращает результат SNew с аргументами SEditorPerformanceReportDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает SNew(SEditorPerformanceReportDialog)
```

<a id="sym-240910"></a>

## SEditorDiagnosticsTab::CreateStallLogPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 147 · function

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateStallLogPanel()
```

AST · строки 147–152

```
149 Объявляет — UStallLogSubsystem* StallLogSubsystem = GEditor->GetEditorSubsystem<UStallLogSubsystem>();
151 Возвращает StallLogSubsystem->CreateStallLogPanel()
```

<a id="sym-240911"></a>

## SEditorDiagnosticsTab::CreateCrashesLogPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 154 · function

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateCrashesLogPanel()
```

AST · строки 154–159

```
156 Объявляет — using namespace UE::Editor::CrashDiagnostics;
157 Объявляет — FCrashDiagnosticsModule& CrashDiagnostics = FCrashDiagnosticsModule::GetChecked();
158 Возвращает CrashDiagnostics.CreateCrashLogPanel()
```

<a id="sym-240912"></a>

## SEditorDiagnosticsTab::SetShowActivityMonitor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 161 · function

```
void SEditorDiagnosticsTab::SetShowActivityMonitor()
```

AST · строки 161–168

```
163 Если (TSharedPtr<SBorder> BorderWidget = ContentBorder.Pin())
165   Вызывает BorderWidget->SetContent(CreateActivityMonitorPanel())
166   Записывает в SelectedCommand значение FEditorDiagnosticsCommands::Get().SetShowActivityMonitor
```

<a id="sym-240913"></a>

## SEditorDiagnosticsTab::SetShowStalls

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 170 · function

```
void SEditorDiagnosticsTab::SetShowStalls()
```

AST · строки 170–177

```
172 Если (TSharedPtr<SBorder> BorderWidget = ContentBorder.Pin())
174   Вызывает BorderWidget->SetContent(CreateStallLogPanel())
175   Записывает в SelectedCommand значение FEditorDiagnosticsCommands::Get().SetShowStalls
```

<a id="sym-240914"></a>

## SEditorDiagnosticsTab::SetShowCrashes

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.cpp, строка 179 · function

```
void SEditorDiagnosticsTab::SetShowCrashes()
```

AST · строки 179–186

```
181 Если (TSharedPtr<SBorder> BorderWidget = ContentBorder.Pin())
183   Вызывает BorderWidget->SetContent(CreateCrashesLogPanel())
184   Записывает в SelectedCommand значение FEditorDiagnosticsCommands::Get().SetShowCrashes
```

<a id="sym-240915"></a>

## FEditorDiagnosticsCommands::FEditorDiagnosticsCommands

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 16 · prototype

```
FEditorDiagnosticsCommands::FEditorDiagnosticsCommands()
```

[Разбор связанной реализации](symbols-0241.md#sym-240902)

<a id="sym-240916"></a>

## FEditorDiagnosticsCommands::RegisterCommands

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 19 · prototype

```
void FEditorDiagnosticsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0241.md#sym-240903)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-240917"></a>

## SEditorDiagnosticsTab::Construct

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 31 · prototype

```
void SEditorDiagnosticsTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0241.md#sym-240904)

<a id="sym-240918"></a>

## SEditorDiagnosticsTab::CreateToolBar

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 34 · prototype

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateToolBar()
```

[Разбор связанной реализации](symbols-0241.md#sym-240905)

<a id="sym-240919"></a>

## SEditorDiagnosticsTab::CreateActivityMonitorPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 36 · prototype

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateActivityMonitorPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240909)

<a id="sym-240920"></a>

## SEditorDiagnosticsTab::CreateStallLogPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 37 · prototype

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateStallLogPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240910)

<a id="sym-240921"></a>

## SEditorDiagnosticsTab::CreateCrashesLogPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 38 · prototype

```
TSharedRef<SWidget> SEditorDiagnosticsTab::CreateCrashesLogPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240911)

<a id="sym-240922"></a>

## SEditorDiagnosticsTab::SetShowActivityMonitor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 40 · prototype

```
void SEditorDiagnosticsTab::SetShowActivityMonitor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240912)

<a id="sym-240923"></a>

## SEditorDiagnosticsTab::SetShowStalls

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 41 · prototype

```
void SEditorDiagnosticsTab::SetShowStalls()
```

[Разбор связанной реализации](symbols-0241.md#sym-240913)

<a id="sym-240924"></a>

## SEditorDiagnosticsTab::SetShowCrashes

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorDiagnosticsTab.h, строка 42 · prototype

```
void SEditorDiagnosticsTab::SetShowCrashes()
```

[Разбор связанной реализации](symbols-0241.md#sym-240914)

<a id="sym-240925"></a>

## SEditorPerformanceReportDialog::~SEditorPerformanceReportDialog

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 38 · function

```
SEditorPerformanceReportDialog::~SEditorPerformanceReportDialog()
```

AST · строки 38–44

```
40 Если (UToolMenus* ToolMenus = UToolMenus::Get())
42   Вызывает ToolMenus->RemoveMenu(SettingsMenuName)
```

<a id="sym-240926"></a>

## SEditorPerformanceReportDialog::Construct

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 46 · function

```
void SEditorPerformanceReportDialog::Construct(const FArguments & InArgs)
```

AST · строки 46–97

```
48 Объявляет — const float RowMargin = 0.0f;
49 Объявляет — const float TitleMargin = 10.0f;
50 Объявляет — const float ColumnMargin = 10.0f;
51 Объявляет — const FMargin DefaultMarginFirstColumn(ColumnMargin, RowMargin);
52 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
54 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
56 Операция — this->ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 5, 0, 0) .AutoHeight() [ SNew(SBox) [ SNew(STextBlock) .Margin(FMargin(TitleMargin, TitleMargin, TitleMargin, 0.f)) .ColorAndOpacity(TitleColor) .Justification(ETextJustify::Left) .Text_Lambda([this, &EditorPerfModule] { return FText::Format(LOCTEXT("Profile", "Profile: {0}"), FText::FromString(*EditorPerfModule.GetKPIProfileName())); } ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f) .Expose(KPIGridSlot) [ GetKPIGridPanel() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) .Expose(HintGridSlot) [ GetHintGridPanel() ] ] ]
```

<a id="sym-240927"></a>

## SEditorPerformanceReportDialog::Construct::__anon6b44cced0102

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 75 · function

```
SEditorPerformanceReportDialog::Construct::__anon6b44cced0102
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this, &EditorPerfModule]
76 Возвращает FText::Format(LOCTEXT("Profile", "Profile: {0}"), FText::FromString(*EditorPerfModule.GetKPIProfileName()))
```

<a id="sym-240928"></a>

## SEditorPerformanceReportDialog::UpdateGridPanels

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 99 · function

```
EActiveTimerReturnType SEditorPerformanceReportDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 99–114

```
101 Операция — (*KPIGridSlot) [ GetKPIGridPanel() ]
106 Операция — (*HintGridSlot) [ GetHintGridPanel() ]
111 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
113 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-240929"></a>

## SEditorPerformanceReportDialog::GetHintGridPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 116 · function

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::GetHintGridPanel()
```

AST · строки 116–238

```
118 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
120 Объявляет — int32 NumHints = 0;
122 Объявляет — TArray<FKPIHint> KPIHints;
124 Объявляет — const FKPIValues& KPIValues = EditorPerfModule.GetKPIRegistry().GetKPIValues();
126 Цикл — for (FKPIValues::TConstIterator It(KPIValues); It; ++It)
128   Объявляет — const FKPIValue& KPIValue = It->Value;
130   Объявляет — FKPIHint KPIHint;
132   Если (KPIValue.State == FKPIValue::Bad && EditorPerfModule.GetKPIRegistry().GetKPIHint(KPIValue.Id, KPIHint))
134     Вызывает KPIHints.Emplace(KPIHint)
138 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
141 Объявляет — const float RowMargin = 0.0f;
142 Объявляет — const float ColumnMargin = 10.0f;
143 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
144 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
146 Объявляет — const FMargin TitleMargin(0.0f, 10.0f, ColumnMargin, 10.0f);
147 Объявляет — const FMargin TitleMarginFirstColumn(ColumnMargin, 10.0f);
148 Объявляет — const FMargin DefaultMargin(0.0f, RowMargin, ColumnMargin, RowMargin);
149 Объявляет — const FMargin DefaultMarginFirstColumn(ColumnMargin, RowMargin);
151 Объявляет — int32 Row = 0;
153 Если (KPIHints.Num()>0)
155   Записывает в CurrentHintIndex значение CurrentHintIndex % KPIHints.Num()
157   Объявляет — const FKPIHint& KPIHint = KPIHints[CurrentHintIndex];
159   Объявляет — FKPIValue KPIValue;
161   Если (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIHint.Id, KPIValue) == true)
163     Операция — Panel->AddSlot(0, Row) .HAlign(HAlign_Left) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Left) .Text(LOCTEXT("HintsTitle", "Hints")) ]
174     Операция — Row++
176     Операция — Panel->AddSlot(0, Row) .HAlign(HAlign_Left) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .ColorAndOpacity(EStyleColor::Foreground) .Font(TitleFont) .Text(FText::Format(LOCTEXT("KPICategoryAndName", "{0} {1}"), KPIValue.DisplayCategory, KPIValue.DisplayName)) ]
186     Операция — Row++
188     Операция — Panel->AddSlot(0, Row) .HAlign(HAlign_Left) [ SNew(STextBlock) .AutoWrapText(true) .Margin(DefaultMarginFirstColumn) .ColorAndOpacity(EStyleColor::Foreground) .Justification(ETextJustify::Left) .Text(KPIHint.Message) ]
199     Операция — Row++
201     Если (!KPIHint.DocumentationLink.IsEmpty())
203       Операция — Panel->AddSlot(0, Row) .HAlign(HAlign_Left) .Padding(FMargin(10.0f, 10.0f)) [ SNew(SHyperlink) .Text(LOCTEXT("HintLinkName", "Further Help & Documentation")) .ToolTipText(FText::FromString(*KPIHint.DocumentationLink)) .OnNavigate_Lambda([KPIHint]() { IDocumentation::Get()->Open(KPIHint.DocumentationLink); }) ]
213       Операция — Row++
216     Если (KPIHints.Num() > 1)
218       Операция — Panel->AddSlot(0, Row) .HAlign(HAlign_Left) .Padding(FMargin(10.0f, 10.0f)) [ SNew(SButton) .Text(LOCTEXT("NextHintName", "Next Hint")) .OnClicked_Lambda([this]() { CurrentHintIndex++; UpdateGridPanels(0.0f, 0.0f); return FReply::Handled(); }) ]
232       Операция — Row++
237 Возвращает Panel
```

<a id="sym-240930"></a>

## SEditorPerformanceReportDialog::GetHintGridPanel::__anon6b44cced0202

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 210 · function

```
SEditorPerformanceReportDialog::GetHintGridPanel::__anon6b44cced0202()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [KPIHint]
210 Вызывает IDocumentation::Get()->Open(KPIHint.DocumentationLink)
```

<a id="sym-240931"></a>

## SEditorPerformanceReportDialog::GetHintGridPanel::__anon6b44cced0302

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 225 · function

```
SEditorPerformanceReportDialog::GetHintGridPanel::__anon6b44cced0302()
```

Лямбда AST · строки 225–229

```
224 Захват лямбды — [this]
226 Операция — CurrentHintIndex++
227 Вызывает UpdateGridPanels(0.0f, 0.0f)
228 Возвращает FReply::Handled()
```

<a id="sym-240932"></a>

## CreateGridSlotHeaderWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 240 · function

```
TSharedRef<SWidget> CreateGridSlotHeaderWidget(FText SlotText,FMargin Margin,ETextJustify::Type TextJustify=ETextJustify::Left,EVisibility SeparatorVisibility=EVisibility::Visible)
```

AST · строки 240–271

```
242 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Header) .Padding(2.f, 0.f) [ SNew(SBox) .MinDesiredHeight(24.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Margin(Margin) .ColorAndOpacity(EStyleColor::Foreground) .Text(SlotText) .Justification(TextJustify) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Thickness(1.f) .Orientation(Orient_Vertical) .Visibility(SeparatorVisibility) ] ] ]
```

<a id="sym-240933"></a>

## CreateGridSlotWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 273 · function

```
TSharedRef<SWidget> CreateGridSlotWidget(TAttribute<FText> SlotText,FMargin Margin,ETextJustify::Type TextJustify=ETextJustify::Left)
```

AST · строки 273–290

```
275 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Background) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .VAlign(VAlign_Center) [ SNew(STextBlock) .Margin(Margin) .ColorAndOpacity(EStyleColor::Foreground) .Text(SlotText) .Justification(TextJustify) ] ]
```

<a id="sym-240934"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 292 · function

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::GetKPIGridPanel()
```

AST · строки 292–670

```
294 Операция — enum EGridColumns { GridColumns_Name, GridColumns_CurrentValue, GridColumns_ExpectedValue, GridColumns_Failures, GridColumns_WarningIcon, GridColumns_Notify, GridColumns_Fill, GridColumns_Count }
307 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel) .FillColumn(GridColumns_Fill, 1.f);
311 Объявляет — const float RowMargin = 0.0f;
312 Объявляет — const float ColumnMargin = 10.0f;
314 Объявляет — const FMargin TitleMargin(ColumnMargin, 10.0f);
315 Объявляет — const FMargin DefaultMargin(ColumnMargin, RowMargin);
317 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
318 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
320 Объявляет — const bool bEnableNotifications = EditorPerformanceSettings && EditorPerformanceSettings->bEnableNotifications;
321 Объявляет — const bool bShowWarningsOnly = EditorPerformanceSettings && EditorPerformanceSettings->bShowWarningsOnly;
324 Объявляет — int32 Row = 0;
326 Операция — Panel->AddSlot(GridColumns_Name, Row) .HAlign(HAlign_Fill) .ColumnSpan(GridColumns_Count) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(TitleMargin) [ SNew(SSegmentedControl<EEditorPerformanceFilterOptions>) .Value(EditorPerformanceSettings->bShowWarningsOnly ? EEditorPerformanceFilterOptions::WarningsOnly : EEditorPerformanceFilterOptions::ShowAll) .OnValueChanged_Lambda([this](EEditorPerformanceFilterOptions OptionValue) { UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bShowWarningsOnly = (OptionValue == EEditorPerformanceFilterOptions::WarningsOnly); EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } UpdateGridPanels(0.0f, 0.0f); }) + SSegmentedControl<EEditorPerformanceFilterOptions>::Slot(EEditorPerformanceFilterOptions::ShowAll) .Text(LOCTEXT("ShowAll", "Show All")) + SSegmentedControl<EEditorPerformanceFilterOptions>::Slot(EEditorPerformanceFilterOptions::WarningsOnly) .Text(LOCTEXT("Warnings Only", "Warnings Only")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1.f) .Padding(TitleMargin) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .HasDownArrow(false) .OnGetMenuContent( this, &SEditorPerformanceReportDialog::CreateSettingsMenuWidget ) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
375 Операция — Row++
377 Объявляет — TMap<FName, TArray<FKPIValue>> SortedKPIValues;
379 Цикл — for (FKPIValues::TConstIterator It(EditorPerfModule.GetKPIRegistry().GetKPIValues()); It; ++It)
381   Объявляет — const FKPIValue& KPIValue = It->Value;
383   Если (bShowWarningsOnly && KPIValue.GetState() != FKPIValue::Bad )
385     Переходит к следующей итерации — continue;
388   Если (SortedKPIValues.Find(KPIValue.Category)!=nullptr)
390     Вызывает SortedKPIValues[KPIValue.Category].Emplace(KPIValue)
392   Иначе
394     Объявляет — TArray<FKPIValue> KPIArray;
395     Вызывает KPIArray.Emplace(KPIValue)
396     Вызывает SortedKPIValues.Emplace(KPIValue.Category, KPIArray)
400 Цикл — for (TMap<FName, TArray<FKPIValue>>::TConstIterator It(SortedKPIValues); It; ++It)
402   Объявляет — const TArray<FKPIValue>& KPIValues = It->Value;
404   Объявляет — FText CategoryText;
406   Если (KPIValues.Num() > 0)
408     Записывает в CategoryText значение KPIValues[0].DisplayCategory
411   Объявляет — int32 NameColumnSpan = Row == 1 ? 1 : GridColumns_Count;
412   Объявляет — EVisibility NameSeparatorVisibility = NameColumnSpan == 1 ? EVisibility::Visible : EVisibility::Hidden;
415   Операция — Panel->AddSlot(GridColumns_Name, Row) .HAlign(HAlign_Fill) .ColumnSpan(NameColumnSpan) [ CreateGridSlotHeaderWidget(CategoryText, DefaultMargin, ETextJustify::Left, NameSeparatorVisibility) ]
422   Если (NameColumnSpan == 1)
424     Операция — Panel->AddSlot(GridColumns_CurrentValue, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateGridSlotHeaderWidget(LOCTEXT("CurrentValueColumn", "Current"), DefaultMargin) ]
431     Операция — Panel->AddSlot(GridColumns_ExpectedValue, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateGridSlotHeaderWidget(LOCTEXT("ExpectedValueColumn", "Expected"), DefaultMargin) ]
438     Операция — Panel->AddSlot(GridColumns_Failures, Row) .ColumnSpan(2) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateGridSlotHeaderWidget(LOCTEXT("FailedValueColumn", "Failures"), DefaultMargin) ]
446     Операция — Panel->AddSlot(GridColumns_Notify, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateGridSlotHeaderWidget(LOCTEXT("NotifyColumn", "Notify"), DefaultMargin, ETextJustify::Center) ]
453     Операция — Panel->AddSlot(GridColumns_Fill, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateGridSlotHeaderWidget(FText(), DefaultMargin, ETextJustify::Left, EVisibility::Hidden) ]
461   Операция — Row++
463   Перебор — for (const FKPIValue& KPIValue : KPIValues)
465     Объявляет — const FKPIValue::EState KPIValueState = KPIValue.GetState();
467     Объявляет — const FSlateColor KPIColor = KPIValueState == FKPIValue::Bad ? EStyleColor::Warning : EStyleColor::Foreground;
468     Объявляет — const float KPIIconSize = 8.0f;
469     Объявляет — const FText& KPIDisplayName = KPIValue.DisplayName;
470     Объявляет — const FName& KPIPath = KPIValue.Path;
472     Операция — Panel->AddSlot(GridColumns_Name, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateGridSlotWidget(KPIDisplayName, DefaultMargin) ]
479     Операция — Panel->AddSlot(GridColumns_CurrentValue, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateGridSlotWidget(TAttribute<FText>::CreateLambda([KPIId = KPIValue.Id]() { FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance"); FKPIValue KPIValue; if (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue)) { if (KPIValue.State == FKPIValue::NotSet) { return LOCTEXT("PendingValue", "..."); } else { return FText::FromString(*FKPIValue::GetValueAsString(KPIValue.CurrentValue, KPIValue.DisplayType, KPIValue.CustomDisplayValueGetter)); } } else { return FText(); } }), DefaultMargin) ]
506     Если (KPIValue.ThresholdValue)
508       Объявляет — FText ExpectedText = FText::FromString(*(FKPIValue::GetComparisonAsString(KPIValue.Compare) + FKPIValue::GetValueAsString(KPIValue.ThresholdValue.GetValue(), KPIValue.DisplayType, KPIValue.CustomDisplayValueGetter)));
510       Операция — Panel->AddSlot(GridColumns_ExpectedValue, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateGridSlotWidget(ExpectedText, DefaultMargin) ]
517       Операция — Panel->AddSlot(GridColumns_Failures, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateGridSlotWidget(TAttribute<FText>::CreateLambda([KPIId = KPIValue.Id]() { FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance"); FKPIValue KPIValue; if (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue)) { return FText::FromString(*FString::Printf(TEXT("%d"), KPIValue.FailureCount)); } else { return FText(); } }), DefaultMargin) ]
538       Операция — Panel->AddSlot(GridColumns_WarningIcon, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Background) .Padding(DefaultMargin) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([KPIId = KPIValue.Id]() { FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance"); FKPIValue KPIValue; if (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue)) { if (KPIValue.State == FKPIValue::Bad) { switch (KPIValue.Severity) { case FKPIValue::ESeverity::Critical: return FAppStyle::Get().GetBrush("EditorPerformance.Report.Critical"); case FKPIValue::ESeverity::Major: return FAppStyle::Get().GetBrush("EditorPerformance.Report.Major"); case FKPIValue::ESeverity::Minor: default: return FAppStyle::Get().GetBrush("EditorPerformance.Report.Minor"); } } else { return FAppStyle::GetNoBrush(); } } else { return FAppStyle::GetNoBrush(); } }) ] ]
583     Иначе
585       Операция — Panel->AddSlot(GridColumns_ExpectedValue, Row) .ColumnSpan(3) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateGridSlotWidget(FText(), DefaultMargin) ]
594     Если (bEnableNotifications && KPIValue.ThresholdValue)
596       Операция — Panel->AddSlot(GridColumns_Notify, Row) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Background) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([KPIPath]() -> ECheckBoxState { UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { return EditorPerformanceSettings->NotifyList.Find(KPIPath) != INDEX_NONE ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } else { return ECheckBoxState::Unchecked; } }) .OnCheckStateChanged_Lambda([this, KPIPath](ECheckBoxState NewState) { UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { if (NewState == ECheckBoxState::Checked) { if (EditorPerformanceSettings->NotifyList.Find(KPIPath) == INDEX_NONE) { // Add this KPI to the notification list EditorPerformanceSettings->NotifyList.Emplace(KPIPath); } } else { // Remove this KPI to the notification ignore list EditorPerformanceSettings->NotifyList.Remove(KPIPath); } EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } }) ] ] ]
648     Иначе
650       Операция — Panel->AddSlot(GridColumns_Notify, Row) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Background) ]
659     Операция — Panel->AddSlot(GridColumns_Fill, Row) .HAlign(HAlign_Fill) [ CreateGridSlotWidget(FText(), DefaultMargin) ]
665     Операция — Row++
669 Возвращает Panel
```

<a id="sym-240935"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0402

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 338 · function

```
SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0402(EEditorPerformanceFilterOptions OptionValue)
```

Лямбда AST · строки 338–349

```
337 Захват лямбды — [this]
339 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
341 Если (EditorPerformanceSettings)
343   Записывает в EditorPerformanceSettings->bShowWarningsOnly значение (OptionValue == EEditorPerformanceFilterOptions::WarningsOnly)
344   Вызывает EditorPerformanceSettings->PostEditChange()
345   Вызывает EditorPerformanceSettings->SaveConfig()
348 Вызывает UpdateGridPanels(0.0f, 0.0f)
```

<a id="sym-240936"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0502

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 484 · function

```
SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0502()
```

Лямбда AST · строки 484–503

```
483 Захват лямбды — [KPIId = KPIValue.Id]
485 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
487 Объявляет — FKPIValue KPIValue;
488 Если (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue))
490   Если (KPIValue.State == FKPIValue::NotSet)
492     Возвращает LOCTEXT("PendingValue", "...")
494   Иначе
496     Возвращает FText::FromString(*FKPIValue::GetValueAsString(KPIValue.CurrentValue, KPIValue.DisplayType, KPIValue.CustomDisplayValueGetter))
499 Иначе
501   Возвращает FText()
```

<a id="sym-240937"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0602

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 522 · function

```
SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0602()
```

Лямбда AST · строки 522–535

```
521 Захват лямбды — [KPIId = KPIValue.Id]
523 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
525 Объявляет — FKPIValue KPIValue;
526 Если (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue))
528   Возвращает FText::FromString(*FString::Printf(TEXT("%d"), KPIValue.FailureCount))
530 Иначе
532   Возвращает FText()
```

<a id="sym-240938"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0702

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 551 · function

```
SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0702()
```

Лямбда AST · строки 551–579

```
550 Захват лямбды — [KPIId = KPIValue.Id]
552 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
554 Объявляет — FKPIValue KPIValue;
555 Если (EditorPerfModule.GetKPIRegistry().GetKPIValue(KPIId, KPIValue))
557   Если (KPIValue.State == FKPIValue::Bad)
559     Выбор ветви — switch (KPIValue.Severity)
561       Ветка FKPIValue::ESeverity::Critical
562         Возвращает FAppStyle::Get().GetBrush("EditorPerformance.Report.Critical")
563       Ветка FKPIValue::ESeverity::Major
564         Возвращает FAppStyle::Get().GetBrush("EditorPerformance.Report.Major")
565       Ветка FKPIValue::ESeverity::Minor
566       Ветка default
567         Возвращает FAppStyle::Get().GetBrush("EditorPerformance.Report.Minor")
570   Иначе
572     Возвращает FAppStyle::GetNoBrush()
575 Иначе
577   Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-240939"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0802

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 609 · function

```
ECheckBoxState SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0802()
```

Лямбда AST · строки 609–619

```
608 Захват лямбды — [KPIPath]
610 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
611 Если (EditorPerformanceSettings)
613   Возвращает EditorPerformanceSettings->NotifyList.Find(KPIPath) != INDEX_NONE ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
615 Иначе
617   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-240940"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0902

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 621 · function

```
SEditorPerformanceReportDialog::GetKPIGridPanel::__anon6b44cced0902(ECheckBoxState NewState)
```

Лямбда AST · строки 621–643

```
620 Захват лямбды — [this, KPIPath]
622 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
624 Если (EditorPerformanceSettings)
626   Если (NewState == ECheckBoxState::Checked)
628     Если (EditorPerformanceSettings->NotifyList.Find(KPIPath) == INDEX_NONE)
631       Вызывает EditorPerformanceSettings->NotifyList.Emplace(KPIPath)
634   Иначе
637     Вызывает EditorPerformanceSettings->NotifyList.Remove(KPIPath)
640   Вызывает EditorPerformanceSettings->PostEditChange()
641   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240941"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 672 · function

```
UToolMenu * SEditorPerformanceReportDialog::RegisterSettingsMenu()
```

AST · строки 672–828

```
674 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
675 Если (!ToolMenus)
677   Возвращает nullptr
680 Объявляет — UToolMenu* SettingsMenu = ToolMenus->RegisterMenu(SettingsMenuName);
682 Объявляет — FToolMenuSection& SettingsMenuSection = SettingsMenu->AddSection("Settings", LOCTEXT("Settings", "Settings"));
684 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("Notifications", LOCTEXT("EnableNotificationsText", "Notifications"), LOCTEXT("EnableNotificationsToolTip", "Enable All Notifications"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bEnableNotifications = !EditorPerformanceSettings->bEnableNotifications; EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); UpdateGridPanels(0.0f, 0.0f); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>(); return EditorPerformanceSettings && EditorPerformanceSettings->bEnableNotifications; }) ), EUserInterfaceActionType::Check))
711 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("Snapshots", LOCTEXT("EnableSnapshotsText", "Snapshots"), LOCTEXT("EnableSnapshotsToolTip", "Enable Automatic Capture of Unreal Insights Snapshots"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bEnableSnapshots = !EditorPerformanceSettings->bEnableSnapshots; EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>(); return EditorPerformanceSettings && EditorPerformanceSettings->bEnableSnapshots; }) ), EUserInterfaceActionType::Check))
737 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("Telemetry", LOCTEXT("EnableTelemetryText", "Telemetry"), LOCTEXT("EnableTelemetryToolTip", "Record Warning Telemetry Events To Analytics System"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bEnableTelemetry = !EditorPerformanceSettings->bEnableTelemetry; EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>(); return EditorPerformanceSettings && EditorPerformanceSettings->bEnableTelemetry; }) ), EUserInterfaceActionType::Check))
762 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("Throttling", LOCTEXT("EnableBackgroundThrottlingText", "Throttling"), LOCTEXT("EnableBackgroundThrottlingToolTip", "Enable CPU throttling when the Editor is in the background."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bThrottleCPUWhenNotForeground = !EditorPerformanceSettings->bThrottleCPUWhenNotForeground; EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>(); return EditorPerformanceSettings && EditorPerformanceSettings->bThrottleCPUWhenNotForeground; }) ), EUserInterfaceActionType::Check))
787 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("Diagnostics", LOCTEXT("EnableShowFrameRateAndMemoryText", "Diagnostics"), LOCTEXT("EnableShowFrameRateAndMemoryToolTip", "Show the Frame Rate, Memory and Stalls."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>(); if (EditorPerformanceSettings) { EditorPerformanceSettings->bShowFrameRateAndMemory = !EditorPerformanceSettings->bShowFrameRateAndMemory; EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>(); return EditorPerformanceSettings && EditorPerformanceSettings->bShowFrameRateAndMemory; }) ), EUserInterfaceActionType::Check))
812 Вызывает SettingsMenuSection.AddSeparator(NAME_None)
814 Вызывает SettingsMenuSection.AddEntry( FToolMenuEntry::InitMenuEntry("AllSettings", LOCTEXT("OpenSettingsText", "More Editor Performance Settings..."), LOCTEXT("OpenSettingsToolTip", "Open the Editor Performance Settings Tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "EditorPerformanceSettings"); }), FCanExecuteAction() )))
827 Возвращает SettingsMenu
```

<a id="sym-240942"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0a02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 690 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0a02()
```

Лямбда AST · строки 690–701

```
690 Захват лямбды — [this]
691 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
693 Если (EditorPerformanceSettings)
695   Записывает в EditorPerformanceSettings->bEnableNotifications значение !EditorPerformanceSettings->bEnableNotifications
696   Вызывает EditorPerformanceSettings->PostEditChange()
697   Вызывает EditorPerformanceSettings->SaveConfig()
699   Вызывает UpdateGridPanels(0.0f, 0.0f)
```

<a id="sym-240943"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0b02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 704 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0b02()
```

Лямбда AST · строки 704–707

```
703 Захват лямбды — [this]
705 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
706 Возвращает EditorPerformanceSettings && EditorPerformanceSettings->bEnableNotifications
```

<a id="sym-240944"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0c02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 717 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0c02()
```

Лямбда AST · строки 717–727

```
717 Захват лямбды — [this]
718 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
720 Если (EditorPerformanceSettings)
722   Записывает в EditorPerformanceSettings->bEnableSnapshots значение !EditorPerformanceSettings->bEnableSnapshots
723   Вызывает EditorPerformanceSettings->PostEditChange()
724   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240945"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0d02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 730 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0d02()
```

Лямбда AST · строки 730–733

```
729 Захват лямбды — [this]
731 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
732 Возвращает EditorPerformanceSettings && EditorPerformanceSettings->bEnableSnapshots
```

<a id="sym-240946"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0e02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 743 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0e02()
```

Лямбда AST · строки 743–752

```
743 Захват лямбды — [this]
744 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
746 Если (EditorPerformanceSettings)
748   Записывает в EditorPerformanceSettings->bEnableTelemetry значение !EditorPerformanceSettings->bEnableTelemetry
749   Вызывает EditorPerformanceSettings->PostEditChange()
750   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240947"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0f02

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 755 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced0f02()
```

Лямбда AST · строки 755–758

```
754 Захват лямбды — [this]
756 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
757 Возвращает EditorPerformanceSettings && EditorPerformanceSettings->bEnableTelemetry
```

<a id="sym-240948"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1002

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 768 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1002()
```

Лямбда AST · строки 768–777

```
768 Захват лямбды — [this]
769 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
771 Если (EditorPerformanceSettings)
773   Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение !EditorPerformanceSettings->bThrottleCPUWhenNotForeground
774   Вызывает EditorPerformanceSettings->PostEditChange()
775   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240949"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1102

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 780 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1102()
```

Лямбда AST · строки 780–783

```
779 Захват лямбды — [this]
781 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
782 Возвращает EditorPerformanceSettings && EditorPerformanceSettings->bThrottleCPUWhenNotForeground
```

<a id="sym-240950"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1202

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 793 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1202()
```

Лямбда AST · строки 793–802

```
793 Захват лямбды — [this]
794 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
796 Если (EditorPerformanceSettings)
798   Записывает в EditorPerformanceSettings->bShowFrameRateAndMemory значение !EditorPerformanceSettings->bShowFrameRateAndMemory
799   Вызывает EditorPerformanceSettings->PostEditChange()
800   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240951"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1302

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 805 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1302()
```

Лямбда AST · строки 805–808

```
804 Захват лямбды — [this]
806 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
807 Возвращает EditorPerformanceSettings && EditorPerformanceSettings->bShowFrameRateAndMemory
```

<a id="sym-240952"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1402

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 821 · function

```
SEditorPerformanceReportDialog::RegisterSettingsMenu::__anon6b44cced1402()
```

Лямбда AST · строки 821–823

```
820 Захват лямбды — []
822 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "EditorPerformanceSettings")
```

<a id="sym-240953"></a>

## SEditorPerformanceReportDialog::CreateSettingsMenuWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.cpp, строка 830 · function

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::CreateSettingsMenuWidget()
```

AST · строки 830–853

```
832 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
833 Если (!ToolMenus)
835   Возвращает SNullWidget::NullWidget
838 Объявляет — UToolMenu* SettingsMenu = ToolMenus->FindMenu(SettingsMenuName);
840 Если (!SettingsMenu)
842   Записывает в SettingsMenu значение RegisterSettingsMenu()
845 Если (SettingsMenu)
847   Возвращает ToolMenus->GenerateWidget(SettingsMenu)
849 Иначе
851   Возвращает SNullWidget::NullWidget
```

<a id="sym-240954"></a>

## SEditorPerformanceReportDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 36 · function

```
SEditorPerformanceReportDialog::SLATE_BEGIN_ARGS(SEditorPerformanceReportDialog)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-240955"></a>

## SEditorPerformanceReportDialog::~SEditorPerformanceReportDialog

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 39 · prototype

```
SLATE_END_ARGS () SEditorPerformanceReportDialog::~SEditorPerformanceReportDialog()
```

Реализация для этой записи пока не установлена.

<a id="sym-240956"></a>

## SEditorPerformanceReportDialog::Construct

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 41 · prototype

```
void SEditorPerformanceReportDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0241.md#sym-240926)

<a id="sym-240957"></a>

## SEditorPerformanceReportDialog::UpdateGridPanels

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 45 · prototype

```
EActiveTimerReturnType SEditorPerformanceReportDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0241.md#sym-240928)

<a id="sym-240958"></a>

## SEditorPerformanceReportDialog::GetKPIGridPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 47 · prototype

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::GetKPIGridPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240934)

<a id="sym-240959"></a>

## SEditorPerformanceReportDialog::GetHintGridPanel

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 48 · prototype

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::GetHintGridPanel()
```

[Разбор связанной реализации](symbols-0241.md#sym-240929)

<a id="sym-240960"></a>

## SEditorPerformanceReportDialog::RegisterSettingsMenu

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 50 · prototype

```
UToolMenu * SEditorPerformanceReportDialog::RegisterSettingsMenu()
```

[Разбор связанной реализации](symbols-0241.md#sym-240941)

<a id="sym-240961"></a>

## SEditorPerformanceReportDialog::CreateSettingsMenuWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceDialogs.h, строка 51 · prototype

```
TSharedRef<SWidget> SEditorPerformanceReportDialog::CreateSettingsMenuWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240953)

<a id="sym-240962"></a>

## SEditorPerformanceStatusBarWidget::ViewPerformanceReport_Clicked

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 69 · function

```
FReply SEditorPerformanceStatusBarWidget::ViewPerformanceReport_Clicked()
```

AST · строки 69–74

```
71 Вызывает FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance").ShowPerformanceReportTab()
73 Возвращает FReply::Handled()
```

<a id="sym-240963"></a>

## SEditorPerformanceStatusBarWidget::Construct

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 76 · function

```
void SEditorPerformanceStatusBarWidget::Construct(const FArguments & InArgs)
```

AST · строки 76–116

```
78 Объявляет — TSharedRef<SLayeredImage> StatusIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Raw(this, &SEditorPerformanceStatusBarWidget::GetStatusIcon) .ToolTipText_Raw(this, &SEditorPerformanceStatusBarWidget::GetStatusToolTipText);
82 Вызывает StatusIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateRaw(this, &SEditorPerformanceStatusBarWidget::GetStatusBadgeIcon))
84 Операция — this->ChildSlot [ SAssignNew(StatusBarButton, SButton) .ButtonStyle(FAppStyle::Get(), "EditorDiagnostics.StatusBarButton") .Content() [ SNew(SBox) .HAlign(HAlign_Fill) .Padding(6.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 3.f, 0.f) [ MoveTemp(StatusIcon) ] +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Diagnostics", "Diagnostics")) ] ] ] .OnClicked(FOnClicked::CreateStatic(&SEditorPerformanceStatusBarWidget::ViewPerformanceReport_Clicked)) ]
114 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
115 Вызывает EditorPerfModule.GetOnPerformanceStateChanged().AddSP(this, &SEditorPerformanceStatusBarWidget::UpdateState)
```

<a id="sym-240964"></a>

## SEditorPerformanceStatusBarWidget::UpdateState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 118 · function

```
void SEditorPerformanceStatusBarWidget::UpdateState()
```

AST · строки 118–353

```
120 Записывает в EditorPerformanceState значение EEditorPerformanceState::Good
121 Записывает в EditorPerformanceStateMessage значение LOCTEXT("ToolTipMessageGood", "Editor Diagnostics: Nothing to report.")
123 Объявляет — FEditorPerformanceModule& EditorPerfModule = FModuleManager::LoadModuleChecked<FEditorPerformanceModule>("EditorPerformance");
125 Объявляет — const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>();
127 Записывает в WarningCount значение 0
129 Объявляет — FText NotificationTitle;
132 Цикл — for (FKPIValues::TConstIterator It(EditorPerfModule.GetKPIRegistry().GetKPIValues()); It; ++It)
134   Объявляет — const FKPIValue& KPIValue = It->Value;
136   Если (KPIValue.GetState() == FKPIValue::Bad)
139     Если (KPIValue.Severity == FKPIValue::ESeverity::Major)
141       Записывает в EditorPerformanceState значение EEditorPerformanceState::Warnings
143     Иначе
143       Если (KPIValue.Severity == FKPIValue::ESeverity::Critical)
145         Записывает в EditorPerformanceState значение EEditorPerformanceState::Critical
148     Если (EditorPerformanceSettings && EditorPerformanceSettings->NotifyList.Find(KPIValue.Path) != INDEX_NONE)
151       Записывает в EditorPerformanceState значение FMath::Max(EEditorPerformanceState::Warnings, EditorPerformanceState)
153       Объявляет — const double* LastShownTime = NotificationLastShownTimes.Find(KPIValue.Path);
154       Объявляет — const bool bWithinCooldown = LastShownTime && (FPlatformTime::Seconds() - *LastShownTime < (double)GKPINotificationCooldownSeconds);
156       Если (AcknowledgedNotifications.Find(KPIValue.Path) == INDEX_NONE && CurrentNotificationName.IsNone() && !bWithinCooldown)
158         Записывает в NotificationTitle значение KPIValue.DisplayName
160         Объявляет — FKPIHint Hint;
161         Если (EditorPerfModule.GetKPIRegistry().GetKPIHint(KPIValue.Id, Hint))
163           Записывает в CurrentNotificationMessage значение Hint.Message
165         Иначе
167           Записывает в CurrentNotificationMessage значение FText::FromString(*FString::Printf(TEXT("%s - %s was %s but should be %s %s"), *KPIValue.Category.ToString(), *KPIValue.Name.ToString(), *FKPIValue::GetValueAsString(KPIValue.CurrentValue, KPIValue.DisplayType, KPIValue.CustomDisplayValueGetter), *FKPIValue::GetComparisonAsPrettyString(KPIValue.Compare), *FKPIValue::GetValueAsString(KPIValue.ThresholdValue.GetValue(), KPIValue.DisplayType, KPIValue.CustomDisplayValueGetter)))
175         Записывает в CurrentNotificationName значение KPIValue.Path
179     Операция — WarningCount++
181   Иначе
185     Вызывает AcknowledgedNotifications.Remove(KPIValue.Path)
187     Если (CurrentNotificationName == KPIValue.Path)
189       Записывает в CurrentNotificationName значение FName()
194 Если (WarningCount > 0)
196   Записывает в EditorPerformanceStateMessage значение LOCTEXT("ToolTipWarning", "Editor Diagnostics: Warning. View report for details.")
200 Если (EditorPerformanceState < EEditorPerformanceState::Critical)
202   Объявляет — using namespace UE::Editor::DataStorage;
203   Объявляет — using namespace UE::Editor::DataStorage::Queries;
205   Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
206   Объявляет — const UTedsEditorPerformanceFactory* Factory = DataStorage ? DataStorage->FindFactory<UTedsEditorPerformanceFactory>() : nullptr;
207   Если (Factory)
209     Объявляет — FText DiagnosticMessage;
210     Объявляет — bool bOverrideMessage = false;
212     Вызывает DataStorage->RunQuery(Factory->GetDiagnosticCriticalQueryHandle(), CreateDirectQueryCallbackBinding( [this, &bOverrideMessage, &DiagnosticMessage](IDirectQueryContext& Context, const FEditorPerformanceCriticalColumn& ErrorColumn) { if (DiagnosticMessage.IsEmpty()) { EditorPerformanceState = EEditorPerformanceState::Critical; DiagnosticMessage = FText::Format(LOCTEXT("EditorErrorColumnMessage", "{0}: {1}"), FText::FromString(FName::NameToDisplayString(ErrorColumn.Instigator.ToString(), false)), ErrorColumn.Message); bOverrideMessage = true; } else if (bOverrideMessage) { bOverrideMessage = false; // Keep the generic message as there are multiple issues } }))
229     Если (EditorPerformanceState < EEditorPerformanceState::Warnings)
231       Вызывает DataStorage->RunQuery(Factory->GetDiagnosticWarningQueryHandle(), CreateDirectQueryCallbackBinding( [this, &bOverrideMessage, &DiagnosticMessage](IDirectQueryContext& Context, const FEditorPerformanceWarningColumn& WarningColumn) { if (DiagnosticMessage.IsEmpty()) { EditorPerformanceState = EEditorPerformanceState::Warnings; DiagnosticMessage = FText::Format(LOCTEXT("EditorWarningColumnMessage", "{0}: {1}"), FText::FromString(FName::NameToDisplayString(WarningColumn.Instigator.ToString(), false)), WarningColumn.Message); bOverrideMessage = true; } else if (bOverrideMessage) { bOverrideMessage = false; // Keep the generic message as there are multiple issues } }))
249     Если (bOverrideMessage)
251       Записывает в EditorPerformanceStateMessage значение DiagnosticMessage
257 Объявляет — const bool bIsWidgetHostedInAWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)).IsValid();
259 Если (CurrentNotificationName.IsNone() == false && EditorPerformanceSettings && EditorPerformanceSettings->bEnableNotifications && bIsWidgetHostedInAWindow)
261   Если (NotificationItem.IsValid() == false || NotificationItem->GetCompletionState() == SNotificationItem::CS_None)
263     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("NotificationTitle", "{0} Warning"), NotificationTitle));
265     Записывает в Info.SubText значение CurrentNotificationMessage
266     Записывает в Info.bUseSuccessFailIcons значение true
267     Записывает в Info.bFireAndForget значение false
268     Записывает в Info.bUseThrobber значение true
269     Записывает в Info.FadeOutDuration значение 1.0f
270     Записывает в Info.ExpireDuration значение 0.0f
273     Объявляет — TPromise<TWeakPtr<SNotificationItem>> AcknowledgeNotificationPromise;
275     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("AcknowledgeNotificationButton", "Dismiss"), FText(), FSimpleDelegate::CreateLambda([NotificationFuture = AcknowledgeNotificationPromise.GetFuture().Share(),this]() { // User has acknowledged this warning TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get(); if (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin()) { Notification->SetCompletionState(SNotificationItem::CS_None); Notification->ExpireAndFadeout(); } AcknowledgedNotifications.Add(CurrentNotificationName); CurrentNotificationName = FName(); }), SNotificationItem::ECompletionState::CS_Fail))
291     Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::CreateLambda([CurrentNotificationName=this->CurrentNotificationName]() { if (CurrentNotificationName.IsNone() == false) { if (const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>()) { return EditorPerformanceSettings->NotifyList.Contains(CurrentNotificationName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; })
303     Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateLambda([CurrentNotificationName=this->CurrentNotificationName](ECheckBoxState NewState) { if (CurrentNotificationName.IsNone()) { return; } if (UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>()) { switch (NewState) { case ECheckBoxState::Checked: EditorPerformanceSettings->NotifyList.Remove(CurrentNotificationName); break; case ECheckBoxState::Unchecked: EditorPerformanceSettings->NotifyList.AddUnique(CurrentNotificationName); break; default: break; } EditorPerformanceSettings->PostEditChange(); EditorPerformanceSettings->SaveConfig(); } })
328     Записывает в Info.CheckBoxText значение LOCTEXT("DontShowThisAgainCheckBoxMessage", "Don't show this again")
332     Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
334     Если (NotificationItem.IsValid())
336       Вызывает AcknowledgeNotificationPromise.SetValue(NotificationItem)
337       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
338       Вызывает NotificationLastShownTimes.Add(CurrentNotificationName, FPlatformTime::Seconds())
343 Иначе
343   Если (NotificationItem.IsValid())
345     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_None)
346     Вызывает NotificationItem->ExpireAndFadeout()
349 Если (StatusBarButton)
351   Вызывает StatusBarButton->SetButtonStyle(GetButtonStyle())
```

<a id="sym-240965"></a>

## SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30102

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 214 · function

```
SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30102(IDirectQueryContext& Context, const FEditorPerformanceCriticalColumn& ErrorColumn)
```

Лямбда AST · строки 214–226

```
213 Захват лямбды — [this, &bOverrideMessage, &DiagnosticMessage]
215 Если (DiagnosticMessage.IsEmpty())
217   Записывает в EditorPerformanceState значение EEditorPerformanceState::Critical
218   Записывает в DiagnosticMessage значение FText::Format(LOCTEXT("EditorErrorColumnMessage", "{0}: {1}"), FText::FromString(FName::NameToDisplayString(ErrorColumn.Instigator.ToString(), false)), ErrorColumn.Message)
220   Записывает в bOverrideMessage значение true
222 Иначе
222   Если (bOverrideMessage)
224     Записывает в bOverrideMessage значение false
```

<a id="sym-240966"></a>

## SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30202

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 233 · function

```
SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30202(IDirectQueryContext& Context, const FEditorPerformanceWarningColumn& WarningColumn)
```

Лямбда AST · строки 233–245

```
232 Захват лямбды — [this, &bOverrideMessage, &DiagnosticMessage]
234 Если (DiagnosticMessage.IsEmpty())
236   Записывает в EditorPerformanceState значение EEditorPerformanceState::Warnings
237   Записывает в DiagnosticMessage значение FText::Format(LOCTEXT("EditorWarningColumnMessage", "{0}: {1}"), FText::FromString(FName::NameToDisplayString(WarningColumn.Instigator.ToString(), false)), WarningColumn.Message)
239   Записывает в bOverrideMessage значение true
241 Иначе
241   Если (bOverrideMessage)
243     Записывает в bOverrideMessage значение false
```

<a id="sym-240967"></a>

## SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30302

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 276 · function

```
SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30302()
```

Лямбда AST · строки 276–288

```
275 Захват лямбды — [NotificationFuture = AcknowledgeNotificationPromise.GetFuture().Share(),this]
278 Объявляет — TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get();
279 Если (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin())
281   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
282   Вызывает Notification->ExpireAndFadeout()
285 Вызывает AcknowledgedNotifications.Add(CurrentNotificationName)
286 Записывает в CurrentNotificationName значение FName()
```

<a id="sym-240968"></a>

## SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30402

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 292 · function

```
SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30402()
```

Лямбда AST · строки 292–302

```
291 Захват лямбды — [CurrentNotificationName=this->CurrentNotificationName]
293 Если (CurrentNotificationName.IsNone() == false)
295   Если (const UEditorPerformanceSettings* EditorPerformanceSettings = GetDefault<UEditorPerformanceSettings>())
297     Возвращает EditorPerformanceSettings->NotifyList.Contains(CurrentNotificationName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
301 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-240969"></a>

## SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30502

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 304 · function

```
SEditorPerformanceStatusBarWidget::UpdateState::__anonbb0404c30502(ECheckBoxState NewState)
```

Лямбда AST · строки 304–327

```
303 Захват лямбды — [CurrentNotificationName=this->CurrentNotificationName]
305 Если (CurrentNotificationName.IsNone())
307   Завершает вызов без значения
310 Если (UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>())
312   Выбор ветви — switch (NewState)
314     Ветка ECheckBoxState::Checked
315       Вызывает EditorPerformanceSettings->NotifyList.Remove(CurrentNotificationName)
316       Выходит из ближайшего цикла или switch — break;
317     Ветка ECheckBoxState::Unchecked
318       Вызывает EditorPerformanceSettings->NotifyList.AddUnique(CurrentNotificationName)
319       Выходит из ближайшего цикла или switch — break;
320     Ветка default
321       Выходит из ближайшего цикла или switch — break;
324   Вызывает EditorPerformanceSettings->PostEditChange()
325   Вызывает EditorPerformanceSettings->SaveConfig()
```

<a id="sym-240970"></a>

## SEditorPerformanceStatusBarWidget::GetStatusIcon

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 355 · function

```
const FSlateBrush * SEditorPerformanceStatusBarWidget::GetStatusIcon() const
```

AST · строки 355–374

```
357 Выбор ветви — switch (EditorPerformanceState)
359   Ветка default
360   Ветка EEditorPerformanceState::Good
362     Возвращает FAppStyle::Get().GetBrush("EditorDiagnostics.StatusBar.Icon")
365   Ветка EEditorPerformanceState::Warnings
367     Возвращает FAppStyle::Get().GetBrush("EditorDiagnostics.StatusBar.BadgeBG")
369   Ветка EEditorPerformanceState::Critical
371     Возвращает FAppStyle::Get().GetBrush("Icons.Alert.Solid")
```

<a id="sym-240971"></a>

## SEditorPerformanceStatusBarWidget::GetStatusBadgeIcon

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 376 · function

```
const FSlateBrush * SEditorPerformanceStatusBarWidget::GetStatusBadgeIcon() const
```

AST · строки 376–392

```
378 Выбор ветви — switch (EditorPerformanceState)
380   Ветка default
381   Ветка EEditorPerformanceState::Good
382   Ветка EEditorPerformanceState::Critical
384     Возвращает FAppStyle::Get().GetBrush("NoBrush")
387   Ветка EEditorPerformanceState::Warnings
389     Возвращает FAppStyle::Get().GetBrush("EditorDiagnostics.StatusBar.WarningBadge")
```

<a id="sym-240972"></a>

## SEditorPerformanceStatusBarWidget::GetStatusToolTipText

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 394 · function

```
FText SEditorPerformanceStatusBarWidget::GetStatusToolTipText() const
```

AST · строки 394–397

```
396 Возвращает EditorPerformanceStateMessage
```

<a id="sym-240973"></a>

## SEditorPerformanceStatusBarWidget::GetButtonStyle

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.cpp, строка 399 · function

```
const FButtonStyle * SEditorPerformanceStatusBarWidget::GetButtonStyle() const
```

AST · строки 399–415

```
401 Выбор ветви — switch (EditorPerformanceState)
403   Ветка default
404   Ветка EEditorPerformanceState::Good
405   Ветка EEditorPerformanceState::Warnings
407     Возвращает &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorDiagnostics.StatusBarButton")
410   Ветка EEditorPerformanceState::Critical
412     Возвращает &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorDiagnostics.StatusBarButtonAlert")
```

<a id="sym-240974"></a>

## SEditorPerformanceStatusBarWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 31 · function

```
SEditorPerformanceStatusBarWidget::SLATE_BEGIN_ARGS(SEditorPerformanceStatusBarWidget)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-240975"></a>

## SEditorPerformanceStatusBarWidget::SLATE_END_ARGS

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 32 · prototype

```
SEditorPerformanceStatusBarWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-240976"></a>

## SEditorPerformanceStatusBarWidget::ViewPerformanceReport_Clicked

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 37 · prototype

```
FReply SEditorPerformanceStatusBarWidget::ViewPerformanceReport_Clicked()
```

[Разбор связанной реализации](symbols-0241.md#sym-240962)

<a id="sym-240977"></a>

## SEditorPerformanceStatusBarWidget::GetStatusIcon

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 39 · prototype

```
const FSlateBrush * SEditorPerformanceStatusBarWidget::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240970)

<a id="sym-240978"></a>

## SEditorPerformanceStatusBarWidget::GetStatusBadgeIcon

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 40 · prototype

```
const FSlateBrush * SEditorPerformanceStatusBarWidget::GetStatusBadgeIcon() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240971)

<a id="sym-240979"></a>

## SEditorPerformanceStatusBarWidget::GetStatusToolTipText

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 41 · prototype

```
FText SEditorPerformanceStatusBarWidget::GetStatusToolTipText() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240972)

<a id="sym-240980"></a>

## SEditorPerformanceStatusBarWidget::GetButtonStyle

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 42 · prototype

```
const FButtonStyle * SEditorPerformanceStatusBarWidget::GetButtonStyle() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240973)

<a id="sym-240981"></a>

## SEditorPerformanceStatusBarWidget::UpdateState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/SEditorPerformanceStatusBar.h, строка 44 · prototype

```
void SEditorPerformanceStatusBarWidget::UpdateState()
```

[Разбор связанной реализации](symbols-0241.md#sym-240964)

<a id="sym-240982"></a>

## UTedsEditorPerformanceFactory::RegisterQueries

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/TedsEditorPerformanceFactory.cpp, строка 8 · function

```
void UTedsEditorPerformanceFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 8–24

```
10 Объявляет — using namespace UE::Editor::DataStorage;
11 Объявляет — using namespace UE::Editor::DataStorage::Queries;
13 Записывает в DiagnosticWarningQueryHandle значение DataStorage.RegisterQuery( Select() .ReadOnly<FEditorPerformanceWarningColumn>() .Where() .Compile())
19 Записывает в DiagnosticCriticalQueryHandle значение DataStorage.RegisterQuery( Select() .ReadOnly<FEditorPerformanceCriticalColumn>() .Where() .Compile())
```

<a id="sym-240983"></a>

## UTedsEditorPerformanceFactory::RegisterQueries

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/TedsEditorPerformanceFactory.h, строка 16 · prototype

```
void UTedsEditorPerformanceFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0241.md#sym-240982)

<a id="sym-240984"></a>

## UTedsEditorPerformanceFactory::GetDiagnosticWarningQueryHandle

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/TedsEditorPerformanceFactory.h, строка 18 · function

```
UE::Editor::DataStorage::QueryHandle UTedsEditorPerformanceFactory::GetDiagnosticWarningQueryHandle() const
```

AST · строки 18–18

```
18 Возвращает DiagnosticWarningQueryHandle
```

<a id="sym-240985"></a>

## UTedsEditorPerformanceFactory::GetDiagnosticCriticalQueryHandle

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Private/TedsEditorPerformanceFactory.h, строка 19 · function

```
UE::Editor::DataStorage::QueryHandle UTedsEditorPerformanceFactory::GetDiagnosticCriticalQueryHandle() const
```

AST · строки 19–19

```
19 Возвращает DiagnosticCriticalQueryHandle
```

<a id="sym-240986"></a>

## FEditorPerformanceModule::StartupModule

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 41 · prototype

```
UE_API void FEditorPerformanceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240846)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-240987"></a>

## FEditorPerformanceModule::ShutdownModule

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 46 · prototype

```
UE_API void FEditorPerformanceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0241.md#sym-240847)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-240988"></a>

## FEditorPerformanceModule::CreateStatusBarWidget

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> FEditorPerformanceModule::CreateStatusBarWidget()
```

[Разбор связанной реализации](symbols-0241.md#sym-240850)

<a id="sym-240989"></a>

## FEditorPerformanceModule::ShowPerformanceReportTab

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 49 · prototype

```
UE_API void FEditorPerformanceModule::ShowPerformanceReportTab()
```

[Разбор связанной реализации](symbols-0241.md#sym-240852)

<a id="sym-240990"></a>

## FEditorPerformanceModule::GetKPIRegistry

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 51 · prototype

```
UE_API const FKPIRegistry & FEditorPerformanceModule::GetKPIRegistry() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240879)

<a id="sym-240991"></a>

## FEditorPerformanceModule::GetKPIProfileName

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 52 · prototype

```
UE_API const FString & FEditorPerformanceModule::GetKPIProfileName() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240880)

<a id="sym-240992"></a>

## FEditorPerformanceModule::RecordInsightsSnapshot

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 54 · prototype

```
UE_API bool FEditorPerformanceModule::RecordInsightsSnapshot(const FKPIValue & Value)
```

[Разбор связанной реализации](symbols-0241.md#sym-240876)

<a id="sym-240993"></a>

## FEditorPerformanceModule::RecordTelemetryEvent

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 55 · prototype

```
UE_API bool FEditorPerformanceModule::RecordTelemetryEvent(const FKPIValue & Value)
```

[Разбор связанной реализации](symbols-0241.md#sym-240877)

<a id="sym-240994"></a>

## FEditorPerformanceModule::IsHotLocalCacheCase

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 56 · prototype

```
UE_API bool FEditorPerformanceModule::IsHotLocalCacheCase() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240875)

<a id="sym-240995"></a>

## FEditorPerformanceModule::GetEditorState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 57 · prototype

```
UE_API FEditorPerformanceModule::EEditorState FEditorPerformanceModule::GetEditorState() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240881)

<a id="sym-240996"></a>

## FEditorPerformanceModule::DECLARE_EVENT

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 59 · prototype

```
FEditorPerformanceModule::DECLARE_EVENT(FEditorPerformanceModule,FPerformanceStateChangedEvent)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (FEditorPerformanceModule,FPerformanceStateChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-240997"></a>

## FEditorPerformanceModule::GetOnPerformanceStateChanged

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 60 · function

```
FPerformanceStateChangedEvent & FEditorPerformanceModule::GetOnPerformanceStateChanged()
```

Границы Ctags · строки 60–60

```
60 Возвращает OnPerformanceStateChanged
```

<a id="sym-240998"></a>

## FEditorPerformanceModule::CreatePerformanceReportTab

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 63 · prototype

```
TSharedRef<SDockTab> FEditorPerformanceModule::CreatePerformanceReportTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0241.md#sym-240851)

<a id="sym-240999"></a>

## FEditorPerformanceModule::InitializeEditor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 66 · prototype

```
void FEditorPerformanceModule::InitializeEditor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240848)

<a id="sym-241000"></a>

## FEditorPerformanceModule::TerminateEditor

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 67 · prototype

```
void FEditorPerformanceModule::TerminateEditor()
```

[Разбор связанной реализации](symbols-0241.md#sym-240849)

