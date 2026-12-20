# Записи 323001–324000

[По модулям](README.md) · [Предыдущий том](symbols-0323.md) · [Следующий том](symbols-0325.md)

<a id="sym-323001"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::PopulateToolBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 59 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::PopulateToolBar(UToolMenu * const InMenu)
```

AST · строки 59–106

```
61 Если (!InMenu)
63   Завершает вызов без значения
66 Объявляет — UNavigationToolViewMenuContext* const ToolBarContext = InMenu->FindContext<UNavigationToolViewMenuContext>();
67 Если (!ToolBarContext)
69   Завершает вызов без значения
72 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = ToolBarContext->GetToolView();
73 Если (!ToolView.IsValid())
75   Завершает вызов без значения
78 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = ToolView->GetFilterBar();
79 Если (!FilterBar.IsValid())
81   Завершает вызов без значения
84 Объявляет — FToolMenuSection& MainSection = InMenu->FindOrAddSection(TEXT("Main") , LOCTEXT("MainSection", "Main"));
87 Вызывает MainSection.AddEntry(FToolMenuEntry::InitWidget(TEXT("AddFilter"), FilterBar->MakeAddFilterButton(), LOCTEXT("AddFilter", "Add Filter")))
91 Объявляет — FToolMenuEntry SearchBoxEntry = FToolMenuEntry::InitWidget(TEXT("SearchBox"), FilterBar->GetOrCreateSearchBoxWidget(), FText());
93 Записывает в SearchBoxEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
94 Записывает в SearchBoxEntry.WidgetData.StyleParams.HorizontalAlignment значение HAlign_Fill
95 Записывает в SearchBoxEntry.WidgetData.StyleParams.FillSize значение 1.f
96 Записывает в SearchBoxEntry.WidgetData.StyleParams.SizeRule значение FSizeParam::ESizeRule::SizeRule_Stretch
97 Вызывает MainSection.AddEntry(SearchBoxEntry)
99 Объявляет — const FToolMenuEntry SettingsEntry = FToolMenuEntry::InitComboButton(TEXT("Settings"), FUIAction(), FNewToolMenuDelegate::CreateSP(this, &FNavigationToolToolbarMenu::CreateSettingsMenu), LOCTEXT("SettingsLabel", "Settings"), LOCTEXT("SettingsToolTip", "Settings"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Settings")));
105 Вызывает MainSection.AddEntry(SettingsEntry)
```

<a id="sym-323002"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateSettingsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 108 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateSettingsMenu(UToolMenu * const InMenu)
```

AST · строки 108–143

```
110 Если (!InMenu)
112   Завершает вызов без значения
115 Объявляет — const FNavigationToolCommands& ToolCommands = FNavigationToolCommands::Get();
117 Объявляет — FToolMenuSection& ViewOptionsSection = InMenu->FindOrAddSection(TEXT("ViewOptions") , LOCTEXT("ViewOptionsHeading", "View Options"));
120 Вызывает ViewOptionsSection.AddMenuEntry(ToolCommands.ExpandAll)
121 Вызывает ViewOptionsSection.AddMenuEntry(ToolCommands.CollapseAll)
124 Вызывает ViewOptionsSection.AddMenuEntry(ToolCommands.ToggleAutoExpandToSelection)
125 Вызывает ViewOptionsSection.AddMenuEntry(ToolCommands.ToggleShortNames)
127 Вызывает CreateItemViewOptionsMenu(InMenu)
129 Объявляет — FToolMenuSection& MiscSection = InMenu->FindOrAddSection(TEXT("Misc") , LOCTEXT("MiscHeading", "Misc"));
132 Вызывает MiscSection.AddSubMenu(TEXT("ColumnViews") , LOCTEXT("ColumnViewsSubMenu", "Column Views") , LOCTEXT("ColumnViewsSubMenuTooltip", "Column View Options") , FNewToolMenuDelegate::CreateSP(this, &FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu))
137 Вызывает MiscSection.AddSubMenu(TEXT("FilterBarOptions") , LOCTEXT("FilterBarOptionsSubMenu", "Filter Bar Options") , LOCTEXT("FilterBarOptionsSubMenuTooltip", "Filter Bar Options") , FNewToolMenuDelegate::CreateSP(this, &FNavigationToolToolbarMenu::CreateFilterBarOptionsMenu))
142 Вызывает MiscSection.AddMenuEntry(ToolCommands.OpenToolSettings)
```

<a id="sym-323003"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 145 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu(UToolMenu * const InMenu)
```

AST · строки 145–281

```
147 Если (!InMenu)
149   Завершает вызов без значения
152 Объявляет — UNavigationToolViewMenuContext* const ToolBarContext = InMenu->FindContext<UNavigationToolViewMenuContext>();
153 Если (!ToolBarContext)
155   Завершает вызов без значения
158 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = ToolBarContext->GetToolView();
159 Если (!ToolView.IsValid())
161   Завершает вызов без значения
164 Объявляет — const TSharedPtr<FNavigationTool> Tool = ToolBarContext->GetTool();
165 Если (!Tool.IsValid())
167   Завершает вызов без значения
170 Объявляет — const TSharedRef<FNavigationToolView> ToolViewRef = ToolView.ToSharedRef();
173 Объявляет — FToolMenuSection& ItemTypeSection = InMenu->FindOrAddSection(TEXT("ItemTypeVisibility") , LOCTEXT("ItemTypeVisibilityHeading", "Item Type Visibility"));
176 Объявляет — const TArray<FName> ItemProxyTypeNames = Tool->GetRegisteredItemProxyTypeNames();
178 Перебор — for (const FName RegisteredTypeName : ItemProxyTypeNames)
180   Объявляет — INavigationToolItemProxyFactory* const ItemProxyFactory = Tool->GetItemProxyFactory(RegisteredTypeName);
181   Вызывает check(ItemProxyFactory)
183   Объявляет — const TSharedPtr<FNavigationToolItemProxy> TemplateProxyItem = ItemProxyFactory->CreateItemProxy(*Tool, nullptr);
186   Если (!TemplateProxyItem.IsValid())
188     Переходит к следующей итерации — continue;
191   Объявляет — const FName ItemProxyTypeName = TemplateProxyItem->GetTypeTable().GetTypeName();
195   Вызывает ensureMsgf(ItemProxyTypeName == RegisteredTypeName, TEXT("Item Proxy Type (%s) does not match Factory registered type (%s)! Check override of the Type Name Getters for both"), *ItemProxyTypeName.ToString(), *RegisteredTypeName.ToString())
200   Вызывает ItemTypeSection.AddMenuEntry(NAME_None, TemplateProxyItem->GetDisplayName(), TemplateProxyItem->GetIconTooltipText(), TemplateProxyItem->GetIcon(), FUIAction( FExecuteAction::CreateSP(ToolViewRef, &FNavigationToolView::ToggleHideItemTypes, ItemProxyTypeName), FCanExecuteAction(), FGetActionCheckState::CreateSP(ToolViewRef, &FNavigationToolView::GetToggleHideItemTypesState, ItemProxyTypeName) ), EUserInterfaceActionType::ToggleButton)
213 Объявляет — auto AddViewModeEntries = [this, &ToolViewRef](FToolMenuSection& InSection, TMemFunPtrType<false, FNavigationToolView, void(ENavigationToolItemViewMode)>::Type InExecuteFunction, TMemFunPtrType<true, FNavigationToolView, ECheckBoxState(ENavigationToolItemViewMode)>::Type InGetActionCheckState) { const UEnum* const ViewModeEnum = StaticEnum<ENavigationToolItemViewMode>(); check(ViewModeEnum); for (const ENavigationToolItemViewMode ViewModeFlags : MakeFlagsRange(ENavigationToolItemViewMode::All)) { const int32 EnumIndex = ViewModeEnum->GetIndexByValue(static_cast<int64>(ViewModeFlags)); InSection.AddMenuEntry(NAME_None, ViewModeEnum->GetDisplayNameTextByIndex(EnumIndex), ViewModeEnum->GetToolTipTextByIndex(EnumIndex), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ToolViewRef, InExecuteFunction, ViewModeFlags), FCanExecuteAction(), FGetActionCheckState::CreateSP(ToolViewRef, InGetActionCheckState, ViewModeFlags) ), EUserInterfaceActionType::ToggleButton); } };
237 Объявляет — FToolMenuSection& ItemDefaultViewModeSection = InMenu->FindOrAddSection(TEXT("ItemDefaultViewMode") , LOCTEXT("ItemDefaultViewMode", "Default Item View Mode"));
240 Вызывает AddViewModeEntries(ItemDefaultViewModeSection , &FNavigationToolView::ToggleItemDefaultViewModeSupport , &FNavigationToolView::GetItemDefaultViewModeCheckState)
244 Если (ItemProxyTypeNames.Num() > 0)
246   Объявляет — FToolMenuSection& ItemProxyViewModeSection = InMenu->FindOrAddSection(TEXT("ItemProxyViewMode") , LOCTEXT("ItemProxyViewMode", "Proxy Item View Mode"));
249   Вызывает AddViewModeEntries(ItemProxyViewModeSection , &FNavigationToolView::ToggleItemProxyViewModeSupport , &FNavigationToolView::GetItemProxyViewModeCheckState)
255 Объявляет — FToolMenuSection& GlobalFiltersSection = InMenu->FindOrAddSection(TEXT("GlobalFilters") , LOCTEXT("GlobalFiltersHeading", "Global Filters"));
258 Объявляет — const TSharedRef<FNavigationTool> ToolRef = Tool.ToSharedRef();
260 Перебор — for (const TSharedPtr<FNavigationToolBuiltInFilter>& Filter : Tool->GlobalFilters)
262   Объявляет — const TSharedRef<FNavigationToolBuiltInFilter> FilterRef = Filter.ToSharedRef();
263   Объявляет — const FText DisplayName = FilterRef->GetDisplayName();
265   Объявляет — FToolMenuEntry& NewMenuEntry = GlobalFiltersSection.AddMenuEntry(*DisplayName.ToString(), DisplayName, FilterRef->GetToolTipText(), FilterRef->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FNavigationToolToolbarMenu::OnToggleGlobalFilter, FilterRef, ToolRef), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationToolToolbarMenu::IsGlobalFilterActive, FilterRef) ), EUserInterfaceActionType::ToggleButton);
276   Если (const TSharedPtr<FUICommandInfo> ToggleCommand = FilterRef->GetToggleCommand())
278     Записывает в NewMenuEntry.InputBindingLabel значение ToggleCommand->GetInputText()
```

<a id="sym-323004"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu::__anona5a350a10202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 216 · function

```
UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu::__anona5a350a10202(FToolMenuSection& InSection, TMemFunPtrType<false, FNavigationToolView, void(ENavigationToolItemViewMode)>::Type InExecuteFunction, TMemFunPtrType<true, FNavigationToolView, ECheckBoxState(ENavigationToolItemViewMode)>::Type InGetActionCheckState)
```

Лямбда AST · строки 216–235

```
213 Захват лямбды — [this, &ToolViewRef]
217 Объявляет — const UEnum* const ViewModeEnum = StaticEnum<ENavigationToolItemViewMode>();
218 Вызывает check(ViewModeEnum)
220 Перебор — for (const ENavigationToolItemViewMode ViewModeFlags : MakeFlagsRange(ENavigationToolItemViewMode::All))
222   Объявляет — const int32 EnumIndex = ViewModeEnum->GetIndexByValue(static_cast<int64>(ViewModeFlags));
224   Вызывает InSection.AddMenuEntry(NAME_None, ViewModeEnum->GetDisplayNameTextByIndex(EnumIndex), ViewModeEnum->GetToolTipTextByIndex(EnumIndex), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ToolViewRef, InExecuteFunction, ViewModeFlags), FCanExecuteAction(), FGetActionCheckState::CreateSP(ToolViewRef, InGetActionCheckState, ViewModeFlags) ), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-323005"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 283 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu(UToolMenu * const InMenu)
```

AST · строки 283–339

```
285 Если (!InMenu)
287   Завершает вызов без значения
290 Объявляет — UNavigationToolViewMenuContext* const ToolBarContext = InMenu->FindContext<UNavigationToolViewMenuContext>();
291 Если (!ToolBarContext)
293   Завершает вызов без значения
296 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = ToolBarContext->GetToolView();
297 Если (!ToolView.IsValid())
299   Завершает вызов без значения
302 Объявляет — const TSharedRef<FNavigationToolView> ToolViewRef = ToolView.ToSharedRef();
304 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
305 Если (!ToolSettings)
307   Завершает вызов без значения
310 Объявляет — const FNavigationToolCommands& ToolCommands = FNavigationToolCommands::Get();
311 Объявляет — const TSharedPtr<FUICommandList> ViewCommandList = ToolViewRef->GetViewCommandList();
313 Объявляет — FToolMenuSection& ColumnViewsSection = InMenu->FindOrAddSection(TEXT("ColumnViews"), LOCTEXT("ColumnViewsHeading", "Column Views"));
315 Вызывает ColumnViewsSection.AddMenuEntryWithCommandList(ToolCommands.ResetVisibleColumnSizes, ViewCommandList)
316 Вызывает ColumnViewsSection.AddMenuEntryWithCommandList(ToolCommands.SaveCurrentColumnView, ViewCommandList)
318 Объявляет — TSet<FNavigationToolColumnView>& CustomColumnViews = ToolSettings->GetCustomColumnViews();
319 Вызывает CustomColumnViews.Sort([](const FNavigationToolColumnView& InA, const FNavigationToolColumnView& InB) { return InA.ViewName.CompareTo(InB.ViewName) > 0; })
324 Если (!CustomColumnViews.IsEmpty())
326   Вызывает ColumnViewsSection.AddSeparator(NAME_None)
328   Перебор — for (const FNavigationToolColumnView& ColumnView : CustomColumnViews)
330     Объявляет — const TSharedRef<SWidget> MenuItemWidget = FNavigationToolFilterMenu::ConstructCustomMenuItemWidget(ColumnView.ViewName, FSimpleDelegate::CreateSP(ToolViewRef, &FNavigationToolView::ApplyCustomColumnView, ColumnView.ViewName), TAttribute<ECheckBoxState>::CreateSP(this, &FNavigationToolToolbarMenu::GetCustomColumnViewMenuItemCheckState, ColumnView.ViewName, ToolViewRef), FAppStyle::GetBrush(TEXT("Icons.Delete")), FSimpleDelegate::CreateSP(this, &FNavigationToolToolbarMenu::OnDeleteCustomColumnViewMenuItemClick, ColumnView.ViewName), true);
336     Вызывает ColumnViewsSection.AddEntry(FToolMenuEntry::InitWidget(NAME_None, MenuItemWidget, FText()))
```

<a id="sym-323006"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu::__anona5a350a10302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 320 · function

```
UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu::__anona5a350a10302(const FNavigationToolColumnView& InA, const FNavigationToolColumnView& InB)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает InA.ViewName.CompareTo(InB.ViewName) > 0
```

<a id="sym-323007"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateFilterBarOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 341 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateFilterBarOptionsMenu(UToolMenu * const InMenu)
```

AST · строки 341–360

```
343 Если (!InMenu)
345   Завершает вызов без значения
348 Объявляет — const FNavigationToolFilterCommands& FilterCommands = FNavigationToolFilterCommands::Get();
350 Объявляет — FToolMenuSection& FilterBarVisibilitySection = InMenu->FindOrAddSection(TEXT("FilterBarVisibility") , LOCTEXT("FilterBarVisibilityHeading", "Filter Bar"));
353 Вызывает FilterBarVisibilitySection.AddMenuEntry(FilterCommands.ToggleFilterBarVisibility)
355 Объявляет — FToolMenuSection& FilterBarLayoutSection = InMenu->FindOrAddSection(TEXT("FilterBarLayout") , LOCTEXT("FilterBarLayoutHeading", "Filter Bar Layout"));
358 Вызывает FilterBarLayoutSection.AddMenuEntry(FilterCommands.SetToVerticalLayout)
359 Вызывает FilterBarLayoutSection.AddMenuEntry(FilterCommands.SetToHorizontalLayout)
```

<a id="sym-323008"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::GetCustomColumnViewMenuItemCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 362 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolToolbarMenu::GetCustomColumnViewMenuItemCheckState(const FText InColumnViewName,const TSharedRef<FNavigationToolView> InToolView) const
```

AST · строки 362–387

```
364 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
365 Если (!ToolSettings)
367   Возвращает ECheckBoxState::Unchecked
370 Объявляет — FNavigationToolColumnView* const SavedColumnView = ToolSettings->FindCustomColumnView(InColumnViewName);
371 Если (!SavedColumnView)
373   Возвращает ECheckBoxState::Unchecked
376 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Column : InToolView->GetColumns())
378   Объявляет — const FName ColumnId = Column.Value->GetColumnId();
379   Объявляет — const bool bColumnVisible = SavedColumnView->VisibleColumns.Contains(ColumnId);
380   Если (InToolView->IsColumnVisible(Column.Value) != bColumnVisible)
382     Возвращает ECheckBoxState::Unchecked
386 Возвращает ECheckBoxState::Checked
```

<a id="sym-323009"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::OnDeleteCustomColumnViewMenuItemClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 389 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::OnDeleteCustomColumnViewMenuItemClick(const FText InColumnViewName)
```

AST · строки 389–405

```
391 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
392 Если (!ToolSettings)
394   Завершает вызов без значения
397 Объявляет — TSet<FNavigationToolColumnView>& CustomColumnViews = ToolSettings->GetCustomColumnViews();
399 Вызывает CustomColumnViews.Remove(InColumnViewName)
401 Вызывает ToolSettings->SaveConfig()
404 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-323010"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::IsGlobalFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 407 · function

```
bool UE::SequenceNavigator::FNavigationToolToolbarMenu::IsGlobalFilterActive(const TSharedRef<FNavigationToolBuiltInFilter> InFilter) const
```

Возвращает результат InFilter->IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает InFilter->IsActive()
```

<a id="sym-323011"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::OnToggleGlobalFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 412 · function

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::OnToggleGlobalFilter(const TSharedRef<FNavigationToolBuiltInFilter> InFilter,const TSharedRef<FNavigationTool> InTool)
```

AST · строки 412–424

```
414 Объявляет — const bool bNewActiveState = !InFilter->IsActive();
416 Вызывает InFilter->SetActive(bNewActiveState)
418 Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
420   Вызывает ToolSettings->SetBuiltInFilterEnabled(InFilter->GetFilterParams().GetFilterId(), bNewActiveState)
423 Вызывает InTool->Refresh()
```

<a id="sym-323012"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::GetMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 22 · prototype

```
FName UE::SequenceNavigator::FNavigationToolToolbarMenu::GetMenuName()
```

[Разбор связанной реализации](symbols-0323.md#sym-322998)

<a id="sym-323013"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar(const TSharedRef<FNavigationToolView> & InToolView)
```

[Разбор связанной реализации](symbols-0323.md#sym-322999)

<a id="sym-323014"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::PopulateToolBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::PopulateToolBar(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0324.md#sym-323001)

<a id="sym-323015"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateSettingsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 29 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateSettingsMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0324.md#sym-323002)

<a id="sym-323016"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 30 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateItemViewOptionsMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0324.md#sym-323003)

<a id="sym-323017"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 31 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateColumnViewOptionsMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0324.md#sym-323005)

<a id="sym-323018"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateFilterBarOptionsMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 32 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateFilterBarOptionsMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0324.md#sym-323007)

<a id="sym-323019"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::GetCustomColumnViewMenuItemCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 34 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolToolbarMenu::GetCustomColumnViewMenuItemCheckState(const FText InColumnViewName,const TSharedRef<FNavigationToolView> InToolView) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323008)

<a id="sym-323020"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::OnDeleteCustomColumnViewMenuItemClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 35 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::OnDeleteCustomColumnViewMenuItemClick(const FText InColumnViewName)
```

[Разбор связанной реализации](symbols-0324.md#sym-323009)

<a id="sym-323021"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::IsGlobalFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 37 · prototype

```
bool UE::SequenceNavigator::FNavigationToolToolbarMenu::IsGlobalFilterActive(const TSharedRef<FNavigationToolBuiltInFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323010)

<a id="sym-323022"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::OnToggleGlobalFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.h, строка 38 · prototype

```
void UE::SequenceNavigator::FNavigationToolToolbarMenu::OnToggleGlobalFilter(const TSharedRef<FNavigationToolBuiltInFilter> InFilter,const TSharedRef<FNavigationTool> InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323011)

<a id="sym-323023"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolViewMenuContext.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPopulateNavigationToolViewToolbarMenu,UToolMenu *)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateNavigationToolViewToolbarMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-323024"></a>

## UNavigationToolViewMenuContext::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolViewMenuContext.h, строка 22 · function

```
void UNavigationToolViewMenuContext::Init(const TWeakPtr<UE::SequenceNavigator::FNavigationToolView> & InToolView)
```

Выполняет присваивание WeakToolView из InToolView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в WeakToolView значение InToolView
```

<a id="sym-323025"></a>

## UNavigationToolViewMenuContext::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolViewMenuContext.h, строка 27 · function

```
TSharedPtr<UE::SequenceNavigator::FNavigationToolView> UNavigationToolViewMenuContext::GetToolView() const
```

Возвращает результат WeakToolView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает WeakToolView.Pin()
```

<a id="sym-323026"></a>

## UNavigationToolViewMenuContext::GetTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolViewMenuContext.h, строка 32 · function

```
TSharedPtr<UE::SequenceNavigator::FNavigationTool> UNavigationToolViewMenuContext::GetTool() const
```

AST · строки 32–39

```
34 Если (const TSharedPtr<UE::SequenceNavigator::FNavigationToolView> ToolView = GetToolView())
36   Возвращает StaticCastSharedPtr<UE::SequenceNavigator::FNavigationTool>(ToolView->GetOwnerTool())
38 Возвращает nullptr
```

<a id="sym-323027"></a>

## UE::SequenceNavigator::FNavigationTool::FNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 43 · function

```
UE::SequenceNavigator::FNavigationTool::FNavigationTool(const TWeakPtr<ISequencer> & InWeakSequencer)
```

AST · строки 43–49

```
44 Инициализирует — : WeakSequencer(InWeakSequencer) , ToolTab(MakeShared<FNavigationToolTab>(*this)) , RootItem(MakeShared<FNavigationToolTreeRoot>(*this)) , BaseCommandList(MakeShared<FUICommandList>())
48 Пустое тело функции.
```

<a id="sym-323028"></a>

## UE::SequenceNavigator::FNavigationTool::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 51 · function

```
void UE::SequenceNavigator::FNavigationTool::Init()
```

AST · строки 51–81

```
54 Объявляет — constexpr int32 DefaultViewId = 0;
55 Объявляет — const TSharedPtr<INavigationToolView> ToolView = RegisterToolView(DefaultViewId);
56 Вызывает check(ToolView.IsValid())
58 Вызывает ToolTab->OnVisibilityChanged().AddSP(this, &FNavigationTool::OnTabVisibilityChanged)
60 Вызывает FNavigationToolExtender::OnProvidersChanged().AddSP(this, &FNavigationTool::OnProvidersChanged)
62 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
64   Объявляет — const TSharedPtr<FUICommandList> SequencerCommandBindings = Sequencer->GetCommandBindings();
65   Объявляет — const FNavigationToolCommands& NavigationToolCommands = FNavigationToolCommands::Get();
67   Вызывает SequencerCommandBindings->MapAction( NavigationToolCommands.ToggleToolTabVisible, FExecuteAction::CreateSP(this, &FNavigationTool::ToggleToolTabVisible), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationTool::IsToolTabVisible))
74 Вызывает RefreshColumnView()
76 Вызывает RefreshGlobalFilters()
78 Вызывает ToolTab->Init()
80 Вызывает OnTreeViewChanged()
```

<a id="sym-323029"></a>

## UE::SequenceNavigator::FNavigationTool::Shutdown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 83 · function

```
void UE::SequenceNavigator::FNavigationTool::Shutdown()
```

AST · строки 83–97

```
85 Вызывает UnbindEvents()
87 Вызывает ToolTab->OnVisibilityChanged().RemoveAll(this)
88 Вызывает ToolTab->Shutdown()
90 Вызывает FNavigationToolExtender::OnProvidersChanged().RemoveAll(this)
92 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
94   Вызывает Sequencer->OnActivateSequence().RemoveAll(this)
95   Вызывает Sequencer->OnCloseEvent().RemoveAll(this)
```

<a id="sym-323030"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 99 · function

```
void UE::SequenceNavigator::FNavigationTool::ForEachProvider(const TFunction<bool (const TSharedRef<FNavigationToolProvider> & InToolProvider)> & InPredicate) const
```

AST · строки 99–124

```
101 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
102 Если (!Sequencer.IsValid())
104   Завершает вызов без значения
107 Объявляет — UMovieSceneSequence* const RootSequence = Sequencer->GetRootMovieSceneSequence();
108 Если (!RootSequence)
110   Завершает вызов без значения
113 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*this);
115 Вызывает FNavigationToolExtender::ForEachToolProvider(ToolId, [&InPredicate, RootSequence] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (InProvider->IsSequenceSupported(RootSequence)) { return InPredicate(InProvider); } return true; // Continue processing providers })
```

<a id="sym-323031"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachProvider::__anon763167220102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 117 · function

```
UE::SequenceNavigator::FNavigationTool::ForEachProvider::__anon763167220102(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 117–123

```
115 Захват лямбды — [&InPredicate, RootSequence]
118 Если (InProvider->IsSequenceSupported(RootSequence))
120   Возвращает InPredicate(InProvider)
122 Возвращает true
```

<a id="sym-323032"></a>

## UE::SequenceNavigator::FNavigationTool::GetSequencerSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 126 · function

```
USequencerSettings * UE::SequenceNavigator::FNavigationTool::GetSequencerSettings() const
```

AST · строки 126–133

```
128 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
130   Возвращает Sequencer->GetSequencerSettings()
132 Возвращает nullptr
```

<a id="sym-323033"></a>

## UE::SequenceNavigator::FNavigationTool::CanProcessSequenceSpawn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 135 · function

```
bool UE::SequenceNavigator::FNavigationTool::CanProcessSequenceSpawn(UMovieSceneSequence * const InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–138

```
137 Возвращает true
```

<a id="sym-323034"></a>

## UE::SequenceNavigator::FNavigationTool::GetBaseCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 140 · function

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationTool::GetBaseCommandList() const
```

AST · строки 140–143

```
142 Возвращает BaseCommandList
```

<a id="sym-323035"></a>

## UE::SequenceNavigator::FNavigationTool::GetRegisteredItemProxyTypeNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 145 · function

```
TArray<FName> UE::SequenceNavigator::FNavigationTool::GetRegisteredItemProxyTypeNames() const
```

AST · строки 145–164

```
147 Объявляет — TArray<FName> OutItemProxyTypeNames;
150 Объявляет — TSet<FName> NameSet;
151 Вызывает ItemProxyRegistry.GetRegisteredItemProxyTypeNames(NameSet)
154 Объявляет — TSet<FName> ModuleNameSet;
155 Вызывает FNavigationToolExtender::GetItemProxyRegistry().GetRegisteredItemProxyTypeNames(ModuleNameSet)
156 Вызывает NameSet.Append(ModuleNameSet)
158 Записывает в OutItemProxyTypeNames значение NameSet.Array()
161 Вызывает OutItemProxyTypeNames.Sort(FNameLexicalLess())
163 Возвращает OutItemProxyTypeNames
```

<a id="sym-323036"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 166 · function

```
void UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem(const FNavigationToolViewModelPtr & InItem,TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

AST · строки 166–194

```
169 Если (!InItem.IsValid() || InItem.ToSharedRef() == RootItem.ToSharedRef())
171   Завершает вызов без значения
174 Вызывает InItem->GetItemProxies(OutItemProxies)
176 Вызывает ForEachProvider([this, &InItem, &OutItemProxies] (const TSharedRef<FNavigationToolProvider>& InProvider) { InProvider->OnExtendItemProxiesForItem(*this, InItem, OutItemProxies); return true; })
184 Вызывает OutItemProxies.RemoveAll([](const TSharedPtr<FNavigationToolItemProxy>& InItemProxy) { return !InItemProxy.IsValid(); })
190 Вызывает OutItemProxies.Sort([](const TSharedPtr<FNavigationToolItemProxy>& InItemProxyA, const TSharedPtr<FNavigationToolItemProxy>& InItemProxyB) { return InItemProxyA->GetPriority() > InItemProxyB->GetPriority(); })
```

<a id="sym-323037"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 178 · function

```
UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220202(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 178–181

```
176 Захват лямбды — [this, &InItem, &OutItemProxies]
179 Вызывает InProvider->OnExtendItemProxiesForItem(*this, InItem, OutItemProxies)
180 Возвращает true
```

<a id="sym-323038"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 185 · function

```
UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220302(const TSharedPtr<FNavigationToolItemProxy>& InItemProxy)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — []
186 Возвращает !InItemProxy.IsValid()
```

<a id="sym-323039"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 191 · function

```
UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem::__anon763167220402(const TSharedPtr<FNavigationToolItemProxy>& InItemProxyA, const TSharedPtr<FNavigationToolItemProxy>& InItemProxyB)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает InItemProxyA->GetPriority() > InItemProxyB->GetPriority()
```

<a id="sym-323040"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 196 · function

```
INavigationToolItemProxyFactory * UE::SequenceNavigator::FNavigationTool::GetItemProxyFactory(const FName InItemProxyTypeName) const
```

AST · строки 196–206

```
199 Если (INavigationToolItemProxyFactory* const Factory = ItemProxyRegistry.GetItemProxyFactory(InItemProxyTypeName))
201   Возвращает Factory
205 Возвращает FNavigationToolExtender::GetItemProxyRegistry().GetItemProxyFactory(InItemProxyTypeName)
```

<a id="sym-323041"></a>

## UE::SequenceNavigator::FNavigationTool::IsToolLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 208 · function

```
bool UE::SequenceNavigator::FNavigationTool::IsToolLocked() const
```

AST · строки 208–224

```
210 Объявляет — bool bOutShouldLock = false;
212 Вызывает ForEachProvider([&bOutShouldLock] (const TSharedRef<FNavigationToolProvider>& InToolProvider) { if (InToolProvider->ShouldLockTool()) { bOutShouldLock = true; return false; // No need to continue processing tool providers } return true; })
223 Возвращает bOutShouldLock
```

<a id="sym-323042"></a>

## UE::SequenceNavigator::FNavigationTool::IsToolLocked::__anon763167220502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 214 · function

```
UE::SequenceNavigator::FNavigationTool::IsToolLocked::__anon763167220502(const TSharedRef<FNavigationToolProvider>& InToolProvider)
```

Лямбда AST · строки 214–221

```
212 Захват лямбды — [&bOutShouldLock]
215 Если (InToolProvider->ShouldLockTool())
217   Записывает в bOutShouldLock значение true
218   Возвращает false
220 Возвращает true
```

<a id="sym-323043"></a>

## UE::SequenceNavigator::FNavigationTool::HandleUndoRedoTransaction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 226 · function

```
void UE::SequenceNavigator::FNavigationTool::HandleUndoRedoTransaction(const FTransaction * const InTransaction,const bool bInIsUndo)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает RequestRefresh()
```

<a id="sym-323044"></a>

## UE::SequenceNavigator::FNavigationTool::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 231 · function

```
TSharedPtr<ISequencer> UE::SequenceNavigator::FNavigationTool::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает WeakSequencer.Pin()
```

<a id="sym-323045"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 236 · function

```
void UE::SequenceNavigator::FNavigationTool::RefreshColumnView()
```

AST · строки 236–264

```
238 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
241 Если (ToolSettings && ToolSettings->ShouldApplyDefaultColumnView())
243   Объявляет — TArray<FText> DefaultColumnViews;
245   Вызывает ForEachProvider([&DefaultColumnViews](const TSharedRef<FNavigationToolProvider>& InProvider) { const FText DefaultColumnView = InProvider->GetDefaultColumnView(); if (!DefaultColumnView.IsEmptyOrWhitespace()) { DefaultColumnViews.Add(DefaultColumnView); } return true; })
256   Если (!DefaultColumnViews.IsEmpty())
258     Вызывает ForEachToolView([&DefaultColumnViews](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->ApplyCustomColumnView(DefaultColumnViews[0]); })
```

<a id="sym-323046"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshColumnView::__anon763167220602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 246 · function

```
UE::SequenceNavigator::FNavigationTool::RefreshColumnView::__anon763167220602(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [&DefaultColumnViews]
247 Объявляет — const FText DefaultColumnView = InProvider->GetDefaultColumnView();
248 Если (!DefaultColumnView.IsEmptyOrWhitespace())
250   Вызывает DefaultColumnViews.Add(DefaultColumnView)
252 Возвращает true
```

<a id="sym-323047"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshColumnView::__anon763167220702

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 259 · function

```
UE::SequenceNavigator::FNavigationTool::RefreshColumnView::__anon763167220702(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&DefaultColumnViews]
260 Вызывает InToolView->ApplyCustomColumnView(DefaultColumnViews[0])
```

<a id="sym-323048"></a>

## UE::SequenceNavigator::FNavigationTool::DoesGlobalFilterExist

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 266 · function

```
bool UE::SequenceNavigator::FNavigationTool::DoesGlobalFilterExist(const FName InFilterId)
```

AST · строки 266–276

```
268 Перебор — for (const TSharedPtr<FNavigationToolBuiltInFilter>& GlobalFilter : GlobalFilters)
270   Если (GlobalFilter->GetName().Equals(InFilterId.ToString()))
272     Возвращает true
275 Возвращает false
```

<a id="sym-323049"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 278 · function

```
void UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters()
```

AST · строки 278–312

```
280 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
281 Если (!ToolSettings)
283   Завершает вызов без значения
286 Объявляет — TArray<FNavigationToolBuiltInFilterParams> NewGlobalFilterParams;
288 Вызывает ForEachProvider([&NewGlobalFilterParams](const TSharedRef<FNavigationToolProvider>& InProvider) { InProvider->OnExtendBuiltInFilters(NewGlobalFilterParams); return true; })
294 Вызывает GlobalFilters.Reset(NewGlobalFilterParams.Num())
296 Перебор — for (const FNavigationToolBuiltInFilterParams& NewFilterParams : NewGlobalFilterParams)
298   Если (!DoesGlobalFilterExist(NewFilterParams.GetFilterId()))
300     Объявляет — const TSharedPtr<FNavigationToolBuiltInFilter> NewFilter = MakeShared<FNavigationToolBuiltInFilter>(NewFilterParams);
302     Объявляет — const TSet<FName>& EnabledBuiltInFilters = ToolSettings->GetEnabledBuiltInFilters();
303     Если (!NewFilterParams.IsEnabledByDefault() && !EnabledBuiltInFilters.Contains(NewFilterParams.GetFilterId()))
306       Вызывает NewFilter->SetActive(false)
309     Вызывает GlobalFilters.Add(NewFilter)
```

<a id="sym-323050"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters::__anon763167220802

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 289 · function

```
UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters::__anon763167220802(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — [&NewGlobalFilterParams]
290 Вызывает InProvider->OnExtendBuiltInFilters(NewGlobalFilterParams)
291 Возвращает true
```

<a id="sym-323051"></a>

## UE::SequenceNavigator::FNavigationTool::RegisterToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 314 · function

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::RegisterToolView(const int32 InToolViewId)
```

AST · строки 314–332

```
316 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = FNavigationToolView::CreateInstance(InToolViewId , SharedThis(this) , GetBaseCommandList());
319 Вызывает ToolViews.Add(InToolViewId, ToolView)
321 Вызывает ForEachProvider([this, &ToolView](const TSharedRef<FNavigationToolProvider>& InProvider) { ToolView->LoadViewState(InProvider); ToolView->CreateColumns(InProvider); ToolView->CreateDefaultColumnViews(InProvider); return true; })
331 Возвращает ToolView
```

<a id="sym-323052"></a>

## UE::SequenceNavigator::FNavigationTool::RegisterToolView::__anon763167220902

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 322 · function

```
UE::SequenceNavigator::FNavigationTool::RegisterToolView::__anon763167220902(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 322–329

```
321 Захват лямбды — [this, &ToolView]
323 Вызывает ToolView->LoadViewState(InProvider)
325 Вызывает ToolView->CreateColumns(InProvider)
326 Вызывает ToolView->CreateDefaultColumnViews(InProvider)
328 Возвращает true
```

<a id="sym-323053"></a>

## UE::SequenceNavigator::FNavigationTool::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 334 · function

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::GetToolView(const int32 InToolViewId) const
```

AST · строки 334–341

```
336 Если (const TSharedPtr<FNavigationToolView>* const FoundToolView = ToolViews.Find(InToolViewId))
338   Возвращает *FoundToolView
340 Возвращает nullptr
```

<a id="sym-323054"></a>

## UE::SequenceNavigator::FNavigationTool::IsObjectAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 343 · function

```
bool UE::SequenceNavigator::FNavigationTool::IsObjectAllowedInTool(const UObject * const InObject) const
```

AST · строки 343–366

```
345 Если (const AActor* const Actor = Cast<AActor>(InObject))
348   Если (!Actor->IsEditable())
350     Возвращает false
353   Возвращает true
356 Если (const UActorComponent* const ActorComponent = Cast<UActorComponent>(InObject))
358   Объявляет — const bool bHideConstructionScriptComponents = GetDefault<UBlueprintEditorSettings>()->bHideConstructionScriptComponentsInDetailsView;
359   Возвращает !ActorComponent->IsVisualizationComponent() && (ActorComponent->CreationMethod != EComponentCreationMethod::UserConstructionScript || !bHideConstructionScriptComponents) && (ActorComponent->CreationMethod != EComponentCreationMethod::Native || FComponentEditorUtils::GetPropertyForEditableNativeComponent(ActorComponent))
365 Возвращает false
```

<a id="sym-323055"></a>

## UE::SequenceNavigator::FNavigationTool::RegisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 368 · function

```
void UE::SequenceNavigator::FNavigationTool::RegisterItem(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 368–388

```
370 Если (!InItem.IsValid())
372   Завершает вызов без значения
375 Объявляет — const FNavigationToolItemId ItemId = InItem->GetItemId();
376 Объявляет — const FNavigationToolViewModelPtr ExistingItem = FindItem(ItemId);
380 Если (!ExistingItem.IsValid() || ExistingItem != InItem)
382   Вызывает InItem->OnItemRegistered()
384   Вызывает AddItem(InItem)
386   Вызывает RequestRefresh()
```

<a id="sym-323056"></a>

## UE::SequenceNavigator::FNavigationTool::UnregisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 390 · function

```
void UE::SequenceNavigator::FNavigationTool::UnregisterItem(const FNavigationToolItemId & InItemId)
```

AST · строки 390–403

```
392 Объявляет — const FNavigationToolViewModelPtr FoundItem = FindItem(InItemId);
393 Если (!FoundItem.IsValid())
395   Завершает вызов без значения
398 Вызывает FoundItem->OnItemUnregistered()
400 Вызывает RemoveItem(InItemId)
402 Вызывает RequestRefresh()
```

<a id="sym-323057"></a>

## UE::SequenceNavigator::FNavigationTool::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 405 · function

```
void UE::SequenceNavigator::FNavigationTool::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в bRefreshRequested значение true
```

<a id="sym-323058"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 410 · function

```
void UE::SequenceNavigator::FNavigationTool::Refresh()
```

AST · строки 410–474

```
412 Объявляет — TGuardValue RefreshGuard(bRefreshing, true);
413 Записывает в bRefreshRequested значение false
418 Объявляет — TUniquePtr<FScopedTransaction> Transaction = nullptr;
420 Если (!GIsTransacting)
422   Объявляет — const bool bShouldTransact = PendingActions.ContainsByPredicate( [](const TSharedPtr<INavigationToolItemAction>& InAction) { return InAction.IsValid() && InAction->ShouldTransact(); });
428   Если (bShouldTransact)
430     Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("ItemAction", "Item Action"))
435 Перебор — for (const TSharedPtr<INavigationToolItemAction>& Action : PendingActions)
437   Если (Action.IsValid())
439     Вызывает Action->Execute(*this)
443 Вызывает PendingActions.Empty()
449 Вызывает ForEachProvider([this](const TSharedRef<FNavigationToolProvider>& InProvider) { InProvider->SaveSerializedTree(*this, /*bInResetTree*/false); return true; })
456 Вызывает ForEachItem([](const FNavigationToolViewModelPtr& InItem) { InItem->RefreshChildren(); })
461 Вызывает RootItem->RefreshChildren()
463 Вызывает ForEachToolView([](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->Refresh(); })
469 Вызывает ForEachProvider([this](const TSharedRef<FNavigationToolProvider>& InProvider) { InProvider->SaveSerializedTree(*this, /*bInResetTree*/false); return true; })
```

<a id="sym-323059"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220a02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 424 · function

```
UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220a02(const TSharedPtr<INavigationToolItemAction>& InAction)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — []
425 Возвращает InAction.IsValid() && InAction->ShouldTransact()
```

<a id="sym-323060"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220b02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 450 · function

```
UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220b02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 450–453

```
449 Захват лямбды — [this]
451 Вызывает InProvider->SaveSerializedTree(*this, /*bInResetTree*/false)
452 Возвращает true
```

<a id="sym-323061"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220c02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 457 · function

```
UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220c02(const FNavigationToolViewModelPtr& InItem)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Вызывает InItem->RefreshChildren()
```

<a id="sym-323062"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220d02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 464 · function

```
UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220d02(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — []
465 Вызывает InToolView->Refresh()
```

<a id="sym-323063"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220e02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 470 · function

```
UE::SequenceNavigator::FNavigationTool::Refresh::__anon763167220e02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 470–473

```
469 Захват лямбды — [this]
471 Вызывает InProvider->SaveSerializedTree(*this, /*bInResetTree*/false)
472 Возвращает true
```

<a id="sym-323064"></a>

## UE::SequenceNavigator::FNavigationTool::GetTreeRoot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 476 · function

```
FNavigationToolViewModelWeakPtr UE::SequenceNavigator::FNavigationTool::GetTreeRoot() const
```

AST · строки 476–479

```
478 Возвращает RootItem
```

<a id="sym-323065"></a>

## UE::SequenceNavigator::FNavigationTool::FindItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 481 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationTool::FindItem(const FNavigationToolItemId & InItemId) const
```

AST · строки 481–497

```
483 Если (bIteratingItemMap)
485   Если (const FNavigationToolViewModelPtr* const FoundItem = ItemsPendingAdd.Find(InItemId))
487     Возвращает *FoundItem
491 Если (const FNavigationToolViewModelPtr* const FoundItem = ItemMap.Find(InItemId))
493   Возвращает *FoundItem
496 Возвращает nullptr
```

<a id="sym-323066"></a>

## UE::SequenceNavigator::FNavigationTool::TryFindItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 499 · function

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::TryFindItems(const FViewModelPtr & InSequencerOutlinerViewModel) const
```

AST · строки 499–525

```
501 Если (const TViewModelPtr<ITrackExtension> TrackExtension = InSequencerOutlinerViewModel.ImplicitCast())
503   Возвращает FindItemsFromMovieSceneObject(TrackExtension->GetTrack())
506 Если (const TViewModelPtr<ITrackRowExtension> TrackRowExtension = InSequencerOutlinerViewModel.ImplicitCast())
508   Возвращает FindItemsFromMovieSceneObject(TrackRowExtension->GetParentTrack())
511 Если (const TViewModelPtr<FObjectBindingModel> ObjectBindingModel = InSequencerOutlinerViewModel.ImplicitCast())
513   Возвращает FindItemsFromObjectGuid(ObjectBindingModel->GetObjectGuid())
516 Если (const TViewModelPtr<FSectionModel> SectionModel = InSequencerOutlinerViewModel.ImplicitCast())
518   Если (UMovieSceneSubSection* const SubSection = Cast<UMovieSceneSubSection>(SectionModel->GetSection()))
520     Возвращает FindItemsFromMovieSceneObject(SubSection->GetSequence())
524 Возвращает {}
```

<a id="sym-323067"></a>

## UE::SequenceNavigator::FNavigationTool::SetIgnoreNotify

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 527 · function

```
void UE::SequenceNavigator::FNavigationTool::SetIgnoreNotify(const ENavigationToolIgnoreNotifyFlags InFlag,const bool bInIgnore)
```

AST · строки 527–537

```
529 Если (bInIgnore)
531   Вызывает EnumAddFlags(IgnoreNotifyFlags, InFlag)
533 Иначе
535   Вызывает EnumRemoveFlags(IgnoreNotifyFlags, InFlag)
```

<a id="sym-323068"></a>

## UE::SequenceNavigator::FNavigationTool::PostUndo

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 539 · function

```
void UE::SequenceNavigator::FNavigationTool::PostUndo(const bool bInSuccess)
```

AST · строки 539–547

```
541 Если (GEditor && bInSuccess)
543   Объявляет — const int32 QueueIndex = GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount();
544   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(QueueIndex);
545   Вызывает HandleUndoRedoTransaction(Transaction, true)
```

<a id="sym-323069"></a>

## UE::SequenceNavigator::FNavigationTool::PostRedo

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 549 · function

```
void UE::SequenceNavigator::FNavigationTool::PostRedo(const bool bInSuccess)
```

AST · строки 549–557

```
551 Если (GEditor && bInSuccess)
553   Объявляет — const int32 QueueIndex = GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount();
554   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(QueueIndex);
555   Вызывает HandleUndoRedoTransaction(Transaction, false)
```

<a id="sym-323070"></a>

## UE::SequenceNavigator::FNavigationTool::GetStatId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 559 · function

```
TStatId UE::SequenceNavigator::FNavigationTool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNavigationTool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNavigationTool, STATGROUP_Tickables)
```

<a id="sym-323071"></a>

## UE::SequenceNavigator::FNavigationTool::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 564 · function

```
void UE::SequenceNavigator::FNavigationTool::Tick(const float InDeltaTime)
```

AST · строки 564–599

```
566 Если (NeedsRefresh())
568   Вызывает Refresh()
571 Если (bToolDirty)
573   Записывает в bToolDirty значение false
577 Если (ItemsLastSelected.IsValid())
579   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItemsToSelect;
581   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : *ItemsLastSelected)
583     Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
585       Вызывает WeakItemsToSelect.Add(Item)
590   Вызывает SelectItems(WeakItemsToSelect, ENavigationToolItemSelectionFlags::ScrollIntoView)
592   Вызывает ItemsLastSelected.Reset()
595 Вызывает ForEachToolView([InDeltaTime](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->Tick(InDeltaTime); })
```

<a id="sym-323072"></a>

## UE::SequenceNavigator::FNavigationTool::Tick::__anon763167220f02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 596 · function

```
UE::SequenceNavigator::FNavigationTool::Tick::__anon763167220f02(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [InDeltaTime]
597 Вызывает InToolView->Tick(InDeltaTime)
```

<a id="sym-323073"></a>

## UE::SequenceNavigator::FNavigationTool::DeleteItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 601 · function

```
void UE::SequenceNavigator::FNavigationTool::DeleteItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems)
```

AST · строки 601–637

```
605 Объявляет — TArray<FNavigationToolViewModelPtr> ItemsToRemove;
607 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : InWeakItems)
609   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
610   Если (Item.IsValid() || Item->CanDelete())
612     Вызывает ItemsToRemove.Add(Item)
616 Если (ItemsToRemove.IsEmpty())
618   Завершает вызов без значения
621 Объявляет — const FScopedTransaction DeleteTransaction(LOCTEXT("ItemDeleteAction", "Delete Item(s)"), !GIsTransacting);
623 Объявляет — bool bRequestRefresh = false;
625 Перебор — for (const FNavigationToolViewModelPtr& Item : ItemsToRemove)
627   Если (Item.IsValid() && Item->Delete())
629     Записывает в bRequestRefresh значение true
633 Если (bRequestRefresh)
635   Вызывает RequestRefresh()
```

<a id="sym-323074"></a>

## UE::SequenceNavigator::FNavigationTool::UnregisterToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 639 · function

```
void UE::SequenceNavigator::FNavigationTool::UnregisterToolView(const int32 InToolViewId)
```

Передаёт управление ToolViews.Remove с аргументами InToolViewId. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает ToolViews.Remove(InToolViewId)
```

<a id="sym-323075"></a>

## UE::SequenceNavigator::FNavigationTool::UpdateRecentToolViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 644 · function

```
void UE::SequenceNavigator::FNavigationTool::UpdateRecentToolViews(const int32 InToolViewId)
```

AST · строки 644–648

```
646 Вызывает RecentToolViews.Remove(InToolViewId)
647 Вызывает RecentToolViews.Add(InToolViewId)
```

<a id="sym-323076"></a>

## UE::SequenceNavigator::FNavigationTool::GetMostRecentToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 650 · function

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::GetMostRecentToolView() const
```

AST · строки 650–660

```
652 Цикл — for (int32 Index = RecentToolViews.Num() - 1; Index >= 0; --Index)
654   Если (const TSharedPtr<INavigationToolView> ToolView = GetToolView(RecentToolViews[Index]))
656     Возвращает StaticCastSharedPtr<FNavigationToolView>(ToolView)
659 Возвращает nullptr
```

<a id="sym-323077"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 662 · function

```
void UE::SequenceNavigator::FNavigationTool::ForEachToolView(const TFunction<void (const TSharedRef<FNavigationToolView> & InToolView)> & InPredicate) const
```

AST · строки 662–677

```
664 Объявляет — FNavigationTool* const MutableThis = const_cast<FNavigationTool*>(this);
665 Цикл — for (TMap<int32, TSharedPtr<FNavigationToolView>>::TIterator Iter(MutableThis->ToolViews); Iter; ++Iter)
667   Объявляет — const TSharedPtr<FNavigationToolView>& ToolView = Iter.Value();
668   Если (ToolView.IsValid())
670     Вызывает InPredicate(ToolView.ToSharedRef())
672   Иначе
674     Вызывает Iter.RemoveCurrent()
```

<a id="sym-323078"></a>

## UE::SequenceNavigator::FNavigationTool::EnqueueItemActions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 679 · function

```
void UE::SequenceNavigator::FNavigationTool::EnqueueItemActions(TArray<TSharedPtr<INavigationToolItemAction>> && InItemActions)
```

AST · строки 679–682

```
681 Вызывает PendingActions.Append(MoveTemp(InItemActions))
```

<a id="sym-323079"></a>

## UE::SequenceNavigator::FNavigationTool::GetPendingItemActionCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 684 · function

```
int32 UE::SequenceNavigator::FNavigationTool::GetPendingItemActionCount() const
```

Возвращает результат PendingActions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает PendingActions.Num()
```

<a id="sym-323080"></a>

## UE::SequenceNavigator::FNavigationTool::NeedsRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 689 · function

```
bool UE::SequenceNavigator::FNavigationTool::NeedsRefresh() const
```

AST · строки 689–702

```
691 Если (bRefreshing)
693   Возвращает false
696 Если (bRefreshRequested || PendingActions.Num() > 0)
698   Возвращает true
701 Возвращает false
```

<a id="sym-323081"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 704 · function

```
TOptional<FColor> UE::SequenceNavigator::FNavigationTool::FindItemColor(const FNavigationToolViewModelPtr & InItem,bool bRecurseParent) const
```

AST · строки 704–735

```
706 Если (!InItem.IsValid())
708   Возвращает TOptional<FColor>()
711 Объявляет — const TSharedPtr<INavigationToolProvider> Provider = InItem->GetProvider();
712 Если (!Provider.IsValid())
714   Возвращает TOptional<FColor>()
717 Объявляет — FNavigationToolSaveState* const SaveState = Provider->GetSaveState(*this);
718 Если (!SaveState)
720   Возвращает TOptional<FColor>()
723 Если (const FColor* const FoundColor = SaveState->ItemColorMap.Find(InItem->GetItemId().GetStringId()))
725   Возвращает *FoundColor
729 Если (bRecurseParent)
731   Возвращает FindItemColor(InItem->GetParent(), bRecurseParent)
734 Возвращает TOptional<FColor>()
```

<a id="sym-323082"></a>

## UE::SequenceNavigator::FNavigationTool::SetItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 737 · function

```
void UE::SequenceNavigator::FNavigationTool::SetItemColor(const FNavigationToolViewModelPtr & InItem,const FColor & InColor)
```

AST · строки 737–801

```
739 Если (!InItem.IsValid())
741   Завершает вызов без значения
744 Объявляет — const TSharedPtr<INavigationToolProvider> Provider = InItem->GetProvider();
745 Если (!Provider.IsValid())
747   Завершает вызов без значения
750 Объявляет — FNavigationToolSaveState* const SaveState = Provider->GetSaveState(*this);
751 Если (!SaveState)
753   Завершает вызов без значения
756 Объявляет — bool bShouldChangeItemColor = true;
758 Объявляет — const TOptional<FColor> InheritedColor = FindItemColor(InItem, true);
759 Объявляет — const bool bHasInheritedColor = InheritedColor.IsSet();
761 Если (bHasInheritedColor)
764   Записывает в bShouldChangeItemColor значение InheritedColor != InColor
767 Если (bShouldChangeItemColor)
769   Объявляет — const TOptional<FColor> ParentInheritedColor = FindItemColor(InItem->GetParent(), true);
772   Если (ParentInheritedColor.IsSet() && ParentInheritedColor == InColor)
775     Вызывает SaveState->ItemColorMap.Remove(InItem->GetItemId().GetStringId())
777   Иначе
779     Вызывает SaveState->ItemColorMap.Add(InItem->GetItemId().GetStringId(), InColor)
783   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakRemainingChildren = InItem->GetChildren();
784   Цикл с условием — while (WeakRemainingChildren.Num() > 0)
786     Если (const FNavigationToolViewModelPtr Child = WeakRemainingChildren.Pop().Pin())
788       Объявляет — const TOptional<FColor> ChildColor = FindItemColor(Child, false);
789       Если (ChildColor.IsSet() && ChildColor == InColor)
791         Вызывает RemoveItemColor(Child)
795         Вызывает WeakRemainingChildren.Append(Child->GetChildren())
799   Вызывает SetToolModified()
```

<a id="sym-323083"></a>

## UE::SequenceNavigator::FNavigationTool::RemoveItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 803 · function

```
void UE::SequenceNavigator::FNavigationTool::RemoveItemColor(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 803–827

```
805 Если (!InItem.IsValid())
807   Завершает вызов без значения
810 Объявляет — const TSharedPtr<INavigationToolProvider> Provider = InItem->GetProvider();
811 Если (!Provider.IsValid())
813   Завершает вызов без значения
816 Объявляет — FNavigationToolSaveState* const SaveState = Provider->GetSaveState(*this);
817 Если (!SaveState)
819   Завершает вызов без значения
822 Объявляет — const bool bRemoved = SaveState->ItemColorMap.Remove(InItem->GetItemId().GetStringId()) > 0;
823 Если (bRemoved)
825   Вызывает SetToolModified()
```

<a id="sym-323084"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyItemIdChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 829 · function

```
void UE::SequenceNavigator::FNavigationTool::NotifyItemIdChanged(const FNavigationToolItemId & OldId,const FNavigationToolViewModelPtr & InItem)
```

AST · строки 829–844

```
831 Объявляет — const FNavigationToolItemId NewId = InItem->GetItemId();
832 Если (OldId == NewId)
834   Завершает вызов без значения
837 Объявляет — const FNavigationToolViewModelPtr FoundItem = FindItem(OldId);
838 Если (FoundItem.IsValid() && FoundItem == InItem)
840   Вызывает AddItem(InItem)
841   Вызывает RemoveItem(OldId)
842   Вызывает SetToolModified()
```

<a id="sym-323085"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 846 · function

```
void UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 846–853

```
848 Вызывает ForEachProvider([&InItem](const TSharedRef<FNavigationToolProvider>& InProvider) { InProvider->NotifyToolItemRenamed(InItem); return true; })
```

<a id="sym-323086"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed::__anon763167221002

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 849 · function

```
UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed::__anon763167221002(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 849–852

```
848 Захват лямбды — [&InItem]
850 Вызывает InProvider->NotifyToolItemRenamed(InItem)
851 Возвращает true
```

<a id="sym-323087"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 855 · function

```
void UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 855–862

```
857 Вызывает ForEachProvider([&InItem](const TSharedRef<INavigationToolProvider>& InProvider) { InProvider->NotifyToolItemDeleted(InItem); return true; })
```

<a id="sym-323088"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted::__anon763167221102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 858 · function

```
UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted::__anon763167221102(const TSharedRef<INavigationToolProvider>& InProvider)
```

Лямбда AST · строки 858–861

```
857 Захват лямбды — [&InItem]
859 Вызывает InProvider->NotifyToolItemDeleted(InItem)
860 Возвращает true
```

<a id="sym-323089"></a>

## UE::SequenceNavigator::FNavigationTool::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 864 · function

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::FNavigationTool::GetSelectedItems(const bool bInNormalizeToTopLevelSelections) const
```

AST · строки 864–880

```
866 Если (const TSharedPtr<INavigationToolView>& ToolView = GetMostRecentToolView())
868   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakSelectedItems = ToolView->GetSelectedItems();
870   Если (bInNormalizeToTopLevelSelections)
872     Вызывает NormalizeToTopLevelSelections(WeakSelectedItems)
873     Возвращает WeakSelectedItems
876   Возвращает WeakSelectedItems
879 Возвращает {}
```

<a id="sym-323090"></a>

## UE::SequenceNavigator::FNavigationTool::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 882 · function

```
void UE::SequenceNavigator::FNavigationTool::SelectItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const ENavigationToolItemSelectionFlags InFlags) const
```

AST · строки 882–889

```
885 Вызывает ForEachToolView([InWeakItems, InFlags](const TSharedPtr<INavigationToolView>& InToolView) { InToolView->SelectItems(InWeakItems, InFlags); })
```

<a id="sym-323091"></a>

## UE::SequenceNavigator::FNavigationTool::SelectItems::__anon763167221202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 886 · function

```
UE::SequenceNavigator::FNavigationTool::SelectItems::__anon763167221202(const TSharedPtr<INavigationToolView>& InToolView)
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — [InWeakItems, InFlags]
887 Вызывает InToolView->SelectItems(InWeakItems, InFlags)
```

<a id="sym-323092"></a>

## UE::SequenceNavigator::FNavigationTool::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 891 · function

```
void UE::SequenceNavigator::FNavigationTool::ClearItemSelection(const bool bInSignalSelectionChange) const
```

AST · строки 891–897

```
893 Вызывает ForEachToolView([bInSignalSelectionChange](const TSharedPtr<INavigationToolView>& InToolView) { InToolView->ClearItemSelection(bInSignalSelectionChange); })
```

<a id="sym-323093"></a>

## UE::SequenceNavigator::FNavigationTool::ClearItemSelection::__anon763167221302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 894 · function

```
UE::SequenceNavigator::FNavigationTool::ClearItemSelection::__anon763167221302(const TSharedPtr<INavigationToolView>& InToolView)
```

Лямбда AST · строки 894–896

```
893 Захват лямбды — [bInSignalSelectionChange]
895 Вызывает InToolView->ClearItemSelection(bInSignalSelectionChange)
```

<a id="sym-323094"></a>

## UE::SequenceNavigator::FNavigationTool::FindLowestCommonAncestor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 899 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationTool::FindLowestCommonAncestor(const TArray<FNavigationToolViewModelPtr> & Items)
```

AST · строки 899–952

```
901 Объявляет — TSet<FNavigationToolViewModelPtr> IntersectedAncestors;
903 Перебор — for (const FNavigationToolViewModelPtr& Item : Items)
905   Объявляет — FNavigationToolViewModelPtr Parent = Item->GetParent();
906   Объявляет — TSet<FNavigationToolViewModelPtr> ItemAncestors;
909   Цикл с условием — while (Parent.IsValid())
911     Вызывает ItemAncestors.Add(Parent)
912     Записывает в Parent значение Parent->GetParent()
916   Если (IntersectedAncestors.Num() == 0)
918     Записывает в IntersectedAncestors значение ItemAncestors
920   Иначе
922     Записывает в IntersectedAncestors значение IntersectedAncestors.Intersect(ItemAncestors)
925     Если (IntersectedAncestors.Num() == 1)
927       Выходит из ближайшего цикла или switch — break;
932 Объявляет — FNavigationToolViewModelPtr LowestCommonAncestor;
933 Перебор — for (const FNavigationToolViewModelPtr& Item : IntersectedAncestors)
935   Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerExtension = Item.ImplicitCast();
936   Если (!OutlinerExtension.IsValid())
938     Переходит к следующей итерации — continue;
941   Объявляет — const TViewModelPtr<IOutlinerExtension> LowestOutlinerExtension = LowestCommonAncestor.ImplicitCast();
944   Если (!LowestCommonAncestor.IsValid() || (LowestOutlinerExtension.IsValid() && OutlinerExtension->GetOutlinerSizing().Height > LowestOutlinerExtension->GetOutlinerSizing().Height))
948     Записывает в LowestCommonAncestor значение Item
951 Возвращает LowestCommonAncestor
```

<a id="sym-323095"></a>

## UE::SequenceNavigator::FNavigationTool::SortItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 954 · function

```
void UE::SequenceNavigator::FNavigationTool::SortItems(TArray<FNavigationToolViewModelWeakPtr> & WeakItems,const bool bInReverseOrder)
```

AST · строки 954–962

```
957 Вызывает WeakItems.Sort([bInReverseOrder] (const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB) { return ItemUtils::CompareToolItemOrder(InWeakItemA.Pin(), InWeakItemB.Pin()) != bInReverseOrder; })
```

<a id="sym-323096"></a>

## UE::SequenceNavigator::FNavigationTool::SortItems::__anon763167221402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 959 · function

```
UE::SequenceNavigator::FNavigationTool::SortItems::__anon763167221402(const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB)
```

Лямбда AST · строки 959–961

```
957 Захват лямбды — [bInReverseOrder]
960 Возвращает ItemUtils::CompareToolItemOrder(InWeakItemA.Pin(), InWeakItemB.Pin()) != bInReverseOrder
```

<a id="sym-323097"></a>

## UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 964 · function

```
void UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections(TArray<FNavigationToolViewModelWeakPtr> & InWeakItems)
```

AST · строки 964–993

```
966 Если (InWeakItems.IsEmpty())
968   Завершает вызов без значения
971 Объявляет — const TSet<FNavigationToolViewModelWeakPtr> SelectedItemSet(InWeakItems);
975 Вызывает InWeakItems.RemoveAllSwap([&SelectedItemSet](const FNavigationToolViewModelWeakPtr& InWeakItem) { const FNavigationToolViewModelPtr Item = InWeakItem.Pin(); if (!Item.IsValid()) { return false; } FNavigationToolViewModelPtr Parent = Item->GetParent(); while (Parent.IsValid()) { if (SelectedItemSet.Contains(Parent)) { return true; } Parent = Parent->GetParent(); } return false; })
```

<a id="sym-323098"></a>

## UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections::__anon763167221502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 976 · function

```
UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections::__anon763167221502(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 976–992

```
975 Захват лямбды — [&SelectedItemSet]
977 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
978 Если (!Item.IsValid())
980   Возвращает false
982 Объявляет — FNavigationToolViewModelPtr Parent = Item->GetParent();
983 Цикл с условием — while (Parent.IsValid())
985   Если (SelectedItemSet.Contains(Parent))
987     Возвращает true
989   Записывает в Parent значение Parent->GetParent()
991 Возвращает false
```

<a id="sym-323099"></a>

## UE::SequenceNavigator::FNavigationTool::SyncSequencerSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 995 · function

```
void UE::SequenceNavigator::FNavigationTool::SyncSequencerSelection(const TArray<FNavigationToolViewModelWeakPtr> & InWeakSelectedItems) const
```

AST · строки 995–1011

```
997 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
998 Если (!Sequencer.IsValid())
1000   Завершает вызов без значения
1003 Объявляет — FNavigationToolScopedSelection ScopedSelection(*Sequencer, ENavigationToolScopedSelectionPurpose::Sync);
1004 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : InWeakSelectedItems)
1006   Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
1008     Вызывает Item->Select(ScopedSelection)
```

<a id="sym-323100"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1013 · function

```
const FNavigationToolItemProxyRegistry & UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry() const
```

Границы Ctags · строки 1013–1016

```
1015 Возвращает ItemProxyRegistry
```

<a id="sym-323101"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1018 · function

```
FNavigationToolItemProxyRegistry & UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry()
```

Границы Ctags · строки 1018–1021

```
1020 Возвращает ItemProxyRegistry
```

<a id="sym-323102"></a>

## UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1023 · function

```
void UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 1023–1046

```
1025 Вызывает ForEachItem([&InReplacementMap](const FNavigationToolViewModelPtr& InItem) { // Recursive not needed since we're calling it on all items in map anyway InItem->OnObjectsReplaced(InReplacementMap, /*bRecursive*/false); })
1031 Перебор — for (const TSharedPtr<INavigationToolItemAction>& Action : PendingActions)
1034   Если (Action.IsValid())
1036     Вызывает Action->OnObjectsReplaced(InReplacementMap, true)
1040 Вызывает ForEachToolView([](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->NotifyObjectsReplaced(); })
1045 Вызывает RequestRefresh()
```

<a id="sym-323103"></a>

## UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced::__anon763167221602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1026 · function

```
UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced::__anon763167221602(const FNavigationToolViewModelPtr& InItem)
```

Лямбда AST · строки 1026–1029

```
1025 Захват лямбды — [&InReplacementMap]
1028 Вызывает InItem->OnObjectsReplaced(InReplacementMap, /*bRecursive*/false)
```

<a id="sym-323104"></a>

## UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced::__anon763167221702

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1041 · function

```
UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced::__anon763167221702(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 1041–1043

```
1040 Захват лямбды — []
1042 Вызывает InToolView->NotifyObjectsReplaced()
```

<a id="sym-323105"></a>

## UE::SequenceNavigator::FNavigationTool::OnActorReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1048 · function

```
void UE::SequenceNavigator::FNavigationTool::OnActorReplaced(AActor * const InOldActor,AActor * const InNewActor)
```

AST · строки 1048–1053

```
1050 Объявляет — TMap<UObject*, UObject*> ReplacementMap;
1051 Вызывает ReplacementMap.Add(InOldActor, InNewActor)
1052 Вызывает OnObjectsReplaced(ReplacementMap)
```

<a id="sym-323106"></a>

## UE::SequenceNavigator::FNavigationTool::SetToolModified

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1055 · function

```
void UE::SequenceNavigator::FNavigationTool::SetToolModified()
```

AST · строки 1055–1061

```
1057 Если (!bToolDirty)
1059   Записывает в bToolDirty значение true
```

<a id="sym-323107"></a>

## UE::SequenceNavigator::FNavigationTool::IsToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1063 · function

```
bool UE::SequenceNavigator::FNavigationTool::IsToolTabVisible() const
```

Возвращает результат ToolTab->IsToolTabVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1063–1066

```
1065 Возвращает ToolTab->IsToolTabVisible()
```

<a id="sym-323108"></a>

## UE::SequenceNavigator::FNavigationTool::ShowHideToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1068 · function

```
void UE::SequenceNavigator::FNavigationTool::ShowHideToolTab(const bool bInVisible)
```

AST · строки 1068–1082

```
1070 Вызывает ToolTab->ShowHideToolTab(bInVisible)
1072 Если (bInVisible)
1074   Вызывает BindEvents()
1076   Вызывает RecordUsageAnalytics(TEXT("ToolOpened"), TEXT("true"))
1078 Иначе
1080   Вызывает UnbindEvents()
```

<a id="sym-323109"></a>

## UE::SequenceNavigator::FNavigationTool::ToggleToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1084 · function

```
void UE::SequenceNavigator::FNavigationTool::ToggleToolTabVisible()
```

AST · строки 1084–1087

```
1086 Вызывает ShowHideToolTab(!IsToolTabVisible())
```

<a id="sym-323110"></a>

## UE::SequenceNavigator::FNavigationTool::OnTabVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1089 · function

```
void UE::SequenceNavigator::FNavigationTool::OnTabVisibilityChanged(const bool bInVisible)
```

AST · строки 1089–1109

```
1091 Если (bInVisible)
1093   Вызывает BindEvents()
1095   Если (GEditor)
1097     Вызывает GEditor->RegisterForUndo(this)
1100 Иначе
1102   Вызывает UnbindEvents()
1104   Если (GEditor)
1106     Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-323111"></a>

## UE::SequenceNavigator::FNavigationTool::BindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1111 · function

```
void UE::SequenceNavigator::FNavigationTool::BindEvents()
```

AST · строки 1111–1145

```
1113 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
1115   Вызывает Sequencer->OnChannelChangedWithTime().AddSPLambda(this, [this](const TArray<FFrameNumber>&,const FMovieSceneChannelMetaData*, UMovieSceneSection*) { OnTreeViewChanged(); })
1119   Вызывает Sequencer->OnMovieSceneBindingsChanged().AddSP(this, &FNavigationTool::OnTreeViewChanged)
1120   Вызывает Sequencer->OnMovieSceneBindingsPasted().AddSPLambda(this, [this](const TArray<FMovieSceneBinding>&) { OnTreeViewChanged(); })
1124   Вызывает Sequencer->OnMovieSceneDataChanged().AddSPLambda(this, [this](const EMovieSceneDataChangeType) { OnTreeViewChanged(); })
1129   Вызывает Sequencer->OnTreeViewChanged().AddSP(this, &FNavigationTool::OnTreeViewChanged)
1130   Вызывает Sequencer->OnEndScrubbingEvent().AddSP(this, &FNavigationTool::OnTreeViewChanged)
1132   Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
1134     Если (const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection())
1136       Вызывает SequencerSelection->Outliner.OnChanged.AddSP(this, &FNavigationTool::OnSequencerSelectionChanged)
1137       Вызывает SequencerSelection->TrackArea.OnChanged.AddSP(this, &FNavigationTool::OnSequencerSelectionChanged)
1143 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FNavigationTool::OnObjectsReplaced)
1144 Вызывает FEditorDelegates::OnEditorActorReplaced.AddSP(this, &FNavigationTool::OnActorReplaced)
```

<a id="sym-323112"></a>

## UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221802

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1116 · function

```
UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221802(const TArray<FFrameNumber>&,const FMovieSceneChannelMetaData*, UMovieSceneSection*)
```

Лямбда AST · строки 1116–1118

```
1115 Захват лямбды — [this]
1117 Вызывает OnTreeViewChanged()
```

<a id="sym-323113"></a>

## UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221902

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1121 · function

```
UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221902(const TArray<FMovieSceneBinding>&)
```

Лямбда AST · строки 1121–1123

```
1120 Захват лямбды — [this]
1122 Вызывает OnTreeViewChanged()
```

<a id="sym-323114"></a>

## UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221a02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1125 · function

```
UE::SequenceNavigator::FNavigationTool::BindEvents::__anon763167221a02(const EMovieSceneDataChangeType)
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — [this]
1126 Вызывает OnTreeViewChanged()
```

<a id="sym-323115"></a>

## UE::SequenceNavigator::FNavigationTool::UnbindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1147 · function

```
void UE::SequenceNavigator::FNavigationTool::UnbindEvents()
```

AST · строки 1147–1171

```
1149 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
1151   Вызывает Sequencer->OnChannelChangedWithTime().RemoveAll(this)
1152   Вызывает Sequencer->OnMovieSceneBindingsChanged().RemoveAll(this)
1153   Вызывает Sequencer->OnMovieSceneBindingsPasted().RemoveAll(this)
1154   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
1156   Вызывает Sequencer->OnTreeViewChanged().RemoveAll(this)
1157   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
1159   Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
1161     Если (const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection())
1163       Вызывает SequencerSelection->Outliner.OnChanged.RemoveAll(this)
1164       Вызывает SequencerSelection->TrackArea.OnChanged.RemoveAll(this)
1169 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
1170 Вызывает FEditorDelegates::OnEditorActorReplaced.RemoveAll(this)
```

<a id="sym-323116"></a>

## UE::SequenceNavigator::FNavigationTool::AddItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1173 · function

```
void UE::SequenceNavigator::FNavigationTool::AddItem(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 1173–1187

```
1175 Объявляет — const FNavigationToolItemId ItemId = InItem->GetItemId();
1177 Вызывает ItemsPendingRemove.Remove(ItemId)
1179 Если (bIteratingItemMap)
1181   Вызывает ItemsPendingAdd.Add(ItemId, InItem)
1183 Иначе
1185   Вызывает ItemMap.Add(ItemId, InItem)
```

<a id="sym-323117"></a>

## UE::SequenceNavigator::FNavigationTool::RemoveItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1189 · function

```
void UE::SequenceNavigator::FNavigationTool::RemoveItem(const FNavigationToolItemId & InItemId)
```

AST · строки 1189–1201

```
1191 Вызывает ItemsPendingAdd.Remove(InItemId)
1193 Если (bIteratingItemMap)
1195   Вызывает ItemsPendingRemove.Add(InItemId)
1197 Иначе
1199   Вызывает ItemMap.Remove(InItemId)
```

<a id="sym-323118"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1203 · function

```
void UE::SequenceNavigator::FNavigationTool::ForEachItem(TFunctionRef<void (const FNavigationToolViewModelPtr &)> InFunc)
```

AST · строки 1203–1228

```
1207 Объявляет — TGuardValue<bool> Guard(bIteratingItemMap, true);
1208 Перебор — for (const TPair<FNavigationToolItemId, FNavigationToolViewModelPtr>& Pair : ItemMap)
1210   Вызывает InFunc(Pair.Value)
1214 Если (!bIteratingItemMap && (!ItemsPendingAdd.IsEmpty() || !ItemsPendingRemove.IsEmpty()))
1216   Перебор — for (const TPair<FNavigationToolItemId, FNavigationToolViewModelPtr>& ItemToAdd : ItemsPendingAdd)
1218     Вызывает ItemMap.Add(ItemToAdd)
1220   Вызывает ItemsPendingAdd.Empty()
1222   Перебор — for (const FNavigationToolItemId& ItemIdToRemove : ItemsPendingRemove)
1224     Вызывает ItemMap.Remove(ItemIdToRemove)
1226   Вызывает ItemsPendingRemove.Empty()
```

<a id="sym-323119"></a>

## UE::SequenceNavigator::FNavigationTool::OnTreeViewChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1230 · function

```
void UE::SequenceNavigator::FNavigationTool::OnTreeViewChanged()
```

AST · строки 1230–1238

```
1232 Если (const TSharedPtr<INavigationToolView> RecentToolView = GetMostRecentToolView())
1234   Вызывает RecentToolView->RequestRefresh()
1237 Вызывает RequestRefresh()
```

<a id="sym-323120"></a>

## UE::SequenceNavigator::FNavigationTool::OnSequencerSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1240 · function

```
void UE::SequenceNavigator::FNavigationTool::OnSequencerSelectionChanged()
```

AST · строки 1240–1283

```
1242 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1243 Если (!ToolSettings->ShouldSyncSelectionToNavigationTool())
1245   Завершает вызов без значения
1249 Если (AreAllViewsSyncingItemSelection())
1251   Завершает вызов без значения
1254 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1255 Если (!Sequencer.IsValid())
1257   Завершает вызов без значения
1260 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel();
1261 Если (!ViewModel.IsValid())
1263   Завершает вызов без значения
1266 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection();
1267 Если (!SequencerSelection.IsValid())
1269   Завершает вызов без значения
1272 Если (!ItemsLastSelected.IsValid())
1274   Записывает в ItemsLastSelected значение MakeShared<TArray<FNavigationToolViewModelWeakPtr>>()
1277 Вызывает ItemsLastSelected->Reserve(ItemsLastSelected->Num() + SequencerSelection->Outliner.Num())
1279 Перебор — for (const FViewModelPtr OutlinerItem : SequencerSelection->Outliner)
1281   Вызывает ItemsLastSelected->Append(TryFindItems(OutlinerItem))
```

<a id="sym-323121"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemsFromMovieSceneObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1285 · function

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::FindItemsFromMovieSceneObject(UObject * const InObject) const
```

AST · строки 1285–1299

```
1287 Объявляет — TArray<FNavigationToolViewModelPtr> OutItems;
1288 Если (InObject)
1290   Перебор — for (const FNavigationToolViewModelPtr& Item : RootItem->GetDescendantsOfType<INavigationToolItem>())
1292     Если (Item->GetItemObject() == InObject)
1294       Вызывает OutItems.Add(Item)
1298 Возвращает OutItems
```

<a id="sym-323122"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemsFromObjectGuid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1301 · function

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::FindItemsFromObjectGuid(const FGuid & InObjectGuid) const
```

AST · строки 1301–1315

```
1303 Объявляет — TArray<FNavigationToolViewModelPtr> OutItems;
1304 Если (InObjectGuid.IsValid())
1306   Перебор — for (const TViewModelPtr<FNavigationToolBinding>& BindingItem : RootItem->GetDescendantsOfType<FNavigationToolBinding>())
1308     Если (BindingItem->GetBinding().GetObjectGuid() == InObjectGuid)
1310       Вызывает OutItems.Add(BindingItem)
1314 Возвращает OutItems
```

<a id="sym-323123"></a>

## UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1317 · function

```
bool UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection() const
```

AST · строки 1317–1327

```
1319 Объявляет — bool bIsSyncingItemSelection = false;
1321 Вызывает ForEachToolView([&bIsSyncingItemSelection](const TSharedPtr<FNavigationToolView>& InView) { bIsSyncingItemSelection |= InView->IsSyncingItemSelection(); })
1326 Возвращает bIsSyncingItemSelection
```

<a id="sym-323124"></a>

## UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection::__anon763167221b02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1322 · function

```
UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection::__anon763167221b02(const TSharedPtr<FNavigationToolView>& InView)
```

Лямбда AST · строки 1322–1324

```
1321 Захват лямбды — [&bIsSyncingItemSelection]
1323 Обновляет bIsSyncingItemSelection операцией |= с InView->IsSyncingItemSelection()
```

<a id="sym-323125"></a>

## UE::SequenceNavigator::FNavigationTool::OnProvidersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.cpp, строка 1329 · function

```
void UE::SequenceNavigator::FNavigationTool::OnProvidersChanged(const FName InToolId,const TSharedRef<FNavigationToolProvider> & InProvider,const ENavigationToolProvidersChangeType InChangeType)
```

AST · строки 1329–1348

```
1333 Если (InToolId != FNavigationToolExtender::GetToolInstanceId(*this))
1335   Завершает вызов без значения
1338 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
1339 Если (!Sequencer.IsValid() || !InProvider->IsSequenceSupported(Sequencer->GetRootMovieSceneSequence()))
1342   Завершает вызов без значения
1345 Вызывает RefreshGlobalFilters()
1347 Вызывает OnTreeViewChanged()
```

<a id="sym-323126"></a>

## UE::SequenceNavigator::FNavigationTool::FNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 42 · prototype

```
UE::SequenceNavigator::FNavigationTool::FNavigationTool(const TWeakPtr<ISequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323027)

<a id="sym-323127"></a>

## UE::SequenceNavigator::FNavigationTool::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 44 · prototype

```
void UE::SequenceNavigator::FNavigationTool::Init()
```

[Разбор связанной реализации](symbols-0324.md#sym-323028)

<a id="sym-323128"></a>

## UE::SequenceNavigator::FNavigationTool::Shutdown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 45 · prototype

```
void UE::SequenceNavigator::FNavigationTool::Shutdown()
```

[Разбор связанной реализации](symbols-0324.md#sym-323029)

<a id="sym-323129"></a>

## UE::SequenceNavigator::FNavigationTool::CanProcessSequenceSpawn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 47 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::CanProcessSequenceSpawn(UMovieSceneSequence * const InSequence) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323033)

<a id="sym-323130"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 52 · prototype

```
void UE::SequenceNavigator::FNavigationTool::GetItemProxiesForItem(const FNavigationToolViewModelPtr & InItem,TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0324.md#sym-323036)

Комментарий исходника

```
Gathers all previously existing and new Item Proxies for a given Item
```

<a id="sym-323131"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 55 · prototype

```
INavigationToolItemProxyFactory * UE::SequenceNavigator::FNavigationTool::GetItemProxyFactory(const FName InItemProxyTypeName) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323040)

Комментарий исходника

```
Tries to find the Item Proxy Factory for the given Item Proxy Type Name
```

<a id="sym-323132"></a>

## UE::SequenceNavigator::FNavigationTool::IsToolLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 58 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::IsToolLocked() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323041)

Комментарий исходника

```
Returns whether the Navigation Tool is in Read-only mode
```

<a id="sym-323133"></a>

## UE::SequenceNavigator::FNavigationTool::HandleUndoRedoTransaction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 60 · prototype

```
void UE::SequenceNavigator::FNavigationTool::HandleUndoRedoTransaction(const FTransaction * const InTransaction,const bool bInIsUndo)
```

[Разбор связанной реализации](symbols-0324.md#sym-323043)

<a id="sym-323134"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 64 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ForEachProvider(const TFunction<bool (const TSharedRef<FNavigationToolProvider> & InToolProvider)> & InPredicate) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323030)

<a id="sym-323135"></a>

## UE::SequenceNavigator::FNavigationTool::GetBaseCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 66 · prototype

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationTool::GetBaseCommandList() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323034)

<a id="sym-323136"></a>

## UE::SequenceNavigator::FNavigationTool::IsToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 68 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::IsToolTabVisible() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323107)

<a id="sym-323137"></a>

## UE::SequenceNavigator::FNavigationTool::ShowHideToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 69 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ShowHideToolTab(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323108)

<a id="sym-323138"></a>

## UE::SequenceNavigator::FNavigationTool::ToggleToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 70 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ToggleToolTabVisible()
```

[Разбор связанной реализации](symbols-0324.md#sym-323109)

<a id="sym-323139"></a>

## UE::SequenceNavigator::FNavigationTool::GetOnToolLoaded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 72 · function

```
FOnToolLoaded & UE::SequenceNavigator::FNavigationTool::GetOnToolLoaded()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnToolLoaded
```

<a id="sym-323140"></a>

## UE::SequenceNavigator::FNavigationTool::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 74 · prototype

```
TSharedPtr<ISequencer> UE::SequenceNavigator::FNavigationTool::GetSequencer() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323044)

<a id="sym-323141"></a>

## UE::SequenceNavigator::FNavigationTool::RegisterToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 76 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::RegisterToolView(const int32 InToolViewId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323051)

<a id="sym-323142"></a>

## UE::SequenceNavigator::FNavigationTool::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 77 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::GetToolView(const int32 InToolViewId) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323053)

<a id="sym-323143"></a>

## UE::SequenceNavigator::FNavigationTool::GetMostRecentToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 78 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationTool::GetMostRecentToolView() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323076)

<a id="sym-323144"></a>

## UE::SequenceNavigator::FNavigationTool::IsObjectAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 80 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::IsObjectAllowedInTool(const UObject * const InObject) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323054)

<a id="sym-323145"></a>

## UE::SequenceNavigator::FNavigationTool::RegisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 82 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RegisterItem(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323055)

<a id="sym-323146"></a>

## UE::SequenceNavigator::FNavigationTool::UnregisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 83 · prototype

```
void UE::SequenceNavigator::FNavigationTool::UnregisterItem(const FNavigationToolItemId & InItemId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323056)

<a id="sym-323147"></a>

## UE::SequenceNavigator::FNavigationTool::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 85 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RequestRefresh()
```

[Разбор связанной реализации](symbols-0324.md#sym-323057)

<a id="sym-323148"></a>

## UE::SequenceNavigator::FNavigationTool::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 86 · prototype

```
void UE::SequenceNavigator::FNavigationTool::Refresh()
```

[Разбор связанной реализации](symbols-0324.md#sym-323058)

<a id="sym-323149"></a>

## UE::SequenceNavigator::FNavigationTool::GetTreeRoot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 88 · prototype

```
FNavigationToolViewModelWeakPtr UE::SequenceNavigator::FNavigationTool::GetTreeRoot() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323064)

<a id="sym-323150"></a>

## UE::SequenceNavigator::FNavigationTool::FindItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 90 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationTool::FindItem(const FNavigationToolItemId & InItemId) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323065)

<a id="sym-323151"></a>

## UE::SequenceNavigator::FNavigationTool::TryFindItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 91 · prototype

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::TryFindItems(const Sequencer::FViewModelPtr & InSequencerOutlinerViewModel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-323152"></a>

## UE::SequenceNavigator::FNavigationTool::SetIgnoreNotify

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 93 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SetIgnoreNotify(const ENavigationToolIgnoreNotifyFlags InFlag,const bool bInIgnore)
```

[Разбор связанной реализации](symbols-0324.md#sym-323067)

<a id="sym-323153"></a>

## UE::SequenceNavigator::FNavigationTool::OnSequencerSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 95 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnSequencerSelectionChanged()
```

[Разбор связанной реализации](symbols-0324.md#sym-323120)

<a id="sym-323154"></a>

## UE::SequenceNavigator::FNavigationTool::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 96 · prototype

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::FNavigationTool::GetSelectedItems(const bool bInNormalizeToTopLevelSelections=false) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323089)

<a id="sym-323155"></a>

## UE::SequenceNavigator::FNavigationTool::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 97 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SelectItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const ENavigationToolItemSelectionFlags InFlags=ENavigationToolItemSelectionFlags::SignalSelectionChange) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323090)

<a id="sym-323156"></a>

## UE::SequenceNavigator::FNavigationTool::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 99 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ClearItemSelection(const bool bInSignalSelectionChange) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323092)

<a id="sym-323157"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 101 · prototype

```
const FNavigationToolItemProxyRegistry & UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323100)

<a id="sym-323158"></a>

## UE::SequenceNavigator::FNavigationTool::GetRegisteredItemProxyTypeNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 102 · prototype

```
TArray<FName> UE::SequenceNavigator::FNavigationTool::GetRegisteredItemProxyTypeNames() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323035)

<a id="sym-323159"></a>

## UE::SequenceNavigator::FNavigationTool::SetItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 104 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SetItemColor(const FNavigationToolViewModelPtr & InItem,const FColor & InColor)
```

[Разбор связанной реализации](symbols-0324.md#sym-323082)

<a id="sym-323160"></a>

## UE::SequenceNavigator::FNavigationTool::RemoveItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 105 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RemoveItemColor(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323083)

<a id="sym-323161"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 106 · prototype

```
TOptional<FColor> UE::SequenceNavigator::FNavigationTool::FindItemColor(const FNavigationToolViewModelPtr & InItem,bool bRecurseParent=true) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323081)

<a id="sym-323162"></a>

## UE::SequenceNavigator::FNavigationTool::EnqueueItemActions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 108 · prototype

```
void UE::SequenceNavigator::FNavigationTool::EnqueueItemActions(TArray<TSharedPtr<INavigationToolItemAction>> && InItemActions)
```

[Разбор связанной реализации](symbols-0324.md#sym-323078)

<a id="sym-323163"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 110 · prototype

```
void UE::SequenceNavigator::FNavigationTool::NotifyToolItemRenamed(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323085)

<a id="sym-323164"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 111 · prototype

```
void UE::SequenceNavigator::FNavigationTool::NotifyToolItemDeleted(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323087)

<a id="sym-323165"></a>

## UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 115 · prototype

```
FNavigationToolItemProxyRegistry & UE::SequenceNavigator::FNavigationTool::GetItemProxyRegistry()
```

[Разбор связанной реализации](symbols-0324.md#sym-323101)

<a id="sym-323166"></a>

## UE::SequenceNavigator::FNavigationTool::PostUndo

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 118 · prototype

```
void UE::SequenceNavigator::FNavigationTool::PostUndo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0324.md#sym-323068)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-323167"></a>

## UE::SequenceNavigator::FNavigationTool::PostRedo

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 119 · prototype

```
void UE::SequenceNavigator::FNavigationTool::PostRedo(const bool bInSuccess)
```

[Разбор связанной реализации](symbols-0324.md#sym-323069)

<a id="sym-323168"></a>

## UE::SequenceNavigator::FNavigationTool::GetStatId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 123 · prototype

```
TStatId UE::SequenceNavigator::FNavigationTool::GetStatId() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323070)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-323169"></a>

## UE::SequenceNavigator::FNavigationTool::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 124 · prototype

```
void UE::SequenceNavigator::FNavigationTool::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0324.md#sym-323071)

<a id="sym-323170"></a>

## UE::SequenceNavigator::FNavigationTool::DeleteItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 128 · prototype

```
void UE::SequenceNavigator::FNavigationTool::DeleteItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems)
```

[Разбор связанной реализации](symbols-0324.md#sym-323073)

Комментарий исходника

```
Delete a set of items in the outliner by calling their custom delete handler
```

<a id="sym-323171"></a>

## UE::SequenceNavigator::FNavigationTool::UnregisterToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 131 · prototype

```
void UE::SequenceNavigator::FNavigationTool::UnregisterToolView(const int32 InToolViewId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323074)

Комментарий исходника

```
Unregisters the Navigation Tool View bound to the given id
```

<a id="sym-323172"></a>

## UE::SequenceNavigator::FNavigationTool::UpdateRecentToolViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 134 · prototype

```
void UE::SequenceNavigator::FNavigationTool::UpdateRecentToolViews(const int32 InToolViewId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323075)

Комментарий исходника

```
Sets the given Navigation Tool View Id as the most recent Navigation Tool View
```

<a id="sym-323173"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 137 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ForEachToolView(const TFunction<void (const TSharedRef<FNavigationToolView> & InToolView)> & InPredicate) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323077)

Комментарий исходника

```
Executes the given predicate for each Navigation Tool View registered
```

<a id="sym-323174"></a>

## UE::SequenceNavigator::FNavigationTool::GetPendingItemActionCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 140 · prototype

```
int32 UE::SequenceNavigator::FNavigationTool::GetPendingItemActionCount() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323079)

Комментарий исходника

```
@return Number of actions that been added to the queue so far before triggering a refresh
```

<a id="sym-323175"></a>

## UE::SequenceNavigator::FNavigationTool::NeedsRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 143 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::NeedsRefresh() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323080)

Комментарий исходника

```
@return True if the Navigation Tool is currently in need of a refresh
```

<a id="sym-323176"></a>

## UE::SequenceNavigator::FNavigationTool::NotifyItemIdChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 149 · prototype

```
void UE::SequenceNavigator::FNavigationTool::NotifyItemIdChanged(const FNavigationToolItemId & OldId,const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323084)

Комментарий исходника

```
Replaces the Item's Id in the Item Map. This can be due to an object item changing it's object
(e.g. a bp component getting destroyed and recreated, the item should be the same but the underlying component will not be)
```

<a id="sym-323177"></a>

## UE::SequenceNavigator::FNavigationTool::FindLowestCommonAncestor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 152 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationTool::FindLowestCommonAncestor(const TArray<FNavigationToolViewModelPtr> & Items)
```

[Разбор связанной реализации](symbols-0324.md#sym-323094)

Комментарий исходника

```
Gets the closest item to all the given items while also being their common ancestor
```

<a id="sym-323178"></a>

## UE::SequenceNavigator::FNavigationTool::SortItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 158 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SortItems(TArray<FNavigationToolViewModelWeakPtr> & WeakItems,const bool bInReverseOrder=false)
```

[Разбор связанной реализации](symbols-0324.md#sym-323095)

Комментарий исходника

```
Sort the given array of items based on their ordering in the Navigation Tool
@see FNavigationTool::CompareToolItemOrder
```

<a id="sym-323179"></a>

## UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 161 · prototype

```
void UE::SequenceNavigator::FNavigationTool::NormalizeToTopLevelSelections(TArray<FNavigationToolViewModelWeakPtr> & WeakItems)
```

[Разбор связанной реализации](symbols-0324.md#sym-323097)

Комментарий исходника

```
Normalizes the given Items by removing selected items that have their parent item also in the selection
```

<a id="sym-323180"></a>

## UE::SequenceNavigator::FNavigationTool::SyncSequencerSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 164 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SyncSequencerSelection(const TArray<FNavigationToolViewModelWeakPtr> & InWeakSelectedItems) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323099)

Комментарий исходника

```
Have the given Selected Items sync to the USelection Instances of Mode Tools
```

<a id="sym-323181"></a>

## UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 167 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0324.md#sym-323102)

Комментарий исходника

```
Called when the engine replaces an object. A common example is when a BP Component is destroyed, and replaced
```

<a id="sym-323182"></a>

## UE::SequenceNavigator::FNavigationTool::OnActorReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 170 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnActorReplaced(AActor * const InOldActor,AActor * const InNewActor)
```

[Разбор связанной реализации](symbols-0324.md#sym-323105)

Комментарий исходника

```
Called when the engine replaces an Actor
```

<a id="sym-323183"></a>

## UE::SequenceNavigator::FNavigationTool::SetToolModified

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 173 · prototype

```
void UE::SequenceNavigator::FNavigationTool::SetToolModified()
```

[Разбор связанной реализации](symbols-0324.md#sym-323106)

Комментарий исходника

```
Marks the Navigation Tool dirty. This triggers INavigationToolProvider::OnToolModified on next tick
```

<a id="sym-323184"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 176 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RefreshColumnView()
```

[Разбор связанной реализации](symbols-0324.md#sym-323045)

Комментарий исходника

```
If ShouldApplyDefaultColumnView(), applies the active providers default column view
```

<a id="sym-323185"></a>

## UE::SequenceNavigator::FNavigationTool::DoesGlobalFilterExist

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 178 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::DoesGlobalFilterExist(const FName InFilterId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323048)

<a id="sym-323186"></a>

## UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 179 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RefreshGlobalFilters()
```

[Разбор связанной реализации](symbols-0324.md#sym-323049)

<a id="sym-323187"></a>

## UE::SequenceNavigator::FNavigationTool::OnTabVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 185 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnTabVisibilityChanged(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323110)

<a id="sym-323188"></a>

## UE::SequenceNavigator::FNavigationTool::BindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 187 · prototype

```
void UE::SequenceNavigator::FNavigationTool::BindEvents()
```

[Разбор связанной реализации](symbols-0324.md#sym-323111)

<a id="sym-323189"></a>

## UE::SequenceNavigator::FNavigationTool::UnbindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 188 · prototype

```
void UE::SequenceNavigator::FNavigationTool::UnbindEvents()
```

[Разбор связанной реализации](symbols-0324.md#sym-323115)

<a id="sym-323190"></a>

## UE::SequenceNavigator::FNavigationTool::AddItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 190 · prototype

```
void UE::SequenceNavigator::FNavigationTool::AddItem(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323116)

<a id="sym-323191"></a>

## UE::SequenceNavigator::FNavigationTool::RemoveItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 191 · prototype

```
void UE::SequenceNavigator::FNavigationTool::RemoveItem(const FNavigationToolItemId & InItemId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323117)

<a id="sym-323192"></a>

## UE::SequenceNavigator::FNavigationTool::ForEachItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 192 · prototype

```
void UE::SequenceNavigator::FNavigationTool::ForEachItem(TFunctionRef<void (const FNavigationToolViewModelPtr &)> InFunc)
```

[Разбор связанной реализации](symbols-0324.md#sym-323118)

<a id="sym-323193"></a>

## UE::SequenceNavigator::FNavigationTool::GetSequencerSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 194 · prototype

```
USequencerSettings * UE::SequenceNavigator::FNavigationTool::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323032)

<a id="sym-323194"></a>

## UE::SequenceNavigator::FNavigationTool::OnTreeViewChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 196 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnTreeViewChanged()
```

[Разбор связанной реализации](symbols-0324.md#sym-323119)

<a id="sym-323195"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemsFromMovieSceneObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 198 · prototype

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::FindItemsFromMovieSceneObject(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323121)

<a id="sym-323196"></a>

## UE::SequenceNavigator::FNavigationTool::FindItemsFromObjectGuid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 199 · prototype

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationTool::FindItemsFromObjectGuid(const FGuid & InObjectGuid) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323122)

<a id="sym-323197"></a>

## UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 201 · prototype

```
bool UE::SequenceNavigator::FNavigationTool::AreAllViewsSyncingItemSelection() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323123)

<a id="sym-323198"></a>

## UE::SequenceNavigator::FNavigationTool::OnProvidersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationTool.h, строка 203 · prototype

```
void UE::SequenceNavigator::FNavigationTool::OnProvidersChanged(const FName InToolId,const TSharedRef<FNavigationToolProvider> & InProvider,const ENavigationToolProvidersChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323125)

<a id="sym-323199"></a>

## UE::SequenceNavigator::FNavigationToolCommands::FNavigationToolCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolCommands.cpp, строка 11 · function

```
UE::SequenceNavigator::FNavigationToolCommands::FNavigationToolCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands<FNavigationToolCommands>(TEXT("SequenceNavigator") , LOCTEXT("SequenceNavigator", "Sequence Navigator") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-323200"></a>

## UE::SequenceNavigator::FNavigationToolCommands::RegisterCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolCommands.cpp, строка 19 · function

```
void UE::SequenceNavigator::FNavigationToolCommands::RegisterCommands()
```

AST · строки 19–137

```
21 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , OpenToolSettings , TEXT("OpenToolSettings") , LOCTEXT("OpenToolSettings", "Sequence Navigator Settings...") , LOCTEXT("OpenToolSettingsTooltip", "Opens the Sequence Navigator editor settings") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Settings")) , EUserInterfaceActionType::Button , FInputChord())
30 Вызывает UI_COMMAND(ToggleToolTabVisible , "Sequence Navigator" , "Toggle the visibility of the Sequence Navigator" , EUserInterfaceActionType::ToggleButton , FInputChord())
36 Вызывает UI_COMMAND(Refresh , "Refresh" , "Refreshes the outliner view" , EUserInterfaceActionType::Button , FInputChord(EKeys::F5))
42 Вызывает UI_COMMAND(SelectAllChildren , "Select All Children" , "Selects all the children (recursively) of each selection" , EUserInterfaceActionType::Button , FInputChord())
48 Вызывает UI_COMMAND(SelectImmediateChildren , "Select Immediate Children" , "Selects only the immediate children of each selection" , EUserInterfaceActionType::Button , FInputChord())
54 Вызывает UI_COMMAND(SelectParent , "Select Parent" , "Selects the parent item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Left))
60 Вызывает UI_COMMAND(SelectFirstChild , "Select First Child" , "Selects the first child item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Right))
66 Вызывает UI_COMMAND(SelectPreviousSibling , "Select Previous Sibling" , "Selects the previous sibling of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Up))
72 Вызывает UI_COMMAND(SelectNextSibling , "Select Next Sibling" , "Selects the next sibling item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Down))
78 Вызывает UI_COMMAND(ExpandAll , "Expand All" , "Expands all items in outliner" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket))
84 Вызывает UI_COMMAND(CollapseAll , "Collapse All" , "Collapses all items in outliner" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket))
90 Вызывает UI_COMMAND(ScrollNextSelectionIntoView , "Scroll to Next" , "Scrolls the next selection into view" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Alt, EKeys::N))
96 Вызывает UI_COMMAND(ToggleMutedHierarchy , "Muted Hierarchy" , "Show the parent of the shown items, even if the parents are filtered out" , EUserInterfaceActionType::ToggleButton , FInputChord())
102 Вызывает UI_COMMAND(ToggleAutoExpandToSelection , "Auto Expand to Selection" , "Auto expand the hierarchy to show the item when selected" , EUserInterfaceActionType::ToggleButton , FInputChord())
108 Вызывает UI_COMMAND(ToggleShortNames , "Short Names" , "Shortens child item names to exclude parent item names" , EUserInterfaceActionType::ToggleButton , FInputChord())
114 Вызывает UI_COMMAND(ResetVisibleColumnSizes , "Reset Visible Column Sizes" , "Resets the size of all visible columns to their defaults" , EUserInterfaceActionType::Button , FInputChord())
120 Вызывает UI_COMMAND(SaveCurrentColumnView , "Save Current Column View..." , "Save the current column visible set as a preset column view" , EUserInterfaceActionType::Button , FInputChord())
126 Вызывает UI_COMMAND(FocusSingleSelection , "Focus Sequence in Sequencer" , "Sets this sequence as the root sequence to focus on in the Sequencer" , EUserInterfaceActionType::Button , FInputChord())
132 Вызывает UI_COMMAND(FocusInContentBrowser , "Focus in Content Browser" , "Focus this sequence in the Content Browser" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-323201"></a>

## UE::SequenceNavigator::FNavigationToolCommands::FNavigationToolCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolCommands.h, строка 14 · prototype

```
UE::SequenceNavigator::FNavigationToolCommands::FNavigationToolCommands()
```

[Разбор связанной реализации](symbols-0324.md#sym-323199)

<a id="sym-323202"></a>

## UE::SequenceNavigator::FNavigationToolCommands::RegisterCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolCommands.h, строка 16 · prototype

```
void UE::SequenceNavigator::FNavigationToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0324.md#sym-323200)

<a id="sym-323203"></a>

## UE::SequenceNavigator::GetToolBarMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolDefines.cpp, строка 10 · function

```
FName UE::SequenceNavigator::GetToolBarMenuName()
```

Возвращает результат FNavigationToolToolbarMenu::GetMenuName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FNavigationToolToolbarMenu::GetMenuName()
```

<a id="sym-323204"></a>

## UE::SequenceNavigator::GetItemContextMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolDefines.cpp, строка 15 · function

```
FName UE::SequenceNavigator::GetItemContextMenuName()
```

Возвращает результат FNavigationToolItemContextMenu::GetMenuName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FNavigationToolItemContextMenu::GetMenuName()
```

<a id="sym-323205"></a>

## UE::SequenceNavigator::FNavigationToolExtender::Get

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 23 · function

```
FNavigationToolExtender & UE::SequenceNavigator::FNavigationToolExtender::Get()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FNavigationToolExtender Instance;
26 Возвращает Instance
```

<a id="sym-323206"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FNavigationToolExtender

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 29 · function

```
UE::SequenceNavigator::FNavigationToolExtender::FNavigationToolExtender()
```

AST · строки 29–40

```
31 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
33 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
35 Записывает в SequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FNavigationToolExtender::OnSequencerCreated))
```

<a id="sym-323207"></a>

## UE::SequenceNavigator::FNavigationToolExtender::~FNavigationToolExtender

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 42 · function

```
UE::SequenceNavigator::FNavigationToolExtender::~FNavigationToolExtender()
```

AST · строки 42–57

```
44 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
46 Если (FModuleManager::Get().IsModuleLoaded(TEXT("Sequencer")))
48   Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
50   Вызывает SequencerModule.UnregisterOnSequencerCreated(SequencerCreatedHandle)
53 Перебор — for (const TPair<FName, FNavigationToolInstance>& ToolInstance : ToolInstances)
55   Вызывает RemoveSequencerToolBarExtension(ToolInstance.Value)
```

<a id="sym-323208"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 59 · function

```
FNavigationToolExtender::FNavigationToolInstance * UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 59–99

```
62 Объявляет — const FName NewToolId = GetToolInstanceId(*InSequencer);
63 Если (NewToolId.IsNone())
65   Возвращает nullptr
68 Объявляет — FNavigationToolInstance& ToolInstance = ToolInstances.FindOrAdd(NewToolId);
70 Записывает в ToolInstance.ToolId значение NewToolId
71 Записывает в ToolInstance.WeakSequencer значение InSequencer
73 Если (!ToolInstance.ActivateSequenceHandle.IsValid())
75   Записывает в ToolInstance.ActivateSequenceHandle значение InSequencer->OnActivateSequence().AddLambda( [this, NewToolId](FMovieSceneSequenceIDRef InSequenceId) { OnSequencerActivated(NewToolId, InSequenceId); })
82 Если (!ToolInstance.SequencerClosedHandle.IsValid())
84   Записывает в ToolInstance.SequencerClosedHandle значение InSequencer->OnCloseEvent().AddLambda( [this, NewToolId](const TSharedRef<ISequencer> InSequencer) { OnSequencerClosed(NewToolId, InSequencer); })
91 Если (!ToolInstance.Instance.IsValid())
93   Объявляет — const TSharedPtr<FNavigationTool> NewInstance = MakeShared<FNavigationTool>(InSequencer);
94   Вызывает NewInstance->Init()
95   Записывает в ToolInstance.Instance значение NewInstance
98 Возвращает &ToolInstance
```

<a id="sym-323209"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal::__anon904527210102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 77 · function

```
UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal::__anon904527210102(FMovieSceneSequenceIDRef InSequenceId)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this, NewToolId]
78 Вызывает OnSequencerActivated(NewToolId, InSequenceId)
```

<a id="sym-323210"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal::__anon904527210202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 86 · function

```
UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal::__anon904527210202(const TSharedRef<ISequencer> InSequencer)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this, NewToolId]
87 Вызывает OnSequencerClosed(NewToolId, InSequencer)
```

<a id="sym-323211"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerCreated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 101 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 101–128

```
103 Объявляет — const FName NewToolId = GetToolInstanceId(*InSequencer);
104 Если (NewToolId.IsNone())
106   Завершает вызов без значения
109 Если (!AnyProviderSupportsSequencer(NewToolId, *InSequencer))
111   Завершает вызов без значения
114 Объявляет — FNavigationToolInstance* const NewToolInstance = FindOrAddToolInstance_Internal(InSequencer);
115 Если (!NewToolInstance || !NewToolInstance->Instance.IsValid())
117   Завершает вызов без значения
120 Объявляет — FNavigationTool& ToolRef = *NewToolInstance->Instance;
122 Перебор — for (const TSharedRef<FNavigationToolProvider>& Provider : NewToolInstance->Providers)
124   Вызывает Provider->Activate(ToolRef)
127 Вызывает AddSequencerToolBarExtension(*NewToolInstance)
```

<a id="sym-323212"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerActivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 130 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerActivated(const FName InToolId,FMovieSceneSequenceIDRef InSequenceId)
```

AST · строки 130–150

```
131 Пустое тело функции.
```

<a id="sym-323213"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerClosed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 152 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerClosed(const FName InToolId,const TSharedRef<ISequencer> InSequencer)
```

AST · строки 152–183

```
154 Объявляет — FNavigationToolInstance* const ToolInstance = ToolInstances.Find(InToolId);
155 Если (!ToolInstance || !ToolInstance->WeakSequencer.IsValid())
157   Завершает вызов без значения
160 Объявляет — const TSharedPtr<ISequencer> Sequencer = ToolInstance->WeakSequencer.Pin();
161 Если (!Sequencer.IsValid() || InSequencer != Sequencer)
163   Завершает вызов без значения
166 Перебор — for (const TSharedRef<FNavigationToolProvider>& Provider : ToolInstance->Providers)
168   Вызывает Provider->Deactivate(*ToolInstance->Instance)
171 Вызывает InSequencer->OnCloseEvent().Remove(ToolInstance->SequencerClosedHandle)
172 Вызывает InSequencer->OnActivateSequence().Remove(ToolInstance->ActivateSequenceHandle)
173 Вызывает ToolInstance->SequencerClosedHandle.Reset()
174 Вызывает ToolInstance->ActivateSequenceHandle.Reset()
176 Если (ToolInstance->Instance.IsValid())
178   Вызывает ToolInstance->Instance->Shutdown()
179   Вызывает ToolInstance->Instance.Reset()
182 Вызывает ToolInstance->WeakSequencer.Reset()
```

<a id="sym-323214"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetModularFeatureName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 185 · function

```
FName UE::SequenceNavigator::FNavigationToolExtender::GetModularFeatureName()
```

AST · строки 185–189

```
187 Объявляет — static FName FeatureName = TEXT("NavigationTool");
188 Возвращает FeatureName
```

<a id="sym-323215"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 191 · function

```
FName UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId(const ISequencer & InSequencer)
```

AST · строки 191–195

```
193 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer.GetSequencerSettings();
194 Возвращает SequencerSettings ? SequencerSettings->GetFName() : NAME_None
```

<a id="sym-323216"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 197 · function

```
FName UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId(const INavigationTool & InTool)
```

AST · строки 197–204

```
199 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
201   Возвращает GetToolInstanceId(*Sequencer)
203 Возвращает NAME_None
```

<a id="sym-323217"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 206 · function

```
TSharedPtr<INavigationTool> UE::SequenceNavigator::FNavigationToolExtender::FindNavigationTool(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 206–221

```
208 Объявляет — const FName ToolId = GetToolInstanceId(*InSequencer);
209 Если (ToolId.IsNone())
211   Возвращает nullptr
214 Объявляет — FNavigationToolInstance* const ToolInstance = Get().ToolInstances.Find(ToolId);
215 Если (!ToolInstance)
217   Возвращает nullptr
220 Возвращает ToolInstance->Instance
```

<a id="sym-323218"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RegisterToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 223 · function

```
bool UE::SequenceNavigator::FNavigationToolExtender::RegisterToolProvider(const TSharedRef<ISequencer> & InSequencer,const TSharedRef<FNavigationToolProvider> & InProvider)
```

AST · строки 223–276

```
226 Объявляет — const FName ToolId = GetToolInstanceId(*InSequencer);
228 Если (ToolId.IsNone())
230   Вызывает UE_LOGF(LogSequenceNavigator, Error, "Invalid tool instance name: %ls" , *ToolId.ToString())
232   Возвращает false
235 Объявляет — const FName NewProviderId = InProvider->GetIdentifier();
237 Если (NewProviderId.IsNone())
239   Вызывает UE_LOGF(LogSequenceNavigator, Error, "Invalid provider name: %ls" , *NewProviderId.ToString())
241   Возвращает false
244 Если (const TSharedPtr<FNavigationToolProvider> ExistingProvider = FindToolProvider(ToolId, NewProviderId))
246   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "Provider already registered: %ls" , *NewProviderId.ToString())
248   Возвращает true
251 Объявляет — FNavigationToolExtender& This = Get();
253 Объявляет — FNavigationToolInstance* const ToolInstance = This.FindOrAddToolInstance_Internal(InSequencer);
254 Если (!ToolInstance)
256   Вызывает UE_LOGF(LogSequenceNavigator, Error, "Tool instance could not be created for provider: %ls" , *NewProviderId.ToString())
258   Возвращает true
261 Вызывает ToolInstance->Providers.Add(InProvider)
263 Если (InProvider->IsSequenceSupported(InSequencer->GetRootMovieSceneSequence()))
265   Вызывает InProvider->Activate(*ToolInstance->Instance)
267   Вызывает AddSequencerToolBarExtension(*ToolInstance)
270 Вызывает UE_LOGF(LogSequenceNavigator, Log, "Tool instance '%ls' provider '%ls' registered" , *ToolId.ToString(), *NewProviderId.ToString())
273 Вызывает This.ProvidersChangedDelegate.Broadcast(ToolId, InProvider, ENavigationToolProvidersChangeType::Add)
275 Возвращает true
```

<a id="sym-323219"></a>

## UE::SequenceNavigator::FNavigationToolExtender::UnregisterToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 278 · function

```
bool UE::SequenceNavigator::FNavigationToolExtender::UnregisterToolProvider(const FName InToolId,const FName InProviderId)
```

AST · строки 278–327

```
280 Объявляет — FNavigationToolExtender& This = Get();
282 Объявляет — FNavigationToolInstance* const ToolInstance = This.ToolInstances.Find(InToolId);
283 Если (!ToolInstance)
285   Возвращает false
288 Объявляет — bool bProviderRemoved = false;
290 Цикл — for (auto It = ToolInstance->Providers.CreateIterator(); It; ++It)
292   Объявляет — const TSharedRef<FNavigationToolProvider>& Provider = *It;
293   Если (Provider->GetIdentifier() == InProviderId)
295     Если (ToolInstance->Instance.IsValid())
297       Если (const TSharedPtr<ISequencer> Sequencer = ToolInstance->WeakSequencer.Pin())
299         Если (Provider->IsSequenceSupported(Sequencer->GetRootMovieSceneSequence()))
301           Вызывает Provider->Deactivate(*ToolInstance->Instance)
306     Вызывает UE_LOGF(LogSequenceNavigator, Log, "Provider unregistered: %ls" , *Provider->GetIdentifier().ToString())
309     Вызывает This.ProvidersChangedDelegate.Broadcast(InToolId, Provider, ENavigationToolProvidersChangeType::Remove)
311     Вызывает It.RemoveCurrent()
312     Записывает в bProviderRemoved значение true
314     Выходит из ближайшего цикла или switch — break;
318 Если (bProviderRemoved && ToolInstance->WeakSequencer.IsValid())
320   Если (!AnyProviderSupportsSequencer(InToolId, *ToolInstance->WeakSequencer.Pin()))
322     Вызывает RemoveSequencerToolBarExtension(*ToolInstance)
326 Возвращает false
```

<a id="sym-323220"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 329 · function

```
TSet<TSharedRef<FNavigationToolProvider>> * UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders(const FName InToolId)
```

AST · строки 329–336

```
331 Если (FNavigationToolInstance* const ToolInstance = Get().ToolInstances.Find(InToolId))
333   Возвращает &ToolInstance->Providers
335 Возвращает nullptr
```

<a id="sym-323221"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 338 · function

```
TSharedPtr<FNavigationToolProvider> UE::SequenceNavigator::FNavigationToolExtender::FindToolProvider(const FName InToolId,const FName InProviderId)
```

AST · строки 338–351

```
340 Если (FNavigationToolInstance* const ToolInstance = Get().ToolInstances.Find(InToolId))
342   Перебор — for (const TSharedRef<FNavigationToolProvider>& Provider : ToolInstance->Providers)
344     Если (Provider->GetIdentifier() == InProviderId)
346       Возвращает Provider
350 Возвращает nullptr
```

<a id="sym-323222"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 353 · function

```
bool UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders(const FName InToolId,TSet<TSharedRef<FNavigationToolProvider>> & OutProviders)
```

AST · строки 353–362

```
356 Если (TSet<TSharedRef<FNavigationToolProvider>>* const Providers = FindToolProviders(InToolId))
358   Вызывает OutProviders.Append(*Providers)
359   Возвращает true
361 Возвращает false
```

<a id="sym-323223"></a>

## UE::SequenceNavigator::FNavigationToolExtender::ForEachProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 364 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::ForEachProvider(const TFunction<bool (const FName InToolId,const TSharedRef<FNavigationToolProvider> & InProvider)> & InPredicate)
```

AST · строки 364–378

```
367 Перебор — for (const TPair<FName, FNavigationToolInstance>& InstancePair : Get().ToolInstances)
369   Перебор — for (const TSharedRef<FNavigationToolProvider>& Provider : InstancePair.Value.Providers)
372     Если (!InPredicate(InstancePair.Key, Provider))
374       Завершает вызов без значения
```

<a id="sym-323224"></a>

## UE::SequenceNavigator::FNavigationToolExtender::ForEachToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 380 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::ForEachToolProvider(const FName InToolId,const TFunction<bool (const TSharedRef<FNavigationToolProvider> & InProvider)> & InPredicate)
```

AST · строки 380–397

```
383 Объявляет — TSet<TSharedRef<FNavigationToolProvider>> const* Providers = Get().FindToolProviders(InToolId);
384 Если (!Providers)
386   Завершает вызов без значения
389 Перебор — for (const TSharedRef<FNavigationToolProvider>& Provider : *Providers)
392   Если (!InPredicate(Provider))
394     Завершает вызов без значения
```

<a id="sym-323225"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 399 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension(const FNavigationToolInstance & InToolInstance)
```

AST · строки 399–452

```
401 Если (!InToolInstance.Instance.IsValid() || !InToolInstance.WeakSequencer.IsValid())
403   Завершает вызов без значения
406 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("ToolMenus")))
408   Завершает вызов без значения
411 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
412 Если (!ToolMenus)
414   Завершает вызов без значения
417 Объявляет — UToolMenu* const ToolMenu = ToolMenus->ExtendMenu(TEXT("Sequencer.MainToolBar"));
418 Если (!ToolMenu)
420   Завершает вызов без значения
423 Объявляет — const FName ToolId = InToolInstance.ToolId;
425 Объявляет — FToolMenuSection& NavigationToolSection = ToolMenu->FindOrAddSection(TEXT("NavigationTool") , LOCTEXT("SequenceNavigatorSectionDisplayName", "Sequence Navigator") , FToolMenuInsert(TEXT("CurveEditor"), EToolMenuInsertType::After));
429 Вызывает NavigationToolSection.AddDynamicEntry(TEXT("NavigationTool") , FNewToolMenuSectionDelegate::CreateLambda([ToolId, ToolInstance = InToolInstance](FToolMenuSection& InSection) { USequencerToolMenuContext* const ContextObject = InSection.FindContext<USequencerToolMenuContext>(); if (!ContextObject) { return; } const TSharedPtr<ISequencer> Sequencer = ContextObject->WeakSequencer.Pin(); if (Sequencer.IsValid() && !AnyProviderSupportsSequencer(ToolId, *Sequencer.Get())) { return; } FToolMenuEntry ToggleTabVisibleEntry = FToolMenuEntry::InitToolBarButton( FNavigationToolCommands::Get().ToggleToolTabVisible, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNavigationToolStyle::Get().GetStyleSetName(), TEXT("Icon.ToolBar"))); ToggleTabVisibleEntry.SetCommandList(ToolInstance.Instance->GetBaseCommandList()); ToggleTabVisibleEntry.StyleNameOverride = TEXT("SequencerToolbar"); InSection.AddEntry(ToggleTabVisibleEntry); }))
```

<a id="sym-323226"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension::__anon904527210302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 431 · function

```
UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension::__anon904527210302(FToolMenuSection& InSection)
```

Лямбда AST · строки 431–451

```
430 Захват лямбды — [ToolId, ToolInstance = InToolInstance]
432 Объявляет — USequencerToolMenuContext* const ContextObject = InSection.FindContext<USequencerToolMenuContext>();
433 Если (!ContextObject)
435   Завершает вызов без значения
438 Объявляет — const TSharedPtr<ISequencer> Sequencer = ContextObject->WeakSequencer.Pin();
439 Если (Sequencer.IsValid() && !AnyProviderSupportsSequencer(ToolId, *Sequencer.Get()))
441   Завершает вызов без значения
444 Объявляет — FToolMenuEntry ToggleTabVisibleEntry = FToolMenuEntry::InitToolBarButton( FNavigationToolCommands::Get().ToggleToolTabVisible, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FNavigationToolStyle::Get().GetStyleSetName(), TEXT("Icon.ToolBar")));
448 Вызывает ToggleTabVisibleEntry.SetCommandList(ToolInstance.Instance->GetBaseCommandList())
449 Записывает в ToggleTabVisibleEntry.StyleNameOverride значение TEXT("SequencerToolbar")
450 Вызывает InSection.AddEntry(ToggleTabVisibleEntry)
```

<a id="sym-323227"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RemoveSequencerToolBarExtension

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 454 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::RemoveSequencerToolBarExtension(const FNavigationToolInstance & InToolInstance)
```

AST · строки 454–471

```
456 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("ToolMenus")))
458   Завершает вызов без значения
461 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
462 Если (!ToolMenus)
464   Завершает вызов без значения
467 Если (UToolMenu* const ToolMenu = ToolMenus->FindMenu(TEXT("Sequencer.MainToolBar")))
469   Вызывает ToolMenu->RemoveSection(TEXT("NavigationTool"))
```

<a id="sym-323228"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 473 · function

```
bool UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer(const FName InToolId,const ISequencer & InSequencer)
```

AST · строки 473–495

```
475 Объявляет — UMovieSceneSequence* const RootSequence = InSequencer.GetRootMovieSceneSequence();
476 Если (!RootSequence)
478   Возвращает false
481 Объявляет — bool bSupportsSequencer = false;
483 Вызывает ForEachToolProvider(InToolId, [RootSequence, &bSupportsSequencer] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (InProvider->IsSequenceSupported(RootSequence)) { bSupportsSequencer = true; return false; } return true; // Continue processing providers })
494 Возвращает bSupportsSequencer
```

<a id="sym-323229"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer::__anon904527210402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 485 · function

```
UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer::__anon904527210402(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 485–492

```
483 Захват лямбды — [RootSequence, &bSupportsSequencer]
486 Если (InProvider->IsSequenceSupported(RootSequence))
488   Записывает в bSupportsSequencer значение true
489   Возвращает false
491 Возвращает true
```

<a id="sym-323230"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOverrideIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 497 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolExtender::FindOverrideIcon(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 497–504

```
499 Если (const TSharedPtr<INavigationToolIconCustomization> CustomizationToUse = Get().GetCustomizationForItem(InItem))
501   Возвращает CustomizationToUse->GetOverrideIcon(InItem)
503 Возвращает FSlateIcon()
```

<a id="sym-323231"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RegisterOverridenIcon_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 506 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::RegisterOverridenIcon_Internal(const Sequencer::FViewModelTypeID & InItemTypeId,const TSharedRef<INavigationToolIconCustomization> & InIconCustomization)
```

AST · строки 506–516

```
508 Объявляет — FIconCustomizationKey Key;
509 Записывает в Key.ItemTypeId значение InItemTypeId.GetTypeID()
510 Записывает в Key.CustomizationSpecializationIdentifier значение InIconCustomization->GetToolItemIdentifier()
512 Если (!IconRegistry.Contains(Key))
514   Вызывает IconRegistry.Add(Key, InIconCustomization)
```

<a id="sym-323232"></a>

## UE::SequenceNavigator::FNavigationToolExtender::UnregisterOverriddenIcon_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 518 · function

```
void UE::SequenceNavigator::FNavigationToolExtender::UnregisterOverriddenIcon_Internal(const Sequencer::FViewModelTypeID & InItemTypeId,const FName & InSpecializationIdentifier)
```

AST · строки 518–525

```
520 Объявляет — FIconCustomizationKey Key;
521 Записывает в Key.ItemTypeId значение InItemTypeId.GetTypeID()
522 Записывает в Key.CustomizationSpecializationIdentifier значение InSpecializationIdentifier
524 Вызывает IconRegistry.Remove(Key)
```

<a id="sym-323233"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetCustomizationForItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolExtender.cpp, строка 527 · function

```
TSharedPtr<INavigationToolIconCustomization> UE::SequenceNavigator::FNavigationToolExtender::GetCustomizationForItem(const FNavigationToolViewModelPtr & InItem) const
```

AST · строки 527–546

```
530 Если (!InItem.IsValid())
532   Возвращает nullptr
536 Перебор — for (const TPair<FIconCustomizationKey, TSharedPtr<INavigationToolIconCustomization>>& IconCustomization : IconRegistry)
538   Если (IconCustomization.Key.ItemTypeId == InItem.AsModel()->GetTypeTable().GetTypeID() && IconCustomization.Value->HasOverrideIcon(InItem))
541     Возвращает IconCustomization.Value
545 Возвращает nullptr
```

<a id="sym-323234"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::FNavigationToolScopedSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 21 · function

```
UE::SequenceNavigator::FNavigationToolScopedSelection::FNavigationToolScopedSelection(ISequencer & InSequencer,ENavigationToolScopedSelectionPurpose InPurpose)
```

AST · строки 21–26

```
23 Инициализирует — : Sequencer(InSequencer) , Purpose(InPurpose)
25 Пустое тело функции.
```

<a id="sym-323235"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::~FNavigationToolScopedSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 28 · function

```
UE::SequenceNavigator::FNavigationToolScopedSelection::~FNavigationToolScopedSelection()
```

AST · строки 28–34

```
30 Если (Purpose == ENavigationToolScopedSelectionPurpose::Sync)
32   Вызывает SyncSelections()
```

<a id="sym-323236"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 36 · function

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(const FGuid & InObjectGuid)
```

AST · строки 36–59

```
38 Если (!ensureMsgf(Purpose == ENavigationToolScopedSelectionPurpose::Sync , TEXT("Scope is trying to Select, but it's not a Sync Scope.")))
41   Завершает вызов без значения
44 Если (!InObjectGuid.IsValid())
46   Завершает вызов без значения
49 Объявляет — const UObject* const SpawnedObject = Sequencer.FindSpawnedObjectOrTemplate(InObjectGuid);
51 Объявляет — bool bIsAlreadyInSet = false;
52 Вызывает ObjectsSet.Add(SpawnedObject, &bIsAlreadyInSet)
53 Если (bIsAlreadyInSet)
55   Завершает вызов без значения
58 Вызывает SelectedObjectGuids.Add(InObjectGuid)
```

<a id="sym-323237"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 61 · function

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneSection * const InSection)
```

AST · строки 61–82

```
63 Если (!ensureMsgf(Purpose == ENavigationToolScopedSelectionPurpose::Sync , TEXT("Scope is trying to Select, but it's not a Sync Scope.")))
66   Завершает вызов без значения
69 Если (!InSection)
71   Завершает вызов без значения
74 Объявляет — bool bIsAlreadyInSet = false;
75 Вызывает ObjectsSet.Add(InSection, &bIsAlreadyInSet)
76 Если (bIsAlreadyInSet)
78   Завершает вызов без значения
81 Вызывает SelectedSections.Add(InSection)
```

<a id="sym-323238"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 84 · function

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneTrack * const InTrack)
```

AST · строки 84–105

```
86 Если (!ensureMsgf(Purpose == ENavigationToolScopedSelectionPurpose::Sync , TEXT("Scope is trying to Select, but it's not a Sync Scope.")))
89   Завершает вызов без значения
92 Если (!InTrack)
94   Завершает вызов без значения
97 Объявляет — bool bIsAlreadyInSet = false;
98 Вызывает ObjectsSet.Add(InTrack, &bIsAlreadyInSet)
99 Если (bIsAlreadyInSet)
101   Завершает вызов без значения
104 Вызывает SelectedTracks.Add(InTrack)
```

<a id="sym-323239"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 107 · function

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneSequence * const InSequence,const int32 InMarkedFrameIndex)
```

AST · строки 107–122

```
110 Если (!ensureMsgf(Purpose == ENavigationToolScopedSelectionPurpose::Sync , TEXT("Scope is trying to Select, but it's not a Sync Scope.")))
113   Завершает вызов без значения
116 Если (!InSequence || InMarkedFrameIndex == INDEX_NONE)
118   Завершает вызов без значения
121 Вызывает SelectedMarkedFrames.FindOrAdd(InSequence).Add(InMarkedFrameIndex)
```

<a id="sym-323240"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 124 · function

```
bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(const UObject * const InObject) const
```

Возвращает результат ObjectsSet.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает ObjectsSet.Contains(InObject)
```

<a id="sym-323241"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 129 · function

```
bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(const FGuid & InObjectGuid) const
```

Возвращает результат SelectedObjectGuids.Contains с аргументами InObjectGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает SelectedObjectGuids.Contains(InObjectGuid)
```

<a id="sym-323242"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 134 · function

```
bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneSection * const InSection) const
```

Возвращает результат SelectedSections.Contains с аргументами InSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает SelectedSections.Contains(InSection)
```

<a id="sym-323243"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 139 · function

```
bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneTrack * const InTrack) const
```

Возвращает результат SelectedTracks.Contains с аргументами InTrack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает SelectedTracks.Contains(InTrack)
```

<a id="sym-323244"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 144 · function

```
bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneSequence * const InSequence,const int32 InMarkedFrameIndex) const
```

AST · строки 144–152

```
147 Если (InSequence && SelectedMarkedFrames.Contains(InSequence))
149   Возвращает SelectedMarkedFrames[InSequence].Contains(InMarkedFrameIndex)
151 Возвращает false
```

<a id="sym-323245"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::SyncSelections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 154 · function

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::SyncSelections()
```

AST · строки 154–242

```
156 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer.GetViewModel();
157 Если (!ViewModel.IsValid())
159   Завершает вызов без значения
162 Объявляет — const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
163 Если (!Selection.IsValid())
165   Завершает вызов без значения
168 Объявляет — const FViewModelPtr RootViewModel = ViewModel->GetRootModel();
169 Если (!Selection.IsValid())
171   Завершает вызов без значения
174 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
175 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
176 Объявляет — const bool bPreviouslySyncingSelection = ToolSettings->ShouldSyncSelectionToNavigationTool();
178 Если (!ModifierKeys.IsAltDown())
180   Вызывает ToolSettings->SetSyncSelectionToNavigationTool(/*bInSync=*/false, /*bInSaveConfig=*/false)
183 Объявляет — const TSharedPtr<SOutlinerView> OutlinerView = Sequencer.GetOutlinerViewWidget();
185 Вызывает Sequencer.EmptySelection()
187 Перебор — for (const FGuid& ObjectGuid : SelectedObjectGuids)
189   Если (FObjectBindingModelStorageExtension* const ObjectBindingModelStorage = RootViewModel->CastDynamic<FObjectBindingModelStorageExtension>())
191     Если (const TSharedPtr<FObjectBindingModel> ObjectBindingModel = ObjectBindingModelStorage->FindModelForObjectBinding(ObjectGuid))
193       Вызывает Selection->Outliner.Select(ObjectBindingModel)
195       Если (OutlinerView.IsValid())
197         Вызывает OutlinerView->RequestScrollIntoView(ObjectBindingModel)
203 Перебор — for (UMovieSceneTrack* const Track : SelectedTracks)
205   Если (FTrackModelStorageExtension* const TrackModelStorage = RootViewModel->CastDynamic<FTrackModelStorageExtension>())
207     Если (const TSharedPtr<FTrackModel> TrackModel = TrackModelStorage->FindModelForTrack(Track))
209       Вызывает Selection->Outliner.Select(TrackModel)
211       Если (OutlinerView.IsValid())
213         Вызывает OutlinerView->RequestScrollIntoView(TrackModel)
219 Перебор — for (UMovieSceneSection* const Section : SelectedSections)
221   Если (FSectionModelStorageExtension* const SectionModelStorage = RootViewModel->CastDynamic<FSectionModelStorageExtension>())
223     Если (const TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(Section))
225       Вызывает Selection->TrackArea.Select(SectionModel)
227       Если (const TViewModelPtr<IOutlinerExtension> LinkedOutlinerItem = SectionModel->GetLinkedOutlinerItem())
229         Если (OutlinerView.IsValid())
231           Вызывает OutlinerView->RequestScrollIntoView(LinkedOutlinerItem)
238 Если (!ModifierKeys.IsAltDown())
240   Вызывает ToolSettings->SetSyncSelectionToNavigationTool(bPreviouslySyncingSelection, /*bInSaveConfig=*/false)
```

<a id="sym-323246"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolScopedSelection.cpp, строка 244 · function

```
ISequencer & UE::SequenceNavigator::FNavigationToolScopedSelection::GetSequencer() const
```

Границы Ctags · строки 244–247

```
246 Возвращает Sequencer
```

<a id="sym-323247"></a>

## UNavigationToolSettings::UNavigationToolSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 8 · function

```
UNavigationToolSettings::UNavigationToolSettings()
```

AST · строки 8–12

```
10 Записывает в CategoryName значение TEXT("Sequencer")
11 Записывает в SectionName значение TEXT("Sequence Navigator")
```

<a id="sym-323248"></a>

## UNavigationToolSettings::OpenEditorSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 14 · function

```
void UNavigationToolSettings::OpenEditorSettings()
```

AST · строки 14–23

```
16 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
18   Если (const UNavigationToolSettings* const Settings = GetDefault<UNavigationToolSettings>())
20     Вызывает SettingsModule->ShowViewer(Settings->GetContainerName(), Settings->GetCategoryName(), Settings->GetSectionName())
```

<a id="sym-323249"></a>

## UNavigationToolSettings::ShouldUseMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 25 · function

```
bool UNavigationToolSettings::ShouldUseMutedHierarchy() const
```

AST · строки 25–28

```
27 Возвращает bUseMutedHierarchy
```

<a id="sym-323250"></a>

## UNavigationToolSettings::SetUseMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 30 · function

```
void UNavigationToolSettings::SetUseMutedHierarchy(const bool bInUseMutedHierarchy)
```

AST · строки 30–37

```
32 Если (bUseMutedHierarchy != bInUseMutedHierarchy)
34   Записывает в bUseMutedHierarchy значение bInUseMutedHierarchy
35   Вызывает SaveConfig()
```

<a id="sym-323251"></a>

## UNavigationToolSettings::ShouldAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 39 · function

```
bool UNavigationToolSettings::ShouldAutoExpandToSelection() const
```

AST · строки 39–42

```
41 Возвращает bAutoExpandToSelection
```

<a id="sym-323252"></a>

## UNavigationToolSettings::SetAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 44 · function

```
void UNavigationToolSettings::SetAutoExpandToSelection(const bool bInAutoExpandToSelection)
```

AST · строки 44–51

```
46 Если (bAutoExpandToSelection != bInAutoExpandToSelection)
48   Записывает в bAutoExpandToSelection значение bInAutoExpandToSelection
49   Вызывает SaveConfig()
```

<a id="sym-323253"></a>

## UNavigationToolSettings::ShouldAlwaysShowLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 53 · function

```
bool UNavigationToolSettings::ShouldAlwaysShowLockState() const
```

AST · строки 53–56

```
55 Возвращает bAlwaysShowLockState
```

<a id="sym-323254"></a>

## UNavigationToolSettings::SetAlwaysShowLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 58 · function

```
void UNavigationToolSettings::SetAlwaysShowLockState(const bool bInAlwaysShowLockState)
```

AST · строки 58–65

```
60 Если (bAlwaysShowLockState != bInAlwaysShowLockState)
62   Записывает в bAlwaysShowLockState значение bInAlwaysShowLockState
63   Вызывает SaveConfig()
```

<a id="sym-323255"></a>

## UNavigationToolSettings::ToggleViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 67 · function

```
void UNavigationToolSettings::ToggleViewModeSupport(ENavigationToolItemViewMode & InOutViewMode,const ENavigationToolItemViewMode InFlags)
```

AST · строки 67–77

```
69 Если (EnumHasAnyFlags(InOutViewMode, InFlags))
71   Вызывает EnumRemoveFlags(InOutViewMode, InFlags)
73 Иначе
75   Вызывает EnumAddFlags(InOutViewMode, InFlags)
```

<a id="sym-323256"></a>

## UNavigationToolSettings::ToggleItemDefaultViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 79 · function

```
void UNavigationToolSettings::ToggleItemDefaultViewModeSupport(const ENavigationToolItemViewMode InFlags)
```

Передаёт управление ToggleViewModeSupport с аргументами ItemDefaultViewMode, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает ToggleViewModeSupport(ItemDefaultViewMode, InFlags)
```

<a id="sym-323257"></a>

## UNavigationToolSettings::ToggleItemProxyViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 84 · function

```
void UNavigationToolSettings::ToggleItemProxyViewModeSupport(const ENavigationToolItemViewMode InFlags)
```

Передаёт управление ToggleViewModeSupport с аргументами ItemProxyViewMode, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ToggleViewModeSupport(ItemProxyViewMode, InFlags)
```

<a id="sym-323258"></a>

## UNavigationToolSettings::ShouldUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 89 · function

```
bool UNavigationToolSettings::ShouldUseShortNames() const
```

AST · строки 89–92

```
91 Возвращает bUseShortNames
```

<a id="sym-323259"></a>

## UNavigationToolSettings::SetUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 94 · function

```
void UNavigationToolSettings::SetUseShortNames(const bool bInUseShortNames)
```

AST · строки 94–101

```
96 Если (bUseShortNames != bInUseShortNames)
98   Записывает в bUseShortNames значение bInUseShortNames
99   Вызывает SaveConfig()
```

<a id="sym-323260"></a>

## UNavigationToolSettings::ShouldApplyDefaultColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 103 · function

```
bool UNavigationToolSettings::ShouldApplyDefaultColumnView() const
```

AST · строки 103–106

```
105 Возвращает bApplyDefaultColumnView
```

<a id="sym-323261"></a>

## UNavigationToolSettings::SetApplyDefaultColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 108 · function

```
void UNavigationToolSettings::SetApplyDefaultColumnView(const bool bInApplyDefaultColumnView)
```

AST · строки 108–115

```
110 Если (bApplyDefaultColumnView != bInApplyDefaultColumnView)
112   Записывает в bApplyDefaultColumnView значение bInApplyDefaultColumnView
113   Вызывает SaveConfig()
```

<a id="sym-323262"></a>

## UNavigationToolSettings::GetItemDefaultViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 117 · function

```
ENavigationToolItemViewMode UNavigationToolSettings::GetItemDefaultViewMode() const
```

AST · строки 117–120

```
119 Возвращает ItemDefaultViewMode
```

<a id="sym-323263"></a>

## UNavigationToolSettings::GetItemProxyViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 122 · function

```
ENavigationToolItemViewMode UNavigationToolSettings::GetItemProxyViewMode() const
```

AST · строки 122–125

```
124 Возвращает ItemProxyViewMode
```

<a id="sym-323264"></a>

## UNavigationToolSettings::FindCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 127 · function

```
FNavigationToolColumnView * UNavigationToolSettings::FindCustomColumnView(const FText & InColumnViewName)
```

AST · строки 127–137

```
129 Перебор — for (FNavigationToolColumnView& ColumnView : CustomColumnViews)
131   Если (ColumnView.ViewName.EqualTo(InColumnViewName))
133     Возвращает &ColumnView
136 Возвращает nullptr
```

<a id="sym-323265"></a>

## UNavigationToolSettings::SetBuiltInFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 139 · function

```
void UNavigationToolSettings::SetBuiltInFilterEnabled(const FName InFilterName,const bool bInEnabled)
```

AST · строки 139–163

```
141 Если (InFilterName.IsNone())
143   Завершает вызов без значения
146 Если (bInEnabled)
148   Объявляет — bool bAlreadyExists = false;
149   Вызывает EnabledBuiltInFilters.Add(InFilterName, &bAlreadyExists)
150   Если (!bAlreadyExists)
152     Вызывает SaveConfig()
155 Иначе
157   Если (EnabledBuiltInFilters.Contains(InFilterName))
159     Вызывает EnabledBuiltInFilters.Remove(InFilterName)
160     Вызывает SaveConfig()
```

<a id="sym-323266"></a>

## UNavigationToolSettings::FindOrAddFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 165 · function

```
FSequencerFilterBarConfig & UNavigationToolSettings::FindOrAddFilterBar(const FName InIdentifier,const bool bInSaveConfig)
```

Границы Ctags · строки 165–175

```
167 Объявляет — FSequencerFilterBarConfig& FilterBarSettings = FilterBars.FindOrAdd(InIdentifier);
169 Если (bInSaveConfig)
171   Вызывает SaveConfig()
174 Возвращает FilterBarSettings
```

<a id="sym-323267"></a>

## UNavigationToolSettings::FindFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 177 · function

```
FSequencerFilterBarConfig * UNavigationToolSettings::FindFilterBar(const FName InIdentifier)
```

Возвращает результат FilterBars.Find с аргументами InIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FilterBars.Find(InIdentifier)
```

<a id="sym-323268"></a>

## UNavigationToolSettings::RemoveFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 182 · function

```
bool UNavigationToolSettings::RemoveFilterBar(const FName InIdentifier)
```

AST · строки 182–193

```
184 Объявляет — const int32 RemovedCount = FilterBars.Remove(InIdentifier);
185 Объявляет — const bool bRemoveSuccess = RemovedCount > 0;
187 Если (bRemoveSuccess)
189   Вызывает SaveConfig()
192 Возвращает bRemoveSuccess
```

<a id="sym-323269"></a>

## UNavigationToolSettings::ShouldAutoExpandNodesOnFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 195 · function

```
bool UNavigationToolSettings::ShouldAutoExpandNodesOnFilterPass() const
```

AST · строки 195–198

```
197 Возвращает bAutoExpandNodesOnFilterPass
```

<a id="sym-323270"></a>

## UNavigationToolSettings::SetAutoExpandNodesOnFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 200 · function

```
void UNavigationToolSettings::SetAutoExpandNodesOnFilterPass(const bool bInAutoExpand)
```

AST · строки 200–207

```
202 Если (bAutoExpandNodesOnFilterPass != bInAutoExpand)
204   Записывает в bAutoExpandNodesOnFilterPass значение bInAutoExpand
205   Вызывает SaveConfig()
```

<a id="sym-323271"></a>

## UNavigationToolSettings::ShouldUseFilterSubmenusForCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 209 · function

```
bool UNavigationToolSettings::ShouldUseFilterSubmenusForCategories() const
```

AST · строки 209–212

```
211 Возвращает bUseFilterSubmenusForCategories
```

<a id="sym-323272"></a>

## UNavigationToolSettings::SetUseFilterSubmenusForCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 214 · function

```
void UNavigationToolSettings::SetUseFilterSubmenusForCategories(const bool bInUseFilterSubmenusForCategories)
```

AST · строки 214–221

```
216 Если (bUseFilterSubmenusForCategories != bInUseFilterSubmenusForCategories)
218   Записывает в bUseFilterSubmenusForCategories значение bInUseFilterSubmenusForCategories
219   Вызывает SaveConfig()
```

<a id="sym-323273"></a>

## UNavigationToolSettings::IsFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 223 · function

```
bool UNavigationToolSettings::IsFilterBarVisible() const
```

AST · строки 223–226

```
225 Возвращает bFilterBarVisible
```

<a id="sym-323274"></a>

## UNavigationToolSettings::SetFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 228 · function

```
void UNavigationToolSettings::SetFilterBarVisible(const bool bInVisible)
```

AST · строки 228–235

```
230 Если (bFilterBarVisible != bInVisible)
232   Записывает в bFilterBarVisible значение bInVisible
233   Вызывает SaveConfig()
```

<a id="sym-323275"></a>

## UNavigationToolSettings::GetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 237 · function

```
EFilterBarLayout UNavigationToolSettings::GetFilterBarLayout() const
```

AST · строки 237–240

```
239 Возвращает LastFilterBarLayout
```

<a id="sym-323276"></a>

## UNavigationToolSettings::SetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 242 · function

```
void UNavigationToolSettings::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

AST · строки 242–249

```
244 Если (LastFilterBarLayout != InLayout)
246   Записывает в LastFilterBarLayout значение InLayout
247   Вызывает SaveConfig()
```

<a id="sym-323277"></a>

## UNavigationToolSettings::GetLastFilterBarSizeCoefficient

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 251 · function

```
float UNavigationToolSettings::GetLastFilterBarSizeCoefficient() const
```

AST · строки 251–254

```
253 Возвращает FMath::Max<float>(LastFilterBarSizeCoefficient, 0.05f)
```

<a id="sym-323278"></a>

## UNavigationToolSettings::SetLastFilterBarSizeCoefficient

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 256 · function

```
void UNavigationToolSettings::SetLastFilterBarSizeCoefficient(const float bInSizeCoefficient,const bool bInSaveConfig)
```

AST · строки 256–267

```
258 Если (LastFilterBarSizeCoefficient != bInSizeCoefficient)
260   Записывает в LastFilterBarSizeCoefficient значение bInSizeCoefficient
262   Если (bInSaveConfig)
264     Вызывает SaveConfig()
```

<a id="sym-323279"></a>

## UNavigationToolSettings::ShouldSyncSelectionToNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 269 · function

```
bool UNavigationToolSettings::ShouldSyncSelectionToNavigationTool() const
```

AST · строки 269–272

```
271 Возвращает bSyncSelectionToNavigationTool
```

<a id="sym-323280"></a>

## UNavigationToolSettings::SetSyncSelectionToNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 274 · function

```
void UNavigationToolSettings::SetSyncSelectionToNavigationTool(const bool bInSync,const bool bInSaveConfig)
```

AST · строки 274–284

```
276 Если (bSyncSelectionToNavigationTool != bInSync)
278   Записывает в bSyncSelectionToNavigationTool значение bInSync
279   Если (bInSaveConfig)
281     Вызывает SaveConfig()
```

<a id="sym-323281"></a>

## UNavigationToolSettings::ShouldSyncSelectionToSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 286 · function

```
bool UNavigationToolSettings::ShouldSyncSelectionToSequencer() const
```

AST · строки 286–289

```
288 Возвращает bSyncSelectionToSequencer
```

<a id="sym-323282"></a>

## UNavigationToolSettings::SetSyncSelectionToSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolSettings.cpp, строка 291 · function

```
void UNavigationToolSettings::SetSyncSelectionToSequencer(const bool bInSync,const bool bInSaveConfig)
```

AST · строки 291–301

```
293 Если (bSyncSelectionToSequencer != bInSync)
295   Записывает в bSyncSelectionToSequencer значение bInSync
296   Если (bInSaveConfig)
298     Вызывает SaveConfig()
```

<a id="sym-323283"></a>

## FNavigationToolStyle::FNavigationToolStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolStyle.cpp, строка 17 · function

```
FNavigationToolStyle::FNavigationToolStyle()
```

AST · строки 17–61

```
18 Инициализирует — : FSlateStyleSet(TEXT("NavigationToolStyle"))
20 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
22 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
23 Вызывает check(Plugin.IsValid())
25 Вызывает FSlateStyleSet::SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
26 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
28 Объявляет — static const FVector2D Icon16x16(16.0f, 16.0f);
29 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
31 Вызывает Set("Icon.ToolBar", new IMAGE_BRUSH_SVG("Icons/SequenceNavigator_20", Icon20x20))
32 Вызывает Set("Icon.Tab", new IMAGE_BRUSH_SVG("Icons/SequenceNavigator_16", Icon16x16))
34 Объявляет — const FTableRowStyle& AlternatingTableRowStyle = FAppStyle::GetWidgetStyle<FTableRowStyle>(TEXT("TableView.AlternatingRow"));
35 Вызывает Set("TableViewRow", FTableRowStyle(AlternatingTableRowStyle))
37 Объявляет — FSpinBoxStyle FrameTimeSpinStyle = FAppStyle::GetWidgetStyle<FSpinBoxStyle>(TEXT("SpinBox"));
38 Записывает в FrameTimeSpinStyle.ForegroundColor значение FStyleColors::Foreground
39 Вызывает Set("SpinBox", FrameTimeSpinStyle)
41 Объявляет — FSpinBoxStyle StartTimeSpinStyle = FrameTimeSpinStyle .SetForegroundColor(FStyleColors::AccentGreen);
43 Вызывает Set("SpinBox.InTime", StartTimeSpinStyle)
45 Объявляет — FSpinBoxStyle EndTimeSpinStyle = FrameTimeSpinStyle .SetForegroundColor(FStyleColors::AccentRed);
47 Вызывает Set("SpinBox.OutTime", EndTimeSpinStyle)
49 Объявляет — FEditableTextBoxStyle NonEditableTextBoxStyle = FEditableTextBoxStyle() .SetPadding(FMargin(4.f)) .SetForegroundColor(FSlateColor::UseSubduedForeground()) .SetBackgroundImageNormal(CORE_BOX_BRUSH("Graph/CommonWidgets/TextBox", FMargin(4.0f/16.0f))) .SetBackgroundImageHovered(CORE_BOX_BRUSH("Graph/CommonWidgets/TextBox_Hovered", FMargin(4.0f/16.0f))) .SetBackgroundImageFocused(CORE_BOX_BRUSH("Graph/CommonWidgets/TextBox_Hovered", FMargin(4.0f/16.0f))) .SetBackgroundImageReadOnly(FSlateRoundedBoxBrush(FStyleColors::Background, 4.0f, FStyleColors::InputOutline, 1.0f));
56 Вызывает Set("NonEditableTextBox", NonEditableTextBoxStyle)
58 Вызывает Set("Item.Marker.Icon", new CORE_IMAGE_BRUSH_SVG("Sequencer/Marker_16", Icon16x16))
60 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-323284"></a>

## FNavigationToolStyle::~FNavigationToolStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolStyle.cpp, строка 63 · function

```
FNavigationToolStyle::~FNavigationToolStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-323285"></a>

## UE::SequenceNavigator::FNavigationToolTab::FNavigationToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 19 · function

```
UE::SequenceNavigator::FNavigationToolTab::FNavigationToolTab(INavigationTool & InOwnerTool)
```

AST · строки 19–22

```
20 Инициализирует — : OwnerTool(InOwnerTool)
21 Пустое тело функции.
```

<a id="sym-323286"></a>

## UE::SequenceNavigator::FNavigationToolTab::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 24 · function

```
void UE::SequenceNavigator::FNavigationToolTab::Init()
```

AST · строки 24–38

```
26 Записывает в bShuttingDown значение false
28 Вызывает RegisterToolTab()
30 Объявляет — USequencerSettings* const SequencerSettings = GetSequencerSettings();
31 Если (SequencerSettings && SequencerSettings->IsNavigationToolVisible())
33   Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
35     Вызывает TabManager->TryInvokeTab(NavigationToolTabId)
```

<a id="sym-323287"></a>

## UE::SequenceNavigator::FNavigationToolTab::Shutdown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 40 · function

```
void UE::SequenceNavigator::FNavigationToolTab::Shutdown()
```

AST · строки 40–46

```
42 Записывает в bShuttingDown значение true
44 Вызывает CloseToolTab()
45 Вызывает UnregisterToolTab()
```

<a id="sym-323288"></a>

## UE::SequenceNavigator::FNavigationToolTab::ShouldShowToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 48 · function

```
bool UE::SequenceNavigator::FNavigationToolTab::ShouldShowToolTab() const
```

AST · строки 48–55

```
50 Если (USequencerSettings* const SequencerSettings = GetSequencerSettings())
52   Возвращает SequencerSettings->IsNavigationToolVisible()
54 Возвращает false
```

<a id="sym-323289"></a>

## UE::SequenceNavigator::FNavigationToolTab::IsToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 57 · function

```
bool UE::SequenceNavigator::FNavigationToolTab::IsToolTabVisible() const
```

AST · строки 57–65

```
59 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
61   Объявляет — const TSharedPtr<SDockTab> LiveTab = TabManager->FindExistingLiveTab(NavigationToolTabId);
62   Возвращает LiveTab.IsValid()
64 Возвращает false
```

<a id="sym-323290"></a>

## UE::SequenceNavigator::FNavigationToolTab::ShowHideToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 67 · function

```
void UE::SequenceNavigator::FNavigationToolTab::ShowHideToolTab(const bool bInVisible)
```

AST · строки 67–80

```
69 Если (bInVisible)
71   Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
73     Вызывает TabManager->TryInvokeTab(NavigationToolTabId)
76 Иначе
78   Вызывает CloseToolTab()
```

<a id="sym-323291"></a>

## UE::SequenceNavigator::FNavigationToolTab::ToggleToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 82 · function

```
void UE::SequenceNavigator::FNavigationToolTab::ToggleToolTabVisible()
```

AST · строки 82–85

```
84 Вызывает ShowHideToolTab(!IsToolTabVisible())
```

<a id="sym-323292"></a>

## UE::SequenceNavigator::FNavigationToolTab::StaticToolTabId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 87 · function

```
FName UE::SequenceNavigator::FNavigationToolTab::StaticToolTabId(const ISequencer & InSequencer)
```

AST · строки 87–98

```
89 Объявляет — const FString DefaultTabId = TEXT("NavigationTool");
91 Если (const USequencerSettings* const SequencerSettings = InSequencer.GetSequencerSettings())
93   Объявляет — const FString TabName = DefaultTabId + TEXT(".") + SequencerSettings->GetName();
94   Возвращает *TabName
97 Возвращает *DefaultTabId
```

<a id="sym-323293"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetToolkitHost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 100 · function

```
TSharedPtr<IToolkitHost> UE::SequenceNavigator::FNavigationToolTab::GetToolkitHost() const
```

AST · строки 100–107

```
102 Если (const TSharedPtr<ISequencer> SequencerHost = OwnerTool.GetSequencer())
104   Возвращает SequencerHost->GetToolkitHost()
106 Возвращает nullptr
```

<a id="sym-323294"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetTabManager

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 109 · function

```
TSharedPtr<FTabManager> UE::SequenceNavigator::FNavigationToolTab::GetTabManager() const
```

AST · строки 109–116

```
111 Если (const TSharedPtr<IToolkitHost> ToolkitHost = GetToolkitHost())
113   Возвращает ToolkitHost->GetTabManager()
115 Возвращает nullptr
```

<a id="sym-323295"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetSequencerSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 118 · function

```
USequencerSettings * UE::SequenceNavigator::FNavigationToolTab::GetSequencerSettings() const
```

AST · строки 118–125

```
120 Если (const TSharedPtr<ISequencer> SequencerHost = OwnerTool.GetSequencer())
122   Возвращает SequencerHost->GetSequencerSettings()
124 Возвращает nullptr
```

<a id="sym-323296"></a>

## UE::SequenceNavigator::FNavigationToolTab::RegisterToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 127 · function

```
void UE::SequenceNavigator::FNavigationToolTab::RegisterToolTab()
```

AST · строки 127–157

```
129 Если (NavigationToolTabId != NAME_None)
131   Завершает вызов без значения
134 Объявляет — const TSharedPtr<ISequencer> Sequencer = OwnerTool.GetSequencer();
135 Если (!Sequencer.IsValid())
137   Завершает вызов без значения
140 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
141 Если (!TabManager.IsValid())
143   Завершает вызов без значения
146 Если (TabManager->HasTabSpawner(NavigationToolTabId))
148   Завершает вызов без значения
151 Записывает в NavigationToolTabId значение StaticToolTabId(*Sequencer)
153 Вызывает TabManager->RegisterTabSpawner(NavigationToolTabId, FOnSpawnTab::CreateSP(this, &FNavigationToolTab::SpawnToolTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .SetDisplayName(LOCTEXT("NavigationToolTab", "Sequence Nav")) .SetIcon(FSlateIcon(FNavigationToolStyle::Get().GetStyleSetName(), TEXT("Icon.Tab")))
```

<a id="sym-323297"></a>

## UE::SequenceNavigator::FNavigationToolTab::UnregisterToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 159 · function

```
void UE::SequenceNavigator::FNavigationToolTab::UnregisterToolTab()
```

AST · строки 159–165

```
161 Если (const TSharedPtr<FTabManager> TabManager = GetTabManager())
163   Вызывает TabManager->UnregisterTabSpawner(NavigationToolTabId)
```

<a id="sym-323298"></a>

## UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 167 · function

```
TSharedRef<SDockTab> UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab(const FSpawnTabArgs & InArgs)
```

AST · строки 167–200

```
169 Объявляет — const TSharedPtr<INavigationToolView> RecentToolView = OwnerTool.GetMostRecentToolView();
170 Вызывает check(RecentToolView.IsValid())
172 Объявляет — const TSharedPtr<SWidget> ToolWidget = RecentToolView->GetToolWidget();
173 Вызывает check(ToolWidget.IsValid())
175 Объявляет — const TSharedRef<SDockTab> ToolTab = SNew(SDockTab) .OnTabClosed_Lambda([this](const TSharedRef<SDockTab> InDockTab) { USequencerSettings* const Settings = GetSequencerSettings(); if (Settings && !bShuttingDown) { Settings->SetNavigationToolVisible(false); } VisibilityChangedDelegate.Broadcast(false); }) [ ToolWidget.ToSharedRef() ];
190 Если (USequencerSettings* const SequencerSettings = GetSequencerSettings())
192   Вызывает SequencerSettings->SetNavigationToolVisible(true)
195 Вызывает VisibilityChangedDelegate.Broadcast(true)
197 Вызывает OwnerTool.Refresh()
199 Возвращает ToolTab
```

<a id="sym-323299"></a>

## UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab::__anon34798b390102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 177 · function

```
UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab::__anon34798b390102(const TSharedRef<SDockTab> InDockTab)
```

Лямбда AST · строки 177–185

```
176 Захват лямбды — [this]
178 Объявляет — USequencerSettings* const Settings = GetSequencerSettings();
179 Если (Settings && !bShuttingDown)
181   Вызывает Settings->SetNavigationToolVisible(false)
184 Вызывает VisibilityChangedDelegate.Broadcast(false)
```

<a id="sym-323300"></a>

## UE::SequenceNavigator::FNavigationToolTab::CloseToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.cpp, строка 202 · function

```
void UE::SequenceNavigator::FNavigationToolTab::CloseToolTab()
```

AST · строки 202–217

```
204 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
205 Если (!TabManager.IsValid())
207   Завершает вызов без значения
210 Объявляет — const TSharedPtr<SDockTab> LiveTab = TabManager->FindExistingLiveTab(NavigationToolTabId);
211 Если (!LiveTab.IsValid())
213   Завершает вызов без значения
216 Вызывает LiveTab->RequestCloseTab()
```

<a id="sym-323301"></a>

## UE::SequenceNavigator::FNavigationToolTab::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 23 · prototype

```
UE::SequenceNavigator::FNavigationToolTab::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisibilityChanged,const bool)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibilityChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-323302"></a>

## UE::SequenceNavigator::FNavigationToolTab::StaticToolTabId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 27 · prototype

```
FName UE::SequenceNavigator::FNavigationToolTab::StaticToolTabId(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323292)

Комментарий исходника

```
@return Returns the auto generated tool instance tab id using the passed in ISequencer.
Tool tab ids are based on the sequencer instance settings name.
```

<a id="sym-323303"></a>

## UE::SequenceNavigator::FNavigationToolTab::FNavigationToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 29 · prototype

```
UE::SequenceNavigator::FNavigationToolTab::FNavigationToolTab(INavigationTool & InOwnerTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323285)

<a id="sym-323304"></a>

## UE::SequenceNavigator::FNavigationToolTab::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 31 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::Init()
```

[Разбор связанной реализации](symbols-0324.md#sym-323286)

<a id="sym-323305"></a>

## UE::SequenceNavigator::FNavigationToolTab::Shutdown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 32 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::Shutdown()
```

[Разбор связанной реализации](symbols-0324.md#sym-323287)

<a id="sym-323306"></a>

## UE::SequenceNavigator::FNavigationToolTab::ShouldShowToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 35 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTab::ShouldShowToolTab() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323288)

Комментарий исходника

```
@return True if the USequencerSettings setting for the tool instance is set to visible
```

<a id="sym-323307"></a>

## UE::SequenceNavigator::FNavigationToolTab::IsToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 38 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTab::IsToolTabVisible() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323289)

Комментарий исходника

```
@return True if the tool instance tab is visible
```

<a id="sym-323308"></a>

## UE::SequenceNavigator::FNavigationToolTab::ShowHideToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 41 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::ShowHideToolTab(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323290)

Комментарий исходника

```
Shows or hides the tool instance tab and toggles the state in the saved settings
```

<a id="sym-323309"></a>

## UE::SequenceNavigator::FNavigationToolTab::ToggleToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 43 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::ToggleToolTabVisible()
```

[Разбор связанной реализации](symbols-0324.md#sym-323291)

<a id="sym-323310"></a>

## UE::SequenceNavigator::FNavigationToolTab::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 45 · function

```
FOnVisibilityChanged & UE::SequenceNavigator::FNavigationToolTab::OnVisibilityChanged()
```

Границы Ctags · строки 45–45

```
45 Возвращает VisibilityChangedDelegate
```

<a id="sym-323311"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetToolkitHost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 48 · prototype

```
TSharedPtr<IToolkitHost> UE::SequenceNavigator::FNavigationToolTab::GetToolkitHost() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323293)

<a id="sym-323312"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetTabManager

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 49 · prototype

```
TSharedPtr<FTabManager> UE::SequenceNavigator::FNavigationToolTab::GetTabManager() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323294)

<a id="sym-323313"></a>

## UE::SequenceNavigator::FNavigationToolTab::GetSequencerSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 50 · prototype

```
USequencerSettings * UE::SequenceNavigator::FNavigationToolTab::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323295)

<a id="sym-323314"></a>

## UE::SequenceNavigator::FNavigationToolTab::RegisterToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 52 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::RegisterToolTab()
```

[Разбор связанной реализации](symbols-0324.md#sym-323296)

<a id="sym-323315"></a>

## UE::SequenceNavigator::FNavigationToolTab::UnregisterToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 53 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::UnregisterToolTab()
```

[Разбор связанной реализации](symbols-0324.md#sym-323297)

<a id="sym-323316"></a>

## UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 55 · prototype

```
TSharedRef<SDockTab> UE::SequenceNavigator::FNavigationToolTab::SpawnToolTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0324.md#sym-323298)

<a id="sym-323317"></a>

## UE::SequenceNavigator::FNavigationToolTab::CloseToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolTab.h, строка 56 · prototype

```
void UE::SequenceNavigator::FNavigationToolTab::CloseToolTab()
```

[Разбор связанной реализации](symbols-0324.md#sym-323300)

<a id="sym-323318"></a>

## UE::SequenceNavigator::FNavigationToolView::FNavigationToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 44 · function

```
UE::SequenceNavigator::FNavigationToolView::FNavigationToolView(FPrivateToken)
```

AST · строки 44–48

```
45 Инициализирует — : WeakToolSettings(GetMutableDefault<UNavigationToolSettings>()) , ItemContextMenu(MakeShared<FNavigationToolItemContextMenu>())
47 Пустое тело функции.
```

<a id="sym-323319"></a>

## UE::SequenceNavigator::FNavigationToolView::~FNavigationToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 50 · function

```
UE::SequenceNavigator::FNavigationToolView::~FNavigationToolView()
```

AST · строки 50–59

```
52 Если (UObjectInitialized())
54   Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
56     Вызывает ToolSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-323320"></a>

## UE::SequenceNavigator::FNavigationToolView::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 61 · function

```
void UE::SequenceNavigator::FNavigationToolView::Init(const TSharedRef<FNavigationTool> & InTool,const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 61–96

```
63 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool->GetSequencer();
64 Если (!Sequencer.IsValid())
66   Завершает вызов без значения
69 Записывает в WeakTool значение InTool
71 Вызывает BindCommands(InBaseCommandList)
73 Записывает в FilterBar значение MakeShared<FNavigationToolFilterBar>(*InTool)
74 Вызывает FilterBar->Init()
75 Вызывает FilterBar->BindCommands(GetBaseCommandList())
77 Объявляет — const auto IssueRebuild = [this] { if (const TSharedPtr<SNavigationToolView> ToolWidget = StaticCastSharedPtr<SNavigationToolView>(GetToolWidget())) { ToolWidget->RebuildWidget(); } };
84 Вызывает FilterBar->OnVisibilityChanged().AddSPLambda(this, [IssueRebuild](auto){ IssueRebuild(); })
85 Вызывает FilterBar->OnLayoutChanged().AddSPLambda(this, [IssueRebuild](auto){ IssueRebuild(); })
86 Вызывает FilterBar->OnActivationStateChanged().AddSPLambda(this, [IssueRebuild]{ IssueRebuild(); })
88 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
90   Вызывает ToolSettings->OnSettingChanged().AddSP(this, &FNavigationToolView::OnToolSettingsChanged)
93 Записывает в ToolViewWidget значение SNew(SNavigationToolView, SharedThis(this))
95 Вызывает UpdateRecentViews()
```

<a id="sym-323321"></a>

## UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 78 · function

```
UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0102
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [this]
79 Если (const TSharedPtr<SNavigationToolView> ToolWidget = StaticCastSharedPtr<SNavigationToolView>(GetToolWidget()))
81   Вызывает ToolWidget->RebuildWidget()
```

<a id="sym-323322"></a>

## UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 84 · function

```
UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0202(auto)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [IssueRebuild]
84 Вызывает IssueRebuild()
```

<a id="sym-323323"></a>

## UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 85 · function

```
UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0302(auto)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [IssueRebuild]
85 Вызывает IssueRebuild()
```

<a id="sym-323324"></a>

## UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 86 · function

```
UE::SequenceNavigator::FNavigationToolView::Init::__anon100bb1dd0402
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [IssueRebuild]
86 Вызывает IssueRebuild()
```

<a id="sym-323325"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 98 · function

```
void UE::SequenceNavigator::FNavigationToolView::CreateColumns(const TSharedRef<FNavigationToolProvider> & InProvider)
```

AST · строки 98–125

```
100 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
101 Если (!Tool.IsValid())
103   Завершает вызов без значения
106 Объявляет — FNavigationToolColumnExtender ColumnExtender;
107 Вызывает InProvider->OnExtendColumns(ColumnExtender)
110 Объявляет — const TArray<TSharedPtr<FNavigationToolColumn>>& ColumnsToAdd = ColumnExtender.GetColumns();
112 Перебор — for (const TSharedPtr<FNavigationToolColumn>& Column : ColumnsToAdd)
114   Объявляет — const FName ColumnId = Column->GetColumnId();
115   Если (!Columns.Contains(ColumnId))
117     Вызывает Columns.Add(ColumnId, Column)
121 Если (ToolViewWidget.IsValid())
123   Вызывает ToolViewWidget->ReconstructColumns()
```

<a id="sym-323326"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateDefaultColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 127 · function

```
void UE::SequenceNavigator::FNavigationToolView::CreateDefaultColumnViews(const TSharedRef<FNavigationToolProvider> & InProvider)
```

AST · строки 127–134

```
129 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
131   Вызывает InProvider->OnExtendColumnViews(ToolSettings->GetCustomColumnViews())
132   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-323327"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateInstance

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 136 · function

```
TSharedRef<FNavigationToolView> UE::SequenceNavigator::FNavigationToolView::CreateInstance(const int32 InToolViewId,const TSharedRef<FNavigationTool> & InTool,const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 136–144

```
140 Объявляет — const TSharedRef<FNavigationToolView> Instance = MakeShared<FNavigationToolView>(FPrivateToken{});
141 Записывает в Instance->ToolViewId значение InToolViewId
142 Вызывает Instance->Init(InTool, InBaseCommandList)
143 Возвращает Instance
```

<a id="sym-323328"></a>

## UE::SequenceNavigator::FNavigationToolView::PostLoad

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 146 · function

```
void UE::SequenceNavigator::FNavigationToolView::PostLoad()
```

AST · строки 146–152

```
148 Если (ToolViewWidget.IsValid())
150   Вызывает ToolViewWidget->ReconstructColumns()
```

<a id="sym-323329"></a>

## UE::SequenceNavigator::FNavigationToolView::OnToolSettingsChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 154 · function

```
void UE::SequenceNavigator::FNavigationToolView::OnToolSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление RefreshTool с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает RefreshTool(false)
```

<a id="sym-323330"></a>

## UE::SequenceNavigator::FNavigationToolView::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 159 · function

```
void UE::SequenceNavigator::FNavigationToolView::Tick(const float InDeltaTime)
```

AST · строки 159–193

```
161 Если (bRefreshRequested)
163   Записывает в bRefreshRequested значение false
164   Вызывает Refresh()
167 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Pair : Columns)
169   Если (const TSharedPtr<INavigationToolColumn>& Column = Pair.Value)
171     Вызывает Column->Tick(InDeltaTime)
176 Если (bRenamingItems && WeakItemsRemainingRename.Num() > 0 && !WeakCurrentItemRenaming.Pin().IsValid())
178   Записывает в WeakCurrentItemRenaming значение WeakItemsRemainingRename[0]
179   Вызывает WeakItemsRemainingRename.RemoveAt(0)
181   Если (const FNavigationToolViewModelPtr CurrentItemRenaming = WeakCurrentItemRenaming.Pin())
183     Вызывает CurrentItemRenaming->OnRenameAction().AddSP(this, &FNavigationToolView::OnItemRenameAction)
184     Вызывает CurrentItemRenaming->OnRenameAction().Broadcast(ENavigationToolRenameAction::Requested, SharedThis(this))
188 Если (bRequestedRename)
190   Записывает в bRequestedRename значение false
191   Вызывает RenameSelected()
```

<a id="sym-323331"></a>

## UE::SequenceNavigator::FNavigationToolView::BindCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 195 · function

```
void UE::SequenceNavigator::FNavigationToolView::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 195–290

```
197 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
198 Объявляет — const FNavigationToolCommands& ToolCommands = FNavigationToolCommands::Get();
200 Записывает в ViewCommandList значение MakeShared<FUICommandList>()
202 Если (InBaseCommandList.IsValid())
204   Вызывает InBaseCommandList->Append(ViewCommandList.ToSharedRef())
207 Вызывает ViewCommandList->MapAction(ToolCommands.OpenToolSettings , FExecuteAction::CreateStatic(&UNavigationToolSettings::OpenEditorSettings))
210 Вызывает ViewCommandList->MapAction(ToolCommands.Refresh , FExecuteAction::CreateSP(this, &FNavigationToolView::RefreshTool, true))
213 Вызывает ViewCommandList->MapAction(GenericCommands.Rename , FExecuteAction::CreateSP(this, &FNavigationToolView::RenameSelected) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanRenameSelected))
217 Вызывает ViewCommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FNavigationToolView::DeleteSelected) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanDeleteSelected))
221 Вызывает ViewCommandList->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FNavigationToolView::DuplicateSelected) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanDuplicateSelected))
225 Вызывает ViewCommandList->MapAction(ToolCommands.SelectAllChildren , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectChildren, true) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectChildren))
229 Вызывает ViewCommandList->MapAction(ToolCommands.SelectImmediateChildren , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectChildren, false) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectChildren))
233 Вызывает ViewCommandList->MapAction(ToolCommands.SelectParent , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectParent) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectParent))
237 Вызывает ViewCommandList->MapAction(ToolCommands.SelectFirstChild , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectFirstChild) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectFirstChild))
241 Вызывает ViewCommandList->MapAction(ToolCommands.SelectNextSibling , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectSibling, +1) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectSibling))
245 Вызывает ViewCommandList->MapAction(ToolCommands.SelectPreviousSibling , FExecuteAction::CreateSP(this, &FNavigationToolView::SelectSibling, -1) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanSelectSibling))
249 Вызывает ViewCommandList->MapAction(ToolCommands.ExpandAll , FExecuteAction::CreateSP(this, &FNavigationToolView::ExpandAll) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanExpandAll))
253 Вызывает ViewCommandList->MapAction(ToolCommands.CollapseAll , FExecuteAction::CreateSP(this, &FNavigationToolView::CollapseAll) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanCollapseAll))
257 Вызывает ViewCommandList->MapAction(ToolCommands.ScrollNextSelectionIntoView , FExecuteAction::CreateSP(this, &FNavigationToolView::ScrollNextIntoView) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanScrollNextIntoView))
261 Вызывает ViewCommandList->MapAction(ToolCommands.ToggleMutedHierarchy , FExecuteAction::CreateSP(this, &FNavigationToolView::ToggleMutedHierarchy) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanToggleMutedHierarchy) , FIsActionChecked::CreateSP(this, &FNavigationToolView::IsMutedHierarchyActive))
266 Вызывает ViewCommandList->MapAction(ToolCommands.ToggleAutoExpandToSelection , FExecuteAction::CreateSP(this, &FNavigationToolView::ToggleAutoExpandToSelection) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanToggleAutoExpandToSelection) , FIsActionChecked::CreateSP(this, &FNavigationToolView::ShouldAutoExpandToSelection))
271 Вызывает ViewCommandList->MapAction(ToolCommands.ToggleShortNames , FExecuteAction::CreateSP(this, &FNavigationToolView::ToggleUseShortNames) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanToggleUseShortNames) , FIsActionChecked::CreateSP(this, &FNavigationToolView::ShouldUseShortNames))
276 Вызывает ViewCommandList->MapAction(ToolCommands.ResetVisibleColumnSizes , FExecuteAction::CreateSP(this, &FNavigationToolView::ResetVisibleColumnSizes) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanResetAllColumnSizes))
280 Вызывает ViewCommandList->MapAction(ToolCommands.SaveCurrentColumnView , FExecuteAction::CreateSP(this, &FNavigationToolView::SaveNewCustomColumnView))
283 Вызывает ViewCommandList->MapAction(ToolCommands.FocusSingleSelection , FExecuteAction::CreateSP(this, &FNavigationToolView::FocusSingleSelection) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanFocusSingleSelection))
287 Вызывает ViewCommandList->MapAction(ToolCommands.FocusInContentBrowser , FExecuteAction::CreateSP(this, &FNavigationToolView::FocusInContentBrowser) , FCanExecuteAction::CreateSP(this, &FNavigationToolView::CanFocusInContentBrowser))
```

<a id="sym-323332"></a>

## UE::SequenceNavigator::FNavigationToolView::GetBaseCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 292 · function

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationToolView::GetBaseCommandList() const
```

AST · строки 292–299

```
294 Если (const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin())
296   Возвращает Tool->GetBaseCommandList()
298 Возвращает nullptr
```

<a id="sym-323333"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateRecentViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 301 · function

```
void UE::SequenceNavigator::FNavigationToolView::UpdateRecentViews()
```

AST · строки 301–307

```
303 Если (const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin())
305   Вызывает Tool->UpdateRecentToolViews(ToolViewId)
```

<a id="sym-323334"></a>

## UE::SequenceNavigator::FNavigationToolView::IsMostRecentToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 309 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsMostRecentToolView() const
```

AST · строки 309–312

```
311 Возвращает WeakTool.IsValid() && WeakTool.Pin()->GetMostRecentToolView().Get() == this
```

<a id="sym-323335"></a>

## UE::SequenceNavigator::FNavigationToolView::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 314 · function

```
TSharedPtr<ISequencer> UE::SequenceNavigator::FNavigationToolView::GetSequencer() const
```

AST · строки 314–321

```
316 Если (const TSharedPtr<INavigationTool> Tool = GetOwnerTool())
318   Возвращает Tool->GetSequencer()
320 Возвращает nullptr
```

<a id="sym-323336"></a>

## UE::SequenceNavigator::FNavigationToolView::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 323 · function

```
TSharedPtr<INavigationTool> UE::SequenceNavigator::FNavigationToolView::GetOwnerTool() const
```

Возвращает результат WeakTool.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает WeakTool.Pin()
```

<a id="sym-323337"></a>

## UE::SequenceNavigator::FNavigationToolView::GetToolWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 328 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FNavigationToolView::GetToolWidget() const
```

AST · строки 328–331

```
330 Возвращает ToolViewWidget
```

<a id="sym-323338"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateItemContextMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 333 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FNavigationToolView::CreateItemContextMenu()
```

AST · строки 333–336

```
335 Возвращает ItemContextMenu->CreateMenu(SharedThis(this), WeakSelectedItems)
```

<a id="sym-323339"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 338 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowColumnByDefault(const TSharedPtr<INavigationToolColumn> & InColumn) const
```

AST · строки 338–356

```
340 Если (!InColumn.IsValid())
342   Возвращает false
345 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
346 Если (!Tool.IsValid())
348   Возвращает false
351 Объявляет — bool bShouldShow = IsColumnVisible(InColumn);
353 Обновляет bShouldShow операцией |= с InColumn->ShouldShowColumnByDefault()
355 Возвращает bShouldShow
```

<a id="sym-323340"></a>

## UE::SequenceNavigator::FNavigationToolView::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 358 · function

```
void UE::SequenceNavigator::FNavigationToolView::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bRefreshRequested значение true
```

<a id="sym-323341"></a>

## UE::SequenceNavigator::FNavigationToolView::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 363 · function

```
void UE::SequenceNavigator::FNavigationToolView::Refresh()
```

AST · строки 363–381

```
368 Записывает в bFilterUpdateRequested значение true
369 Вызывает UpdateFilters()
371 Вызывает UpdateRootVisibleItems()
373 Вызывает UpdateItemExpansions()
375 Если (ToolViewWidget.IsValid())
377   Вызывает ToolViewWidget->RequestTreeRefresh()
380 Вызывает OnToolViewRefreshed.Broadcast()
```

<a id="sym-323342"></a>

## UE::SequenceNavigator::FNavigationToolView::SetKeyboardFocus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 383 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetKeyboardFocus()
```

AST · строки 383–389

```
385 Если (ToolViewWidget.IsValid())
387   Вызывает ToolViewWidget->SetKeyboardFocus()
```

<a id="sym-323343"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateRootVisibleItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 391 · function

```
void UE::SequenceNavigator::FNavigationToolView::UpdateRootVisibleItems()
```

AST · строки 391–400

```
393 Вызывает WeakRootVisibleItems.Reset()
394 Вызывает WeakReadOnlyItems.Reset()
396 Если (WeakTool.IsValid())
398   Вызывает GetChildrenOfItem(WeakTool.Pin()->GetTreeRoot(), WeakRootVisibleItems)
```

<a id="sym-323344"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 402 · function

```
void UE::SequenceNavigator::FNavigationToolView::UpdateItemExpansions()
```

AST · строки 402–463

```
404 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakRootVisibleItem : WeakRootVisibleItems)
406   Объявляет — const FNavigationToolViewModelPtr RootVisibleItem = WeakRootVisibleItem.Pin();
407   Если (!RootVisibleItem.IsValid())
409     Переходит к следующей итерации — continue;
412   Перебор — for (const FNavigationToolViewModelPtr& Item : RootVisibleItem.AsModel()->GetDescendantsOfType<INavigationToolItem>())
414     Объявляет — const ENavigationToolItemFlags ItemFlags = GetViewItemFlags(Item);
415     Объявляет — const bool bHasExpandedFlag = EnumHasAnyFlags(ItemFlags, ENavigationToolItemFlags::Expanded);
416     Вызывает SetItemExpansion(Item, bHasExpandedFlag)
420 Если (ToolViewWidget.IsValid())
422   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakRootVisibleItem : WeakRootVisibleItems)
424     Объявляет — const FNavigationToolViewModelPtr RootVisibleItem = WeakRootVisibleItem.Pin();
425     Если (!RootVisibleItem.IsValid())
427       Переходит к следующей итерации — continue;
430     Перебор — for (const FNavigationToolViewModelPtr& Item : RootVisibleItem.AsModel()->GetDescendantsOfType<INavigationToolItem>())
432       Вызывает ToolViewWidget->UpdateItemExpansions(Item)
```

<a id="sym-323345"></a>

## UE::SequenceNavigator::FNavigationToolView::NotifyObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 465 · function

```
void UE::SequenceNavigator::FNavigationToolView::NotifyObjectsReplaced()
```

AST · строки 465–471

```
467 Если (ToolViewWidget.IsValid())
469   Вызывает ToolViewWidget->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-323346"></a>

## UE::SequenceNavigator::FNavigationToolView::GetRootItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 473 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolView::GetRootItem() const
```

AST · строки 473–480

```
475 Если (WeakTool.IsValid())
477   Возвращает WeakTool.Pin()->GetTreeRoot().Pin()
479 Возвращает nullptr
```

<a id="sym-323347"></a>

## UE::SequenceNavigator::FNavigationToolView::GetRootVisibleItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 482 · function

```
const TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::FNavigationToolView::GetRootVisibleItems() const
```

Границы Ctags · строки 482–485

```
484 Возвращает WeakRootVisibleItems
```

<a id="sym-323348"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveViewItemFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 487 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveViewItemFlags(const FNavigationToolViewModelWeakPtr & InWeakItem,const ENavigationToolItemFlags InFlags)
```

AST · строки 487–529

```
490 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
491 Если (!Item.IsValid())
493   Завершает вызов без значения
496 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = Item->GetProvider();
497 Если (!Provider.IsValid())
499   Завершает вызов без значения
502 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
503 Если (!Tool.IsValid())
505   Завершает вызов без значения
508 Объявляет — FNavigationToolSaveState* const SaveState = Provider->GetSaveState(*Tool);
509 Если (!SaveState)
511   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "SaveViewItemFlags(): Save state is NULL!")
512   Завершает вызов без значения
515 Если (!SaveState->ToolViewSaveStates.IsValidIndex(ToolViewId))
517   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "SaveViewItemFlags(): Invalid tool view Id: %d", ToolViewId)
518   Завершает вызов без значения
521 Если (InFlags == ENavigationToolItemFlags::None)
523   Вызывает SaveState->ToolViewSaveStates[ToolViewId].ViewItemFlags.Remove(Item->GetItemId().GetStringId())
525 Иначе
527   Вызывает SaveState->ToolViewSaveStates[ToolViewId].ViewItemFlags.Add(Item->GetItemId().GetStringId(), InFlags)
```

<a id="sym-323349"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewItemFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 531 · function

```
ENavigationToolItemFlags UE::SequenceNavigator::FNavigationToolView::GetViewItemFlags(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

AST · строки 531–563

```
533 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
534 Если (!Item.IsValid())
536   Возвращает ENavigationToolItemFlags::None
539 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = Item->GetProvider();
540 Если (!Provider.IsValid())
542   Возвращает ENavigationToolItemFlags::None
545 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
546 Если (!Tool.IsValid())
548   Возвращает ENavigationToolItemFlags::None
551 Объявляет — FNavigationToolViewSaveState* const ViewSaveState = Provider->GetViewSaveState(*Tool, ToolViewId);
552 Если (!ViewSaveState)
554   Возвращает ENavigationToolItemFlags::None
557 Если (const ENavigationToolItemFlags* const OverrideFlags = ViewSaveState->ViewItemFlags.Find(Item->GetItemId().GetStringId()))
559   Возвращает *OverrideFlags
562 Возвращает ENavigationToolItemFlags::None
```

<a id="sym-323350"></a>

## UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 565 · function

```
void UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren) const
```

AST · строки 565–570

```
568 Объявляет — static const TSet<FNavigationToolViewModelWeakPtr> EmptySet;
569 Вызывает GetChildrenOfItem(InWeakItem, OutWeakChildren, ENavigationToolItemViewMode::ItemTree, EmptySet)
```

<a id="sym-323351"></a>

## UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 572 · function

```
void UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const ENavigationToolItemViewMode InViewMode,const TSet<FNavigationToolViewModelWeakPtr> & InWeakRecursionDisallowedItems) const
```

AST · строки 572–637

```
577 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
578 Если (!Item.IsValid())
580   Завершает вызов без значения
583 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = Item->GetProvider();
584 Если (!Provider.IsValid() && Item->GetItemId() != FNavigationToolItemId::RootId)
586   Вызывает UE_LOGF(LogTemp, Warning, "Sequence Navigator Item Id \"%ls\" has no provider, but is a root item!" , *Item->GetItemId().GetStringId())
588   Завершает вызов без значения
591 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChildItem : Item->GetChildren())
593   Если (!WeakChildItem.Pin().IsValid())
595     Переходит к следующей итерации — continue;
598   Если (ShouldShowItem(WeakChildItem, true, InViewMode))
601     Вызывает OutWeakChildren.Add(WeakChildItem)
603   Иначе
603     Если (!InWeakRecursionDisallowedItems.Contains(WeakChildItem))
605       Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakGrandChildren;
609       Объявляет — const bool bShouldUseMutedHierarchy = WeakToolSettings.IsValid() ? WeakToolSettings.Get()->ShouldUseMutedHierarchy() : false;
610       Объявляет — const bool bShouldShowItemWithoutFilters = ShouldShowItem(WeakChildItem, false, InViewMode);
611       Объявляет — const bool bShouldMuteItem = bShouldUseMutedHierarchy && bShouldShowItemWithoutFilters;
616       Объявляет — const ENavigationToolItemViewMode ViewModeToUse = bShouldMuteItem ? ENavigationToolItemViewMode::All : InViewMode;
618       Вызывает GetChildrenOfItem(WeakChildItem, WeakGrandChildren, ViewModeToUse, InWeakRecursionDisallowedItems)
620       Если (!WeakGrandChildren.IsEmpty())
622         Если (bShouldMuteItem)
624           Вызывает WeakReadOnlyItems.Add(WeakChildItem)
625           Вызывает OutWeakChildren.Add(WeakChildItem)
627         Иначе
631           Вызывает ensure(ViewModeToUse == InViewMode)
632           Вызывает OutWeakChildren.Append(WeakGrandChildren)
```

<a id="sym-323352"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemBrushColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 639 · function

```
FLinearColor UE::SequenceNavigator::FNavigationToolView::GetItemBrushColor(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 639–657

```
641 Если (InItem.IsValid())
643   Объявляет — FLinearColor OutColor = InItem->GetItemTintColor();
647   Если (WeakSortedSelectedItems.IsValidIndex(NextSelectedItemIntoView) && WeakSortedSelectedItems[NextSelectedItemIntoView] != InItem)
650     Обновляет OutColor.A операцией *= с 0.5f
653   Возвращает OutColor
656 Возвращает FStyleColors::White.GetSpecifiedColor()
```

<a id="sym-323353"></a>

## UE::SequenceNavigator::FNavigationToolView::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 659 · function

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::FNavigationToolView::GetSelectedItems() const
```

AST · строки 659–662

```
661 Возвращает WeakSelectedItems
```

<a id="sym-323354"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewSelectedItemCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 664 · function

```
int32 UE::SequenceNavigator::FNavigationToolView::GetViewSelectedItemCount() const
```

Возвращает результат WeakSelectedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает WeakSelectedItems.Num()
```

<a id="sym-323355"></a>

## UE::SequenceNavigator::FNavigationToolView::CalculateVisibleItemCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 669 · function

```
int32 UE::SequenceNavigator::FNavigationToolView::CalculateVisibleItemCount() const
```

AST · строки 669–692

```
671 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakRemainingItems = WeakRootVisibleItems;
673 Объявляет — int32 VisibleItemCount = WeakRemainingItems.Num();
675 Цикл с условием — while (WeakRemainingItems.Num() > 0)
677   Если (const FNavigationToolViewModelPtr Item = WeakRemainingItems.Pop().Pin())
679     Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildItems;
680     Вызывает GetChildrenOfItem(Item, WeakChildItems)
682     Обновляет VisibleItemCount операцией += с WeakChildItems.Num()
684     Вызывает WeakRemainingItems.Append(MoveTemp(WeakChildItems))
689 Обновляет VisibleItemCount операцией -= с WeakReadOnlyItems.Num()
691 Возвращает VisibleItemCount
```

<a id="sym-323356"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 694 · function

```
void UE::SequenceNavigator::FNavigationToolView::SelectItems(TArray<FNavigationToolViewModelWeakPtr> InWeakItems,const ENavigationToolItemSelectionFlags InFlags)
```

AST · строки 694–751

```
697 Объявляет — const TSet<FNavigationToolViewModelWeakPtr> WeakItemSet(InWeakItems);
699 Объявляет — TSet<FNavigationToolViewModelWeakPtr> WeakSeenItems;
700 Вызывает WeakSeenItems.Reserve(InWeakItems.Num())
716 Если (EnumHasAnyFlags(InFlags, ENavigationToolItemSelectionFlags::IncludeChildren))
718   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakRemainingChildItems(InWeakItems);
719   Цикл с условием — while (WeakRemainingChildItems.Num() > 0)
721     Если (FNavigationToolViewModelPtr ChildItem = WeakRemainingChildItems.Pop().Pin())
723       Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren;
724       Вызывает GetChildrenOfItem(ChildItem, WeakChildren)
726       Вызывает InWeakItems.Append(WeakChildren)
727       Вызывает WeakRemainingChildItems.Append(WeakChildren)
732 Если (EnumHasAnyFlags(InFlags, ENavigationToolItemSelectionFlags::AppendToCurrentSelection))
735   Вызывает WeakSelectedItems.RemoveAll([&WeakSeenItems](const FNavigationToolViewModelWeakPtr& InWeakItem) { return WeakSeenItems.Contains(InWeakItem); })
739   Объявляет — TArray<FNavigationToolViewModelWeakPtr> Items = MoveTemp(WeakSelectedItems);
740   Вызывает Items.Append(MoveTemp(InWeakItems))
741   Записывает в InWeakItems значение MoveTemp(Items)
744 Если (!InWeakItems.IsEmpty() && EnumHasAnyFlags(InFlags, ENavigationToolItemSelectionFlags::ScrollIntoView))
746   Вызывает ScrollItemIntoView(InWeakItems[0])
749 Объявляет — const bool bSignalSelectionChange = EnumHasAnyFlags(InFlags, ENavigationToolItemSelectionFlags::SignalSelectionChange);
750 Вызывает SetItemSelectionImpl(MoveTemp(InWeakItems), bSignalSelectionChange)
```

<a id="sym-323357"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectItems::__anon100bb1dd0502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 736 · function

```
UE::SequenceNavigator::FNavigationToolView::SelectItems::__anon100bb1dd0502(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — [&WeakSeenItems]
737 Возвращает WeakSeenItems.Contains(InWeakItem)
```

<a id="sym-323358"></a>

## UE::SequenceNavigator::FNavigationToolView::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 753 · function

```
void UE::SequenceNavigator::FNavigationToolView::ClearItemSelection(const bool bInSignalSelectionChange)
```

Передаёт управление SetItemSelectionImpl с аргументами {}, bInSignalSelectionChange. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает SetItemSelectionImpl({}, bInSignalSelectionChange)
```

<a id="sym-323359"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemSelectionImpl

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 758 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetItemSelectionImpl(TArray<FNavigationToolViewModelWeakPtr> && InWeakItems,const bool bInSignalSelectionChange)
```

AST · строки 758–780

```
768 Записывает в WeakSelectedItems значение MoveTemp(InWeakItems)
770 Если (ToolViewWidget.IsValid())
772   Вызывает ToolViewWidget->SetItemSelection(WeakSelectedItems, bInSignalSelectionChange)
774 Иначе
774   Если (bInSignalSelectionChange)
776     Вызывает NotifyItemSelectionChanged(WeakSelectedItems, nullptr, true)
779 Вызывает Refresh()
```

<a id="sym-323360"></a>

## UE::SequenceNavigator::FNavigationToolView::NotifyItemSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 782 · function

```
void UE::SequenceNavigator::FNavigationToolView::NotifyItemSelectionChanged(const TArray<FNavigationToolViewModelWeakPtr> & InWeakSelectedItems,const FNavigationToolViewModelPtr & InItem,const bool bInUpdateModeTools)
```

AST · строки 782–817

```
786 Если (bSyncingItemSelection)
788   Завершает вызов без значения
790 Объявляет — TGuardValue<bool> Guard(bSyncingItemSelection, true);
792 Записывает в WeakSelectedItems значение InWeakSelectedItems
793 Записывает в WeakSortedSelectedItems значение InWeakSelectedItems
794 Записывает в NextSelectedItemIntoView значение -1
796 Вызывает FNavigationTool::SortItems(WeakSortedSelectedItems)
799 Если (bRenamingItems && InItem.IsValid() && InItem != WeakCurrentItemRenaming)
801   Записывает в bRequestedRename значение true
804 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
805 Если (bInUpdateModeTools && Tool.IsValid())
807   Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
809     Если (ToolSettings->ShouldSyncSelectionToSequencer())
811       Вызывает Tool->SyncSequencerSelection(WeakSelectedItems)
815   Вызывает Tool->SelectItems(WeakSelectedItems, ENavigationToolItemSelectionFlags::None)
```

<a id="sym-323361"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 819 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemReadOnly(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Возвращает результат WeakReadOnlyItems.Contains с аргументами InWeakItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает WeakReadOnlyItems.Contains(InWeakItem)
```

<a id="sym-323362"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 824 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectItem(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

AST · строки 824–829

```
826 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
827 Объявляет — const bool bIsSelectable = Item.IsValid() && Item->IsSelectable();
828 Возвращает bIsSelectable && !IsItemReadOnly(InWeakItem)
```

<a id="sym-323363"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 831 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemSelected(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Возвращает результат WeakSelectedItems.Contains с аргументами InWeakItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает WeakSelectedItems.Contains(InWeakItem)
```

<a id="sym-323364"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 836 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemExpanded(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInUseFilter) const
```

AST · строки 836–852

```
841 Если (!ShouldShowItem(InWeakItem, bInUseFilter, ENavigationToolItemViewMode::ItemTree))
843   Возвращает false
846 Если (ToolViewWidget.IsValid())
848   Возвращает ToolViewWidget->IsItemExpanded(InWeakItem)
851 Возвращает false
```

<a id="sym-323365"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 854 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetItemExpansion(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand,const bool bInUseFilter)
```

AST · строки 854–873

```
860 Если (!ShouldShowItem(InWeakItem, bInUseFilter, ENavigationToolItemViewMode::ItemTree))
862   Завершает вызов без значения
865 Если (ToolViewWidget.IsValid())
867   Вызывает ToolViewWidget->SetItemExpansion(InWeakItem, bInExpand)
869 Иначе
871   Вызывает OnItemExpansionChanged(InWeakItem, bInExpand)
```

<a id="sym-323366"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemExpansionRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 875 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetItemExpansionRecursive(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInExpand)
```

AST · строки 875–889

```
877 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
878 Если (!Item.IsValid())
880   Завершает вызов без значения
883 Вызывает SetItemExpansion(InWeakItem, bInExpand, false)
885 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChildItem : Item->GetChildren())
887   Вызывает SetItemExpansionRecursive(WeakChildItem, bInExpand)
```

<a id="sym-323367"></a>

## UE::SequenceNavigator::FNavigationToolView::SetParentItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 891 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetParentItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand)
```

AST · строки 891–917

```
893 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
894 Если (!Item.IsValid())
896   Завершает вызов без значения
899 Объявляет — TArray<FNavigationToolViewModelPtr> ItemsToExpand;
902 Объявляет — FNavigationToolViewModelPtr ParentItem = Item->GetParent();
903 Цикл с условием — while (ParentItem.IsValid())
905   Если (!ParentItem->CanAutoExpand())
907     Завершает вызов без значения
909   Вызывает ItemsToExpand.Add(ParentItem)
910   Записывает в ParentItem значение ParentItem->GetParent()
913 Перебор — for (const FNavigationToolViewModelPtr& ItemToExpand : ItemsToExpand)
915   Вызывает SetItemExpansion(ItemToExpand, bInExpand)
```

<a id="sym-323368"></a>

## UE::SequenceNavigator::FNavigationToolView::OnItemExpansionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 919 · function

```
void UE::SequenceNavigator::FNavigationToolView::OnItemExpansionChanged(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInIsExpanded)
```

AST · строки 919–946

```
921 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
922 Если (!Item.IsValid())
924   Завершает вызов без значения
927 Объявляет — const ENavigationToolItemFlags CurrentFlags = GetViewItemFlags(InWeakItem);
929 Объявляет — ENavigationToolItemFlags TargetFlags = CurrentFlags;
931 Если (bInIsExpanded)
933   Обновляет TargetFlags операцией |= с ENavigationToolItemFlags::Expanded
935 Иначе
937   Обновляет TargetFlags операцией &= с ~ENavigationToolItemFlags::Expanded
940 Вызывает SaveViewItemFlags(InWeakItem, TargetFlags)
942 Если (CurrentFlags != TargetFlags)
944   Вызывает Item->OnExpansionChanged().Broadcast(SharedThis(this), bInIsExpanded)
```

<a id="sym-323369"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 948 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowItem(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInUseFilters,const ENavigationToolItemViewMode InViewMode) const
```

AST · строки 948–1038

```
951 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
952 Если (!Item.IsValid())
954   Возвращает false
957 Если (Item.AsModel()->IsA<FNavigationToolTreeRoot>())
959   Возвращает true
962 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
963 Если (!Tool.IsValid())
965   Возвращает false
968 Если (!Item->IsAllowedInTool())
971   Возвращает false
974 Если (!Item->IsViewModeSupported(InViewMode, *this))
977   Возвращает false
981 Объявляет — bool bProviderShouldHideItem = false;
982 Вызывает Tool->ForEachProvider([&bProviderShouldHideItem, &Item] (const TSharedRef<FNavigationToolProvider>& InToolProvider) { if (InToolProvider->ShouldHideItem(Item)) { bProviderShouldHideItem = true; return false; } return true; })
992 Если (bProviderShouldHideItem)
995   Возвращает false
1000 Если (!Item.AsModel()->IsA<FNavigationToolItemProxy>())
1002   Объявляет — FNavigationToolViewModelPtr ItemParent = Item->GetParent();
1003   Цикл с условием — while (ItemParent.IsValid())
1005     Если (ItemParent.AsModel()->IsA<FNavigationToolItemProxy>())
1008       Выходит из ближайшего цикла или switch — break;
1010     Записывает в ItemParent значение ItemParent->GetParent()
1015 Объявляет — bool bGlobalFilterOut = false;
1017 Перебор — for (const TSharedPtr<FNavigationToolBuiltInFilter>& GlobalFilter : Tool->GlobalFilters)
1019   Если (!GlobalFilter->IsActive() && GlobalFilter->PassesFilter(Item))
1021     Записывает в bGlobalFilterOut значение true
1022     Выходит из ближайшего цикла или switch — break;
1026 Если (bGlobalFilterOut)
1028   Возвращает false
1031 Если (bInUseFilters && FilterBar->GetFilterData().IsFilteredOut(Item))
1034   Возвращает false
1037 Возвращает true
```

<a id="sym-323370"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowItem::__anon100bb1dd0602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 984 · function

```
UE::SequenceNavigator::FNavigationToolView::ShouldShowItem::__anon100bb1dd0602(const TSharedRef<FNavigationToolProvider>& InToolProvider)
```

Лямбда AST · строки 984–991

```
982 Захват лямбды — [&bProviderShouldHideItem, &Item]
985 Если (InToolProvider->ShouldHideItem(Item))
987   Записывает в bProviderShouldHideItem значение true
988   Возвращает false
990 Возвращает true
```

<a id="sym-323371"></a>

## UE::SequenceNavigator::FNavigationToolView::GetVisibleChildIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1040 · function

```
int32 UE::SequenceNavigator::FNavigationToolView::GetVisibleChildIndex(const FNavigationToolViewModelPtr & InParentItem,const FNavigationToolViewModelPtr & InChildItem) const
```

AST · строки 1040–1049

```
1042 Если (InParentItem.IsValid())
1044   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren;
1045   Вызывает GetChildrenOfItem(InParentItem, WeakChildren)
1046   Возвращает WeakChildren.Find(InChildItem)
1048 Возвращает INDEX_NONE
```

<a id="sym-323372"></a>

## UE::SequenceNavigator::FNavigationToolView::GetVisibleChildAt

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1051 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolView::GetVisibleChildAt(const FNavigationToolViewModelPtr & InParentItem,int32 InChildIndex) const
```

AST · строки 1051–1063

```
1053 Если (InParentItem.IsValid())
1055   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren;
1056   Вызывает GetChildrenOfItem(InParentItem, WeakChildren)
1057   Если (WeakChildren.IsValidIndex(InChildIndex))
1059     Возвращает WeakChildren[InChildIndex].Pin()
1062 Возвращает nullptr
```

<a id="sym-323373"></a>

## UE::SequenceNavigator::FNavigationToolView::IsToolLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1065 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsToolLocked() const
```

AST · строки 1065–1068

```
1067 Возвращает WeakTool.IsValid() && WeakTool.Pin()->IsToolLocked()
```

<a id="sym-323374"></a>

## UE::SequenceNavigator::FNavigationToolView::ShowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1070 · function

```
void UE::SequenceNavigator::FNavigationToolView::ShowColumn(const TSharedPtr<INavigationToolColumn> & InColumn)
```

AST · строки 1070–1074

```
1072 Объявляет — const FName ColumnId = InColumn->GetColumnId();
1073 Вызывает ShowColumnById(ColumnId)
```

<a id="sym-323375"></a>

## UE::SequenceNavigator::FNavigationToolView::ShowColumnById

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1076 · function

```
void UE::SequenceNavigator::FNavigationToolView::ShowColumnById(const FName & InColumnId)
```

AST · строки 1076–1084

```
1078 Если (ToolViewWidget.IsValid())
1080   Вызывает ToolViewWidget->ShowHideColumn(InColumnId, true)
1083 Вызывает SaveColumnState(InColumnId)
```

<a id="sym-323376"></a>

## UE::SequenceNavigator::FNavigationToolView::HideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1086 · function

```
void UE::SequenceNavigator::FNavigationToolView::HideColumn(const TSharedPtr<INavigationToolColumn> & InColumn)
```

AST · строки 1086–1096

```
1088 Объявляет — const FName ColumnId = InColumn->GetColumnId();
1090 Если (ToolViewWidget.IsValid())
1092   Вызывает ToolViewWidget->ShowHideColumn(ColumnId, false)
1095 Вызывает SaveColumnState(ColumnId)
```

<a id="sym-323377"></a>

## UE::SequenceNavigator::FNavigationToolView::IsColumnVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1098 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsColumnVisible(const TSharedPtr<INavigationToolColumn> & InColumn) const
```

AST · строки 1098–1123

```
1100 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1101 Если (!Tool.IsValid())
1103   Возвращает false
1106 Объявляет — bool bShouldShow = false;
1108 Вызывает Tool->ForEachProvider([this, &InColumn, &Tool, &bShouldShow] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(*Tool, ToolViewId)) { const FName ColumnId = InColumn->GetColumnId(); if (const FNavigationToolViewColumnSaveState* const FoundColumnState = ViewSaveState->ColumnsState.Find(ColumnId)) { bShouldShow |= FoundColumnState->bVisible; } } return true; })
1122 Возвращает bShouldShow
```

<a id="sym-323378"></a>

## UE::SequenceNavigator::FNavigationToolView::IsColumnVisible::__anon100bb1dd0702

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1110 · function

```
UE::SequenceNavigator::FNavigationToolView::IsColumnVisible::__anon100bb1dd0702(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 1110–1120

```
1108 Захват лямбды — [this, &InColumn, &Tool, &bShouldShow]
1111 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(*Tool, ToolViewId))
1113   Объявляет — const FName ColumnId = InColumn->GetColumnId();
1114   Если (const FNavigationToolViewColumnSaveState* const FoundColumnState = ViewSaveState->ColumnsState.Find(ColumnId))
1116     Обновляет bShouldShow операцией |= с FoundColumnState->bVisible
1119 Возвращает true
```

<a id="sym-323379"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1125 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewMode() const
```

AST · строки 1125–1132

```
1127 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1129   Возвращает ToolSettings->GetItemDefaultViewMode()
1131 Возвращает ENavigationToolItemViewMode::None
```

<a id="sym-323380"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1134 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewMode() const
```

AST · строки 1134–1141

```
1136 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1138   Возвращает ToolSettings->GetItemProxyViewMode()
1140 Возвращает ENavigationToolItemViewMode::None
```

<a id="sym-323381"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1143 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleViewModeSupport(ENavigationToolItemViewMode & InOutViewMode,ENavigationToolItemViewMode InFlags)
```

AST · строки 1143–1151

```
1145 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1147   Вызывает ToolSettings->ToggleViewModeSupport(InOutViewMode, InFlags)
1150 Вызывает Refresh()
```

<a id="sym-323382"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleItemDefaultViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1153 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleItemDefaultViewModeSupport(ENavigationToolItemViewMode InFlags)
```

AST · строки 1153–1161

```
1155 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1157   Вызывает ToolSettings->ToggleItemDefaultViewModeSupport(InFlags)
1160 Вызывает Refresh()
```

<a id="sym-323383"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleItemProxyViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1163 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleItemProxyViewModeSupport(ENavigationToolItemViewMode InFlags)
```

AST · строки 1163–1171

```
1165 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1167   Вызывает ToolSettings->ToggleItemProxyViewModeSupport(InFlags)
1170 Вызывает Refresh()
```

<a id="sym-323384"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1173 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetViewModeCheckState(ENavigationToolItemViewMode InViewMode,ENavigationToolItemViewMode InFlags) const
```

AST · строки 1173–1188

```
1175 Объявляет — const ENavigationToolItemViewMode Result = InViewMode & InFlags;
1177 Если (Result == InFlags)
1179   Возвращает ECheckBoxState::Checked
1182 Если (Result != ENavigationToolItemViewMode::None)
1184   Возвращает ECheckBoxState::Undetermined
1187 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-323385"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1190 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewModeCheckState(ENavigationToolItemViewMode InFlags) const
```

AST · строки 1190–1197

```
1192 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1194   Возвращает GetViewModeCheckState(ToolSettings->GetItemDefaultViewMode(), InFlags)
1196 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-323386"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1199 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewModeCheckState(ENavigationToolItemViewMode InFlags) const
```

AST · строки 1199–1206

```
1201 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1203   Возвращает GetViewModeCheckState(ToolSettings->GetItemProxyViewMode(), InFlags)
1205 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-323387"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1208 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleMutedHierarchy()
```

AST · строки 1208–1216

```
1210 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1212   Вызывает ToolSettings->SetUseMutedHierarchy(!ToolSettings->ShouldUseMutedHierarchy())
1215 Вызывает Refresh()
```

<a id="sym-323388"></a>

## UE::SequenceNavigator::FNavigationToolView::IsMutedHierarchyActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1218 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsMutedHierarchyActive() const
```

AST · строки 1218–1225

```
1220 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1222   Возвращает ToolSettings->ShouldUseMutedHierarchy()
1224 Возвращает false
```

<a id="sym-323389"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1227 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleAutoExpandToSelection()
```

AST · строки 1227–1235

```
1229 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1231   Вызывает ToolSettings->SetAutoExpandToSelection(!ToolSettings->ShouldAutoExpandToSelection())
1234 Вызывает Refresh()
```

<a id="sym-323390"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1237 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldAutoExpandToSelection() const
```

AST · строки 1237–1244

```
1239 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1241   Возвращает ToolSettings->ShouldAutoExpandToSelection()
1243 Возвращает false
```

<a id="sym-323391"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1246 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleUseShortNames()
```

AST · строки 1246–1254

```
1248 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1250   Вызывает ToolSettings->SetUseShortNames(!ToolSettings->ShouldUseShortNames())
1253 Вызывает Refresh()
```

<a id="sym-323392"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1256 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldUseShortNames() const
```

AST · строки 1256–1263

```
1258 Если (UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get())
1260   Возвращает ToolSettings->ShouldUseShortNames()
1262 Возвращает false
```

<a id="sym-323393"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleShowItemFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1265 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleShowItemFilters()
```

AST · строки 1265–1269

```
1268 Записывает в bShowItemFilters значение !bShowItemFilters
```

<a id="sym-323394"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1271 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleShowItemColumns()
```

AST · строки 1271–1274

```
1273 Записывает в bShowItemColumns значение !bShowItemColumns
```

<a id="sym-323395"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1276 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetItemTypeHidden(const FName InItemTypeName,const bool bInHidden)
```

AST · строки 1276–1290

```
1278 Если (IsItemTypeHidden(InItemTypeName) != bInHidden)
1280   Если (bInHidden)
1282     Вызывает HiddenItemTypes.Add(InItemTypeName)
1284   Иначе
1286     Вызывает HiddenItemTypes.Remove(InItemTypeName)
1288   Вызывает RequestRefresh()
```

<a id="sym-323396"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleHideItemTypes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1292 · function

```
void UE::SequenceNavigator::FNavigationToolView::ToggleHideItemTypes(const FName InItemTypeName)
```

AST · строки 1292–1295

```
1294 Вызывает SetItemTypeHidden(InItemTypeName, !IsItemTypeHidden(InItemTypeName))
```

<a id="sym-323397"></a>

## UE::SequenceNavigator::FNavigationToolView::GetToggleHideItemTypesState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1297 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetToggleHideItemTypesState(const FName InItemTypeName) const
```

AST · строки 1297–1300

```
1299 Возвращает IsItemTypeHidden(InItemTypeName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-323398"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1302 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden(const FName InItemTypeName) const
```

Возвращает результат HiddenItemTypes.Contains с аргументами InItemTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1305

```
1304 Возвращает HiddenItemTypes.Contains(InItemTypeName)
```

<a id="sym-323399"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1307 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden(const FNavigationToolViewModelPtr & InItem) const
```

AST · строки 1307–1310

```
1309 Возвращает IsItemTypeHidden(InItem.AsModel()->GetTypeTable().GetTypeName())
```

<a id="sym-323400"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1312 · function

```
void UE::SequenceNavigator::FNavigationToolView::OnDragEnter(const FDragDropEvent & InDragDropEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

AST · строки 1312–1339

```
1315 Объявляет — bool bDragIntoTreeRoot = false;
1317 Объявляет — const FNavigationToolViewModelPtr TargetItem = InWeakTargetItem.Pin();
1318 Если (!TargetItem.IsValid() && WeakTool.IsValid())
1320   Объявляет — const FNavigationToolViewModelPtr TreeRoot = WeakTool.Pin()->GetTreeRoot().Pin();
1321   Объявляет — const bool bCanAcceptDrop = TreeRoot.IsValid() && TreeRoot->CanAcceptDrop(InDragDropEvent, EItemDropZone::OntoItem).IsSet();
1323   Вызывает SetDragIntoTreeRoot(bCanAcceptDrop)
1326 Вызывает SetDragIntoTreeRoot(bDragIntoTreeRoot)
```

<a id="sym-323401"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1341 · function

```
void UE::SequenceNavigator::FNavigationToolView::OnDragLeave(const FDragDropEvent & InDragDropEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

AST · строки 1341–1346

```
1345 Вызывает SetDragIntoTreeRoot(InWeakTargetItem.Pin().IsValid())
```

<a id="sym-323402"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1348 · function

```
FReply UE::SequenceNavigator::FNavigationToolView::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

AST · строки 1348–1386

```
1352 Если (IsToolLocked())
1354   Возвращает FReply::Unhandled()
1358 Если (!IsItemSelected(InWeakTargetItem.ImplicitPin()))
1360   Объявляет — const ENavigationToolItemSelectionFlags SelectionFlags = InPointerEvent.IsControlDown() ? ENavigationToolItemSelectionFlags::AppendToCurrentSelection : ENavigationToolItemSelectionFlags::None;
1364   Вызывает SelectItems({ InWeakTargetItem.ImplicitPin() }, SelectionFlags)
1368 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItems = GetSelectedItems();
1369 Вызывает WeakItems.RemoveAll([this](const FNavigationToolViewModelWeakPtr& InWeakItem) -> bool { return !CanSelectItem(InWeakItem); })
1374 Если (WeakItems.Num() > 0)
1376   Объявляет — const ENavigationToolDragDropActionType ActionType = InPointerEvent.IsAltDown() ? ENavigationToolDragDropActionType::Copy : ENavigationToolDragDropActionType::Move;
1380   Объявляет — const TSharedRef<FNavigationToolItemDragDropOp> DragDropOp = FNavigationToolItemDragDropOp::New(WeakItems, SharedThis(this), ActionType);
1382   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1385 Возвращает FReply::Unhandled()
```

<a id="sym-323403"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragDetected::__anon100bb1dd0802

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1370 · function

```
bool UE::SequenceNavigator::FNavigationToolView::OnDragDetected::__anon100bb1dd0802(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 1370–1372

```
1369 Захват лямбды — [this]
1371 Возвращает !CanSelectItem(InWeakItem)
```

<a id="sym-323404"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1388 · function

```
FReply UE::SequenceNavigator::FNavigationToolView::OnDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

AST · строки 1388–1413

```
1392 Вызывает SetDragIntoTreeRoot(false)
1394 Объявляет — const FNavigationToolViewModelPtr TargetItem = InWeakTargetItem.Pin();
1395 Если (TargetItem.IsValid())
1397   Возвращает TargetItem->AcceptDrop(InDragDropEvent, InDropZone)
1400 Объявляет — FNavigationToolViewModelPtr TreeRoot;
1402 Если (WeakTool.IsValid())
1404   Записывает в TreeRoot значение WeakTool.Pin()->GetTreeRoot().Pin()
1407 Если (TreeRoot.IsValid() && TreeRoot->CanAcceptDrop(InDragDropEvent, EItemDropZone::OntoItem))
1409   Возвращает TreeRoot->AcceptDrop(InDragDropEvent, EItemDropZone::OntoItem)
1412 Возвращает FReply::Unhandled()
```

<a id="sym-323405"></a>

## UE::SequenceNavigator::FNavigationToolView::OnCanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1415 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolView::OnCanDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem) const
```

AST · строки 1415–1425

```
1419 Объявляет — const FNavigationToolViewModelPtr TargetItem = InWeakTargetItem.Pin();
1420 Если (TargetItem.IsValid() && !IsToolLocked() && CanSelectItem(TargetItem))
1422   Возвращает TargetItem->CanAcceptDrop(InDragDropEvent, InDropZone)
1424 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-323406"></a>

## UE::SequenceNavigator::FNavigationToolView::SetDragIntoTreeRoot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1427 · function

```
void UE::SequenceNavigator::FNavigationToolView::SetDragIntoTreeRoot(const bool bInIsDraggingIntoTreeRoot)
```

AST · строки 1427–1433

```
1429 Если (ToolViewWidget.IsValid())
1431   Вызывает ToolViewWidget->SetTreeBorderVisibility(bInIsDraggingIntoTreeRoot)
```

<a id="sym-323407"></a>

## UE::SequenceNavigator::FNavigationToolView::RenameSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1435 · function

```
void UE::SequenceNavigator::FNavigationToolView::RenameSelected()
```

AST · строки 1435–1477

```
1437 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1438 Если (!Tool.IsValid())
1440   Завершает вызов без значения
1443 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItems = GetSelectedItems();
1445 Если (WeakItems.IsEmpty())
1447   Завершает вызов без значения
1451 Вызывает ResetRenaming()
1454 Вызывает WeakItems.RemoveAll([](const FNavigationToolViewModelWeakPtr& InWeakItem) { const FNavigationToolViewModelPtr Item = InWeakItem.Pin(); if (!Item.IsValid()) { return true; } if (const TViewModelPtr<IRenameableExtension> RenameableExtension = Item.ImplicitCast()) { return !RenameableExtension->CanRename(); } return true; })
1470 Записывает в WeakItemsRemainingRename значение MoveTemp(WeakItems)
1472 Если (WeakItemsRemainingRename.Num() > 0)
1474   Вызывает FNavigationTool::SortItems(WeakItemsRemainingRename)
1475   Записывает в bRenamingItems значение true
```

<a id="sym-323408"></a>

## UE::SequenceNavigator::FNavigationToolView::RenameSelected::__anon100bb1dd0902

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1455 · function

```
UE::SequenceNavigator::FNavigationToolView::RenameSelected::__anon100bb1dd0902(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 1455–1468

```
1454 Захват лямбды — []
1456 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
1457 Если (!Item.IsValid())
1459   Возвращает true
1462 Если (const TViewModelPtr<IRenameableExtension> RenameableExtension = Item.ImplicitCast())
1464   Возвращает !RenameableExtension->CanRename()
1467 Возвращает true
```

<a id="sym-323409"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetRenaming

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1479 · function

```
void UE::SequenceNavigator::FNavigationToolView::ResetRenaming()
```

AST · строки 1479–1491

```
1481 Если (const FNavigationToolViewModelPtr CurrentItemRenaming = WeakCurrentItemRenaming.Pin())
1483   Вызывает CurrentItemRenaming->OnRenameAction().RemoveAll(this)
1484   Записывает в WeakCurrentItemRenaming значение nullptr
1487 Если (WeakItemsRemainingRename.IsEmpty())
1489   Записывает в bRenamingItems значение false
```

<a id="sym-323410"></a>

## UE::SequenceNavigator::FNavigationToolView::OnItemRenameAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1493 · function

```
void UE::SequenceNavigator::FNavigationToolView::OnItemRenameAction(const ENavigationToolRenameAction InRenameAction,const TSharedPtr<INavigationToolView> & InToolView)
```

AST · строки 1493–1520

```
1495 Если (InToolView.Get() != this)
1497   Завершает вызов без значения
1500 Выбор ветви — switch (InRenameAction)
1502   Ветка ENavigationToolRenameAction::None
1503     Выходит из ближайшего цикла или switch — break;
1505   Ветка ENavigationToolRenameAction::Requested
1506     Выходит из ближайшего цикла или switch — break;
1508   Ветка ENavigationToolRenameAction::Cancelled
1509     Вызывает WeakItemsRemainingRename.Reset()
1510     Вызывает ResetRenaming()
1511     Выходит из ближайшего цикла или switch — break;
1513   Ветка ENavigationToolRenameAction::Completed
1514     Вызывает ResetRenaming()
1515     Выходит из ближайшего цикла или switch — break;
1517   Ветка default
1518     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-323411"></a>

## UE::SequenceNavigator::FNavigationToolView::CanRenameSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1522 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanRenameSelected() const
```

AST · строки 1522–1542

```
1524 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakSelectedItems)
1526   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
1527   Если (!Item.IsValid())
1529     Возвращает false
1532   Если (const TViewModelPtr<IRenameableExtension> RenameableExtension = Item.ImplicitCast())
1534     Если (!RenameableExtension->CanRename())
1536       Возвращает false
1541 Возвращает WeakSelectedItems.Num() > 0
```

<a id="sym-323412"></a>

## UE::SequenceNavigator::FNavigationToolView::DeleteSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1544 · function

```
void UE::SequenceNavigator::FNavigationToolView::DeleteSelected()
```

AST · строки 1544–1566

```
1546 Если (const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin())
1548   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItems = GetSelectedItems();
1550   Вызывает WeakItems.RemoveAll([](const FNavigationToolViewModelWeakPtr& InWeakItem) { if (const FNavigationToolViewModelPtr Item = InWeakItem.Pin()) { return !Item.IsValid() || !Item->CanDelete(); } return false; })
1559   Если (WeakItems.IsEmpty())
1561     Завершает вызов без значения
1564   Вызывает Tool->DeleteItems(WeakItems)
```

<a id="sym-323413"></a>

## UE::SequenceNavigator::FNavigationToolView::DeleteSelected::__anon100bb1dd0a02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1551 · function

```
UE::SequenceNavigator::FNavigationToolView::DeleteSelected::__anon100bb1dd0a02(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 1551–1557

```
1550 Захват лямбды — []
1552 Если (const FNavigationToolViewModelPtr Item = InWeakItem.Pin())
1554   Возвращает !Item.IsValid() || !Item->CanDelete()
1556 Возвращает false
```

<a id="sym-323414"></a>

## UE::SequenceNavigator::FNavigationToolView::CanDeleteSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1568 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanDeleteSelected() const
```

AST · строки 1568–1581

```
1570 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : GetSelectedItems())
1572   Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
1574     Если (Item->CanDelete())
1576       Возвращает true
1580 Возвращает false
```

<a id="sym-323415"></a>

## UE::SequenceNavigator::FNavigationToolView::DuplicateSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1583 · function

```
void UE::SequenceNavigator::FNavigationToolView::DuplicateSelected()
```

AST · строки 1583–1590

```
1584 Пустое тело функции.
```

<a id="sym-323416"></a>

## UE::SequenceNavigator::FNavigationToolView::CanDuplicateSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1592 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanDuplicateSelected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1592–1603

```
1602 Возвращает false
```

<a id="sym-323417"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1605 · function

```
void UE::SequenceNavigator::FNavigationToolView::SelectChildren(const bool bInIsRecursive)
```

AST · строки 1605–1630

```
1607 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItemsToSelect;
1608 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakRemainingItems = GetSelectedItems();
1610 Цикл с условием — while (WeakRemainingItems.Num() > 0)
1613   Объявляет — const FNavigationToolViewModelPtr ParentItem = WeakRemainingItems.Pop().Pin();
1614   Если (!ParentItem.IsValid())
1616     Переходит к следующей итерации — continue;
1619   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildItems;
1620   Вызывает GetChildrenOfItem(ParentItem, WeakChildItems)
1621   Если (bInIsRecursive)
1623     Вызывает WeakRemainingItems.Append(WeakChildItems)
1625   Вызывает WeakItemsToSelect.Append(WeakChildItems)
1628 Вызывает SelectItems(WeakItemsToSelect, ENavigationToolItemSelectionFlags::AppendToCurrentSelection | ENavigationToolItemSelectionFlags::SignalSelectionChange)
```

<a id="sym-323418"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1632 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectChildren() const
```

AST · строки 1632–1635

```
1634 Возвращает GetViewSelectedItemCount() > 0
```

<a id="sym-323419"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1637 · function

```
void UE::SequenceNavigator::FNavigationToolView::SelectParent()
```

AST · строки 1637–1665

```
1639 Объявляет — const TSet<FNavigationToolViewModelWeakPtr> WeakItems(GetSelectedItems());
1641 Объявляет — TSet<FNavigationToolViewModelWeakPtr> WeakParentItemsToSelect;
1642 Вызывает WeakParentItemsToSelect.Reserve(WeakItems.Num())
1644 Объявляет — const FNavigationToolViewModelPtr RootItem = GetRootItem();
1647 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
1649   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
1650   Если (!Item.IsValid())
1652     Переходит к следующей итерации — continue;
1655   Объявляет — const FNavigationToolViewModelPtr ParentItem = Item->GetParent();
1656   Если (ParentItem.IsValid() && ParentItem != RootItem && !WeakItems.Contains(ParentItem))
1660     Вызывает WeakParentItemsToSelect.Add(ParentItem)
1664 Вызывает SortAndSelectItems(WeakParentItemsToSelect.Array())
```

<a id="sym-323420"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1667 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectParent() const
```

AST · строки 1667–1670

```
1669 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-323421"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectFirstChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1672 · function

```
void UE::SequenceNavigator::FNavigationToolView::SelectFirstChild()
```

AST · строки 1672–1697

```
1674 Объявляет — const TSet<FNavigationToolViewModelWeakPtr> WeakItems(GetSelectedItems());
1676 Объявляет — TSet<FNavigationToolViewModelWeakPtr> WeakFirstChildItemsToSelect;
1677 Вызывает WeakFirstChildItemsToSelect.Reserve(WeakItems.Num())
1679 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
1681   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
1682   Если (!Item.IsValid())
1684     Переходит к следующей итерации — continue;
1687   Объявляет — const FNavigationToolViewModelPtr FirstChildItem = GetVisibleChildAt(Item, 0);
1690   Если (FirstChildItem.IsValid() && !FirstChildItem.AsModel()->IsA<FNavigationToolComponent>())
1692     Вызывает WeakFirstChildItemsToSelect.Add(FirstChildItem)
1696 Вызывает SortAndSelectItems(WeakFirstChildItemsToSelect.Array())
```

<a id="sym-323422"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectFirstChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1699 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectFirstChild() const
```

AST · строки 1699–1702

```
1701 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-323423"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectSibling

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1704 · function

```
void UE::SequenceNavigator::FNavigationToolView::SelectSibling(const int32 InDeltaIndex)
```

AST · строки 1704–1739

```
1706 Объявляет — const TArray<FNavigationToolViewModelWeakPtr> WeakItems = GetSelectedItems();
1708 Объявляет — TSet<FNavigationToolViewModelWeakPtr> WeakSiblingItemsToSelect;
1709 Вызывает WeakSiblingItemsToSelect.Reserve(WeakItems.Num())
1711 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
1713   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
1714   Если (!Item.IsValid())
1716     Переходит к следующей итерации — continue;
1719   Объявляет — const FNavigationToolViewModelPtr ParentItem = Item->GetParent();
1720   Если (!ParentItem.IsValid())
1722     Переходит к следующей итерации — continue;
1725   Объявляет — const int32 ItemIndex = GetVisibleChildIndex(ParentItem, Item);
1726   Объявляет — const int32 TargetIndex = ItemIndex + InDeltaIndex;
1729   Объявляет — const FNavigationToolViewModelPtr SiblingToSelect = GetVisibleChildAt(ParentItem, TargetIndex);
1732   Если (SiblingToSelect.IsValid() && !SiblingToSelect.AsModel()->IsA<FNavigationToolComponent>())
1734     Вызывает WeakSiblingItemsToSelect.Add(SiblingToSelect)
1738 Вызывает SortAndSelectItems(WeakSiblingItemsToSelect.Array())
```

<a id="sym-323424"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectSibling

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1741 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectSibling() const
```

AST · строки 1741–1744

```
1743 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-323425"></a>

## UE::SequenceNavigator::FNavigationToolView::ExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1746 · function

```
void UE::SequenceNavigator::FNavigationToolView::ExpandAll()
```

AST · строки 1746–1752

```
1748 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakRootVisibleItems)
1750   Вызывает SetItemExpansionRecursive(WeakItem.Pin(), true)
```

<a id="sym-323426"></a>

## UE::SequenceNavigator::FNavigationToolView::CanExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1754 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanExpandAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1754–1757

```
1756 Возвращает true
```

<a id="sym-323427"></a>

## UE::SequenceNavigator::FNavigationToolView::CollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1759 · function

```
void UE::SequenceNavigator::FNavigationToolView::CollapseAll()
```

AST · строки 1759–1765

```
1761 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakRootVisibleItems)
1763   Вызывает SetItemExpansionRecursive(WeakItem.Pin(), false)
```

<a id="sym-323428"></a>

## UE::SequenceNavigator::FNavigationToolView::CanCollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1767 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanCollapseAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1767–1770

```
1769 Возвращает true
```

<a id="sym-323429"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollNextIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1772 · function

```
void UE::SequenceNavigator::FNavigationToolView::ScrollNextIntoView()
```

Передаёт управление ScrollDeltaIndexIntoView с аргументами +1. Сам вызов записан как отдельная инструкция.

AST · строки 1772–1775

```
1774 Вызывает ScrollDeltaIndexIntoView(+1)
```

<a id="sym-323430"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollPrevIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1777 · function

```
void UE::SequenceNavigator::FNavigationToolView::ScrollPrevIntoView()
```

Передаёт управление ScrollDeltaIndexIntoView с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 1777–1780

```
1779 Вызывает ScrollDeltaIndexIntoView(-1)
```

<a id="sym-323431"></a>

## UE::SequenceNavigator::FNavigationToolView::CanScrollNextIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1782 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanScrollNextIntoView() const
```

AST · строки 1782–1785

```
1784 Возвращает GetViewSelectedItemCount() > 0
```

<a id="sym-323432"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollDeltaIndexIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1787 · function

```
void UE::SequenceNavigator::FNavigationToolView::ScrollDeltaIndexIntoView(const int32 InDeltaIndex)
```

AST · строки 1787–1800

```
1789 Объявляет — const int32 SelectedItemCount = WeakSortedSelectedItems.Num();
1790 Если (WeakSortedSelectedItems.Num() > 0)
1792   Объявляет — const int32 TargetIndex = NextSelectedItemIntoView + InDeltaIndex;
1793   Записывает в NextSelectedItemIntoView значение TargetIndex % SelectedItemCount
1794   Если (NextSelectedItemIntoView < 0)
1796     Обновляет NextSelectedItemIntoView операцией += с SelectedItemCount
1798   Вызывает ScrollItemIntoView(WeakSortedSelectedItems[NextSelectedItemIntoView].Pin())
```

<a id="sym-323433"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollItemIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1802 · function

```
void UE::SequenceNavigator::FNavigationToolView::ScrollItemIntoView(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

AST · строки 1802–1817

```
1804 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
1805 Если (!Item.IsValid())
1807   Завершает вызов без значения
1810 Вызывает SetParentItemExpansions(InWeakItem, true)
1812 Если (ToolViewWidget.IsValid() && ToolViewWidget->GetTreeView())
1814   Вызывает ToolViewWidget->GetTreeView()->FocusOnItem(Item)
1815   Вызывает ToolViewWidget->ScrollItemIntoView(InWeakItem)
```

<a id="sym-323434"></a>

## UE::SequenceNavigator::FNavigationToolView::SortAndSelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1819 · function

```
void UE::SequenceNavigator::FNavigationToolView::SortAndSelectItems(TArray<FNavigationToolViewModelWeakPtr> InWeakItemsToSelect)
```

AST · строки 1819–1831

```
1821 Если (InWeakItemsToSelect.IsEmpty())
1823   Завершает вызов без значения
1826 Вызывает FNavigationTool::SortItems(InWeakItemsToSelect)
1828 Вызывает SelectItems(InWeakItemsToSelect , ENavigationToolItemSelectionFlags::SignalSelectionChange | ENavigationToolItemSelectionFlags::ScrollIntoView)
```

<a id="sym-323435"></a>

## UE::SequenceNavigator::FNavigationToolView::RefreshTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1833 · function

```
void UE::SequenceNavigator::FNavigationToolView::RefreshTool(const bool bInImmediateRefresh)
```

AST · строки 1833–1846

```
1835 Если (const TSharedPtr<INavigationTool> Tool = GetOwnerTool())
1837   Если (bInImmediateRefresh)
1839     Вызывает Tool->Refresh()
1841   Иначе
1843     Вызывает Tool->RequestRefresh()
```

<a id="sym-323436"></a>

## UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1848 · function

```
void UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount(const int32 InToolViewId) const
```

AST · строки 1848–1864

```
1850 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1851 Если (!Tool.IsValid())
1853   Завершает вызов без значения
1856 Объявляет — FNavigationTool& ToolRef = *Tool;
1858 Вызывает ToolRef.ForEachProvider([&ToolRef, InToolViewId] (const TSharedRef<FNavigationToolProvider>& InToolProvider) { InToolProvider->EnsureToolViewCount(ToolRef, InToolViewId); return true; })
```

<a id="sym-323437"></a>

## UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount::__anon100bb1dd0b02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1860 · function

```
UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount::__anon100bb1dd0b02(const TSharedRef<FNavigationToolProvider>& InToolProvider)
```

Лямбда AST · строки 1860–1863

```
1858 Захват лямбды — [&ToolRef, InToolViewId]
1861 Вызывает InToolProvider->EnsureToolViewCount(ToolRef, InToolViewId)
1862 Возвращает true
```

<a id="sym-323438"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveViewState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1866 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveViewState(const TSharedRef<FNavigationToolProvider> & InProvider)
```

AST · строки 1866–1890

```
1868 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1869 Если (!Tool.IsValid())
1871   Завершает вызов без значения
1874 Объявляет — const FNavigationTool& ToolRef = *Tool;
1876 Вызывает EnsureToolViewCount(ToolViewId)
1878 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
1881   Вызывает ViewSaveState->ActiveItemFilters.Reset()
1882   Перебор — for (const TSharedRef<FNavigationToolFilter>& ActiveItemFilter : FilterBar->GetActiveFilters())
1884     Вызывает ViewSaveState->ActiveItemFilters.Add(*ActiveItemFilter->GetDisplayName().ToString())
1887   Вызывает SaveColumnState()
1888   Вызывает SaveToolViewItems(*ViewSaveState)
```

<a id="sym-323439"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadViewState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1892 · function

```
void UE::SequenceNavigator::FNavigationToolView::LoadViewState(const TSharedRef<FNavigationToolProvider> & InProvider)
```

AST · строки 1892–1920

```
1894 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1895 Если (!Tool.IsValid())
1897   Завершает вызов без значения
1900 Объявляет — const FNavigationTool& ToolRef = *Tool;
1902 Вызывает EnsureToolViewCount(ToolViewId)
1905 Вызывает FilterBar->EnableAllFilters(false, {})
1907 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
1909   Вызывает LoadFilterState(*ViewSaveState, false, false)
1910   Вызывает LoadToolViewItems(*ViewSaveState)
1912 Иначе
1914   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "FNavigationToolView::LoadViewState(): Save state is NULL!")
1917 Вызывает PostLoad()
1919 Вызывает FilterBar->RequestFilterUpdate()
```

<a id="sym-323440"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveColumnState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1922 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveColumnState(const FName InColumnId)
```

AST · строки 1922–1978

```
1924 Если (!ToolViewWidget.IsValid())
1926   Завершает вызов без значения
1929 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
1930 Если (!Tool.IsValid())
1932   Завершает вызов без значения
1935 Объявляет — const FNavigationTool& ToolRef = *Tool;
1938 Если (InColumnId.IsNone())
1942   Перебор — for (const TTuple<FName, TSharedPtr<INavigationToolColumn>>& Column : Columns)
1944     Если (!Column.Value.IsValid())
1946       Переходит к следующей итерации — continue;
1949     Объявляет — const FName ColumnId = Column.Value->GetColumnId();
1951     Вызывает Tool->ForEachProvider([this, &ColumnId, &ToolRef] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId)) { FNavigationToolViewColumnSaveState& FoundColumnState = ViewSaveState->ColumnsState.FindOrAdd(ColumnId); ToolViewWidget->GenerateColumnState(ColumnId, FoundColumnState); } return true; })
1963 Иначе
1963   Если (ensure(Columns.Contains(InColumnId)))
1965     Вызывает Tool->ForEachProvider([this, &InColumnId, &ToolRef] (const TSharedRef<FNavigationToolProvider>& InProvider) { // Save the specific column to its providers save data const TSharedPtr<INavigationToolColumn>& Column = Columns[InColumnId]; if (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId)) { FNavigationToolViewColumnSaveState& FoundColumnState = ViewSaveState->ColumnsState.FindOrAdd(InColumnId); ToolViewWidget->GenerateColumnState(InColumnId, FoundColumnState); } return true; })
```

<a id="sym-323441"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveColumnState::__anon100bb1dd0c02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1953 · function

```
UE::SequenceNavigator::FNavigationToolView::SaveColumnState::__anon100bb1dd0c02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 1953–1960

```
1951 Захват лямбды — [this, &ColumnId, &ToolRef]
1954 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
1956   Объявляет — FNavigationToolViewColumnSaveState& FoundColumnState = ViewSaveState->ColumnsState.FindOrAdd(ColumnId);
1957   Вызывает ToolViewWidget->GenerateColumnState(ColumnId, FoundColumnState)
1959 Возвращает true
```

<a id="sym-323442"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveColumnState::__anon100bb1dd0d02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1967 · function

```
UE::SequenceNavigator::FNavigationToolView::SaveColumnState::__anon100bb1dd0d02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 1967–1976

```
1965 Захват лямбды — [this, &InColumnId, &ToolRef]
1969 Объявляет — const TSharedPtr<INavigationToolColumn>& Column = Columns[InColumnId];
1970 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
1972   Объявляет — FNavigationToolViewColumnSaveState& FoundColumnState = ViewSaveState->ColumnsState.FindOrAdd(InColumnId);
1973   Вызывает ToolViewWidget->GenerateColumnState(InColumnId, FoundColumnState)
1975 Возвращает true
```

<a id="sym-323443"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveFilterState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1980 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveFilterState(FNavigationToolViewSaveState & OutViewSaveState)
```

AST · строки 1980–1988

```
1982 Вызывает OutViewSaveState.ActiveItemFilters.Reset()
1984 Перебор — for (const TSharedRef<FNavigationToolFilter>& ActiveItemFilter : FilterBar->GetActiveFilters())
1986   Вызывает OutViewSaveState.ActiveItemFilters.Add(*ActiveItemFilter->GetDisplayName().ToString())
```

<a id="sym-323444"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadFilterState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 1990 · function

```
void UE::SequenceNavigator::FNavigationToolView::LoadFilterState(const FNavigationToolViewSaveState & InViewSaveState,const bool bInDisableAllFilters,const bool bInRequestFilterUpdate)
```

AST · строки 1990–2008

```
1994 Если (bInDisableAllFilters)
1996   Вызывает FilterBar->EnableAllFilters(false, {})
1999 Перебор — for (const FName ActiveItemFilterName : InViewSaveState.ActiveItemFilters)
2001   Вызывает FilterBar->SetFilterActiveByDisplayName(ActiveItemFilterName.ToString(), true, false)
2004 Если (bInRequestFilterUpdate)
2006   Вызывает FilterBar->RequestFilterUpdate()
```

<a id="sym-323445"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveToolViewItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2010 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveToolViewItems(FNavigationToolViewSaveState & OutViewSaveState)
```

AST · строки 2010–2052

```
2012 Объявляет — const TSharedPtr<FNavigationTool> OwnerTool = WeakTool.Pin();
2013 Если (!OwnerTool.IsValid())
2015   Завершает вызов без значения
2018 Объявляет — const FNavigationToolViewModelPtr TreeRoot = OwnerTool->GetTreeRoot().Pin();
2019 Если (!TreeRoot.IsValid())
2021   Завершает вызов без значения
2024 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItemsToSave = TreeRoot->GetChildren();
2026 Вызывает OutViewSaveState.ViewItemFlags.Reset()
2028 Цикл с условием — while (WeakItemsToSave.Num() > 0)
2030   Объявляет — const FNavigationToolViewModelPtr ItemToSave = WeakItemsToSave.Pop().Pin();
2031   Если (!ItemToSave.IsValid())
2033     Переходит к следующей итерации — continue;
2037   Вызывает WeakItemsToSave.Append(ItemToSave->GetChildren())
2039   Объявляет — const FNavigationToolItemId ItemId = ItemToSave->GetItemId();
2040   Объявляет — const FString StringId = ItemId.GetStringId();
2043   Если (const ENavigationToolItemFlags* const ItemFlags = OutViewSaveState.ViewItemFlags.Find(StringId))
2045     Вызывает OutViewSaveState.ViewItemFlags.Add(StringId, *ItemFlags)
2047   Иначе
2049     Вызывает OutViewSaveState.ViewItemFlags.Remove(StringId)
```

<a id="sym-323446"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadToolViewItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2054 · function

```
void UE::SequenceNavigator::FNavigationToolView::LoadToolViewItems(FNavigationToolViewSaveState & InViewSaveState)
```

AST · строки 2054–2094

```
2056 Объявляет — const TSharedPtr<FNavigationTool> OwnerTool = WeakTool.Pin();
2057 Если (!OwnerTool.IsValid())
2059   Завершает вызов без значения
2062 Объявляет — const FNavigationToolViewModelPtr TreeRoot = OwnerTool->GetTreeRoot().Pin();
2063 Если (!TreeRoot.IsValid())
2065   Завершает вызов без значения
2068 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItemsToLoad = TreeRoot->GetChildren();
2070 Цикл с условием — while (WeakItemsToLoad.Num() > 0)
2072   Объявляет — const FNavigationToolViewModelPtr ItemToLoad = WeakItemsToLoad.Pop().Pin();
2073   Если (!ItemToLoad.IsValid())
2075     Переходит к следующей итерации — continue;
2079   Вызывает WeakItemsToLoad.Append(ItemToLoad->GetChildren())
2081   Объявляет — const FNavigationToolItemId ItemId = ItemToLoad->GetItemId();
2082   Объявляет — const FString StringId = ItemId.GetStringId();
2085   Если (const ENavigationToolItemFlags* const ItemFlags = InViewSaveState.ViewItemFlags.Find(StringId))
2087     Вызывает InViewSaveState.ViewItemFlags.Add(StringId, *ItemFlags)
2089   Иначе
2091     Вызывает InViewSaveState.ViewItemFlags.Remove(StringId)
```

<a id="sym-323447"></a>

## UE::SequenceNavigator::FNavigationToolView::GetColumnMenuContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2096 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolView::GetColumnMenuContent(const FName InColumnId)
```

AST · строки 2096–2114

```
2098 Объявляет — FMenuBuilder MenuBuilder(true, ViewCommandList);
2100 Объявляет — const FNavigationToolCommands& ToolCommands = FNavigationToolCommands::Get();
2102 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetColumnSize", "Reset Column Size"), LOCTEXT("ResetColumnSizeTooltip", "Resets the size of this column to the default"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FNavigationToolView::ResetColumnSize, InColumnId), FCanExecuteAction::CreateRaw(this, &FNavigationToolView::CanResetColumnSize, InColumnId)))
2109 Вызывает MenuBuilder.AddMenuSeparator()
2111 Вызывает MenuBuilder.AddMenuEntry(ToolCommands.ResetVisibleColumnSizes)
2113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-323448"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetColumnSize

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2116 · function

```
void UE::SequenceNavigator::FNavigationToolView::ResetColumnSize(const FName InColumnId)
```

AST · строки 2116–2153

```
2118 Если (!ToolViewWidget.IsValid())
2120   Завершает вызов без значения
2123 Если (!Columns.Contains(InColumnId) || !ToolViewWidget->IsColumnVisible(InColumnId))
2125   Завершает вызов без значения
2128 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
2129 Если (!Tool.IsValid())
2131   Завершает вызов без значения
2134 Объявляет — const FNavigationTool& ToolRef = *Tool;
2136 Вызывает Tool->ForEachProvider([this, &InColumnId, &ToolRef] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId)) { const float DefaultSize = Columns[InColumnId]->GetFillWidth(); if (DefaultSize > 0.f) { ViewSaveState->ColumnsState.FindOrAdd(InColumnId).Size = DefaultSize; ToolViewWidget->SetColumnWidth(InColumnId, DefaultSize); ToolViewWidget->GenerateColumnState(InColumnId, ViewSaveState->ColumnsState.FindOrAdd(InColumnId)); } } return true; })
```

<a id="sym-323449"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetColumnSize::__anon100bb1dd0e02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2138 · function

```
UE::SequenceNavigator::FNavigationToolView::ResetColumnSize::__anon100bb1dd0e02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 2138–2152

```
2136 Захват лямбды — [this, &InColumnId, &ToolRef]
2139 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
2141   Объявляет — const float DefaultSize = Columns[InColumnId]->GetFillWidth();
2142   Если (DefaultSize > 0.f)
2144     Записывает в ViewSaveState->ColumnsState.FindOrAdd(InColumnId).Size значение DefaultSize
2146     Вызывает ToolViewWidget->SetColumnWidth(InColumnId, DefaultSize)
2148     Вызывает ToolViewWidget->GenerateColumnState(InColumnId, ViewSaveState->ColumnsState.FindOrAdd(InColumnId))
2151 Возвращает true
```

<a id="sym-323450"></a>

## UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2155 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize(const FName InColumnId) const
```

AST · строки 2155–2193

```
2157 Если (!Columns.Contains(InColumnId) || !ToolViewWidget->IsColumnVisible(InColumnId))
2159   Возвращает false
2162 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
2163 Если (!Tool.IsValid())
2165   Возвращает false
2168 Объявляет — const FNavigationTool& ToolRef = *Tool;
2170 Объявляет — bool bCanReset = false;
2172 Вызывает Tool->ForEachProvider([this, &InColumnId, &ToolRef, &bCanReset] (const TSharedRef<FNavigationToolProvider>& InProvider) { const FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId); if (!ViewSaveState || !ViewSaveState->ColumnsState.Contains(InColumnId)) { return true; } const float DefaultSize = Columns[InColumnId]->GetFillWidth(); if (DefaultSize <= 0.f) { return true; } bCanReset |= ViewSaveState->ColumnsState[InColumnId].Size != DefaultSize; return true; })
2192 Возвращает bCanReset
```

<a id="sym-323451"></a>

## UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize::__anon100bb1dd0f02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2174 · function

```
UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize::__anon100bb1dd0f02(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 2174–2190

```
2172 Захват лямбды — [this, &InColumnId, &ToolRef, &bCanReset]
2175 Объявляет — const FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId);
2176 Если (!ViewSaveState || !ViewSaveState->ColumnsState.Contains(InColumnId))
2178   Возвращает true
2181 Объявляет — const float DefaultSize = Columns[InColumnId]->GetFillWidth();
2182 Если (DefaultSize <= 0.f)
2184   Возвращает true
2187 Обновляет bCanReset операцией |= с ViewSaveState->ColumnsState[InColumnId].Size != DefaultSize
2189 Возвращает true
```

<a id="sym-323452"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2195 · function

```
void UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes()
```

AST · строки 2195–2236

```
2197 Если (!ToolViewWidget.IsValid())
2199   Завершает вызов без значения
2202 Объявляет — const TSharedPtr<FNavigationTool> Tool = WeakTool.Pin();
2203 Если (!Tool.IsValid())
2205   Завершает вызов без значения
2208 Объявляет — const FNavigationTool& ToolRef = *Tool;
2210 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Pair : Columns)
2212   Объявляет — const FName& ColumnId = Pair.Key;
2214   Если (!ToolViewWidget->IsColumnVisible(ColumnId))
2216     Переходит к следующей итерации — continue;
2219   Объявляет — const float DefaultSize = Columns[ColumnId]->GetFillWidth();
2220   Если (DefaultSize <= 0.f)
2222     Переходит к следующей итерации — continue;
2225   Вызывает Tool->ForEachProvider([this, &ColumnId, &ToolRef, DefaultSize] (const TSharedRef<FNavigationToolProvider>& InProvider) { if (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId)) { ToolViewWidget->SetColumnWidth(ColumnId, DefaultSize); ToolViewWidget->GenerateColumnState(ColumnId, ViewSaveState->ColumnsState.FindOrAdd(ColumnId)); } return true; })
```

<a id="sym-323453"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes::__anon100bb1dd1002

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2227 · function

```
UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes::__anon100bb1dd1002(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 2227–2234

```
2225 Захват лямбды — [this, &ColumnId, &ToolRef, DefaultSize]
2228 Если (FNavigationToolViewSaveState* const ViewSaveState = InProvider->GetViewSaveState(ToolRef, ToolViewId))
2230   Вызывает ToolViewWidget->SetColumnWidth(ColumnId, DefaultSize)
2231   Вызывает ToolViewWidget->GenerateColumnState(ColumnId, ViewSaveState->ColumnsState.FindOrAdd(ColumnId))
2233 Возвращает true
```

<a id="sym-323454"></a>

## UE::SequenceNavigator::FNavigationToolView::CanResetAllColumnSizes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2238 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanResetAllColumnSizes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2238–2241

```
2240 Возвращает true
```

<a id="sym-323455"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2243 · function

```
void UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView()
```

AST · строки 2243–2312

```
2245 Объявляет — UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get();
2246 Если (!ToolSettings)
2248   Завершает вызов без значения
2251 Объявляет — TSet<FNavigationToolColumnView>& CustomColumnViews = ToolSettings->GetCustomColumnViews();
2253 Вызывает SaveColumnState()
2256 Объявляет — auto DoesColumnViewExist = [&CustomColumnViews](const FText& InViewName) { for (const FNavigationToolColumnView& ColumnView : CustomColumnViews) { if (ColumnView.ViewName.EqualTo(InViewName)) { return true; } } return false; };
2268 Объявляет — FNavigationToolColumnView NewColumnView;
2270 Цикл — for (int32 Index = 1; Index < INT_MAX; ++Index)
2272   Записывает в NewColumnView.ViewName значение FText::Format(LOCTEXT("ColumnViewName", "Column View {0}"), { Index })
2273   Если (!DoesColumnViewExist(NewColumnView.ViewName))
2275     Выходит из ближайшего цикла или switch — break;
2279 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Column : Columns)
2281   Объявляет — const FName ColumnId = Column.Value->GetColumnId();
2282   Если (IsColumnVisible(Column.Value))
2284     Вызывает NewColumnView.VisibleColumns.Add(ColumnId)
2289 Объявляет — FModalTextInputDialog InputDialog;
2290 Записывает в InputDialog.InputLabel значение LOCTEXT("NewColumnViewName_InputLabel", "New Column View Name")
2291 Если (!InputDialog.Open(NewColumnView.ViewName, NewColumnView.ViewName))
2293   Завершает вызов без значения
2296 Объявляет — bool bAlreadyExists = false;
2297 Вызывает CustomColumnViews.Add(NewColumnView, &bAlreadyExists)
2299 Если (bAlreadyExists)
2301   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok , LOCTEXT("AlreadyExistsErrorText", "Column view name already exists!"))
2303   Завершает вызов без значения
2306 Вызывает CustomColumnViews.Sort([](const FNavigationToolColumnView& InA, const FNavigationToolColumnView& InB) { return InA.ViewName.CompareTo(InB.ViewName) < 0; })
2311 Вызывает ToolSettings->SaveConfig()
```

<a id="sym-323456"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView::__anon100bb1dd1102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2257 · function

```
UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView::__anon100bb1dd1102(const FText& InViewName)
```

Лямбда AST · строки 2257–2266

```
2256 Захват лямбды — [&CustomColumnViews]
2258 Перебор — for (const FNavigationToolColumnView& ColumnView : CustomColumnViews)
2260   Если (ColumnView.ViewName.EqualTo(InViewName))
2262     Возвращает true
2265 Возвращает false
```

<a id="sym-323457"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView::__anon100bb1dd1202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2307 · function

```
UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView::__anon100bb1dd1202(const FNavigationToolColumnView& InA, const FNavigationToolColumnView& InB)
```

Лямбда AST · строки 2307–2309

```
2306 Захват лямбды — []
2308 Возвращает InA.ViewName.CompareTo(InB.ViewName) < 0
```

<a id="sym-323458"></a>

## UE::SequenceNavigator::FNavigationToolView::ApplyCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2314 · function

```
void UE::SequenceNavigator::FNavigationToolView::ApplyCustomColumnView(const FText InColumnViewName)
```

AST · строки 2314–2341

```
2316 Если (!ToolViewWidget.IsValid() || InColumnViewName.IsEmptyOrWhitespace())
2318   Завершает вызов без значения
2321 Объявляет — UNavigationToolSettings* const ToolSettings = WeakToolSettings.Get();
2322 Если (!ToolSettings)
2324   Завершает вызов без значения
2327 Объявляет — const FNavigationToolColumnView* const SavedColumnView = ToolSettings->FindCustomColumnView(InColumnViewName);
2328 Если (!SavedColumnView)
2330   Завершает вызов без значения
2333 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Column : Columns)
2335   Объявляет — const FName ColumnId = Column.Value->GetColumnId();
2336   Объявляет — const bool bColumnVisible = SavedColumnView->VisibleColumns.Contains(ColumnId);
2337   Вызывает ToolViewWidget->ShowHideColumn(ColumnId, bColumnVisible)
2340 Вызывает SaveColumnState()
```

<a id="sym-323459"></a>

## UE::SequenceNavigator::FNavigationToolView::CanFocusSingleSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2343 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanFocusSingleSelection() const
```

AST · строки 2343–2354

```
2345 Если (WeakSelectedItems.Num() == 1)
2347   Если (const FNavigationToolViewModelPtr SelectedItem = WeakSelectedItems[0].Pin())
2349     Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = SelectedItem.ImplicitCast();
2350     Возвращает SequenceItem && SequenceItem->GetSequence()
2353 Возвращает false
```

<a id="sym-323460"></a>

## UE::SequenceNavigator::FNavigationToolView::FocusSingleSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2356 · function

```
void UE::SequenceNavigator::FNavigationToolView::FocusSingleSelection()
```

AST · строки 2356–2388

```
2358 Если (WeakSelectedItems.Num() != 1)
2360   Завершает вызов без значения
2363 Объявляет — const FNavigationToolViewModelPtr SelectedItem = WeakSelectedItems[0].Pin();
2364 Если (!SelectedItem.IsValid())
2366   Завершает вызов без значения
2369 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = SelectedItem.ImplicitCast();
2370 Если (!SequenceItem.IsValid())
2372   Завершает вызов без значения
2375 Объявляет — UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
2376 Если (!Sequence)
2378   Завершает вызов без значения
2381 Объявляет — const TSharedPtr<INavigationTool> Tool = GetOwnerTool();
2382 Если (!Tool.IsValid())
2384   Завершает вызов без значения
2387 Вызывает FocusSequence(*Tool, *Sequence)
```

<a id="sym-323461"></a>

## UE::SequenceNavigator::FNavigationToolView::CanFocusInContentBrowser

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2390 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanFocusInContentBrowser() const
```

AST · строки 2390–2416

```
2392 Если (WeakSelectedItems.Num() != 1)
2394   Возвращает false
2397 Объявляет — const FNavigationToolViewModelPtr SelectedItem = WeakSelectedItems[0].Pin();
2398 Если (!SelectedItem.IsValid())
2400   Возвращает false
2403 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = SelectedItem.ImplicitCast();
2404 Если (!SequenceItem.IsValid())
2406   Возвращает false
2409 Объявляет — UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
2410 Если (!Sequence)
2412   Возвращает false
2415 Возвращает Cast<ULevelSequence>(Sequence) != nullptr
```

<a id="sym-323462"></a>

## UE::SequenceNavigator::FNavigationToolView::FocusInContentBrowser

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2418 · function

```
void UE::SequenceNavigator::FNavigationToolView::FocusInContentBrowser()
```

AST · строки 2418–2453

```
2420 Если (WeakSelectedItems.Num() != 1)
2422   Завершает вызов без значения
2425 Объявляет — const FNavigationToolViewModelPtr SelectedItem = WeakSelectedItems[0].Pin();
2426 Если (!SelectedItem.IsValid())
2428   Завершает вызов без значения
2431 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = SelectedItem.ImplicitCast();
2432 Если (!SequenceItem.IsValid())
2434   Завершает вызов без значения
2437 Объявляет — UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
2438 Если (!Sequence)
2440   Завершает вызов без значения
2443 Объявляет — ULevelSequence* const LevelSequence = Cast<ULevelSequence>(Sequence);
2444 Если (!LevelSequence)
2446   Завершает вызов без значения
2449 Объявляет — const TArray<UObject*> ObjectsToSync = { LevelSequence };
2451 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2452 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-323463"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.cpp, строка 2455 · function

```
bool UE::SequenceNavigator::FNavigationToolView::UpdateFilters()
```

AST · строки 2455–2476

```
2457 Если (!bFilterUpdateRequested)
2459   Возвращает false
2462 Объявляет — const TSharedPtr<INavigationTool> Tool = GetOwnerTool();
2463 Если (!Tool.IsValid())
2465   Возвращает false
2468 Объявляет — const FNavigationToolFilterData PreviousFilterData = FilterBar->GetFilterData();
2469 Объявляет — const FNavigationToolFilterData& FilterData = FilterBar->FilterNodes();
2472 Записывает в bFilterUpdateRequested значение false
2475 Возвращает PreviousFilterData != FilterData
```

<a id="sym-323464"></a>

## UE::SequenceNavigator::FNavigationToolView::FPrivateToken::FPrivateToken

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 41 · prototype

```
UE::SequenceNavigator::FNavigationToolView::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323465"></a>

## UE::SequenceNavigator::FNavigationToolView::FNavigationToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 44 · prototype

```
UE::SequenceNavigator::FNavigationToolView::FNavigationToolView(FPrivateToken)
```

[Разбор связанной реализации](symbols-0324.md#sym-323318)

<a id="sym-323466"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 48 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::CreateColumns(const TSharedRef<FNavigationToolProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0324.md#sym-323325)

Комментарий исходника

```
Creates columns from a specific provider
```

<a id="sym-323467"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateDefaultColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 50 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::CreateDefaultColumnViews(const TSharedRef<FNavigationToolProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0324.md#sym-323326)

<a id="sym-323468"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateInstance

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 58 · prototype

```
TSharedRef<FNavigationToolView> UE::SequenceNavigator::FNavigationToolView::CreateInstance(const int32 InToolViewId,const TSharedRef<FNavigationTool> & InTool,const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0324.md#sym-323327)

Комментарий исходника

```
Creates a Navigation Tool View Instance and register it to the Navigation Tool
@param InToolViewId the Id assigned to the Instance created
@param InTool the Navigation Tool this Instance View belongs to
@param InBaseCommandList the base command list
```

<a id="sym-323469"></a>

## UE::SequenceNavigator::FNavigationToolView::PostLoad

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 62 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::PostLoad()
```

[Разбор связанной реализации](symbols-0324.md#sym-323328)

<a id="sym-323470"></a>

## UE::SequenceNavigator::FNavigationToolView::OnToolSettingsChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 65 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::OnToolSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323329)

Комментарий исходника

```
Called when the UNavigationToolSettings has a property change
```

<a id="sym-323471"></a>

## UE::SequenceNavigator::FNavigationToolView::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 67 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0324.md#sym-323330)

<a id="sym-323472"></a>

## UE::SequenceNavigator::FNavigationToolView::BindCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 69 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0324.md#sym-323331)

<a id="sym-323473"></a>

## UE::SequenceNavigator::FNavigationToolView::GetBaseCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 71 · prototype

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationToolView::GetBaseCommandList() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323332)

<a id="sym-323474"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 72 · function

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationToolView::GetViewCommandList() const
```

AST · строки 72–72

```
72 Возвращает ViewCommandList
```

<a id="sym-323475"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateRecentViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 75 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::UpdateRecentViews()
```

[Разбор связанной реализации](symbols-0324.md#sym-323333)

Комментарий исходника

```
Notifies FNavigationTool so that this view instance becomes the most recent interacted outliner view
```

<a id="sym-323476"></a>

## UE::SequenceNavigator::FNavigationToolView::IsMostRecentToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 78 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsMostRecentToolView() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323334)

Комментарий исходника

```
Returns whether this view instance is the most recently interacted between the instances in FNavigationTool
```

<a id="sym-323477"></a>

## UE::SequenceNavigator::FNavigationToolView::GetToolViewId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 80 · function

```
int32 UE::SequenceNavigator::FNavigationToolView::GetToolViewId() const
```

AST · строки 80–80

```
80 Возвращает ToolViewId
```

<a id="sym-323478"></a>

## UE::SequenceNavigator::FNavigationToolView::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 83 · prototype

```
TSharedPtr<INavigationTool> UE::SequenceNavigator::FNavigationToolView::GetOwnerTool() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323336)

Комментарий исходника

```
~ Begin INavigationToolView
```

<a id="sym-323479"></a>

## UE::SequenceNavigator::FNavigationToolView::GetToolWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 84 · prototype

```
TSharedPtr<SWidget> UE::SequenceNavigator::FNavigationToolView::GetToolWidget() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323337)

<a id="sym-323480"></a>

## UE::SequenceNavigator::FNavigationToolView::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 85 · prototype

```
TSharedPtr<ISequencer> UE::SequenceNavigator::FNavigationToolView::GetSequencer() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323335)

<a id="sym-323481"></a>

## UE::SequenceNavigator::FNavigationToolView::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 86 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0324.md#sym-323340)

<a id="sym-323482"></a>

## UE::SequenceNavigator::FNavigationToolView::GetOnToolViewRefreshed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 87 · function

```
FOnToolViewRefreshed & UE::SequenceNavigator::FNavigationToolView::GetOnToolViewRefreshed()
```

Границы Ctags · строки 87–87

```
87 Возвращает OnToolViewRefreshed
```

<a id="sym-323483"></a>

## UE::SequenceNavigator::FNavigationToolView::SetKeyboardFocus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 88 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-0324.md#sym-323342)

<a id="sym-323484"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 89 · prototype

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewMode() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323379)

<a id="sym-323485"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 90 · prototype

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewMode() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323380)

<a id="sym-323486"></a>

## UE::SequenceNavigator::FNavigationToolView::GetColumnMenuContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 91 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolView::GetColumnMenuContent(const FName InColumnId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323447)

<a id="sym-323487"></a>

## UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 92 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323350)

<a id="sym-323488"></a>

## UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 94 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const ENavigationToolItemViewMode InViewMode,const TSet<FNavigationToolViewModelWeakPtr> & InWeakRecursionDisallowedItems) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323351)

<a id="sym-323489"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 98 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemReadOnly(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323361)

<a id="sym-323490"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 99 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectItem(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323362)

<a id="sym-323491"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 100 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SelectItems(TArray<FNavigationToolViewModelWeakPtr> InWeakItems,const ENavigationToolItemSelectionFlags InFlags=ENavigationToolItemSelectionFlags::SignalSelectionChange)
```

[Разбор связанной реализации](symbols-0324.md#sym-323356)

<a id="sym-323492"></a>

## UE::SequenceNavigator::FNavigationToolView::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 102 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ClearItemSelection(const bool bInSignalSelectionChange=true)
```

[Разбор связанной реализации](symbols-0324.md#sym-323358)

<a id="sym-323493"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 103 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemSelected(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323363)

<a id="sym-323494"></a>

## UE::SequenceNavigator::FNavigationToolView::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 104 · prototype

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::FNavigationToolView::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323353)

<a id="sym-323495"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 114 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemExpanded(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInUseFilter=true) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323364)

Комментарий исходника

```
virtual FReply OnDragDetected(const FGeometry& InGeometry
, const FPointerEvent& InPointerEvent
, const FNavigationToolViewModelWeakPtr InWeakTargetItem) override;
virtual FReply OnDrop(const FDragDropEvent& InDragDropEvent
, const EItemDropZone InDropZone
, const FNavigationToolViewModelWeakPtr InWeakTargetItem) override;
virtual TOptional<EItemDropZone> OnCanDrop(const FDragDropEvent& InDragDropEvent
, const EItemDropZone InDropZone
, const FNavigationToolViewModelWeakPtr InWeakTargetItem) const override;
```

<a id="sym-323496"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 115 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetItemExpansion(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand,const bool bInUseFilter=true)
```

[Разбор связанной реализации](symbols-0324.md#sym-323365)

<a id="sym-323497"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemExpansionRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 117 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetItemExpansionRecursive(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInExpand)
```

[Разбор связанной реализации](symbols-0324.md#sym-323366)

<a id="sym-323498"></a>

## UE::SequenceNavigator::FNavigationToolView::SetParentItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 118 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetParentItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand)
```

[Разбор связанной реализации](symbols-0324.md#sym-323367)

<a id="sym-323499"></a>

## UE::SequenceNavigator::FNavigationToolView::CanExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 119 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanExpandAll() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323426)

<a id="sym-323500"></a>

## UE::SequenceNavigator::FNavigationToolView::ExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 120 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ExpandAll()
```

[Разбор связанной реализации](symbols-0324.md#sym-323425)

<a id="sym-323501"></a>

## UE::SequenceNavigator::FNavigationToolView::CollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 121 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::CollapseAll()
```

[Разбор связанной реализации](symbols-0324.md#sym-323427)

<a id="sym-323502"></a>

## UE::SequenceNavigator::FNavigationToolView::CanCollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 122 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanCollapseAll() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323428)

<a id="sym-323503"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 125 · prototype

```
FReply UE::SequenceNavigator::FNavigationToolView::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323402)

<a id="sym-323504"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 128 · prototype

```
FReply UE::SequenceNavigator::FNavigationToolView::OnDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323404)

<a id="sym-323505"></a>

## UE::SequenceNavigator::FNavigationToolView::OnCanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 131 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolView::OnCanDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323405)

<a id="sym-323506"></a>

## UE::SequenceNavigator::FNavigationToolView::CreateItemContextMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 135 · prototype

```
TSharedPtr<SWidget> UE::SequenceNavigator::FNavigationToolView::CreateItemContextMenu()
```

[Разбор связанной реализации](symbols-0324.md#sym-323338)

<a id="sym-323507"></a>

## UE::SequenceNavigator::FNavigationToolView::GetColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 138 · function

```
const TMap<FName,TSharedPtr<INavigationToolColumn>> & UE::SequenceNavigator::FNavigationToolView::GetColumns() const
```

Границы Ctags · строки 138–138

```
138 Возвращает Columns
```

<a id="sym-323508"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 141 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowColumnByDefault(const TSharedPtr<INavigationToolColumn> & InColumn) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323339)

Комментарий исходника

```
Whether the given column should be shown by default. This is only used at the start when creating the columns
```

<a id="sym-323509"></a>

## UE::SequenceNavigator::FNavigationToolView::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 144 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::Refresh()
```

[Разбор связанной реализации](symbols-0324.md#sym-323341)

Комментарий исходника

```
Refreshes the items visible in this view and refreshes the Navigation Tool widget if it was created
```

<a id="sym-323510"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateRootVisibleItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 147 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::UpdateRootVisibleItems()
```

[Разбор связанной реализации](symbols-0324.md#sym-323343)

Комментарий исходника

```
Refreshes the items that will be at the top level of the tree (e.g. Actors with no parent item)
```

<a id="sym-323511"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 150 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::UpdateItemExpansions()
```

[Разбор связанной реализации](symbols-0324.md#sym-323344)

Комментарий исходника

```
Updates the item expansions in the tree widget based on whether the Items have the expanded flag or not
```

<a id="sym-323512"></a>

## UE::SequenceNavigator::FNavigationToolView::NotifyObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 153 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::NotifyObjectsReplaced()
```

[Разбор связанной реализации](symbols-0324.md#sym-323345)

Комментарий исходника

```
Called when object replacement has taken place. Used to invalidate the widget for painting
```

<a id="sym-323513"></a>

## UE::SequenceNavigator::FNavigationToolView::GetRootItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 156 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolView::GetRootItem() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323346)

Комментарий исходника

```
The root item of the tree. Convenience function to get the RootItem from FNavigationTool
```

<a id="sym-323514"></a>

## UE::SequenceNavigator::FNavigationToolView::GetRootVisibleItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 159 · prototype

```
const TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::FNavigationToolView::GetRootVisibleItems() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323347)

Комментарий исходника

```
Gets the top level items that should be visible in the tree. This can differ between views depending on filters and other factors
```

<a id="sym-323515"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveViewItemFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 161 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveViewItemFlags(const FNavigationToolViewModelWeakPtr & InWeakItem,const ENavigationToolItemFlags InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323348)

<a id="sym-323516"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewItemFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 164 · prototype

```
ENavigationToolItemFlags UE::SequenceNavigator::FNavigationToolView::GetViewItemFlags(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323349)

<a id="sym-323517"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemBrushColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 166 · prototype

```
FLinearColor UE::SequenceNavigator::FNavigationToolView::GetItemBrushColor(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323352)

<a id="sym-323518"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewSelectedItemCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 169 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolView::GetViewSelectedItemCount() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323354)

Комментарий исходника

```
Gets the Currently Selected Item Count in the Tree View
```

<a id="sym-323519"></a>

## UE::SequenceNavigator::FNavigationToolView::CalculateVisibleItemCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 172 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolView::CalculateVisibleItemCount() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323355)

Комментарий исходника

```
Calculates the amount of Items that are visible in this Navigation Tool View
```

<a id="sym-323520"></a>

## UE::SequenceNavigator::FNavigationToolView::IsSyncingItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 175 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsSyncingItemSelection() const
```

AST · строки 175–175

```
175 Возвращает bSyncingItemSelection
```

<a id="sym-323521"></a>

## UE::SequenceNavigator::FNavigationToolView::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 177 · function

```
TSharedPtr<FNavigationToolFilterBar> UE::SequenceNavigator::FNavigationToolView::GetFilterBar() const
```

AST · строки 177–177

```
177 Возвращает FilterBar
```

<a id="sym-323522"></a>

## UE::SequenceNavigator::FNavigationToolView::NotifyItemSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 180 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::NotifyItemSelectionChanged(const TArray<FNavigationToolViewModelWeakPtr> & InWeakSelectedItems,const FNavigationToolViewModelPtr & InItem,const bool bInUpdateModeTools)
```

[Разбор связанной реализации](symbols-0324.md#sym-323360)

Комментарий исходника

```
Called when Item selection has changed. This can be called by the Navigation Tool Widget or by the View itself if there's no ToolWidget
```

<a id="sym-323523"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 185 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowItem(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInUseFilters,const ENavigationToolItemViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323369)

Комментарий исходника

```
Return whether the given item should be visible in this Navigation Tool Instance
```

<a id="sym-323524"></a>

## UE::SequenceNavigator::FNavigationToolView::GetVisibleChildIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 189 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolView::GetVisibleChildIndex(const FNavigationToolViewModelPtr & InParentItem,const FNavigationToolViewModelPtr & InChildItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323371)

Комментарий исходника

```
Returns the Index of the Child from the Parent's Children Visible List (Visible List can vary between Tool Instances)
```

<a id="sym-323525"></a>

## UE::SequenceNavigator::FNavigationToolView::GetVisibleChildAt

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 192 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolView::GetVisibleChildAt(const FNavigationToolViewModelPtr & InParentItem,const int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323372)

Комментарий исходника

```
Returns the Child from the Parent's Children Visible List at the given Index (Visible List can vary between Tool Instances)
```

<a id="sym-323526"></a>

## UE::SequenceNavigator::FNavigationToolView::IsToolLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 195 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsToolLocked() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323373)

Комментарий исходника

```
Returns whether the Tool is Locked. See FNavigationTool::IsToolLocked
```

<a id="sym-323527"></a>

## UE::SequenceNavigator::FNavigationToolView::ShowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 201 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ShowColumn(const TSharedPtr<INavigationToolColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0324.md#sym-323374)

Комментарий исходника

```
Activate an Item Column
@param InColumn the column to activate
```

<a id="sym-323528"></a>

## UE::SequenceNavigator::FNavigationToolView::ShowColumnById

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 207 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ShowColumnById(const FName & InColumnId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323375)

Комментарий исходника

```
Activate the Item Column with the given ID
@param InColumnId the filter id associated with the Filter to activate
```

<a id="sym-323529"></a>

## UE::SequenceNavigator::FNavigationToolView::HideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 213 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::HideColumn(const TSharedPtr<INavigationToolColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0324.md#sym-323376)

Комментарий исходника

```
Deactivates the given Item Column
@param InColumn the filter to remove from the active filter list
```

<a id="sym-323530"></a>

## UE::SequenceNavigator::FNavigationToolView::IsColumnVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 216 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsColumnVisible(const TSharedPtr<INavigationToolColumn> & InColumn) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323377)

Комментарий исходника

```
Whether the given Column is in the Active Column List
```

<a id="sym-323531"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 218 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleViewModeSupport(ENavigationToolItemViewMode & InOutViewMode,ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323381)

<a id="sym-323532"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleItemDefaultViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 219 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleItemDefaultViewModeSupport(ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323382)

<a id="sym-323533"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleItemProxyViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 220 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleItemProxyViewModeSupport(ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323383)

<a id="sym-323534"></a>

## UE::SequenceNavigator::FNavigationToolView::GetViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 222 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetViewModeCheckState(ENavigationToolItemViewMode InViewMode,ENavigationToolItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323384)

<a id="sym-323535"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 223 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetItemDefaultViewModeCheckState(ENavigationToolItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323385)

<a id="sym-323536"></a>

## UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewModeCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 224 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetItemProxyViewModeCheckState(ENavigationToolItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323386)

<a id="sym-323537"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 230 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleMutedHierarchy()
```

[Разбор связанной реализации](symbols-0324.md#sym-323387)

Комментарий исходника

```
Action to turn Muted Hierarchy on or off
@see bUseMutedHierarchy
```

<a id="sym-323538"></a>

## UE::SequenceNavigator::FNavigationToolView::CanToggleMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 231 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanToggleMutedHierarchy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–231

```
231 Возвращает true
```

<a id="sym-323539"></a>

## UE::SequenceNavigator::FNavigationToolView::IsMutedHierarchyActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 232 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsMutedHierarchyActive() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323388)

<a id="sym-323540"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 238 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleAutoExpandToSelection()
```

[Разбор связанной реализации](symbols-0324.md#sym-323389)

Комментарий исходника

```
Action to turn Auto Expand to Selection on or off
@see bAutoExpandToSelection
```

<a id="sym-323541"></a>

## UE::SequenceNavigator::FNavigationToolView::CanToggleAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 239 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanToggleAutoExpandToSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–239

```
239 Возвращает true
```

<a id="sym-323542"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 240 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldAutoExpandToSelection() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323390)

<a id="sym-323543"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 242 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleUseShortNames()
```

[Разбор связанной реализации](symbols-0324.md#sym-323391)

<a id="sym-323544"></a>

## UE::SequenceNavigator::FNavigationToolView::CanToggleUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 243 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanToggleUseShortNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 243–243

```
243 Возвращает true
```

<a id="sym-323545"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 244 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldUseShortNames() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323392)

<a id="sym-323546"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleShowItemFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 246 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleShowItemFilters()
```

[Разбор связанной реализации](symbols-0324.md#sym-323393)

<a id="sym-323547"></a>

## UE::SequenceNavigator::FNavigationToolView::CanToggleShowItemFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 247 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanToggleShowItemFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 247–247

```
247 Возвращает true
```

<a id="sym-323548"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowItemFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 248 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowItemFilters() const
```

AST · строки 248–248

```
248 Возвращает bShowItemFilters
```

<a id="sym-323549"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 250 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleShowItemColumns()
```

[Разбор связанной реализации](symbols-0324.md#sym-323394)

<a id="sym-323550"></a>

## UE::SequenceNavigator::FNavigationToolView::CanToggleShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 251 · function

```
bool UE::SequenceNavigator::FNavigationToolView::CanToggleShowItemColumns() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–251

```
251 Возвращает true
```

<a id="sym-323551"></a>

## UE::SequenceNavigator::FNavigationToolView::ShouldShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 252 · function

```
bool UE::SequenceNavigator::FNavigationToolView::ShouldShowItemColumns() const
```

AST · строки 252–252

```
252 Возвращает bShowItemColumns
```

<a id="sym-323552"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 255 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetItemTypeHidden(const FName InItemTypeName,const bool bInHidden)
```

[Разбор связанной реализации](symbols-0324.md#sym-323395)

Комментарий исходника

```
Sets whether the given item type should be hidden or not
```

<a id="sym-323553"></a>

## UE::SequenceNavigator::FNavigationToolView::ToggleHideItemTypes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 258 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ToggleHideItemTypes(const FName InItemTypeName)
```

[Разбор связанной реализации](symbols-0324.md#sym-323396)

Комментарий исходника

```
Toggles the given Item Types to Hide/Show
```

<a id="sym-323554"></a>

## UE::SequenceNavigator::FNavigationToolView::GetToggleHideItemTypesState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 259 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolView::GetToggleHideItemTypesState(const FName InItemTypeName) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323397)

<a id="sym-323555"></a>

## UE::SequenceNavigator::FNavigationToolView::HideItemType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 263 · function

```
void UE::SequenceNavigator::FNavigationToolView::HideItemType()
```

AST · строки 263–266

```
265 Вызывает SetItemTypeHidden(InItemType::GetTypeTable().GetTypeName(), true)
```

<a id="sym-323556"></a>

## UE::SequenceNavigator::FNavigationToolView::ExposeItemType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 270 · function

```
void UE::SequenceNavigator::FNavigationToolView::ExposeItemType()
```

AST · строки 270–273

```
272 Вызывает SetItemTypeHidden(InItemType::GetTypeTable().GetTypeName(), false)
```

<a id="sym-323557"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 276 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden(const FName InItemTypeName) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323398)

Комментарий исходника

```
Whether the given Outliner Item Type is currently hidden in this Outliner View
```

<a id="sym-323558"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 277 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden(const FNavigationToolViewModelPtr & InItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323399)

<a id="sym-323559"></a>

## UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 280 · function

```
bool UE::SequenceNavigator::FNavigationToolView::IsItemTypeHidden() const
```

AST · строки 280–283

```
282 Возвращает IsItemTypeHidden(InItemType::GetStaticTypeName())
```

<a id="sym-323560"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 286 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::OnDragEnter(const FDragDropEvent & InDragDropEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323400)

Комментарий исходника

```
Called when a drag enters the Navigation Tool widgets for the given item (if null, treat as root)
```

<a id="sym-323561"></a>

## UE::SequenceNavigator::FNavigationToolView::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 290 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::OnDragLeave(const FDragDropEvent & InDragDropEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323401)

Комментарий исходника

```
Called when a drag leaves the Navigation Tool widgets for the given item (if null, treat as root)
```

<a id="sym-323562"></a>

## UE::SequenceNavigator::FNavigationToolView::SetDragIntoTreeRoot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 294 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetDragIntoTreeRoot(const bool bInIsDraggingIntoTreeRoot)
```

[Разбор связанной реализации](symbols-0324.md#sym-323406)

Комментарий исходника

```
Called when there's a drag being started/ended to the Navigation Tool widget as a whole (i.e. root) and not an individual item
```

<a id="sym-323563"></a>

## UE::SequenceNavigator::FNavigationToolView::RenameSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 296 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::RenameSelected()
```

[Разбор связанной реализации](symbols-0324.md#sym-323407)

<a id="sym-323564"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetRenaming

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 297 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ResetRenaming()
```

[Разбор связанной реализации](symbols-0324.md#sym-323409)

<a id="sym-323565"></a>

## UE::SequenceNavigator::FNavigationToolView::OnItemRenameAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 298 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::OnItemRenameAction(const ENavigationToolRenameAction InRenameAction,const TSharedPtr<INavigationToolView> & InToolView)
```

[Разбор связанной реализации](symbols-0324.md#sym-323410)

<a id="sym-323566"></a>

## UE::SequenceNavigator::FNavigationToolView::CanRenameSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 299 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanRenameSelected() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323411)

<a id="sym-323567"></a>

## UE::SequenceNavigator::FNavigationToolView::DeleteSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 301 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::DeleteSelected()
```

[Разбор связанной реализации](symbols-0324.md#sym-323412)

<a id="sym-323568"></a>

## UE::SequenceNavigator::FNavigationToolView::CanDeleteSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 302 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanDeleteSelected() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323414)

<a id="sym-323569"></a>

## UE::SequenceNavigator::FNavigationToolView::DuplicateSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 304 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::DuplicateSelected()
```

[Разбор связанной реализации](symbols-0324.md#sym-323415)

<a id="sym-323570"></a>

## UE::SequenceNavigator::FNavigationToolView::CanDuplicateSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 305 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanDuplicateSelected() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323416)

<a id="sym-323571"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 307 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SelectChildren(const bool bInIsRecursive)
```

[Разбор связанной реализации](symbols-0324.md#sym-323417)

<a id="sym-323572"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 308 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectChildren() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323418)

<a id="sym-323573"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 310 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SelectParent()
```

[Разбор связанной реализации](symbols-0324.md#sym-323419)

<a id="sym-323574"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 311 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectParent() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323420)

<a id="sym-323575"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectFirstChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 313 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SelectFirstChild()
```

[Разбор связанной реализации](symbols-0324.md#sym-323421)

<a id="sym-323576"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectFirstChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 314 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectFirstChild() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323422)

<a id="sym-323577"></a>

## UE::SequenceNavigator::FNavigationToolView::SelectSibling

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 316 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SelectSibling(const int32 InDeltaIndex)
```

[Разбор связанной реализации](symbols-0324.md#sym-323423)

<a id="sym-323578"></a>

## UE::SequenceNavigator::FNavigationToolView::CanSelectSibling

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 317 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanSelectSibling() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323424)

<a id="sym-323579"></a>

## UE::SequenceNavigator::FNavigationToolView::OnItemExpansionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 320 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::OnItemExpansionChanged(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0324.md#sym-323368)

Комментарий исходника

```
Called when the given item's expansion state (expanded/collapsed) has changed
```

<a id="sym-323580"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollNextIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 322 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ScrollNextIntoView()
```

[Разбор связанной реализации](symbols-0324.md#sym-323429)

<a id="sym-323581"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollPrevIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 323 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ScrollPrevIntoView()
```

[Разбор связанной реализации](symbols-0324.md#sym-323430)

<a id="sym-323582"></a>

## UE::SequenceNavigator::FNavigationToolView::CanScrollNextIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 324 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanScrollNextIntoView() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323431)

<a id="sym-323583"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollDeltaIndexIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 325 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ScrollDeltaIndexIntoView(const int32 InDeltaIndex)
```

[Разбор связанной реализации](symbols-0324.md#sym-323432)

<a id="sym-323584"></a>

## UE::SequenceNavigator::FNavigationToolView::ScrollItemIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 326 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ScrollItemIntoView(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323433)

<a id="sym-323585"></a>

## UE::SequenceNavigator::FNavigationToolView::SortAndSelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 329 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SortAndSelectItems(TArray<FNavigationToolViewModelWeakPtr> InWeakItemsToSelect)
```

[Разбор связанной реализации](symbols-0324.md#sym-323434)

Комментарий исходника

```
Sorts the given Items in the user-defined order and selects them, and if the Widget is valid focusing to the item in the Widget
```

<a id="sym-323586"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveViewState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 332 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveViewState(const TSharedRef<FNavigationToolProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0324.md#sym-323438)

Комментарий исходника

```
Save the current state of the Navigation Tool
```

<a id="sym-323587"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadViewState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 334 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::LoadViewState(const TSharedRef<FNavigationToolProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0324.md#sym-323439)

Комментарий исходника

```
Load the current state of the Navigation Tool
```

<a id="sym-323588"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveColumnState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 337 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveColumnState(const FName InColumnId=NAME_None)
```

[Разбор связанной реализации](symbols-0324.md#sym-323440)

<a id="sym-323589"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetColumnSize

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 339 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ResetColumnSize(const FName InColumnId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323448)

<a id="sym-323590"></a>

## UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 340 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanResetColumnSize(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323450)

<a id="sym-323591"></a>

## UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 342 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ResetVisibleColumnSizes()
```

[Разбор связанной реализации](symbols-0324.md#sym-323452)

<a id="sym-323592"></a>

## UE::SequenceNavigator::FNavigationToolView::CanResetAllColumnSizes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 343 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanResetAllColumnSizes() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323454)

<a id="sym-323593"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 346 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveNewCustomColumnView()
```

[Разбор связанной реализации](symbols-0324.md#sym-323455)

Комментарий исходника

```
Display a modal dialog for saving a new custom column view
```

<a id="sym-323594"></a>

## UE::SequenceNavigator::FNavigationToolView::ApplyCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 349 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::ApplyCustomColumnView(const FText InColumnViewName)
```

[Разбор связанной реализации](symbols-0324.md#sym-323458)

Комментарий исходника

```
Apply a saved custom column view by name
```

<a id="sym-323595"></a>

## UE::SequenceNavigator::FNavigationToolView::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 353 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::Init(const TSharedRef<FNavigationTool> & InTool,const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0324.md#sym-323320)

Комментарий исходника

```
Initializes the Navigation Tool Instance. Only executed once
```

<a id="sym-323596"></a>

## UE::SequenceNavigator::FNavigationToolView::SetItemSelectionImpl

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 356 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SetItemSelectionImpl(TArray<FNavigationToolViewModelWeakPtr> && InWeakItems,const bool bSignalSelectionChange)
```

[Разбор связанной реализации](symbols-0324.md#sym-323359)

Комментарий исходника

```
Sets the Selected Items to be the given Items in this List.
```

<a id="sym-323597"></a>

## UE::SequenceNavigator::FNavigationToolView::RefreshTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 359 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::RefreshTool(const bool bInImmediateRefresh)
```

[Разбор связанной реализации](symbols-0324.md#sym-323435)

Комментарий исходника

```
Triggers a Refresh on the FNavigationTool
```

<a id="sym-323598"></a>

## UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 361 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::EnsureToolViewCount(const int32 InToolViewId) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323436)

<a id="sym-323599"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveFilterState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 364 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveFilterState(FNavigationToolViewSaveState & OutViewSaveState)
```

[Разбор связанной реализации](symbols-0324.md#sym-323443)

<a id="sym-323600"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadFilterState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 366 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::LoadFilterState(const FNavigationToolViewSaveState & InViewSaveState,const bool bInDisableAllFilters=true,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-0324.md#sym-323444)

<a id="sym-323601"></a>

## UE::SequenceNavigator::FNavigationToolView::SaveToolViewItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 371 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::SaveToolViewItems(FNavigationToolViewSaveState & OutViewSaveState)
```

[Разбор связанной реализации](symbols-0324.md#sym-323445)

Комментарий исходника

```
Save the Item State in the Navigation Tool Widget (e.g. Item Scoped Flags)
```

<a id="sym-323602"></a>

## UE::SequenceNavigator::FNavigationToolView::LoadToolViewItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 373 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::LoadToolViewItems(FNavigationToolViewSaveState & InViewSaveState)
```

[Разбор связанной реализации](symbols-0324.md#sym-323446)

Комментарий исходника

```
Load the Item State in the Navigation Tool Widget (e.g. Item Scoped Flags)
```

<a id="sym-323603"></a>

## UE::SequenceNavigator::FNavigationToolView::CanFocusSingleSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 375 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanFocusSingleSelection() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323459)

<a id="sym-323604"></a>

## UE::SequenceNavigator::FNavigationToolView::FocusSingleSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 376 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::FocusSingleSelection()
```

[Разбор связанной реализации](symbols-0324.md#sym-323460)

<a id="sym-323605"></a>

## UE::SequenceNavigator::FNavigationToolView::CanFocusInContentBrowser

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 378 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::CanFocusInContentBrowser() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323461)

<a id="sym-323606"></a>

## UE::SequenceNavigator::FNavigationToolView::FocusInContentBrowser

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 379 · prototype

```
void UE::SequenceNavigator::FNavigationToolView::FocusInContentBrowser()
```

[Разбор связанной реализации](symbols-0324.md#sym-323462)

<a id="sym-323607"></a>

## UE::SequenceNavigator::FNavigationToolView::UpdateFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/NavigationToolView.h, строка 381 · prototype

```
bool UE::SequenceNavigator::FNavigationToolView::UpdateFilters()
```

[Разбор связанной реализации](symbols-0324.md#sym-323463)

<a id="sym-323608"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 16 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

AST · строки 16–25

```
18 Вызывает INavigationToolProvider::OnExtendColumnViews(OutColumnViews)
20 Вызывает ExtendedColumnViewNames.Reset(OutColumnViews.Num())
21 Перебор — for (const FNavigationToolColumnView& ColumnView : OutColumnViews)
23   Вызывает ExtendedColumnViewNames.Add(ColumnView.ViewName)
```

<a id="sym-323609"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 27 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

AST · строки 27–36

```
29 Вызывает INavigationToolProvider::OnExtendBuiltInFilters(OutFilterParams)
31 Вызывает ExtendedBuiltInFilterNames.Reset(OutFilterParams.Num())
32 Перебор — for (const FNavigationToolBuiltInFilterParams& FilterParams : OutFilterParams)
34   Вызывает ExtendedBuiltInFilterNames.Add(FilterParams.GetFilterId())
```

<a id="sym-323610"></a>

## UE::SequenceNavigator::FNavigationToolProvider::UpdateItemIdContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 38 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::UpdateItemIdContexts(const INavigationTool & InTool)
```

AST с фрагментами · строки 38–90

```
40 Объявляет — FNavigationToolSaveState* const SaveState = GetSaveState(InTool);
41 Если (!SaveState)
43   Завершает вызов без значения
46 Объявляет — const FString ContextString = GetIdentifier().ToString();
49 Если (SaveState->ContextPath == ContextString)
51   Завершает вызов без значения
54 Операция — ON_SCOPE_EXIT { SaveState->ContextPath = ContextString; }
59 Объявляет — auto FixItemIdMap = [&ContextPath = SaveState->ContextPath, &ContextString]<typename InValueType>(TMap<FString, InValueType>& InItemIdMap) { TMap<FString, InValueType> ItemIdMapTemp = InItemIdMap; for (TPair<FString, InValueType>& Pair : ItemIdMapTemp) { FSoftObjectPath ObjectPath; ObjectPath.SetPath(ContextPath); FString AssetPath = ObjectPath.GetAssetPath().ToString(); if (AssetPath.IsEmpty() || Pair.Key.StartsWith(AssetPath)) { InItemIdMap.Remove(Pair.Key); Pair.Key.RemoveFromStart(AssetPath); Pair.Key.RemoveFromStart(TEXT(":")); FSoftObjectPath NewPath; NewPath.SetPath(ContextString); NewPath.SetSubPathString(Pair.Key); InItemIdMap.Add(NewPath.ToString(), Pair.Value); } } };
84 Вызывает FixItemIdMap(SaveState->ItemColorMap)
86 Перебор — for (FNavigationToolViewSaveState& ViewState : SaveState->ToolViewSaveStates)
88   Вызывает FixItemIdMap(ViewState.ViewItemFlags)
```

<a id="sym-323611"></a>

## UE::SequenceNavigator::FNavigationToolProvider::GetViewSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 92 · function

```
FNavigationToolViewSaveState * UE::SequenceNavigator::FNavigationToolProvider::GetViewSaveState(const INavigationTool & InTool,const int32 InToolViewId) const
```

AST · строки 92–108

```
94 Объявляет — FNavigationToolSaveState* const SaveState = GetSaveState(InTool);
95 Если (!SaveState)
97   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "GetViewSaveState(): Save state is NULL!")
98   Возвращает nullptr
101 Если (!SaveState->ToolViewSaveStates.IsValidIndex(InToolViewId))
103   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "GetViewSaveState(): Invalid tool view Id: %d", InToolViewId)
104   Возвращает nullptr
107 Возвращает &SaveState->ToolViewSaveStates[InToolViewId]
```

<a id="sym-323612"></a>

## UE::SequenceNavigator::FNavigationToolProvider::EnsureToolViewCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 110 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::EnsureToolViewCount(const INavigationTool & InTool,const int32 InToolViewId)
```

AST · строки 110–126

```
112 Объявляет — FNavigationToolSaveState* const SaveState = GetSaveState(InTool);
113 Если (!SaveState)
115   Вызывает UE_LOGF(LogSequenceNavigator, Warning, "EnsureToolViewCount(): Save state is NULL!")
116   Завершает вызов без значения
119 Объявляет — const int32 CurrentCount = SaveState->ToolViewSaveStates.Num();
120 Объявляет — const int32 MinViewCount = InToolViewId + 1;
122 Если (CurrentCount < MinViewCount)
124   Вызывает SaveState->ToolViewSaveStates.AddDefaulted(MinViewCount - CurrentCount)
```

<a id="sym-323613"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnToolItemCanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 128 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolProvider::OnToolItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

AST · строки 128–133

```
132 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-323614"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnToolItemAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 135 · function

```
FReply UE::SequenceNavigator::FNavigationToolProvider::OnToolItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–140

```
139 Возвращает FReply::Unhandled()
```

<a id="sym-323615"></a>

## UE::SequenceNavigator::FNavigationToolProvider::Activate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 142 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::Activate(FNavigationTool & InTool)
```

AST · строки 142–165

```
144 Объявляет — const FName ProviderId = GetIdentifier();
145 Вызывает UE_LOGF(LogSequenceNavigator, Log, "Activating provider: %ls", *ProviderId.ToString())
147 Если (const TSharedPtr<FUICommandList> BaseCommandList = InTool.GetBaseCommandList())
149   Вызывает BindCommands(BaseCommandList.ToSharedRef())
152 Вызывает LoadState(InTool)
154 Объявляет — const TSharedRef<FNavigationToolProvider> SharedThisRef = SharedThis(this);
156 Вызывает InTool.ForEachToolView([&SharedThisRef](const TSharedRef<FNavigationToolView>& InToolView) { InToolView->CreateColumns(SharedThisRef); InToolView->CreateDefaultColumnViews(SharedThisRef); })
162 Вызывает InTool.RefreshColumnView()
164 Вызывает OnActivate()
```

<a id="sym-323616"></a>

## UE::SequenceNavigator::FNavigationToolProvider::Activate::__anonc90fe9ba0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 157 · function

```
UE::SequenceNavigator::FNavigationToolProvider::Activate::__anonc90fe9ba0102(const TSharedRef<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — [&SharedThisRef]
158 Вызывает InToolView->CreateColumns(SharedThisRef)
159 Вызывает InToolView->CreateDefaultColumnViews(SharedThisRef)
```

<a id="sym-323617"></a>

## UE::SequenceNavigator::FNavigationToolProvider::Deactivate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 167 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::Deactivate(FNavigationTool & InTool)
```

AST · строки 167–175

```
169 Объявляет — const FName ProviderId = GetIdentifier();
170 Вызывает UE_LOGF(LogSequenceNavigator, Log, "Deactivating provider: %ls", *ProviderId.ToString())
172 Вызывает CleanupExtendedColumnViews()
174 Вызывает OnDeactivate()
```

<a id="sym-323618"></a>

## UE::SequenceNavigator::FNavigationToolProvider::CleanupExtendedColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 177 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::CleanupExtendedColumnViews()
```

AST · строки 177–193

```
179 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
180 Если (!ToolSettings)
182   Завершает вызов без значения
185 Объявляет — TSet<FNavigationToolColumnView>& CustomColumnViews = ToolSettings->GetCustomColumnViews();
187 Перебор — for (const FText& ColumnViewName : ExtendedColumnViewNames)
189   Вызывает CustomColumnViews.Remove(ColumnViewName)
192 Вызывает ToolSettings->SaveConfig()
```

<a id="sym-323619"></a>

## UE::SequenceNavigator::FNavigationToolProvider::IsSequenceSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 195 · function

```
bool UE::SequenceNavigator::FNavigationToolProvider::IsSequenceSupported(UMovieSceneSequence * const InSequence) const
```

AST · строки 195–202

```
197 Если (InSequence)
199   Возвращает GetSupportedSequenceClasses().Contains(InSequence->GetClass())
201 Возвращает false
```

<a id="sym-323620"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 204 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveState(FNavigationTool & InTool)
```

AST · строки 204–233

```
206 Объявляет — const FName ProviderId = GetIdentifier();
207 Вызывает UE_LOGF(LogSequenceNavigator, Log, "Saving provider state: %ls", *ProviderId.ToString())
209 Вызывает SaveSerializedTree(InTool, /*bInResetTree*/true)
211 Объявляет — const TSharedRef<FNavigationToolProvider> SharedThisRef = SharedThis(this);
213 Вызывает InTool.ForEachToolView([&SharedThisRef](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->SaveViewState(SharedThisRef); })
218 Если (FNavigationToolSaveState* const SaveState = GetSaveState(InTool))
221   Объявляет — TArray<FString> ItemIds;
222   Вызывает SaveState->ItemColorMap.GetKeys(ItemIds)
223   Перебор — for (const FString& ItemId : ItemIds)
225     Если (!InTool.FindItem(ItemId).IsValid())
227       Вызывает SaveState->ItemColorMap.Remove(ItemId)
232 Вызывает UpdateItemIdContexts(InTool)
```

<a id="sym-323621"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveState::__anonc90fe9ba0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 214 · function

```
UE::SequenceNavigator::FNavigationToolProvider::SaveState::__anonc90fe9ba0202(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&SharedThisRef]
215 Вызывает InToolView->SaveViewState(SharedThisRef)
```

<a id="sym-323622"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 235 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::LoadState(FNavigationTool & InTool)
```

AST · строки 235–268

```
237 Объявляет — const FNavigationToolViewModelPtr RootItem = InTool.GetTreeRoot().Pin();
238 Если (!RootItem.IsValid())
240   Завершает вызов без значения
243 Объявляет — FNavigationToolSaveState* const SaveState = GetSaveState(InTool);
244 Если (!SaveState)
246   Завершает вызов без значения
249 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
250 Если (!ToolSettings)
252   Завершает вызов без значения
255 Объявляет — const FName ProviderId = GetIdentifier();
256 Вызывает UE_LOGF(LogSequenceNavigator, Log, "Loading provider state: %ls", *ProviderId.ToString())
258 Вызывает UpdateItemIdContexts(InTool)
260 Вызывает LoadSerializedTree(RootItem, &SaveState->SerializedTree)
262 Объявляет — const TSharedRef<FNavigationToolProvider> SharedThisRef = SharedThis(this);
264 Вызывает InTool.ForEachToolView([&SharedThisRef](const TSharedPtr<FNavigationToolView>& InToolView) { InToolView->LoadViewState(SharedThisRef); })
```

<a id="sym-323623"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadState::__anonc90fe9ba0302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 265 · function

```
UE::SequenceNavigator::FNavigationToolProvider::LoadState::__anonc90fe9ba0302(const TSharedPtr<FNavigationToolView>& InToolView)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&SharedThisRef]
266 Вызывает InToolView->LoadViewState(SharedThisRef)
```

<a id="sym-323624"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTree

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 270 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTree(FNavigationTool & InTool,const bool bInResetTree)
```

AST · строки 270–290

```
272 Объявляет — const FNavigationToolViewModelPtr RootItem = InTool.GetTreeRoot().Pin();
273 Если (!RootItem.IsValid())
275   Завершает вызов без значения
278 Объявляет — FNavigationToolSaveState* const SaveState = GetSaveState(InTool);
279 Если (!SaveState)
281   Завершает вызов без значения
284 Если (bInResetTree)
286   Вызывает SaveState->SerializedTree.Reset()
289 Вызывает SaveSerializedTreeRecursive(RootItem, SaveState->SerializedTree)
```

<a id="sym-323625"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTreeRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 292 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTreeRecursive(const FNavigationToolViewModelPtr & InParentItem,FNavigationToolSerializedTree & InSerializedTree)
```

AST · строки 292–314

```
295 Объявляет — const TArray<FNavigationToolViewModelWeakPtr>& WeakChildren = InParentItem->GetChildren();
297 Объявляет — const FNavigationToolSerializedItem ParentSceneItem = InParentItem->MakeSerializedItem();
299 Цикл — for (int32 Index = 0; Index < WeakChildren.Num(); ++Index)
301   Если (const FNavigationToolViewModelPtr ChildItem = WeakChildren[Index].Pin())
303     Если (ChildItem->ShouldSort())
305       Объявляет — const FNavigationToolSerializedItem SceneItem = ChildItem->MakeSerializedItem();
306       Если (SceneItem.IsValid())
308         Вызывает InSerializedTree.GetOrAddTreeNode(SceneItem, ParentSceneItem)
311     Вызывает SaveSerializedTreeRecursive(ChildItem, InSerializedTree)
```

<a id="sym-323626"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 316 · function

```
void UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree(const FNavigationToolViewModelPtr & InParentItem,FNavigationToolSerializedTree * const InSerializedTree)
```

AST · строки 316–350

```
319 Объявляет — using namespace ItemUtils;
321 Объявляет — TArray<FNavigationToolViewModelWeakPtr>& WeakChildren = InParentItem->GetChildrenMutable();
323 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakSortable;
324 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakUnsortable;
325 Вызывает SplitSortableAndUnsortableItems(WeakChildren, WeakSortable, WeakUnsortable)
329 Если (InSerializedTree)
331   Вызывает WeakSortable.Sort([InSerializedTree](const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB) { const TViewModelPtr<INavigationToolItem> ItemA = InWeakItemA.Pin(); const TViewModelPtr<INavigationToolItem> ItemB = InWeakItemB.Pin(); const FNavigationToolSerializedTreeNode* const NodeA = ItemA.IsValid() ? InSerializedTree->FindTreeNode(ItemA->MakeSerializedItem()) : nullptr; const FNavigationToolSerializedTreeNode* const NodeB = ItemB.IsValid() ? InSerializedTree->FindTreeNode(ItemB->MakeSerializedItem()) : nullptr; return FNavigationToolSerializedTree::CompareTreeItemOrder(NodeA, NodeB); })
343 Записывает в WeakChildren значение MoveTemp(WeakUnsortable)
344 Вызывает WeakChildren.Append(MoveTemp(WeakSortable))
346 Перебор — for (FNavigationToolViewModelWeakPtr& WeakChild : WeakChildren)
348   Вызывает LoadSerializedTree(WeakChild.Pin(), InSerializedTree)
```

<a id="sym-323627"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree::__anonc90fe9ba0402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Providers/NavigationToolProvider.cpp, строка 332 · function

```
UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree::__anonc90fe9ba0402(const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB)
```

Лямбда AST · строки 332–340

```
331 Захват лямбды — [InSerializedTree]
333 Объявляет — const TViewModelPtr<INavigationToolItem> ItemA = InWeakItemA.Pin();
334 Объявляет — const TViewModelPtr<INavigationToolItem> ItemB = InWeakItemB.Pin();
335 Объявляет — const FNavigationToolSerializedTreeNode* const NodeA = ItemA.IsValid() ? InSerializedTree->FindTreeNode(ItemA->MakeSerializedItem()) : nullptr;
337 Объявляет — const FNavigationToolSerializedTreeNode* const NodeB = ItemB.IsValid() ? InSerializedTree->FindTreeNode(ItemB->MakeSerializedItem()) : nullptr;
339 Возвращает FNavigationToolSerializedTree::CompareTreeItemOrder(NodeA, NodeB)
```

<a id="sym-323628"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSequenceNavigator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-323629"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogSequenceNavigator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-323630"></a>

## FSequenceNavigatorModule::StartupModule

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorModule.cpp, строка 28 · function

```
void FSequenceNavigatorModule::StartupModule()
```

AST · строки 28–33

```
30 Объявляет — using namespace UE::SequenceNavigator;
32 Вызывает FNavigationToolCommands::Register()
```

<a id="sym-323631"></a>

## FSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorModule.cpp, строка 35 · function

```
void FSequenceNavigatorModule::ShutdownModule()
```

AST · строки 35–40

```
37 Объявляет — using namespace UE::SequenceNavigator;
39 Вызывает FNavigationToolCommands::Unregister()
```

<a id="sym-323632"></a>

## FSequenceNavigatorModule::StartupModule

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorModule.h, строка 11 · prototype

```
void FSequenceNavigatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0324.md#sym-323630)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-323633"></a>

## FSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/SequenceNavigatorModule.h, строка 12 · prototype

```
void FSequenceNavigatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0324.md#sym-323631)

<a id="sym-323634"></a>

## UE::SequenceNavigator::RecordUsageAnalytics

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 25 · function

```
void UE::SequenceNavigator::RecordUsageAnalytics(const FString & InParamName,const FString & InParamValue)
```

AST · строки 25–32

```
27 Если (FEngineAnalytics::IsAvailable())
29   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.SequenceNavigator") , InParamName, InParamValue)
```

<a id="sym-323635"></a>

## UE::SequenceNavigator::FindSourceControlState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 34 · function

```
FSourceControlStatePtr UE::SequenceNavigator::FindSourceControlState(UPackage * const InPackage)
```

AST · строки 34–54

```
36 Если (!InPackage)
38   Возвращает nullptr
41 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
42 Если (!SourceControlModule.IsEnabled())
44   Возвращает nullptr
47 Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
48 Если (!SourceControlProvider.IsAvailable())
50   Возвращает nullptr
53 Возвращает SourceControlProvider.GetState(InPackage, EStateCacheUsage::Use)
```

<a id="sym-323636"></a>

## UE::SequenceNavigator::FindSourceControlStatusBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 56 · function

```
const FSlateBrush * UE::SequenceNavigator::FindSourceControlStatusBrush(UPackage * const InPackage)
```

AST · строки 56–67

```
58 Если (const FSourceControlStatePtr SourceControlState = FindSourceControlState(InPackage))
60   Объявляет — const FSlateIcon Icon = SourceControlState->GetIcon();
61   Если (Icon.IsSet())
63     Возвращает Icon.GetIcon()
66 Возвращает nullptr
```

<a id="sym-323637"></a>

## UE::SequenceNavigator::FindSourceControlStatusText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 69 · function

```
FText UE::SequenceNavigator::FindSourceControlStatusText(UPackage * const InPackage)
```

AST · строки 69–76

```
71 Если (const FSourceControlStatePtr SourceControlState = FindSourceControlState(InPackage))
73   Возвращает SourceControlState->GetDisplayTooltip()
75 Возвращает FText::GetEmpty()
```

<a id="sym-323638"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 78 · function

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence)
```

AST · строки 78–111

```
80 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer();
81 Если (!Sequencer.IsValid())
83   Завершает вызов без значения
86 Если (Sequencer->GetRootMovieSceneSequence() == &InSequence)
88   Вызывает Sequencer->ResetToNewRootSequence(InSequence)
89   Завершает вызов без значения
92 Если (Sequencer->GetFocusedMovieSceneSequence() == &InSequence)
94   Завершает вызов без значения
97 Объявляет — FMovieSceneEvaluationState* const EvaluationState = Sequencer->GetEvaluationState();
98 Если (!EvaluationState)
100   Завершает вызов без значения
103 Объявляет — FMovieSceneSequenceIDRef SequenceID = EvaluationState->FindSequenceId(&InSequence);
104 Объявляет — UMovieSceneSubSection* const SubSection = Sequencer->FindSubSection(SequenceID);
105 Если (!SubSection)
107   Завершает вызов без значения
110 Вызывает Sequencer->FocusSequenceInstance(*SubSection)
```

<a id="sym-323639"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 113 · function

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolSequence & InSequenceItem)
```

AST · строки 113–129

```
117 Вызывает FocusSequence(InTool, InSequence)
119 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
121   Если (UMovieSceneSubSection* const SubSection = InSequenceItem.GetSubSection())
123     Вызывает Sequencer->EmptySelection()
124     Вызывает Sequencer->SelectSection(SubSection)
128 Вызывает RecordUsageAnalytics(TEXT("FocusItemInSequencer"), TEXT("SubSection"))
```

<a id="sym-323640"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 131 · function

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolTrack & InTrackItem)
```

AST · строки 131–158

```
135 Объявляет — using namespace Sequencer;
137 Вызывает FocusSequence(InTool, InSequence)
139 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
141   Если (UMovieSceneTrack* const Track = InTrackItem.GetTrack())
143     Вызывает Sequencer->EmptySelection()
144     Вызывает Sequencer->SelectTrack(Track)
146     Если (const TSharedPtr<SOutlinerView> OutlinerView = Sequencer->GetOutlinerViewWidget())
148       Если (const TViewModelPtr<FTrackModel> TrackModel = InTrackItem.GetViewModel())
150         Вызывает OutlinerView->ExpandCollapseNode(TrackModel, true, ETreeRecursion::NonRecursive)
151         Вызывает OutlinerView->RequestScrollIntoView(TrackModel)
157 Вызывает RecordUsageAnalytics(TEXT("FocusItemInSequencer"), TEXT("Track"))
```

<a id="sym-323641"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 160 · function

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolBinding & InBindingItem)
```

AST · строки 160–183

```
164 Объявляет — using namespace Sequencer;
166 Вызывает FocusSequence(InTool, InSequence)
168 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
170   Вызывает SelectSequencerBindingTrack(*Sequencer, InBindingItem.GetBinding().GetObjectGuid())
172   Если (const TSharedPtr<SOutlinerView> OutlinerView = Sequencer->GetOutlinerViewWidget())
174     Если (const TViewModelPtr<FObjectBindingModel> ObjectBindingViewModel = InBindingItem.GetViewModel())
176       Вызывает OutlinerView->ExpandCollapseNode(ObjectBindingViewModel, true, ETreeRecursion::NonRecursive)
177       Вызывает OutlinerView->RequestScrollIntoView(ObjectBindingViewModel)
182 Вызывает RecordUsageAnalytics(TEXT("FocusItemInSequencer"), TEXT("ObjectBinding"))
```

<a id="sym-323642"></a>

## UE::SequenceNavigator::SelectSequencerBindingTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 185 · function

```
void UE::SequenceNavigator::SelectSequencerBindingTrack(const ISequencer & InSequencer,const FGuid & InObjectId)
```

AST · строки 185–221

```
187 Объявляет — using namespace Sequencer;
189 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
190 Если (!ViewModel.IsValid())
192   Завершает вызов без значения
195 Объявляет — const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
196 Если (!Selection.IsValid())
198   Завершает вызов без значения
201 Объявляет — const FViewModelPtr RootViewModel = ViewModel->GetRootModel();
202 Если (!Selection.IsValid())
204   Завершает вызов без значения
207 Объявляет — const FObjectBindingModelStorageExtension* const ObjectBindingStorage = RootViewModel->CastDynamic<FObjectBindingModelStorageExtension>();
208 Если (!ObjectBindingStorage)
210   Завершает вызов без значения
213 Объявляет — const TSharedPtr<FObjectBindingModel> ObjectBindingModel = ObjectBindingStorage->FindModelForObjectBinding(InObjectId);
214 Если (!ObjectBindingModel.IsValid())
216   Завершает вызов без значения
219 Вызывает Selection->Empty()
220 Вызывает Selection->Outliner.Select(ObjectBindingModel)
```

<a id="sym-323643"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 223 · function

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FMovieSceneMarkedFrame & InMarkedFrame)
```

AST · строки 223–233

```
227 Вызывает FocusSequence(InTool, InSequence)
229 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
231   Вызывает Sequencer->SetGlobalTime(InMarkedFrame.FrameNumber)
```

<a id="sym-323644"></a>

## UE::SequenceNavigator::FocusItemInSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 235 · function

```
void UE::SequenceNavigator::FocusItemInSequencer(const INavigationTool & InTool,const FNavigationToolViewModelPtr & InItem)
```

AST · строки 235–258

```
237 Если (const TViewModelPtr<FNavigationToolSequence> SequenceItem = InItem.ImplicitCast())
239   Если (UMovieSceneSequence* const ParentSequence = SequenceItem->GetSequence())
241     Вызывает FocusSequence(InTool, *ParentSequence)
244 Иначе
244   Если (const TViewModelPtr<FNavigationToolTrack> TrackItem = InItem.ImplicitCast())
246     Если (UMovieSceneSequence* const Sequence = TrackItem->GetSequence())
248       Вызывает FocusSequence(InTool, *Sequence, *TrackItem)
251   Иначе
251     Если (const TViewModelPtr<FNavigationToolBinding> BindingItem = InItem.ImplicitCast())
253       Если (UMovieSceneSequence* const Sequence = BindingItem->GetSequence())
255         Вызывает FocusSequence(InTool, *Sequence, *BindingItem)
```

<a id="sym-323645"></a>

## UE::SequenceNavigator::ResolveSequenceID

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 260 · function

```
FMovieSceneSequenceID UE::SequenceNavigator::ResolveSequenceID(const ISequencer & InSequencer,UMovieSceneSequence * const InSequence)
```

AST · строки 260–267

```
262 Если (FMovieSceneEvaluationState* const EvaluationState = InSequencer.GetSharedPlaybackState()->FindCapability<FMovieSceneEvaluationState>())
264   Возвращает EvaluationState->FindSequenceId(InSequence)
266 Возвращает FMovieSceneSequenceID()
```

<a id="sym-323646"></a>

## UE::SequenceNavigator::ResolveBoundObjects

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.cpp, строка 269 · function

```
TArrayView<TWeakObjectPtr<>> UE::SequenceNavigator::ResolveBoundObjects(const ISequencer & InSequencer,UMovieSceneSequence * const InSequence,const FGuid & InBindingId)
```

AST · строки 269–281

```
272 Объявляет — const TSharedRef<const MovieScene::FSharedPlaybackState> SharedPlaybackState = InSequencer.GetSharedPlaybackState();
274 Если (FMovieSceneEvaluationState* const EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
276   Объявляет — FMovieSceneSequenceIDRef SequenceID = EvaluationState->FindSequenceId(InSequence);
277   Возвращает EvaluationState->FindBoundObjects(InBindingId, SequenceID, SharedPlaybackState)
280 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-323647"></a>

## UE::SequenceNavigator::RecordUsageAnalytics

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 30 · prototype

```
void UE::SequenceNavigator::RecordUsageAnalytics(const FString & InParamName,const FString & InParamValue)
```

[Разбор связанной реализации](symbols-0324.md#sym-323634)

Комментарий исходника

```
Records usage analytics for the Sequence Navigator tool.
@param InParamName Parameter name string
@param InParamValue Parameter value string
```

<a id="sym-323648"></a>

## UE::SequenceNavigator::FindSourceControlState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 37 · prototype

```
FSourceControlStatePtr UE::SequenceNavigator::FindSourceControlState(UPackage * const InPackage)
```

[Разбор связанной реализации](symbols-0324.md#sym-323635)

Комментарий исходника

```
Find the source control state for a given package.
@param InPackage The package for which the source control state is being queried.
@return The source control state if available, otherwise nullptr.
```

<a id="sym-323649"></a>

## UE::SequenceNavigator::FindSourceControlStatusBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 44 · prototype

```
const FSlateBrush * UE::SequenceNavigator::FindSourceControlStatusBrush(UPackage * const InPackage)
```

[Разбор связанной реализации](symbols-0324.md#sym-323636)

Комментарий исходника

```
Find the source control status brush associated with a given package.
@param InPackage The package for which the source control status brush is being queried.
@return A pointer to the slate brush representing the source control status, or nullptr if unavailable.
```

<a id="sym-323650"></a>

## UE::SequenceNavigator::FindSourceControlStatusText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 51 · prototype

```
FText UE::SequenceNavigator::FindSourceControlStatusText(UPackage * const InPackage)
```

[Разбор связанной реализации](symbols-0324.md#sym-323637)

Комментарий исходника

```
Find the source control status text for the specified package.
@param InPackage The package for which the source control status text is being requested.
@return The tooltip text representing the source control status if available, otherwise an empty text.
```

<a id="sym-323651"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 58 · prototype

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence)
```

[Разбор связанной реализации](symbols-0324.md#sym-323638)

Комментарий исходника

```
Focuses a sub-movie scene (MovieScene within a MovieScene) in the sequencer.
@param InTool The Navigation Tool that manages scene sequences.
@param InSequence The movie scene sequence to focus on.
```

<a id="sym-323652"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 66 · prototype

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolSequence & InSequenceItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323639)

Комментарий исходника

```
Focuses a sub-movie scene (MovieScene within a MovieScene) in the sequencer.
@param InTool The Navigation Tool that manages scene sequences.
@param InSequence The movie scene sequence to focus on.
@param InSequenceItem Optional sequence item to select in the sequence.
```

<a id="sym-323653"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 76 · prototype

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolTrack & InTrackItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323640)

Комментарий исходника

```
Focuses a sub-movie scene (MovieScene within a MovieScene) in the sequencer.
@param InTool The Navigation Tool that manages scene sequences.
@param InSequence The movie scene sequence to focus on.
@param InTrackItem Optional track item to select in the sequence.
```

<a id="sym-323654"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 86 · prototype

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FNavigationToolBinding & InBindingItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323641)

Комментарий исходника

```
Focuses a sub-movie scene (MovieScene within a MovieScene) in the sequencer.
@param InTool The Navigation Tool that manages scene sequences.
@param InSequence The movie scene sequence to focus on.
@param InBindingItem Optional binding item to select in the sequence.
```

<a id="sym-323655"></a>

## UE::SequenceNavigator::SelectSequencerBindingTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 91 · prototype

```
void UE::SequenceNavigator::SelectSequencerBindingTrack(const ISequencer & InSequencer,const FGuid & InObjectId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323642)

Комментарий исходника

```
Selects an object binding track in a sequencer.
```

<a id="sym-323656"></a>

## UE::SequenceNavigator::FocusSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 99 · prototype

```
void UE::SequenceNavigator::FocusSequence(const INavigationTool & InTool,UMovieSceneSequence & InSequence,const FMovieSceneMarkedFrame & InMarkedFrame)
```

[Разбор связанной реализации](symbols-0324.md#sym-323643)

Комментарий исходника

```
Focuses a sub-movie scene (MovieScene within a MovieScene) in the sequencer.
@param InTool The Navigation Tool that manages scene sequences.
@param InSequence The movie scene sequence to focus on.
@param InMarkedFrame Optional marked frame to select in the sequence.
```

<a id="sym-323657"></a>

## UE::SequenceNavigator::FocusItemInSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 103 · prototype

```
void UE::SequenceNavigator::FocusItemInSequencer(const INavigationTool & InTool,const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323644)

<a id="sym-323658"></a>

## UE::SequenceNavigator::ResolveSequenceID

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 112 · prototype

```
FMovieSceneSequenceID UE::SequenceNavigator::ResolveSequenceID(const ISequencer & InSequencer,UMovieSceneSequence * const InSequence)
```

[Разбор связанной реализации](symbols-0324.md#sym-323645)

Комментарий исходника

```
Resolve the sequence ID for a given sequence within the provided sequencer.
@param InSequencer The sequencer instance to retrieve the sequence ID from.
@param InSequence The sequence whose ID is to be resolved.
@return The resolved sequence ID if found, otherwise an empty sequence ID.
```

<a id="sym-323659"></a>

## UE::SequenceNavigator::ResolveBoundObjects

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMiscUtils.h, строка 121 · prototype

```
TArrayView<TWeakObjectPtr<>> UE::SequenceNavigator::ResolveBoundObjects(const ISequencer & InSequencer,UMovieSceneSequence * const InSequence,const FGuid & InBindingId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323646)

Комментарий исходника

```
Resolves the objects bound to a specified binding ID within a sequence.
@param InSequencer The sequencer instance used for evaluating bindings and sequences.
@param InSequence The movie scene sequence to search for bindings.
@param InBindingId The binding ID whose bound objects are being resolved.
@return A view of the objects bound to the specified binding ID in the specified sequence.
```

<a id="sym-323660"></a>

## UE::SequenceNavigator::ConvertToDisplayRateTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 13 · function

```
FFrameTime UE::SequenceNavigator::ConvertToDisplayRateTime(const UMovieSceneSequence & InSequence,const FFrameTime & InTime)
```

AST · строки 13–22

```
15 Если (UMovieScene* const MovieScene = InSequence.GetMovieScene())
17   Возвращает ConvertFrameTime(InTime , MovieScene->GetTickResolution() , MovieScene->GetDisplayRate())
21 Возвращает 0
```

<a id="sym-323661"></a>

## UE::SequenceNavigator::ConvertToTickResolutionTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 24 · function

```
FFrameTime UE::SequenceNavigator::ConvertToTickResolutionTime(const UMovieSceneSequence & InSequence,const FFrameTime & InTime)
```

AST · строки 24–33

```
26 Если (UMovieScene* const MovieScene = InSequence.GetMovieScene())
28   Возвращает ConvertFrameTime(InTime , MovieScene->GetDisplayRate() , MovieScene->GetTickResolution())
32 Возвращает 0
```

<a id="sym-323662"></a>

## UE::SequenceNavigator::FindSequenceSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 35 · function

```
UMovieSceneSubSection * UE::SequenceNavigator::FindSequenceSubSection(ISequencer & InSequencer,UMovieSceneSequence * const InSequence)
```

AST · строки 35–46

```
37 Объявляет — FMovieSceneEvaluationState* const EvaluationState = InSequencer.GetEvaluationState();
38 Если (!EvaluationState)
40   Возвращает nullptr
43 Объявляет — FMovieSceneSequenceIDRef SequenceID = EvaluationState->FindSequenceId(InSequence);
45 Возвращает InSequencer.FindSubSection(SequenceID)
```

<a id="sym-323663"></a>

## UE::SequenceNavigator::IsGloballyMarkedFramesForSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 48 · function

```
bool UE::SequenceNavigator::IsGloballyMarkedFramesForSequence(UMovieSceneSequence * const InSequence)
```

AST · строки 48–62

```
50 Если (!InSequence)
52   Возвращает false
55 Объявляет — const UMovieScene* const MovieScene = InSequence->GetMovieScene();
56 Если (!MovieScene)
58   Возвращает false
61 Возвращает MovieScene->GetGloballyShowMarkedFrames()
```

<a id="sym-323664"></a>

## UE::SequenceNavigator::ShowGloballyMarkedFramesForSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 64 · function

```
void UE::SequenceNavigator::ShowGloballyMarkedFramesForSequence(ISequencer & InSequencer,UMovieSceneSequence * const InSequence,const bool bInVisible)
```

AST · строки 64–89

```
66 Если (!InSequence)
68   Завершает вызов без значения
71 Объявляет — UMovieScene* const MovieScene = InSequence->GetMovieScene();
72 Если (!MovieScene)
74   Завершает вызов без значения
77 Если (MovieScene->IsReadOnly())
79   Вызывает FSequencerUtilities::ShowReadOnlyError()
80   Завершает вызов без значения
83 Вызывает InSequence->Modify()
84 Вызывает MovieScene->Modify()
86 Вызывает MovieScene->SetGloballyShowMarkedFrames(bInVisible)
```

<a id="sym-323665"></a>

## UE::SequenceNavigator::ModifySequenceAndMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 91 · function

```
void UE::SequenceNavigator::ModifySequenceAndMovieScene(UMovieSceneSequence * const InSequence)
```

AST · строки 91–106

```
93 Если (!InSequence)
95   Завершает вызов без значения
98 Объявляет — UMovieScene* const MovieScene = InSequence->GetMovieScene();
99 Если (!MovieScene)
101   Завершает вызов без значения
104 Вызывает InSequence->Modify()
105 Вызывает MovieScene->Modify()
```

<a id="sym-323666"></a>

## UE::SequenceNavigator::GetSequenceSubSections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.cpp, строка 108 · function

```
void UE::SequenceNavigator::GetSequenceSubSections(UMovieSceneSequence * const InSequence,TArray<UMovieSceneSubSection * > & OutSubSections)
```

AST · строки 108–128

```
110 Если (!InSequence)
112   Завершает вызов без значения
115 Объявляет — const UMovieScene* const MovieScene = InSequence->GetMovieScene();
116 Если (!MovieScene)
118   Завершает вызов без значения
121 Перебор — for (UMovieSceneSection* const Section : MovieScene->GetAllSections())
123   Если (UMovieSceneSubSection* const SubSection = Cast<UMovieSceneSubSection>(Section))
125     Вызывает OutSubSections.Add(SubSection)
```

<a id="sym-323667"></a>

## UE::SequenceNavigator::ConvertToDisplayRateTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 16 · prototype

```
FFrameTime UE::SequenceNavigator::ConvertToDisplayRateTime(const UMovieSceneSequence & InSequence,const FFrameTime & InTime)
```

[Разбор связанной реализации](symbols-0324.md#sym-323660)

<a id="sym-323668"></a>

## UE::SequenceNavigator::ConvertToTickResolutionTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 17 · prototype

```
FFrameTime UE::SequenceNavigator::ConvertToTickResolutionTime(const UMovieSceneSequence & InSequence,const FFrameTime & InTime)
```

[Разбор связанной реализации](symbols-0324.md#sym-323661)

<a id="sym-323669"></a>

## UE::SequenceNavigator::FindSequenceSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 25 · prototype

```
UMovieSceneSubSection * UE::SequenceNavigator::FindSequenceSubSection(ISequencer & InSequencer,UMovieSceneSequence * const InSequence)
```

[Разбор связанной реализации](symbols-0324.md#sym-323662)

Комментарий исходника

```
Finds the subsection corresponding to a given sequence within the specified sequencer.
@param InSequencer The sequencer to search within.
@param InSequence The movie scene sequence for which the subsection is to be found.
@return The found movie scene subsection, or nullptr if no matching subsection is found.
```

<a id="sym-323670"></a>

## UE::SequenceNavigator::IsGloballyMarkedFramesForSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 32 · prototype

```
bool UE::SequenceNavigator::IsGloballyMarkedFramesForSequence(UMovieSceneSequence * const InSequence)
```

[Разбор связанной реализации](symbols-0324.md#sym-323663)

Комментарий исходника

```
Checks if globally marked frames are enabled for the given movie scene sequence.
@param InSequence The movie scene sequence to check.
@return True if globally marked frames are enabled for the specified sequence, false otherwise.
```

<a id="sym-323671"></a>

## UE::SequenceNavigator::ShowGloballyMarkedFramesForSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 40 · prototype

```
void UE::SequenceNavigator::ShowGloballyMarkedFramesForSequence(ISequencer & InSequencer,UMovieSceneSequence * const InSequence,const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323664)

Комментарий исходника

```
Toggles the visibility of globally marked frames for the specified sequence within the provided sequencer.
@param InSequencer The sequencer controlling the movie scene.
@param InSequence The movie scene sequence for which the globally marked frame visibility is to be changed.
@param bInVisible Indicates whether the globally marked frames should be visible (true) or hidden (false).
```

<a id="sym-323672"></a>

## UE::SequenceNavigator::ModifySequenceAndMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 47 · prototype

```
void UE::SequenceNavigator::ModifySequenceAndMovieScene(UMovieSceneSequence * const InSequence)
```

[Разбор связанной реализации](symbols-0324.md#sym-323665)

Комментарий исходника

```
Modifies the given sequence and its associated movie scene to ensure they are marked as modified.
@param InSequence The movie scene sequence to modify, including its associated movie scene.
```

<a id="sym-323673"></a>

## UE::SequenceNavigator::GetSequenceSubSections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Utils/NavigationToolMovieSceneUtils.h, строка 54 · prototype

```
void UE::SequenceNavigator::GetSequenceSubSections(UMovieSceneSequence * const InSequence,TArray<UMovieSceneSubSection * > & OutSubSections)
```

[Разбор связанной реализации](symbols-0324.md#sym-323666)

Комментарий исходника

```
Retrieves all sections as subsections from the given movie scene sequence.
@param InSequence The movie scene sequence to retrieve subsections from.
@param OutSubSections The array to be populated with found movie scene subsections.
```

<a id="sym-323674"></a>

## UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 22 · prototype

```
UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnColorEntrySelected,FName EntryName)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnColorEntrySelected,FName EntryName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-323675"></a>

## UE::SequenceNavigator::SNavigationToolColorEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 27 · function

```
UE::SequenceNavigator::SNavigationToolColorEntry::SLATE_BEGIN_ARGS(SNavigationToolColorEntry)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-323676"></a>

## UE::SequenceNavigator::SNavigationToolColorEntry::SLATE_EVENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 28 · function

```
UE::SequenceNavigator::SNavigationToolColorEntry::SLATE_EVENT(FOnColorEntrySelected,OnColorEntrySelected)
```

Границы Ctags · строки 28–69

```
34 Записывает в ColorEntryName значение InEntryName
35 Записывает в MenuButtonStyle значение &FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("Menu.Button"))
37 Записывает в OnColorEntrySelected значение InArgs._OnColorEntrySelected
39 Операция — ChildSlot [ SNew(SBox) .WidthOverride(120.f) [ SNew(SBorder) .BorderImage(this, &SNavigationToolColorEntry::GetBorderImage) .Padding(FMargin(12.f, 1.f, 12.f, 1.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.8f) .Padding(FMargin(0.f, 2.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromName(InEntryName)) .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(SBorder) [ SNew(SColorBlock) .Color(InEntryColor) ] ] ] ] ]
```

<a id="sym-323677"></a>

## UE::SequenceNavigator::SNavigationToolColorEntry::GetBorderImage

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 71 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolColorEntry::GetBorderImage() const
```

AST · строки 71–78

```
73 Если (IsHovered())
75   Возвращает &MenuButtonStyle->Hovered
77 Возвращает &MenuButtonStyle->Normal
```

<a id="sym-323678"></a>

## UE::SequenceNavigator::SNavigationToolColorEntry::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 80 · function

```
FReply UE::SequenceNavigator::SNavigationToolColorEntry::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 80–87

```
82 Если (OnColorEntrySelected.IsBound())
84   Возвращает OnColorEntrySelected.Execute(ColorEntryName)
86 Возвращает FReply::Handled()
```

<a id="sym-323679"></a>

## UE::SequenceNavigator::FColorDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 98 · prototype

```
UE::SequenceNavigator::FColorDragDropOp::DRAG_DROP_OPERATOR_TYPE(FColorDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-323680"></a>

## UE::SequenceNavigator::FColorDragDropOp::GetDefaultDecorator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 102 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FColorDragDropOp::GetDefaultDecorator() const
```

AST · строки 102–105

```
104 Возвращает SNullWidget::NullWidget
```

<a id="sym-323681"></a>

## UE::SequenceNavigator::FColorDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 107 · function

```
TSharedRef<FColorDragDropOp> UE::SequenceNavigator::FColorDragDropOp::New(const FColor & Color)
```

AST · строки 107–113

```
109 Объявляет — const TSharedRef<FColorDragDropOp> Operation = MakeShared<FColorDragDropOp>();
110 Записывает в Operation->Color значение Color
111 Вызывает Operation->Construct()
112 Возвращает Operation
```

<a id="sym-323682"></a>

## UE::SequenceNavigator::SNavigationToolColor::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 116 · function

```
void UE::SequenceNavigator::SNavigationToolColor::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 116–145

```
121 Записывает в WeakItem значение InItem
122 Записывает в WeakView значение InView
123 Записывает в WeakRowWidget значение InRowWidget
125 Записывает в WeakTool значение InView->GetOwnerTool()
127 Вызывает SetColorAndOpacity(TAttribute<FLinearColor>(this, &SNavigationToolColor::GetStateColorAndOpacity))
129 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(6.f, 0.f, 0.f, 0.f)) [ SNew(SBorder) .Padding(0.f, 1.f) .BorderBackgroundColor(this, &SNavigationToolColor::GetBorderColor) [ SNew(SColorBlock) .Color(this, &SNavigationToolColor::GetColorBlockColor) .Size(FVector2D(14.f, 22.f)) .OnMouseButtonDown(this, &SNavigationToolColor::OnColorMouseButtonDown) ] ] ]
```

<a id="sym-323683"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetColorBlockColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 147 · function

```
FLinearColor UE::SequenceNavigator::SNavigationToolColor::GetColorBlockColor() const
```

AST · строки 147–160

```
149 Записывает в ItemColor значение FColor()
151 Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
153   Если (const TViewModelPtr<IColorExtension> ColorExtension = Item.ImplicitCast())
155     Записывает в ItemColor значение ColorExtension->GetColor().Get(FColor())
159 Возвращает ItemColor
```

<a id="sym-323684"></a>

## UE::SequenceNavigator::SNavigationToolColor::RemoveItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 162 · function

```
void UE::SequenceNavigator::SNavigationToolColor::RemoveItemColor() const
```

AST · строки 162–167

```
164 Объявляет — const TSharedPtr<INavigationTool> Tool = WeakTool.Pin();
165 Вызывает check(Tool.IsValid())
166 Вызывает Tool->RemoveItemColor(WeakItem.Pin())
```

<a id="sym-323685"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetBorderColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 169 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolColor::GetBorderColor() const
```

AST · строки 169–176

```
171 Если (IsHovered())
173   Возвращает FSlateColor::UseForeground()
175 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-323686"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetStateColorAndOpacity

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 178 · function

```
FLinearColor UE::SequenceNavigator::SNavigationToolColor::GetStateColorAndOpacity() const
```

AST · строки 178–206

```
180 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
181 Если (!Item.IsValid())
183   Возвращает FLinearColor::Transparent
186 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
187 Если (!ToolView.IsValid())
189   Возвращает FLinearColor::Transparent
192 Объявляет — const bool bIsSelected = ToolView->IsItemSelected(Item);
194 Объявляет — const TSharedPtr<SNavigationToolTreeRow> Row = WeakRowWidget.Pin();
196 Объявляет — const bool IsRowNotHovered = Row.IsValid() && !Row->IsHovered();
197 Объявляет — const bool IsColorOptionsClosed = ColorOptions.IsValid() && !ColorOptions->IsOpen();
200 Если (ItemColor == FColor() && IsRowNotHovered && !bIsSelected && IsColorOptionsClosed)
202   Возвращает FLinearColor::Transparent
205 Возвращает FLinearColor::White
```

<a id="sym-323687"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnColorEntrySelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 208 · function

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnColorEntrySelected(const FColor & InColor) const
```

AST · строки 208–222

```
210 Если (ColorOptions.IsValid())
212   Вызывает ColorOptions->SetIsOpen(false)
215 Если (const TSharedPtr<INavigationTool> Tool = WeakTool.Pin())
217   Вызывает Tool->SetItemColor(WeakItem.Pin(), InColor)
218   Возвращает FReply::Handled()
221 Возвращает FReply::Unhandled()
```

<a id="sym-323688"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 224 · function

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 224–232

```
226 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
228   Возвращает FReply::Handled().BeginDragDrop(FColorDragDropOp::New(ItemColor))
231 Возвращает SCompoundWidget::OnDragDetected(InGeometry, InPointerEvent)
```

<a id="sym-323689"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 234 · function

```
void UE::SequenceNavigator::SNavigationToolColor::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 234–242

```
236 Если (const TSharedPtr<FColorDragDropOp> ColorOp = InDragDropEvent.GetOperationAs<FColorDragDropOp>())
238   Вызывает OnColorEntrySelected(ColorOp->Color)
241 Вызывает SCompoundWidget::OnDragEnter(InGeometry, InDragDropEvent)
```

<a id="sym-323690"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnColorMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 244 · function

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnColorMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

AST · строки 244–249

```
246 Вызывает OpenColorPickerDialog()
248 Возвращает FReply::Handled()
```

<a id="sym-323691"></a>

## UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 251 · function

```
void UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog()
```

AST · строки 251–276

```
253 Объявляет — const FLinearColor PreviousColor = ItemColor;
255 Объявляет — FColorPickerArgs PickerArgs;
256 Записывает в PickerArgs.bUseAlpha значение false
257 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
258 Записывает в PickerArgs.InitialColor значение ItemColor
259 Записывает в PickerArgs.ParentWidget значение GetParentWidget()
260 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([this](const FLinearColor InNewColor) { if (const TViewModelPtr<IColorExtension> ColorExtension = WeakItem.ImplicitPin()) { ColorExtension->SetColor(InNewColor.ToFColor(true)); } })
267 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateLambda([this, PreviousColor](const FLinearColor& InNewColor) { if (const TViewModelPtr<IColorExtension> ColorExtension = WeakItem.ImplicitPin()) { ColorExtension->SetColor(PreviousColor.ToFColor(true)); } })
275 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-323692"></a>

## UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog::__anonf5defb6a0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 261 · function

```
UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog::__anonf5defb6a0102(const FLinearColor InNewColor)
```

Лямбда AST · строки 261–266

```
260 Захват лямбды — [this]
262 Если (const TViewModelPtr<IColorExtension> ColorExtension = WeakItem.ImplicitPin())
264   Вызывает ColorExtension->SetColor(InNewColor.ToFColor(true))
```

<a id="sym-323693"></a>

## UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog::__anonf5defb6a0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.cpp, строка 268 · function

```
UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog::__anonf5defb6a0202(const FLinearColor& InNewColor)
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — [this, PreviousColor]
269 Если (const TViewModelPtr<IColorExtension> ColorExtension = WeakItem.ImplicitPin())
271   Вызывает ColorExtension->SetColor(PreviousColor.ToFColor(true))
```

<a id="sym-323694"></a>

## UE::SequenceNavigator::SNavigationToolColor::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 21 · function

```
UE::SequenceNavigator::SNavigationToolColor::SLATE_BEGIN_ARGS(SNavigationToolColor)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-323695"></a>

## UE::SequenceNavigator::SNavigationToolColor::~SNavigationToolColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 24 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolColor::~SNavigationToolColor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323696"></a>

## UE::SequenceNavigator::SNavigationToolColor::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 26 · prototype

```
void UE::SequenceNavigator::SNavigationToolColor::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323682)

<a id="sym-323697"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetColorBlockColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 31 · prototype

```
FLinearColor UE::SequenceNavigator::SNavigationToolColor::GetColorBlockColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323683)

<a id="sym-323698"></a>

## UE::SequenceNavigator::SNavigationToolColor::RemoveItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 32 · prototype

```
void UE::SequenceNavigator::SNavigationToolColor::RemoveItemColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323684)

<a id="sym-323699"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetBorderColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 34 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolColor::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323685)

<a id="sym-323700"></a>

## UE::SequenceNavigator::SNavigationToolColor::GetStateColorAndOpacity

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 35 · prototype

```
FLinearColor UE::SequenceNavigator::SNavigationToolColor::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323686)

<a id="sym-323701"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnColorEntrySelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 37 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnColorEntrySelected(const FColor & InColor) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323687)

<a id="sym-323702"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 39 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323688)

<a id="sym-323703"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 40 · prototype

```
void UE::SequenceNavigator::SNavigationToolColor::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323689)

<a id="sym-323704"></a>

## UE::SequenceNavigator::SNavigationToolColor::OnColorMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 43 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolColor::OnColorMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323690)

<a id="sym-323705"></a>

## UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolColor.h, строка 45 · prototype

```
void UE::SequenceNavigator::SNavigationToolColor::OpenColorPickerDialog()
```

[Разбор связанной реализации](symbols-0324.md#sym-323691)

<a id="sym-323706"></a>

## UE::SequenceNavigator::SNavigationToolComment::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 18 · function

```
void UE::SequenceNavigator::SNavigationToolComment::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 18–34

```
23 Записывает в WeakItem значение InItem
24 Записывает в WeakView значение InView
25 Записывает в WeakRowWidget значение InRowWidget
27 Операция — ChildSlot [ SNew(SEditableTextBox) .Text(this, &SNavigationToolComment::GetCommentText) .OnTextChanged(this, &SNavigationToolComment::OnCommentTextChanged) .OnTextCommitted(this, &SNavigationToolComment::OnCommentTextCommitted) ]
```

<a id="sym-323707"></a>

## UE::SequenceNavigator::SNavigationToolComment::~SNavigationToolComment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 36 · function

```
UE::SequenceNavigator::SNavigationToolComment::~SNavigationToolComment()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-323708"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetMetaDataComment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 40 · function

```
FString UE::SequenceNavigator::SNavigationToolComment::GetMetaDataComment() const
```

AST · строки 40–47

```
42 Если (const UMovieSceneMetaData* const SequenceMetaData = ItemUtils::GetSequenceItemMetaData(WeakItem.Pin()))
44   Возвращает SequenceMetaData->GetNotes()
46 Возвращает FString()
```

<a id="sym-323709"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetCommentText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 49 · function

```
FText UE::SequenceNavigator::SNavigationToolComment::GetCommentText() const
```

AST · строки 49–52

```
51 Возвращает FText::FromString(GetMetaDataComment())
```

<a id="sym-323710"></a>

## UE::SequenceNavigator::SNavigationToolComment::OnCommentTextChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 54 · function

```
void UE::SequenceNavigator::SNavigationToolComment::OnCommentTextChanged(const FText & InNewText)
```

Передаёт управление OnCommentTextCommitted с аргументами InNewText, ETextCommit::Default. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OnCommentTextCommitted(InNewText, ETextCommit::Default)
```

<a id="sym-323711"></a>

## UE::SequenceNavigator::SNavigationToolComment::OnCommentTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 59 · function

```
void UE::SequenceNavigator::SNavigationToolComment::OnCommentTextCommitted(const FText & InNewText,const ETextCommit::Type InCommitType)
```

AST · строки 59–97

```
61 Объявляет — using namespace Sequencer;
63 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
64 Если (!Item.IsValid())
66   Завершает вызов без значения
69 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = Item.ImplicitCast();
70 Если (!SequenceItem.IsValid())
72   Завершает вызов без значения
75 Объявляет — UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
76 Если (!Sequence)
78   Завершает вызов без значения
81 Объявляет — UMovieSceneMetaData* const SequenceMetaData = FSubTrackEditorUtil::FindOrAddMetaData(Sequence);
82 Если (!SequenceMetaData)
84   Завершает вызов без значения
87 Если (InNewText.ToString().Equals(SequenceMetaData->GetNotes(), ESearchCase::CaseSensitive))
89   Завершает вызов без значения
92 Объявляет — const bool bShouldTransact = (InCommitType != ETextCommit::Default);
93 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
95 Вызывает Sequence->Modify()
96 Вызывает SequenceMetaData->SetNotes(InNewText.ToString())
```

<a id="sym-323712"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.cpp, строка 99 · function

```
FText UE::SequenceNavigator::SNavigationToolComment::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetSequenceCommentTransaction", "Set Sequence Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("SetSequenceCommentTransaction", "Set Sequence Comment")
```

<a id="sym-323713"></a>

## UE::SequenceNavigator::SNavigationToolComment::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 21 · function

```
UE::SequenceNavigator::SNavigationToolComment::SLATE_BEGIN_ARGS(SNavigationToolComment)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-323714"></a>

## UE::SequenceNavigator::SNavigationToolComment::~SNavigationToolComment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 24 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolComment::~SNavigationToolComment()
```

Реализация для этой записи пока не установлена.

<a id="sym-323715"></a>

## UE::SequenceNavigator::SNavigationToolComment::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 26 · prototype

```
void UE::SequenceNavigator::SNavigationToolComment::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323706)

<a id="sym-323716"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetMetaDataComment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 32 · prototype

```
FString UE::SequenceNavigator::SNavigationToolComment::GetMetaDataComment() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323708)

<a id="sym-323717"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetCommentText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 34 · prototype

```
FText UE::SequenceNavigator::SNavigationToolComment::GetCommentText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323709)

<a id="sym-323718"></a>

## UE::SequenceNavigator::SNavigationToolComment::OnCommentTextChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 35 · prototype

```
void UE::SequenceNavigator::SNavigationToolComment::OnCommentTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0324.md#sym-323710)

<a id="sym-323719"></a>

## UE::SequenceNavigator::SNavigationToolComment::OnCommentTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 36 · prototype

```
void UE::SequenceNavigator::SNavigationToolComment::OnCommentTextCommitted(const FText & InNewText,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323711)

<a id="sym-323720"></a>

## UE::SequenceNavigator::SNavigationToolComment::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolComment.h, строка 38 · prototype

```
FText UE::SequenceNavigator::SNavigationToolComment::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323712)

<a id="sym-323721"></a>

## UE::SequenceNavigator::FEvaluationStateDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 22 · prototype

```
UE::SequenceNavigator::FEvaluationStateDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-323722"></a>

## UE::SequenceNavigator::FEvaluationStateDragDropOp::GetDefaultDecorator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 31 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FEvaluationStateDragDropOp::GetDefaultDecorator() const
```

AST · строки 31–34

```
33 Возвращает SNullWidget::NullWidget
```

<a id="sym-323723"></a>

## UE::SequenceNavigator::FEvaluationStateDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 37 · function

```
TSharedRef<FEvaluationStateDragDropOp> UE::SequenceNavigator::FEvaluationStateDragDropOp::New(const EDeactivatableState InEvaluationState,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 37–44

```
39 Объявляет — TSharedRef<FEvaluationStateDragDropOp> Operation = MakeShared<FEvaluationStateDragDropOp>();
40 Записывает в Operation->InactiveState значение InEvaluationState
41 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
42 Вызывает Operation->Construct()
43 Возвращает Operation
```

<a id="sym-323724"></a>

## UE::SequenceNavigator::GetItemDeactivatedState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 47 · function

```
EDeactivatableState UE::SequenceNavigator::GetItemDeactivatedState(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 47–68

```
49 Объявляет — using namespace Sequencer;
50 Объявляет — using namespace ItemUtils;
52 Если (!InItem.IsValid())
54   Возвращает EDeactivatableState::None
57 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<IDeactivatableExtension>(InItem, [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return InItem->IsDeactivated(); }, [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return !InItem->IsDeactivated(); });
67 Возвращает static_cast<EDeactivatableState>(State)
```

<a id="sym-323725"></a>

## UE::SequenceNavigator::GetItemDeactivatedState::__anon3c8640d10102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 59 · function

```
UE::SequenceNavigator::GetItemDeactivatedState::__anon3c8640d10102(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает InItem->IsDeactivated()
```

<a id="sym-323726"></a>

## UE::SequenceNavigator::GetItemDeactivatedState::__anon3c8640d10202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 63 · function

```
UE::SequenceNavigator::GetItemDeactivatedState::__anon3c8640d10202(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает !InItem->IsDeactivated()
```

<a id="sym-323727"></a>

## UE::SequenceNavigator::SetItemDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 70 · function

```
void UE::SequenceNavigator::SetItemDeactivated(const FNavigationToolViewModelPtr & InItem,const bool bInInactive)
```

AST · строки 70–76

```
72 Если (const TViewModelPtr<IDeactivatableExtension> DeactivatableItem = InItem.ImplicitCast())
74   Вызывает DeactivatableItem->SetIsDeactivated(bInInactive)
```

<a id="sym-323728"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 78 · function

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolDeactiveStateColumn> & InColumn,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 78–93

```
84 Записывает в WeakColumn значение InColumn
85 Записывает в WeakItem значение InItem
86 Записывает в WeakView значение InView
87 Записывает в WeakRowWidget значение InRowWidget
89 Вызывает SImage::Construct(SImage::FArguments() .IsEnabled(this, &SNavigationToolDeactiveState::IsVisibilityWidgetEnabled) .ColorAndOpacity(this, &SNavigationToolDeactiveState::GetForegroundColor) .Image(this, &SNavigationToolDeactiveState::GetBrush))
```

<a id="sym-323729"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 95 · function

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 95–107

```
97 Объявляет — using namespace Sequencer;
99 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
101   Объявляет — const EDeactivatableState NewState = (GetInactiveState() != EDeactivatableState::None) ? EDeactivatableState::Deactivated : EDeactivatableState::None;
103   Возвращает FReply::Handled().BeginDragDrop(FEvaluationStateDragDropOp::New(NewState, UndoTransaction))
106 Возвращает FReply::Unhandled()
```

<a id="sym-323730"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 109 · function

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 109–117

```
111 Объявляет — const TSharedPtr<FEvaluationStateDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FEvaluationStateDragDropOp>();
112 Если (DragDropOp.IsValid())
114   Объявляет — const bool bItemInactive = (DragDropOp->InactiveState != EDeactivatableState::None);
115   Вызывает SetIsDeactivated(bItemInactive)
```

<a id="sym-323731"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 119 · function

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::HandleClick()
```

AST · строки 119–156

```
121 Объявляет — using namespace Sequencer;
123 Если (!IsVisibilityWidgetEnabled())
125   Возвращает FReply::Unhandled()
128 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
129 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
130 Объявляет — const TSharedPtr<FNavigationToolDeactiveStateColumn> Column = WeakColumn.Pin();
132 Если (!ToolView.IsValid() || !Item.IsValid() || !Column.IsValid())
134   Возвращает FReply::Unhandled()
138 Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetNavigationToolItemInactiveState", "Set Item Inactive State"))
140 Объявляет — const bool bNewIsInactive = (GetInactiveState() != EDeactivatableState::Deactivated);
143 Если (ToolView->IsItemSelected(Item))
145   Перебор — for (FNavigationToolViewModelWeakPtr& WeakSelectedItem : ToolView->GetSelectedItems())
147     Вызывает SetItemDeactivated(WeakSelectedItem.Pin(), bNewIsInactive)
150 Иначе
152   Вызывает SetIsDeactivated(bNewIsInactive)
155 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-323732"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 158 · function

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает HandleClick()
```

<a id="sym-323733"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 163 · function

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 163–171

```
165 Если (InPointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
167   Возвращает FReply::Unhandled()
170 Возвращает HandleClick()
```

<a id="sym-323734"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 173 · function

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 173–182

```
175 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
177   Вызывает UndoTransaction.Reset()
178   Возвращает FReply::Handled()
181 Возвращает FReply::Unhandled()
```

<a id="sym-323735"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 184 · function

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает UndoTransaction.Reset()
```

<a id="sym-323736"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 189 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolDeactiveState::GetBrush() const
```

AST · строки 189–192

```
191 Возвращает FAppStyle::GetBrush(TEXT("Sequencer.Column.Mute"))
```

<a id="sym-323737"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 194 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolDeactiveState::GetForegroundColor() const
```

AST · строки 194–233

```
196 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
197 Если (!Item.IsValid())
199   Возвращает FStyleColors::Transparent
202 Объявляет — const bool bIsItemHovered = WeakRowWidget.IsValid() && WeakRowWidget.Pin()->IsHovered();
203 Если (bIsItemHovered || IsHovered())
205   Выбор ветви — switch (GetInactiveState())
207     Ветка EDeactivatableState::None
208       Возвращает FStyleColors::White25
210     Ветка EDeactivatableState::PartiallyDeactivated
211       Возвращает FStyleColors::ForegroundHover
213     Ветка EDeactivatableState::Deactivated
214       Возвращает FStyleColors::ForegroundHover
217 Иначе
219   Выбор ветви — switch (GetInactiveState())
221     Ветка EDeactivatableState::None
222       Возвращает FStyleColors::Transparent
224     Ветка EDeactivatableState::PartiallyDeactivated
225       Возвращает FStyleColors::White25
227     Ветка EDeactivatableState::Deactivated
228       Возвращает FStyleColors::Foreground
232 Возвращает FStyleColors::Transparent
```

<a id="sym-323738"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetInactiveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 235 · function

```
EDeactivatableState UE::SequenceNavigator::SNavigationToolDeactiveState::GetInactiveState() const
```

AST · строки 235–238

```
237 Возвращает GetItemDeactivatedState(WeakItem.Pin())
```

<a id="sym-323739"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.cpp, строка 240 · function

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::SetIsDeactivated(const bool bInIsDeactivated)
```

AST · строки 240–243

```
242 Вызывает SetItemDeactivated(WeakItem.Pin(), bInIsDeactivated)
```

<a id="sym-323740"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 28 · function

```
UE::SequenceNavigator::SNavigationToolDeactiveState::SLATE_BEGIN_ARGS(SNavigationToolDeactiveState)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-323741"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 29 · prototype

```
UE::SequenceNavigator::SNavigationToolDeactiveState::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323742"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::IsVisibilityWidgetEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 39 · function

```
bool UE::SequenceNavigator::SNavigationToolDeactiveState::IsVisibilityWidgetEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-323743"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 41 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolDeactiveState::GetBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323736)

<a id="sym-323744"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323729)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-323745"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 45 · prototype

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323730)

<a id="sym-323746"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 46 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323732)

<a id="sym-323747"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 47 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323733)

<a id="sym-323748"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 48 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323734)

<a id="sym-323749"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 49 · prototype

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323735)

<a id="sym-323750"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 52 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolDeactiveState::HandleClick()
```

[Разбор связанной реализации](symbols-0324.md#sym-323731)

<a id="sym-323751"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 54 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolDeactiveState::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323737)

<a id="sym-323752"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::GetInactiveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 56 · prototype

```
Sequencer::EDeactivatableState UE::SequenceNavigator::SNavigationToolDeactiveState::GetInactiveState() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323738)

<a id="sym-323753"></a>

## UE::SequenceNavigator::SNavigationToolDeactiveState::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolDeactiveState.h, строка 57 · prototype

```
void UE::SequenceNavigator::SNavigationToolDeactiveState::SetIsDeactivated(const bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-0324.md#sym-323739)

<a id="sym-323754"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.cpp, строка 17 · function

```
void UE::SequenceNavigator::SNavigationToolEndFrameOffset::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 17–27

```
22 Записывает в WeakItem значение InItem
23 Записывает в WeakView значение InView
24 Записывает в WeakRowWidget значение InRowWidget
26 Вызывает SNavigationToolTime::Construct(SNavigationToolTime::FArguments(), InItem, InView, InRowWidget)
```

<a id="sym-323755"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.cpp, строка 29 · function

```
double UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetFrameTimeValue() const
```

AST · строки 29–44

```
31 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = WeakItem.ImplicitPin();
32 Если (!SequenceItem.IsValid())
34   Возвращает 0.
37 Объявляет — UMovieSceneSubSection* const SubSection = SequenceItem->GetSubSection();
38 Если (!SubSection)
40   Возвращает 0.
43 Возвращает SubSection->Parameters.EndFrameOffset.Value
```

<a id="sym-323756"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.cpp, строка 46 · function

```
void UE::SequenceNavigator::SNavigationToolEndFrameOffset::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 46–66

```
48 Объявляет — using namespace ItemUtils;
50 Объявляет — UMovieSceneSubSection* const SubSection = GetSequenceItemSubSection(WeakItem.Pin());
51 Если (!SubSection)
53   Завершает вызов без значения
56 Если (InNewValue == SubSection->Parameters.EndFrameOffset.Value)
58   Завершает вызов без значения
61 Объявляет — const bool bShouldTransact = !UndoTransaction.IsValid() && (InCommitType == ETextCommit::OnEnter);
62 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
64 Вызывает SubSection->Modify()
65 Записывает в SubSection->Parameters.EndFrameOffset значение static_cast<int32>(InNewValue)
```

<a id="sym-323757"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.cpp, строка 68 · function

```
FText UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetEndFrameOffsetTransaction", "Set End Frame Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("SetEndFrameOffsetTransaction", "Set End Frame Offset")
```

<a id="sym-323758"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 17 · function

```
UE::SequenceNavigator::SNavigationToolEndFrameOffset::SLATE_BEGIN_ARGS(SNavigationToolEndFrameOffset)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-323759"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::~SNavigationToolEndFrameOffset

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 20 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolEndFrameOffset::~SNavigationToolEndFrameOffset()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323760"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 22 · prototype

```
void UE::SequenceNavigator::SNavigationToolEndFrameOffset::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323754)

<a id="sym-323761"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 29 · prototype

```
double UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetFrameTimeValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323755)

Комментарий исходника

```
~ Begin SNavigationToolTime
```

<a id="sym-323762"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 30 · prototype

```
void UE::SequenceNavigator::SNavigationToolEndFrameOffset::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323756)

<a id="sym-323763"></a>

## UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolEndFrameOffset.h, строка 31 · prototype

```
FText UE::SequenceNavigator::SNavigationToolEndFrameOffset::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323757)

<a id="sym-323764"></a>

## UE::SequenceNavigator::SNavigationToolHBias::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 19 · function

```
void UE::SequenceNavigator::SNavigationToolHBias::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 19–39

```
24 Записывает в WeakItem значение InItem
25 Записывает в WeakView значение InView
26 Записывает в WeakRowWidget значение InRowWidget
28 Операция — ChildSlot [ SNew(SSpinBox<int32>) .Justification(ETextJustify::Center) .Style(&FNavigationToolStyle::Get(), TEXT("SpinBox")) .Value(this, &SNavigationToolHBias::GetValue) .OnValueChanged(this, &SNavigationToolHBias::OnValueChanged) .OnValueCommitted(this, &SNavigationToolHBias::OnValueCommitted) .OnBeginSliderMovement(this, &SNavigationToolHBias::OnBeginSliderMovement) .OnEndSliderMovement(this, &SNavigationToolHBias::OnEndSliderMovement) ]
```

<a id="sym-323765"></a>

## UE::SequenceNavigator::SNavigationToolHBias::GetValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 41 · function

```
int32 UE::SequenceNavigator::SNavigationToolHBias::GetValue() const
```

AST · строки 41–48

```
43 Если (const UMovieSceneSubSection* const SubSection = ItemUtils::GetSequenceItemSubSection(WeakItem.Pin()))
45   Возвращает SubSection->Parameters.HierarchicalBias
47 Возвращает 0
```

<a id="sym-323766"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 50 · function

```
void UE::SequenceNavigator::SNavigationToolHBias::OnValueChanged(const int32 InNewValue)
```

Передаёт управление OnValueCommitted с аргументами InNewValue, ETextCommit::Default. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OnValueCommitted(InNewValue, ETextCommit::Default)
```

<a id="sym-323767"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 55 · function

```
void UE::SequenceNavigator::SNavigationToolHBias::OnValueCommitted(const int32 InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 55–75

```
57 Объявляет — using namespace ItemUtils;
59 Объявляет — UMovieSceneSubSection* const SubSection = GetSequenceItemSubSection(WeakItem.Pin());
60 Если (!SubSection)
62   Завершает вызов без значения
65 Если (InNewValue == SubSection->Parameters.HierarchicalBias)
67   Завершает вызов без значения
70 Объявляет — const bool bShouldTransact = !UndoTransaction.IsValid() && (InCommitType == ETextCommit::OnEnter);
71 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
73 Вызывает SubSection->Modify()
74 Записывает в SubSection->Parameters.HierarchicalBias значение InNewValue
```

<a id="sym-323768"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnBeginSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 77 · function

```
void UE::SequenceNavigator::SNavigationToolHBias::OnBeginSliderMovement()
```

AST · строки 77–83

```
79 Если (!UndoTransaction.IsValid())
81   Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(GetTransactionText())
```

<a id="sym-323769"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnEndSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 85 · function

```
void UE::SequenceNavigator::SNavigationToolHBias::OnEndSliderMovement(const int32 InNewValue)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UndoTransaction.Reset()
```

<a id="sym-323770"></a>

## UE::SequenceNavigator::SNavigationToolHBias::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.cpp, строка 90 · function

```
FText UE::SequenceNavigator::SNavigationToolHBias::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetSequenceHBiasTransaction", "Set Sequence HBias". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает LOCTEXT("SetSequenceHBiasTransaction", "Set Sequence HBias")
```

<a id="sym-323771"></a>

## UE::SequenceNavigator::SNavigationToolHBias::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 20 · function

```
UE::SequenceNavigator::SNavigationToolHBias::SLATE_BEGIN_ARGS(SNavigationToolHBias)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-323772"></a>

## UE::SequenceNavigator::SNavigationToolHBias::~SNavigationToolHBias

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 23 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolHBias::~SNavigationToolHBias()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323773"></a>

## UE::SequenceNavigator::SNavigationToolHBias::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 25 · prototype

```
void UE::SequenceNavigator::SNavigationToolHBias::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323764)

<a id="sym-323774"></a>

## UE::SequenceNavigator::SNavigationToolHBias::GetValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 31 · prototype

```
int32 UE::SequenceNavigator::SNavigationToolHBias::GetValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323765)

<a id="sym-323775"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 32 · prototype

```
void UE::SequenceNavigator::SNavigationToolHBias::OnValueChanged(const int32 InNewValue)
```

[Разбор связанной реализации](symbols-0324.md#sym-323766)

<a id="sym-323776"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 33 · prototype

```
void UE::SequenceNavigator::SNavigationToolHBias::OnValueCommitted(const int32 InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323767)

<a id="sym-323777"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnBeginSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 34 · prototype

```
void UE::SequenceNavigator::SNavigationToolHBias::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0324.md#sym-323768)

<a id="sym-323778"></a>

## UE::SequenceNavigator::SNavigationToolHBias::OnEndSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 35 · prototype

```
void UE::SequenceNavigator::SNavigationToolHBias::OnEndSliderMovement(const int32 InNewValue)
```

[Разбор связанной реализации](symbols-0324.md#sym-323769)

<a id="sym-323779"></a>

## UE::SequenceNavigator::SNavigationToolHBias::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolHBias.h, строка 37 · prototype

```
FText UE::SequenceNavigator::SNavigationToolHBias::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323770)

<a id="sym-323780"></a>

## UE::SequenceNavigator::SNavigationToolId::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.cpp, строка 17 · function

```
void UE::SequenceNavigator::SNavigationToolId::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 17–31

```
22 Вызывает check(InItem.IsValid())
23 Записывает в WeakItem значение InItem
25 Операция — ChildSlot [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &SNavigationToolId::GetItemText) ]
```

<a id="sym-323781"></a>

## UE::SequenceNavigator::SNavigationToolId::GetItemText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.cpp, строка 33 · function

```
FText UE::SequenceNavigator::SNavigationToolId::GetItemText() const
```

AST · строки 33–43

```
35 Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
37   Если (const TViewModelPtr<IIdExtension> IdExtension = Item.ImplicitCast())
39     Возвращает IdExtension->GetId()
42 Возвращает FText()
```

<a id="sym-323782"></a>

## UE::SequenceNavigator::SNavigationToolId::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.h, строка 17 · function

```
UE::SequenceNavigator::SNavigationToolId::SLATE_BEGIN_ARGS(SNavigationToolId)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-323783"></a>

## UE::SequenceNavigator::SNavigationToolId::~SNavigationToolId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.h, строка 20 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolId::~SNavigationToolId()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323784"></a>

## UE::SequenceNavigator::SNavigationToolId::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.h, строка 22 · prototype

```
void UE::SequenceNavigator::SNavigationToolId::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323780)

<a id="sym-323785"></a>

## UE::SequenceNavigator::SNavigationToolId::GetItemText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolId.h, строка 29 · prototype

```
FText UE::SequenceNavigator::SNavigationToolId::GetItemText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323781)

<a id="sym-323786"></a>

## UE::SequenceNavigator::SNavigationToolInTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.cpp, строка 17 · function

```
void UE::SequenceNavigator::SNavigationToolInTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 17–27

```
22 Записывает в WeakItem значение InItem
23 Записывает в WeakView значение InView
24 Записывает в WeakRowWidget значение InRowWidget
26 Вызывает SNavigationToolTime::Construct(SNavigationToolTime::FArguments(), InItem, InView, InRowWidget)
```

<a id="sym-323787"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.cpp, строка 29 · function

```
FName UE::SequenceNavigator::SNavigationToolInTime::GetStyleName() const
```

Возвращает результат TEXT с аргументами "SpinBox.InTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("SpinBox.InTime")
```

<a id="sym-323788"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.cpp, строка 34 · function

```
double UE::SequenceNavigator::SNavigationToolInTime::GetFrameTimeValue() const
```

AST · строки 34–41

```
36 Если (const TViewModelPtr<IInTimeExtension> Item = WeakItem.ImplicitPin())
38   Возвращает Item->GetInTime().Value
40 Возвращает 0.
```

<a id="sym-323789"></a>

## UE::SequenceNavigator::SNavigationToolInTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.cpp, строка 43 · function

```
void UE::SequenceNavigator::SNavigationToolInTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 43–55

```
45 Объявляет — const TViewModelPtr<IInTimeExtension> Item = WeakItem.ImplicitPin();
46 Если (!Item.IsValid())
48   Завершает вызов без значения
51 Объявляет — const bool bShouldTransact = !UndoTransaction.IsValid() && (InCommitType == ETextCommit::OnEnter);
52 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
54 Возвращает Item->SetInTime(static_cast<int32>(InNewValue))
```

<a id="sym-323790"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.cpp, строка 57 · function

```
FText UE::SequenceNavigator::SNavigationToolInTime::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetInTimeTransaction", "Set In Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("SetInTimeTransaction", "Set In Time")
```

<a id="sym-323791"></a>

## UE::SequenceNavigator::SNavigationToolInTime::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 18 · function

```
UE::SequenceNavigator::SNavigationToolInTime::SLATE_BEGIN_ARGS(SNavigationToolInTime)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-323792"></a>

## UE::SequenceNavigator::SNavigationToolInTime::~SNavigationToolInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 21 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolInTime::~SNavigationToolInTime()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323793"></a>

## UE::SequenceNavigator::SNavigationToolInTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 23 · prototype

```
void UE::SequenceNavigator::SNavigationToolInTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323786)

<a id="sym-323794"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 30 · prototype

```
FName UE::SequenceNavigator::SNavigationToolInTime::GetStyleName() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323787)

Комментарий исходника

```
~ Begin SNavigationToolTime
```

<a id="sym-323795"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 31 · prototype

```
double UE::SequenceNavigator::SNavigationToolInTime::GetFrameTimeValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323788)

<a id="sym-323796"></a>

## UE::SequenceNavigator::SNavigationToolInTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 32 · prototype

```
void UE::SequenceNavigator::SNavigationToolInTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323789)

<a id="sym-323797"></a>

## UE::SequenceNavigator::SNavigationToolInTime::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolInTime.h, строка 33 · prototype

```
FText UE::SequenceNavigator::SNavigationToolInTime::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323790)

<a id="sym-323798"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 19 · function

```
void UE::SequenceNavigator::SNavigationToolItemChip::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedPtr<INavigationToolView> & InView)
```

AST · строки 19–54

```
23 Вызывает check(InItem.IsValid())
24 Записывает в WeakItem значение InItem
25 Записывает в WeakView значение InView
27 Записывает в ChipStyle значение InArgs._ChipStyle
28 Записывает в OnItemChipClicked значение InArgs._OnItemChipClicked
29 Записывает в OnValidDragOver значение InArgs._OnValidDragOver
31 Объявляет — constexpr float ChipSize = 14.f;
32 Объявляет — const TSharedRef<INavigationToolItem> ItemRef = InItem.ToSharedRef();
34 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(2.f, 1.f) .Visibility(EVisibility::Visible) [ SNew(SBox) .WidthOverride(ChipSize) .HeightOverride(ChipSize) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(ItemRef, &INavigationToolItem::GetIconBrush) .ColorAndOpacity(this, &SNavigationToolItemChip::GetIconColor) ] ] ])
52 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SNavigationToolItemChip::GetTooltipText))
53 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SNavigationToolItemChip::GetItemBackgroundBrush))
```

<a id="sym-323799"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnPaint

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 56 · function

```
int32 UE::SequenceNavigator::SNavigationToolItemChip::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 56–84

```
60 Записывает в LayerId значение SBorder::OnPaint(InArgs, InAllottedGeometry, InCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
61 Если (ItemDropZone.IsSet())
63   Объявляет — const FSlateBrush* const DropIndicatorBrush = GetDropIndicatorBrush(*ItemDropZone);
66   Объявляет — const FVector2f LocalSize(InAllottedGeometry.GetLocalSize());
67   Объявляет — const FVector2f Pivot(LocalSize * 0.5f);
68   Объявляет — const FVector2f RotatedLocalSize(LocalSize.Y, LocalSize.X);
71   Объявляет — const FSlateLayoutTransform RotatedTransform(Pivot - RotatedLocalSize * 0.5f);
73   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements , LayerId++ , InAllottedGeometry.ToPaintGeometry(RotatedLocalSize, RotatedTransform) , DropIndicatorBrush , ESlateDrawEffect::None , -UE_HALF_PI // 90 deg CCW , RotatedLocalSize * 0.5f // Relative center to the flipped , FSlateDrawElement::RelativeToElement , DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint())
83 Возвращает LayerId
```

<a id="sym-323800"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 86 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 86–100

```
88 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
90   Вызывает Press()
92   Объявляет — const TSharedRef<SNavigationToolItemChip> This = SharedThis(this);
94   Возвращает FReply::Handled() .DetectDrag(This, InPointerEvent.GetEffectingButton()) .CaptureMouse(This) .SetUserFocus(This, EFocusCause::Mouse)
99 Возвращает FReply::Unhandled()
```

<a id="sym-323801"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 102 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 102–139

```
104 Объявляет — FReply Reply = FReply::Unhandled();
106 Если (IsPressed() && InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
108   Вызывает Release()
110   Если (OnItemChipClicked.IsBound())
112     Объявляет — bool bEventOverButton = IsHovered();
113     Если (!bEventOverButton && InPointerEvent.IsTouchEvent())
115       Записывает в bEventOverButton значение InGeometry.IsUnderLocation(InPointerEvent.GetScreenSpacePosition())
118     Если (bEventOverButton && HasMouseCapture())
120       Записывает в Reply значение OnItemChipClicked.Execute(WeakItem.Pin(), InPointerEvent)
125   Если (!Reply.IsEventHandled())
127     Записывает в Reply значение FReply::Handled()
133 Если (Reply.GetMouseCaptor().IsValid() == false && HasMouseCapture())
135   Вызывает Reply.ReleaseMouseCapture()
138 Возвращает Reply
```

<a id="sym-323802"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 141 · function

```
void UE::SequenceNavigator::SNavigationToolItemChip::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает Release()
```

<a id="sym-323803"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 212 · function

```
bool UE::SequenceNavigator::SNavigationToolItemChip::IsSelected() const
```

AST · строки 212–227

```
214 Объявляет — const TSharedPtr<INavigationToolView> View = WeakView.Pin();
215 Если (!View.IsValid())
217   Возвращает false
220 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
221 Если (!View.IsValid())
223   Возвращает false
226 Возвращает View->IsItemSelected(Item)
```

<a id="sym-323804"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetItemBackgroundBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 229 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolItemChip::GetItemBackgroundBrush() const
```

AST · строки 229–233

```
231 Объявляет — const EStyleType StyleType = IsHovered() ? EStyleType::Hovered : EStyleType::Normal;
232 Возвращает &FStyleUtils::GetBrush(StyleType, IsSelected())
```

<a id="sym-323805"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetDropIndicatorBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 235 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolItemChip::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

AST · строки 235–251

```
237 Выбор ветви — switch (InItemDropZone)
239   Ветка EItemDropZone::AboveItem
240     Возвращает &ChipStyle->DropIndicator_Above
242   Ветка EItemDropZone::OntoItem
243     Возвращает &ChipStyle->DropIndicator_Onto
245   Ветка EItemDropZone::BelowItem
246     Возвращает &ChipStyle->DropIndicator_Below
248   Ветка default
249     Возвращает nullptr
250 Операция — ;
```

<a id="sym-323806"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::Press

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 253 · function

```
void UE::SequenceNavigator::SNavigationToolItemChip::Press()
```

Выполняет присваивание bIsPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в bIsPressed значение true
```

<a id="sym-323807"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::Release

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 258 · function

```
void UE::SequenceNavigator::SNavigationToolItemChip::Release()
```

Выполняет присваивание bIsPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в bIsPressed значение false
```

<a id="sym-323808"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetHoverZone

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 263 · function

```
EItemDropZone UE::SequenceNavigator::SNavigationToolItemChip::GetHoverZone(const FVector2f & InLocalPosition,const FVector2f & InLocalSize)
```

AST · строки 263–283

```
267 Объявляет — constexpr float MinEdgeSize = 3.f;
268 Объявляет — constexpr float MaxEdgeSize = 10.f;
270 Объявляет — const float EdgeZoneSize = FMath::Clamp(InLocalSize.X * 0.25f, MinEdgeSize, MaxEdgeSize);
272 Если (InLocalPosition.X < EdgeZoneSize)
274   Возвращает EItemDropZone::AboveItem
277 Если (InLocalPosition.X > InLocalSize.X - EdgeZoneSize)
279   Возвращает EItemDropZone::BelowItem
282 Возвращает EItemDropZone::OntoItem
```

<a id="sym-323809"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 285 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolItemChip::GetIconColor() const
```

AST · строки 285–288

```
287 Возвращает IsHovered() ? FStyleColors::ForegroundHover : FStyleColors::Foreground
```

<a id="sym-323810"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.cpp, строка 290 · function

```
FText UE::SequenceNavigator::SNavigationToolItemChip::GetTooltipText() const
```

AST · строки 290–304

```
292 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
293 Если (!Item.IsValid())
295   Возвращает FText::GetEmpty()
298 Объявляет — const FText ItemDisplayName = Item->GetDisplayName();
300 Возвращает FText::Format(LOCTEXT("TooltipText", "{0}\n\n" "Click to select in Sequencer\n\n" "Alt + Click to select item in Sequence Navigator") , ItemDisplayName)
```

<a id="sym-323811"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 28 · prototype

```
UE::SequenceNavigator::SNavigationToolItemChip::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnItemChipClicked,const FNavigationToolViewModelPtr & InItem,const FPointerEvent & InPointerEvent)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnItemChipClicked,const FNavigationToolViewModelPtr & InItem,const FPointerEvent & InPointerEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-323812"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 30 · function

```
UE::SequenceNavigator::SNavigationToolItemChip::SLATE_BEGIN_ARGS(SNavigationToolItemChip)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-323813"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::SLATE_EVENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 31 · prototype

```
UE::SequenceNavigator::SNavigationToolItemChip::SLATE_EVENT(FOnItemChipClicked,OnItemChipClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-323814"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnPaint

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 41 · prototype

```
int32 UE::SequenceNavigator::SNavigationToolItemChip::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323799)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-323815"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323800)

<a id="sym-323816"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 45 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemChip::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323801)

<a id="sym-323817"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 46 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemChip::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323802)

<a id="sym-323818"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 53 · prototype

```
bool UE::SequenceNavigator::SNavigationToolItemChip::IsSelected() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323803)

<a id="sym-323819"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetItemBackgroundBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 54 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolItemChip::GetItemBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323804)

<a id="sym-323820"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetDropIndicatorBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 55 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolItemChip::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323805)

<a id="sym-323821"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::IsPressed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 58 · function

```
bool UE::SequenceNavigator::SNavigationToolItemChip::IsPressed() const
```

AST · строки 58–58

```
58 Возвращает bIsPressed
```

<a id="sym-323822"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::Press

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 59 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemChip::Press()
```

[Разбор связанной реализации](symbols-0324.md#sym-323806)

<a id="sym-323823"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::Release

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 60 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemChip::Release()
```

[Разбор связанной реализации](symbols-0324.md#sym-323807)

<a id="sym-323824"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetHoverZone

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 62 · prototype

```
EItemDropZone UE::SequenceNavigator::SNavigationToolItemChip::GetHoverZone(const FVector2f & InLocalPosition,const FVector2f & InLocalSize)
```

[Разбор связанной реализации](symbols-0324.md#sym-323808)

<a id="sym-323825"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 64 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolItemChip::GetIconColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323809)

<a id="sym-323826"></a>

## UE::SequenceNavigator::SNavigationToolItemChip::GetTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemChip.h, строка 66 · prototype

```
FText UE::SequenceNavigator::SNavigationToolItemChip::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323810)

<a id="sym-323827"></a>

## UE::SequenceNavigator::SNavigationToolItemList::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 19 · function

```
void UE::SequenceNavigator::SNavigationToolItemList::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 19–41

```
24 Записывает в WeakItem значение InItem
25 Записывает в WeakView значение InView
26 Записывает в WeakRowWidget значение InRowWidget
28 Вызывает InView->GetOnToolViewRefreshed().AddSP(this, &SNavigationToolItemList::Refresh)
29 Вызывает InItem->OnExpansionChanged().AddSP(this, &SNavigationToolItemList::OnItemExpansionChanged)
31 Операция — ChildSlot .HAlign(HAlign_Left) [ SAssignNew(ItemListBox, SScrollBox) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .Orientation(Orient_Horizontal) .ScrollBarThickness(FVector2D(2.f)) ]
40 Вызывает Refresh()
```

<a id="sym-323828"></a>

## UE::SequenceNavigator::SNavigationToolItemList::~SNavigationToolItemList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 43 · function

```
UE::SequenceNavigator::SNavigationToolItemList::~SNavigationToolItemList()
```

AST · строки 43–56

```
45 Объявляет — using namespace Sequencer;
47 Если (const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin())
49   Вызывает ToolView->GetOnToolViewRefreshed().RemoveAll(this)
52 Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
54   Вызывает Item->OnExpansionChanged().RemoveAll(this)
```

<a id="sym-323829"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemExpansionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 58 · function

```
void UE::SequenceNavigator::SNavigationToolItemList::OnItemExpansionChanged(const TSharedPtr<INavigationToolView> & InToolView,bool bInIsExpanded)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Refresh()
```

<a id="sym-323830"></a>

## UE::SequenceNavigator::SNavigationToolItemList::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 63 · function

```
void UE::SequenceNavigator::SNavigationToolItemList::Refresh()
```

AST · строки 63–147

```
65 Вызывает ItemListBox->ClearChildren()
66 Вызывает WeakChildItems.Reset()
68 Объявляет — const FNavigationToolViewModelPtr ParentItem = WeakItem.Pin();
69 Объявляет — const TSharedPtr<SNavigationToolTreeRow> TreeRow = WeakRowWidget.Pin();
70 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = StaticCastSharedPtr<FNavigationToolView>(WeakView.Pin());
72 Если (!ParentItem.IsValid() || !ToolView.IsValid() || !TreeRow.IsValid())
74   Завершает вызов без значения
77 Объявляет — TSet<FNavigationToolViewModelWeakPtr> WeakDisallowedItems;
79 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakItemsToDisallow;
83 Объявляет — static const TSet<FNavigationToolViewModelWeakPtr> WeakEmptySet;
84 Вызывает ToolView->GetChildrenOfItem(ParentItem, WeakItemsToDisallow, ENavigationToolItemViewMode::ItemTree, WeakEmptySet)
88 Если (!EnumHasAllFlags(ToolView->GetViewItemFlags(ParentItem), ENavigationToolItemFlags::Expanded))
91   Вызывает WeakItemsToDisallow.RemoveAllSwap([](const FNavigationToolViewModelWeakPtr& InWeakChild) { const TViewModelPtr<INavigationToolItem> Child = InWeakChild.Pin(); return !Child.IsValid() || !Child->CanBeTopLevel(); } , EAllowShrinking::No)
99 Вызывает WeakDisallowedItems.Append(MoveTemp(WeakItemsToDisallow))
102 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren;
103 Вызывает ToolView->GetChildrenOfItem(ParentItem, WeakChildren, ENavigationToolItemViewMode::HorizontalItemList, WeakDisallowedItems)
107 Объявляет — TArray<FNavigationToolViewModelPtr> ItemsToAdd;
109 Объявляет — const INavigationToolView& ToolViewConstRef = *ToolView;
111 Цикл с условием — while (!WeakChildren.IsEmpty())
113   Объявляет — const FNavigationToolViewModelPtr Child = WeakChildren.Pop().ImplicitPin();
115   Если (!Child.IsValid() || WeakDisallowedItems.Contains(Child))
117     Переходит к следующей итерации — continue;
120   Если (Child->IsViewModeSupported(ENavigationToolItemViewMode::HorizontalItemList, ToolViewConstRef))
122     Вызывает ItemsToAdd.Add(Child)
124   Иначе
126     Вызывает ToolView->GetChildrenOfItem(Child, WeakChildren, ENavigationToolItemViewMode::HorizontalItemList, WeakDisallowedItems)
130 Вызывает WeakChildItems.Reserve(ItemsToAdd.Num())
132 Цикл — for (int32 ItemIndex = ItemsToAdd.Num() - 1; ItemIndex >= 0; --ItemIndex)
134   Объявляет — const FNavigationToolViewModelPtr& Item = ItemsToAdd[ItemIndex];
136   Вызывает WeakChildItems.Add(Item)
138   Операция — ItemListBox->AddSlot() .Padding(0.f, 1.f) [ SNew(SNavigationToolItemChip, Item, ToolView) .ChipStyle(TreeRow->GetStyle()) .OnItemChipClicked(this, &SNavigationToolItemList::OnItemChipSelected) .OnValidDragOver(this, &SNavigationToolItemList::OnItemChipValidDragOver) ]
```

<a id="sym-323831"></a>

## UE::SequenceNavigator::SNavigationToolItemList::Refresh::__anona79af1f60102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 92 · function

```
UE::SequenceNavigator::SNavigationToolItemList::Refresh::__anona79af1f60102(const FNavigationToolViewModelWeakPtr& InWeakChild)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — []
93 Объявляет — const TViewModelPtr<INavigationToolItem> Child = InWeakChild.Pin();
94 Возвращает !Child.IsValid() || !Child->CanBeTopLevel()
```

<a id="sym-323832"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemChipSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 149 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemList::OnItemChipSelected(const FNavigationToolViewModelPtr & InItem,const FPointerEvent & InPointerEvent)
```

AST · строки 149–173

```
151 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
152 Объявляет — const FNavigationToolViewModelPtr ParentItem = WeakItem.Pin();
154 Если (!InItem.IsValid() || !ToolView.IsValid() || !ParentItem.IsValid())
156   Возвращает FReply::Unhandled()
159 Если (InPointerEvent.IsAltDown())
161   Объявляет — constexpr ENavigationToolItemSelectionFlags SelectionFlags = ENavigationToolItemSelectionFlags::SignalSelectionChange;
162   Вызывает ToolView->SelectItems({ InItem }, SelectionFlags)
164   Возвращает FReply::Handled()
167 Если (const TSharedPtr<INavigationTool> Tool = ToolView->GetOwnerTool())
169   Вызывает FocusItemInSequencer(*Tool, InItem)
172 Возвращает FReply::Handled()
```

<a id="sym-323833"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemChipValidDragOver

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.cpp, строка 175 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemList::OnItemChipValidDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 175–188

```
177 Объявляет — TSharedPtr<SNavigationToolTreeRow> TreeRow = WeakRowWidget.Pin();
178 Если (!TreeRow.IsValid())
180   Возвращает FReply::Unhandled()
185 Вызывает TreeRow->OnDragLeave(InDragDropEvent)
187 Возвращает FReply::Handled()
```

<a id="sym-323834"></a>

## UE::SequenceNavigator::SNavigationToolItemList::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 20 · function

```
UE::SequenceNavigator::SNavigationToolItemList::SLATE_BEGIN_ARGS(SNavigationToolItemList)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-323835"></a>

## UE::SequenceNavigator::SNavigationToolItemList::~SNavigationToolItemList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 23 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolItemList::~SNavigationToolItemList()
```

Реализация для этой записи пока не установлена.

<a id="sym-323836"></a>

## UE::SequenceNavigator::SNavigationToolItemList::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 25 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemList::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323827)

<a id="sym-323837"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemExpansionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 30 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemList::OnItemExpansionChanged(const TSharedPtr<INavigationToolView> & InToolView,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0324.md#sym-323829)

<a id="sym-323838"></a>

## UE::SequenceNavigator::SNavigationToolItemList::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 32 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemList::Refresh()
```

[Разбор связанной реализации](symbols-0324.md#sym-323830)

<a id="sym-323839"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemChipSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 34 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemList::OnItemChipSelected(const FNavigationToolViewModelPtr & InItem,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323832)

<a id="sym-323840"></a>

## UE::SequenceNavigator::SNavigationToolItemList::OnItemChipValidDragOver

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolItemList.h, строка 36 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemList::OnItemChipValidDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323833)

<a id="sym-323841"></a>

## UE::SequenceNavigator::SNavigationToolLabelComponent::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelComponent.cpp, строка 13 · function

```
void UE::SequenceNavigator::SNavigationToolLabelComponent::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 13–18

```
17 Вызывает SNavigationToolLabelItem::Construct(SNavigationToolLabelItem::FArguments(), InItem, InRowWidget)
```

<a id="sym-323842"></a>

## UE::SequenceNavigator::SNavigationToolLabelComponent::GetTextBlockStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelComponent.cpp, строка 20 · function

```
const FInlineEditableTextBlockStyle * UE::SequenceNavigator::SNavigationToolLabelComponent::GetTextBlockStyle() const
```

AST · строки 20–32

```
22 Объявляет — static FInlineEditableTextBlockStyle Style = *SNavigationToolLabelItem::GetTextBlockStyle();
23 Объявляет — static bool bFontSet = false;
25 Если (!bFontSet)
27   Записывает в Style.TextStyle.Font значение FSlateFontInfo(FCoreStyle::GetDefaultFont(), 10, TEXT("Italic"))
28   Записывает в bFontSet значение true
31 Возвращает &Style
```

<a id="sym-323843"></a>

## UE::SequenceNavigator::SNavigationToolLabelComponent::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelComponent.h, строка 19 · function

```
UE::SequenceNavigator::SNavigationToolLabelComponent::SLATE_BEGIN_ARGS(SNavigationToolLabelComponent)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-323844"></a>

## UE::SequenceNavigator::SNavigationToolLabelComponent::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelComponent.h, строка 20 · prototype

```
UE::SequenceNavigator::SNavigationToolLabelComponent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323845"></a>

## UE::SequenceNavigator::SNavigationToolLabelComponent::GetTextBlockStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelComponent.h, строка 27 · prototype

```
const FInlineEditableTextBlockStyle * UE::SequenceNavigator::SNavigationToolLabelComponent::GetTextBlockStyle() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323842)

Комментарий исходника

```
~ Begin SNavigationToolLabelItem
```

<a id="sym-323846"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 22 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 22–92

```
26 Вызывает check(InItem.IsValid())
27 Записывает в WeakItem значение InItem
28 Записывает в WeakView значение InRowWidget->GetToolView()
30 Объявляет — const TSharedRef<INavigationToolItem> ItemRef = InItem.ToSharedRef();
32 Вызывает InItem->OnRenameAction().AddSP(this, &SNavigationToolLabelItem::OnRenameAction)
34 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight(25) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SNavigationToolExpanderArrow, InRowWidget) .ExpanderArrowArgs(SExpanderArrow::FArguments() .IndentAmount(12) .ShouldDrawWires(true)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 1.f, 6.f, 1.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .IsEnabled(this, &SNavigationToolLabelItem::IsItemEnabled) .ColorAndOpacity(ItemRef, &INavigationToolItem::GetIconColor) .Image(ItemRef, &INavigationToolItem::GetIconBrush) .ToolTipText(ItemRef, &INavigationToolItem::GetIconTooltipText) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .IsEnabled(this, &SNavigationToolLabelItem::IsItemEnabled) .Text(this, &SNavigationToolLabelItem::GetItemText) .Style(GetTextBlockStyle()) .Font(FAppStyle::GetFontStyle(TEXT("Sequencer.AnimationOutliner.RegularFont"))) .HighlightText(InRowWidget->GetHighlightText()) .OnTextCommitted(this, &SNavigationToolLabelItem::OnLabelTextCommitted) .OnVerifyTextChanged(this, &SNavigationToolLabelItem::OnVerifyItemLabelChanged) .OnEnterEditingMode(this, &SNavigationToolLabelItem::OnEnterEditingMode) .OnExitEditingMode(this, &SNavigationToolLabelItem::OnExitEditingMode) .IsSelected(FIsSelected::CreateSP(InRowWidget, &SNavigationToolTreeRow::IsSelectedExclusively)) .IsReadOnly(this, &SNavigationToolLabelItem::IsReadOnly) ] ] ] ]
```

<a id="sym-323847"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::IsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 94 · function

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::IsReadOnly() const
```

AST · строки 94–117

```
96 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
97 Если (!Item.IsValid())
99   Возвращает true
102 Если (const TViewModelPtr<IRenameableExtension> RenameableExtension = Item.ImplicitCast())
104   Если (!RenameableExtension->CanRename())
106     Возвращает true
110 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
111 Если (!ToolView.IsValid())
113   Возвращает true
116 Возвращает ToolView->IsItemReadOnly(Item)
```

<a id="sym-323848"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::IsItemEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 119 · function

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::IsItemEnabled() const
```

AST · строки 119–134

```
121 Объявляет — const TSharedPtr<INavigationToolView> View = WeakView.Pin();
122 Если (!View.IsValid())
124   Возвращает false
127 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
128 Если (!Item.IsValid())
130   Возвращает false
133 Возвращает !View->IsItemReadOnly(Item)
```

<a id="sym-323849"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::GetItemText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 136 · function

```
FText UE::SequenceNavigator::SNavigationToolLabelItem::GetItemText() const
```

AST · строки 136–150

```
138 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
139 Если (!Item.IsValid())
141   Возвращает FText::GetEmpty()
144 Если (bInEditingMode)
146   Возвращает Item->GetDisplayName()
149 Возвращает Item->GetDisplayName()
```

<a id="sym-323850"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnVerifyItemLabelChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 152 · function

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

Возвращает результат FActorEditorUtils::ValidateActorName с аргументами InLabel, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FActorEditorUtils::ValidateActorName(InLabel, OutErrorMessage)
```

<a id="sym-323851"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnLabelTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 157 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnLabelTextCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 157–179

```
159 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
160 Если (!Item.IsValid())
162   Завершает вызов без значения
165 Выбор ветви — switch (InCommitInfo)
167   Ветка ETextCommit::OnEnter
168   Ветка ETextCommit::OnUserMovedFocus
169     Вызывает RenameItem(InLabel)
170     Вызывает Item->OnRenameAction().Broadcast(ENavigationToolRenameAction::Completed, WeakView.Pin())
171     Выходит из ближайшего цикла или switch — break;
173   Ветка ETextCommit::Default
174   Ветка ETextCommit::OnCleared
175   Ветка default
176     Вызывает Item->OnRenameAction().Broadcast(ENavigationToolRenameAction::Cancelled, WeakView.Pin())
177     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-323852"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::RenameItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 181 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::RenameItem(const FText & InLabel)
```

AST · строки 181–203

```
183 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
184 Если (!Item.IsValid())
186   Завершает вызов без значения
189 Объявляет — const TViewModelPtr<IRenameableExtension> RenameableExtension = Item.ImplicitCast();
190 Если (!RenameableExtension.IsValid())
192   Завершает вызов без значения
195 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ItemRename", "Rename Item"));
197 Вызывает RenameableExtension->Rename(InLabel)
199 Если (WeakView.IsValid())
201   Вызывает WeakView.Pin()->SetKeyboardFocus()
```

<a id="sym-323853"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnRenameAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 205 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnRenameAction(ENavigationToolRenameAction InRenameAction,const TSharedPtr<INavigationToolView> & InToolView) const
```

AST · строки 205–211

```
207 Если (InRenameAction == ENavigationToolRenameAction::Requested && InToolView == WeakView)
209   Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-323854"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnEnterEditingMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 213 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в bInEditingMode значение true
```

<a id="sym-323855"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnExitEditingMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 218 · function

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в bInEditingMode значение false
```

<a id="sym-323856"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::GetTextBlockStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.cpp, строка 223 · function

```
const FInlineEditableTextBlockStyle * UE::SequenceNavigator::SNavigationToolLabelItem::GetTextBlockStyle() const
```

AST · строки 223–226

```
225 Возвращает &FCoreStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>(TEXT("InlineEditableTextBlockStyle"))
```

<a id="sym-323857"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 23 · function

```
UE::SequenceNavigator::SNavigationToolLabelItem::SLATE_BEGIN_ARGS(SNavigationToolLabelItem)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-323858"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 24 · prototype

```
UE::SequenceNavigator::SNavigationToolLabelItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323859"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::IsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 30 · prototype

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323847)

<a id="sym-323860"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::IsItemEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 32 · prototype

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::IsItemEnabled() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323848)

<a id="sym-323861"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::GetItemText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 34 · prototype

```
FText UE::SequenceNavigator::SNavigationToolLabelItem::GetItemText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323849)

<a id="sym-323862"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnVerifyItemLabelChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 36 · prototype

```
bool UE::SequenceNavigator::SNavigationToolLabelItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0324.md#sym-323850)

<a id="sym-323863"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnLabelTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 38 · prototype

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnLabelTextCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0324.md#sym-323851)

<a id="sym-323864"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::RenameItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 39 · prototype

```
void UE::SequenceNavigator::SNavigationToolLabelItem::RenameItem(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0324.md#sym-323852)

<a id="sym-323865"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnRenameAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 41 · prototype

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnRenameAction(ENavigationToolRenameAction InRenameAction,const TSharedPtr<INavigationToolView> & InToolView) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323853)

<a id="sym-323866"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnEnterEditingMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 43 · prototype

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0324.md#sym-323854)

<a id="sym-323867"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::OnExitEditingMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 44 · prototype

```
void UE::SequenceNavigator::SNavigationToolLabelItem::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0324.md#sym-323855)

<a id="sym-323868"></a>

## UE::SequenceNavigator::SNavigationToolLabelItem::GetTextBlockStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLabelItem.h, строка 46 · prototype

```
const FInlineEditableTextBlockStyle * UE::SequenceNavigator::SNavigationToolLabelItem::GetTextBlockStyle() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323856)

<a id="sym-323869"></a>

## UE::SequenceNavigator::SNavigationToolLength::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.cpp, строка 17 · function

```
void UE::SequenceNavigator::SNavigationToolLength::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 17–27

```
22 Записывает в WeakItem значение InItem
23 Записывает в WeakView значение InView
24 Записывает в WeakRowWidget значение InRowWidget
26 Вызывает SNavigationToolTime::Construct(SNavigationToolTime::FArguments(), InItem, InView, InRowWidget)
```

<a id="sym-323870"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.cpp, строка 29 · function

```
double UE::SequenceNavigator::SNavigationToolLength::GetFrameTimeValue() const
```

AST · строки 29–36

```
31 Если (const UMovieSceneSubSection* const SubSection = ItemUtils::GetSequenceItemSubSection(WeakItem.Pin()))
33   Возвращает SubSection->GetRange().Size<FFrameNumber>().Value
35 Возвращает 0.
```

<a id="sym-323871"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.cpp, строка 38 · function

```
FText UE::SequenceNavigator::SNavigationToolLength::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetLengthTransaction", "Set Length". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("SetLengthTransaction", "Set Length")
```

<a id="sym-323872"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetNumericTypeInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.cpp, строка 43 · function

```
TSharedPtr<INumericTypeInterface<double>> UE::SequenceNavigator::SNavigationToolLength::GetNumericTypeInterface() const
```

AST · строки 43–50

```
45 Если (const TSharedPtr<ISequencer> Sequencer = GetSequencer())
47   Возвращает Sequencer->GetNumericTypeInterface(ENumericIntent::Duration)
49 Возвращает nullptr
```

<a id="sym-323873"></a>

## UE::SequenceNavigator::SNavigationToolLength::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 17 · function

```
UE::SequenceNavigator::SNavigationToolLength::SLATE_BEGIN_ARGS(SNavigationToolLength)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-323874"></a>

## UE::SequenceNavigator::SNavigationToolLength::~SNavigationToolLength

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 20 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolLength::~SNavigationToolLength()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323875"></a>

## UE::SequenceNavigator::SNavigationToolLength::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 22 · prototype

```
void UE::SequenceNavigator::SNavigationToolLength::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323869)

<a id="sym-323876"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 29 · prototype

```
double UE::SequenceNavigator::SNavigationToolLength::GetFrameTimeValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323870)

Комментарий исходника

```
~ Begin SNavigationToolTime
```

<a id="sym-323877"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 30 · prototype

```
FText UE::SequenceNavigator::SNavigationToolLength::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323871)

<a id="sym-323878"></a>

## UE::SequenceNavigator::SNavigationToolLength::GetNumericTypeInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLength.h, строка 31 · prototype

```
TSharedPtr<INumericTypeInterface<double>> UE::SequenceNavigator::SNavigationToolLength::GetNumericTypeInterface() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323872)

<a id="sym-323879"></a>

## UE::SequenceNavigator::FLockDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 20 · prototype

```
UE::SequenceNavigator::FLockDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLockDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-323880"></a>

## UE::SequenceNavigator::FLockDragDropOp::GetDefaultDecorator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 29 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FLockDragDropOp::GetDefaultDecorator() const
```

AST · строки 29–32

```
31 Возвращает SNullWidget::NullWidget
```

<a id="sym-323881"></a>

## UE::SequenceNavigator::FLockDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 35 · function

```
TSharedRef<FLockDragDropOp> UE::SequenceNavigator::FLockDragDropOp::New(const bool bShouldLock,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 35–42

```
37 Объявляет — const TSharedRef<FLockDragDropOp> Operation = MakeShared<FLockDragDropOp>();
38 Записывает в Operation->bShouldLock значение bShouldLock
39 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
40 Вызывает Operation->Construct()
41 Возвращает Operation
```

<a id="sym-323882"></a>

## UE::SequenceNavigator::GetItemLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 45 · function

```
ELockableLockState UE::SequenceNavigator::GetItemLockState(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 45–52

```
47 Если (const TViewModelPtr<ILockableExtension> LockableItem = InItem.ImplicitCast())
49   Возвращает LockableItem->GetLockState()
51 Возвращает ELockableLockState::None
```

<a id="sym-323883"></a>

## UE::SequenceNavigator::SetItemLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 54 · function

```
void UE::SequenceNavigator::SetItemLocked(const FNavigationToolViewModelPtr & InItem,const bool bInIsLocked)
```

AST · строки 54–60

```
56 Если (const TViewModelPtr<ILockableExtension> LockableItem = InItem.ImplicitCast())
58   Вызывает LockableItem->SetIsLocked(bInIsLocked)
```

<a id="sym-323884"></a>

## UE::SequenceNavigator::SNavigationToolLock::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 62 · function

```
void UE::SequenceNavigator::SNavigationToolLock::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 62–74

```
67 Записывает в WeakItem значение InItem
68 Записывает в WeakView значение InView
69 Записывает в WeakRowWidget значение InRowWidget
71 Вызывает SImage::Construct(SImage::FArguments() .ColorAndOpacity(this, &SNavigationToolLock::GetForegroundColor) .Image(this, &SNavigationToolLock::GetBrush))
```

<a id="sym-323885"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 76 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolLock::GetForegroundColor() const
```

AST · строки 76–128

```
78 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
79 Если (!Item.IsValid())
81   Возвращает FSlateColor::UseForeground()
84 Объявляет — const bool bIsItemSelected = WeakView.IsValid() && WeakView.Pin()->IsItemSelected(Item);
85 Объявляет — const bool bIsItemHovered = WeakRowWidget.IsValid() && WeakRowWidget.Pin()->IsHovered();
86 Объявляет — const bool bAlwaysShowLock = GetDefault<UNavigationToolSettings>()->ShouldAlwaysShowLockState();
90 Если (!bAlwaysShowLock && GetLockState() == ELockableLockState::None && !bIsItemSelected && !bIsItemHovered)
95   Возвращает FLinearColor::Transparent
98 Если (bIsItemHovered || IsHovered())
100   Выбор ветви — switch (GetLockState())
102     Ветка ELockableLockState::None
103       Возвращает FStyleColors::White25
105     Ветка ELockableLockState::PartiallyLocked
106       Возвращает FStyleColors::ForegroundHover
108     Ветка ELockableLockState::Locked
109       Возвращает FStyleColors::ForegroundHover
112 Иначе
114   Выбор ветви — switch (GetLockState())
116     Ветка ELockableLockState::None
117       Возвращает FStyleColors::Transparent
119     Ветка ELockableLockState::PartiallyLocked
120       Возвращает FStyleColors::White25
122     Ветка ELockableLockState::Locked
123       Возвращает FStyleColors::Foreground
127 Возвращает FSlateColor::UseForeground()
```

<a id="sym-323886"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 130 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolLock::GetBrush() const
```

AST · строки 130–135

```
132 Возвращает (GetLockState() == ELockableLockState::None) ? FAppStyle::GetBrush(TEXT("Icons.Unlock")) : FAppStyle::GetBrush(TEXT("Icons.Lock"))
```

<a id="sym-323887"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 137 · function

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 137–145

```
139 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
141   Объявляет — const bool bShouldLock = GetLockState() == ELockableLockState::Locked;
142   Возвращает FReply::Handled().BeginDragDrop(FLockDragDropOp::New(bShouldLock, UndoTransaction))
144 Возвращает FReply::Unhandled()
```

<a id="sym-323888"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 147 · function

```
void UE::SequenceNavigator::SNavigationToolLock::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 147–153

```
149 Если (const TSharedPtr<FLockDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FLockDragDropOp>())
151   Вызывает SetIsLocked(DragDropOp->bShouldLock)
```

<a id="sym-323889"></a>

## UE::SequenceNavigator::SNavigationToolLock::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 155 · function

```
FReply UE::SequenceNavigator::SNavigationToolLock::HandleClick()
```

AST · строки 155–187

```
157 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
158 Если (!ToolView.IsValid())
160   Возвращает FReply::Unhandled()
163 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
164 Если (!Item.IsValid())
166   Возвращает FReply::Unhandled()
169 Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetNavigationToolItemLock", "Set Item Lock"))
171 Объявляет — const bool bNewIsLocked = (GetLockState() != ELockableLockState::Locked);
174 Если (ToolView->IsItemSelected(Item))
176   Перебор — for (FNavigationToolViewModelWeakPtr& WeakSelectedItem : ToolView->GetSelectedItems())
178     Вызывает SetItemLocked(WeakSelectedItem.Pin(), bNewIsLocked)
181 Иначе
183   Вызывает SetIsLocked(bNewIsLocked)
186 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-323890"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 189 · function

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает HandleClick()
```

<a id="sym-323891"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 194 · function

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 194–201

```
196 Если (InPointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
198   Возвращает FReply::Unhandled()
200 Возвращает HandleClick()
```

<a id="sym-323892"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 203 · function

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 203–213

```
205 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
207   Вызывает UndoTransaction.Reset()
209   Возвращает FReply::Handled()
212 Возвращает FReply::Unhandled()
```

<a id="sym-323893"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 215 · function

```
void UE::SequenceNavigator::SNavigationToolLock::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает UndoTransaction.Reset()
```

<a id="sym-323894"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 220 · function

```
ELockableLockState UE::SequenceNavigator::SNavigationToolLock::GetLockState() const
```

AST · строки 220–223

```
222 Возвращает GetItemLockState(WeakItem.Pin())
```

<a id="sym-323895"></a>

## UE::SequenceNavigator::SNavigationToolLock::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.cpp, строка 225 · function

```
void UE::SequenceNavigator::SNavigationToolLock::SetIsLocked(const bool bInIsLocked)
```

AST · строки 225–228

```
227 Вызывает SetItemLocked(WeakItem.Pin(), bInIsLocked)
```

<a id="sym-323896"></a>

## UE::SequenceNavigator::SNavigationToolLock::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 28 · function

```
UE::SequenceNavigator::SNavigationToolLock::SLATE_BEGIN_ARGS(SNavigationToolLock)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-323897"></a>

## UE::SequenceNavigator::SNavigationToolLock::~SNavigationToolLock

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 31 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolLock::~SNavigationToolLock()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323898"></a>

## UE::SequenceNavigator::SNavigationToolLock::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 33 · prototype

```
void UE::SequenceNavigator::SNavigationToolLock::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323884)

<a id="sym-323899"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 38 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolLock::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323885)

<a id="sym-323900"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 40 · prototype

```
Sequencer::ELockableLockState UE::SequenceNavigator::SNavigationToolLock::GetLockState() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323894)

<a id="sym-323901"></a>

## UE::SequenceNavigator::SNavigationToolLock::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 42 · prototype

```
void UE::SequenceNavigator::SNavigationToolLock::SetIsLocked(const bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0324.md#sym-323895)

<a id="sym-323902"></a>

## UE::SequenceNavigator::SNavigationToolLock::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 44 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolLock::GetBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323886)

<a id="sym-323903"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 46 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323887)

<a id="sym-323904"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 49 · prototype

```
void UE::SequenceNavigator::SNavigationToolLock::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323888)

Комментарий исходника

```
If a lock drag drop operation has entered this widget, set its item to the new lock state
```

<a id="sym-323905"></a>

## UE::SequenceNavigator::SNavigationToolLock::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 51 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolLock::HandleClick()
```

[Разбор связанной реализации](symbols-0324.md#sym-323889)

<a id="sym-323906"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 53 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323890)

<a id="sym-323907"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 55 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323891)

<a id="sym-323908"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 57 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolLock::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323892)

<a id="sym-323909"></a>

## UE::SequenceNavigator::SNavigationToolLock::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolLock.h, строка 59 · prototype

```
void UE::SequenceNavigator::SNavigationToolLock::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323893)

<a id="sym-323910"></a>

## UE::SequenceNavigator::FMarkerVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 21 · prototype

```
UE::SequenceNavigator::FMarkerVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE(FMarkerVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-323911"></a>

## UE::SequenceNavigator::FMarkerVisibilityDragDropOp::GetDefaultDecorator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 30 · function

```
TSharedPtr<SWidget> UE::SequenceNavigator::FMarkerVisibilityDragDropOp::GetDefaultDecorator() const
```

AST · строки 30–33

```
32 Возвращает SNullWidget::NullWidget
```

<a id="sym-323912"></a>

## UE::SequenceNavigator::FMarkerVisibilityDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 36 · function

```
TSharedRef<FMarkerVisibilityDragDropOp> UE::SequenceNavigator::FMarkerVisibilityDragDropOp::New(const EItemMarkerVisibility InMarkerVisibility,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 36–43

```
38 Объявляет — TSharedRef<FMarkerVisibilityDragDropOp> Operation = MakeShared<FMarkerVisibilityDragDropOp>();
39 Записывает в Operation->MarkerVisibility значение InMarkerVisibility
40 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
41 Вызывает Operation->Construct()
42 Возвращает Operation
```

<a id="sym-323913"></a>

## UE::SequenceNavigator::GetItemMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 46 · function

```
EItemMarkerVisibility UE::SequenceNavigator::GetItemMarkerVisibility(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 46–60

```
48 Если (!InItem.IsValid())
50   Возвращает EItemMarkerVisibility::None
53 Объявляет — const TViewModelPtr<IMarkerVisibilityExtension> MarkerVisibilityItem = InItem.ImplicitCast();
54 Если (!MarkerVisibilityItem)
56   Возвращает EItemMarkerVisibility::None
59 Возвращает MarkerVisibilityItem->GetMarkerVisibility()
```

<a id="sym-323914"></a>

## UE::SequenceNavigator::SetItemMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 62 · function

```
void UE::SequenceNavigator::SetItemMarkerVisibility(const FNavigationToolViewModelPtr & InItem,const bool bInMarkersVisible)
```

AST · строки 62–73

```
64 Если (!InItem.IsValid())
66   Завершает вызов без значения
69 Если (const TViewModelPtr<IMarkerVisibilityExtension> MarkerVisibilityItem = InItem.ImplicitCast())
71   Вызывает MarkerVisibilityItem->SetMarkerVisibility(bInMarkersVisible)
```

<a id="sym-323915"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 75 · function

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolMarkerVisibilityColumn> & InColumn,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 75–90

```
81 Записывает в WeakColumn значение InColumn
82 Записывает в WeakItem значение InItem
83 Записывает в WeakView значение InView
84 Записывает в WeakRowWidget значение InRowWidget
86 Вызывает SImage::Construct(SImage::FArguments() .IsEnabled(this, &SNavigationToolMarkerVisibility::IsVisibilityWidgetEnabled) .ColorAndOpacity(this, &SNavigationToolMarkerVisibility::GetForegroundColor) .Image(this, &SNavigationToolMarkerVisibility::GetBrush))
```

<a id="sym-323916"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 92 · function

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 92–99

```
94 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
96   Возвращает FReply::Handled().BeginDragDrop(FMarkerVisibilityDragDropOp::New(GetMarkerVisibility(), UndoTransaction))
98 Возвращает FReply::Unhandled()
```

<a id="sym-323917"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 101 · function

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 101–109

```
103 Объявляет — const TSharedPtr<FMarkerVisibilityDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FMarkerVisibilityDragDropOp>();
104 Если (DragDropOp.IsValid())
106   Объявляет — const bool bNewVisible = (DragDropOp->MarkerVisibility != EItemMarkerVisibility::Visible);
107   Вызывает SetMarkersVisible(bNewVisible)
```

<a id="sym-323918"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 111 · function

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::HandleClick()
```

AST · строки 111–158

```
113 Объявляет — const TSharedPtr<INavigationToolView> ToolView = WeakView.Pin();
114 Если (!ToolView.IsValid())
116   Возвращает FReply::Unhandled()
119 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
120 Если (!Item.IsValid())
122   Возвращает FReply::Unhandled()
125 Объявляет — const TSharedPtr<FNavigationToolMarkerVisibilityColumn> Column = WeakColumn.Pin();
126 Если (!Column.IsValid())
128   Возвращает FReply::Unhandled()
131 Если (!IsVisibilityWidgetEnabled())
133   Возвращает FReply::Unhandled()
137 Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetNavigationToolMarkerVisibility", "Set Marker Visibility"))
139 Объявляет — const bool bNewVisible = (GetMarkerVisibility() != EItemMarkerVisibility::Visible);
142 Если (ToolView->IsItemSelected(Item))
144   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakSelectedItem : ToolView->GetSelectedItems())
146     Если (const TViewModelPtr<IMarkerVisibilityExtension> MarkerVisibilityItem = WeakSelectedItem.ImplicitPin())
148       Вызывает MarkerVisibilityItem->SetMarkerVisibility(bNewVisible)
152 Иначе
154   Вызывает SetMarkersVisible(bNewVisible)
157 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-323919"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 160 · function

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает HandleClick()
```

<a id="sym-323920"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 165 · function

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 165–173

```
167 Если (InPointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
169   Возвращает FReply::Unhandled()
172 Возвращает HandleClick()
```

<a id="sym-323921"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 175 · function

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 175–184

```
177 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
179   Вызывает UndoTransaction.Reset()
180   Возвращает FReply::Handled()
183 Возвращает FReply::Unhandled()
```

<a id="sym-323922"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 186 · function

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает UndoTransaction.Reset()
```

<a id="sym-323923"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 191 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetBrush() const
```

AST · строки 191–194

```
193 Возвращает FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-323924"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 196 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetForegroundColor() const
```

AST · строки 196–236

```
198 Объявляет — const TViewModelPtr<IMarkerVisibilityExtension> Item = WeakItem.ImplicitPin();
199 Если (!Item.IsValid())
201   Возвращает FLinearColor::Transparent
204 Объявляет — const bool bIsItemHovered = WeakRowWidget.IsValid() && WeakRowWidget.Pin()->IsHovered();
206 Если (IsHovered() || bIsItemHovered)
208   Выбор ветви — switch (GetMarkerVisibility())
210     Ветка EItemMarkerVisibility::None
211       Возвращает FStyleColors::White25
213     Ветка EItemMarkerVisibility::PartiallyVisible
214       Возвращает FStyleColors::ForegroundHover
216     Ветка EItemMarkerVisibility::Visible
217       Возвращает FStyleColors::ForegroundHover
220 Иначе
222   Выбор ветви — switch (GetMarkerVisibility())
224     Ветка EItemMarkerVisibility::None
225       Возвращает FStyleColors::Transparent
227     Ветка EItemMarkerVisibility::PartiallyVisible
228       Возвращает FStyleColors::White25
230     Ветка EItemMarkerVisibility::Visible
231       Возвращает FStyleColors::Foreground
235 Возвращает FStyleColors::Transparent
```

<a id="sym-323925"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 238 · function

```
EItemMarkerVisibility UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetMarkerVisibility() const
```

AST · строки 238–241

```
240 Возвращает GetItemMarkerVisibility(WeakItem.Pin())
```

<a id="sym-323926"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::SetMarkersVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.cpp, строка 243 · function

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::SetMarkersVisible(const bool bInVisible)
```

AST · строки 243–246

```
245 Вызывает SetItemMarkerVisibility(WeakItem.Pin(), bInVisible)
```

<a id="sym-323927"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 22 · function

```
UE::SequenceNavigator::SNavigationToolMarkerVisibility::SLATE_BEGIN_ARGS(SNavigationToolMarkerVisibility)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-323928"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 23 · prototype

```
UE::SequenceNavigator::SNavigationToolMarkerVisibility::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323929"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::IsVisibilityWidgetEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 33 · function

```
bool UE::SequenceNavigator::SNavigationToolMarkerVisibility::IsVisibilityWidgetEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-323930"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 35 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323923)

<a id="sym-323931"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 37 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323916)

<a id="sym-323932"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 38 · prototype

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323917)

<a id="sym-323933"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::HandleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 40 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::HandleClick()
```

[Разбор связанной реализации](symbols-0324.md#sym-323918)

<a id="sym-323934"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 42 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDoubleClick(const FGeometry & InInGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323919)

<a id="sym-323935"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 43 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323920)

<a id="sym-323936"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323921)

<a id="sym-323937"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseCaptureLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 45 · prototype

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

[Разбор связанной реализации](symbols-0324.md#sym-323922)

<a id="sym-323938"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 47 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323924)

<a id="sym-323939"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 49 · prototype

```
EItemMarkerVisibility UE::SequenceNavigator::SNavigationToolMarkerVisibility::GetMarkerVisibility() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323925)

<a id="sym-323940"></a>

## UE::SequenceNavigator::SNavigationToolMarkerVisibility::SetMarkersVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolMarkerVisibility.h, строка 51 · prototype

```
void UE::SequenceNavigator::SNavigationToolMarkerVisibility::SetMarkersVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323926)

<a id="sym-323941"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.cpp, строка 17 · function

```
void UE::SequenceNavigator::SNavigationToolOutTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 17–27

```
22 Записывает в WeakItem значение InItem
23 Записывает в WeakView значение InView
24 Записывает в WeakRowWidget значение InRowWidget
26 Вызывает SNavigationToolTime::Construct(SNavigationToolTime::FArguments(), InItem, InView, InRowWidget)
```

<a id="sym-323942"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.cpp, строка 29 · function

```
FName UE::SequenceNavigator::SNavigationToolOutTime::GetStyleName() const
```

Возвращает результат TEXT с аргументами "SpinBox.OutTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("SpinBox.OutTime")
```

<a id="sym-323943"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.cpp, строка 34 · function

```
double UE::SequenceNavigator::SNavigationToolOutTime::GetFrameTimeValue() const
```

AST · строки 34–41

```
36 Если (const TViewModelPtr<IOutTimeExtension> Item = WeakItem.ImplicitPin())
38   Возвращает Item->GetOutTime().Value
40 Возвращает 0.
```

<a id="sym-323944"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.cpp, строка 43 · function

```
void UE::SequenceNavigator::SNavigationToolOutTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 43–55

```
45 Объявляет — const TViewModelPtr<IOutTimeExtension> Item = WeakItem.ImplicitPin();
46 Если (!Item.IsValid())
48   Завершает вызов без значения
51 Объявляет — const bool bShouldTransact = !UndoTransaction.IsValid() && (InCommitType == ETextCommit::OnEnter);
52 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
54 Возвращает Item->SetOutTime(static_cast<int32>(InNewValue))
```

<a id="sym-323945"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.cpp, строка 57 · function

```
FText UE::SequenceNavigator::SNavigationToolOutTime::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetOutTimeTransaction", "Set Out Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("SetOutTimeTransaction", "Set Out Time")
```

<a id="sym-323946"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 19 · function

```
UE::SequenceNavigator::SNavigationToolOutTime::SLATE_BEGIN_ARGS(SNavigationToolOutTime)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-323947"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::~SNavigationToolOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 22 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolOutTime::~SNavigationToolOutTime()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323948"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 24 · prototype

```
void UE::SequenceNavigator::SNavigationToolOutTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323941)

<a id="sym-323949"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 31 · prototype

```
FName UE::SequenceNavigator::SNavigationToolOutTime::GetStyleName() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323942)

Комментарий исходника

```
~ Begin SNavigationToolTime
```

<a id="sym-323950"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 32 · prototype

```
double UE::SequenceNavigator::SNavigationToolOutTime::GetFrameTimeValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323943)

<a id="sym-323951"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 33 · prototype

```
void UE::SequenceNavigator::SNavigationToolOutTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323944)

<a id="sym-323952"></a>

## UE::SequenceNavigator::SNavigationToolOutTime::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolOutTime.h, строка 34 · prototype

```
FText UE::SequenceNavigator::SNavigationToolOutTime::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323945)

<a id="sym-323953"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.cpp, строка 19 · function

```
void UE::SequenceNavigator::SNavigationToolPlayhead::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolPlayheadColumn> & InColumn,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 19–35

```
25 Вызывает check(InItem.IsValid())
26 Записывает в WeakColumn значение InColumn
27 Записывает в WeakItem значение InItem
28 Записывает в WeakView значение InView
29 Записывает в WeakRowWidget значение InRowWidget
31 Вызывает SImage::Construct(SImage::FArguments() .IsEnabled(this, &SNavigationToolPlayhead::IsVisibilityWidgetEnabled) .ColorAndOpacity(this, &SNavigationToolPlayhead::GetForegroundColor) .Image(this, &SNavigationToolPlayhead::GetBrush))
```

<a id="sym-323954"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.cpp, строка 37 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolPlayhead::GetBrush() const
```

AST · строки 37–40

```
39 Возвращает FAppStyle::GetBrush(TEXT("GenericPlay"))
```

<a id="sym-323955"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.cpp, строка 42 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolPlayhead::GetForegroundColor() const
```

AST · строки 42–76

```
44 Объявляет — const bool bIsItemHovered = WeakRowWidget.IsValid() && WeakRowWidget.Pin()->IsHovered();
46 Если (IsHovered() || bIsItemHovered)
48   Выбор ветви — switch (GetContainsPlayhead())
50     Ветка EItemContainsPlayhead::None
51       Возвращает FStyleColors::White25
53     Ветка EItemContainsPlayhead::PartiallyContainsPlayhead
54       Возвращает FStyleColors::ForegroundHover.GetSpecifiedColor() * FStyleColors::AccentGreen.GetSpecifiedColor()
56     Ветка EItemContainsPlayhead::ContainsPlayhead
57       Возвращает FStyleColors::ForegroundHover.GetSpecifiedColor() * FStyleColors::AccentGreen.GetSpecifiedColor()
60 Иначе
62   Выбор ветви — switch (GetContainsPlayhead())
64     Ветка EItemContainsPlayhead::None
65       Возвращает FStyleColors::Transparent
67     Ветка EItemContainsPlayhead::PartiallyContainsPlayhead
68       Возвращает FStyleColors::White25.GetSpecifiedColor() * FStyleColors::AccentGreen.GetSpecifiedColor()
70     Ветка EItemContainsPlayhead::ContainsPlayhead
71       Возвращает FStyleColors::Foreground.GetSpecifiedColor() * FStyleColors::AccentGreen.GetSpecifiedColor()
75 Возвращает FStyleColors::Transparent
```

<a id="sym-323956"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.cpp, строка 78 · function

```
EItemContainsPlayhead UE::SequenceNavigator::SNavigationToolPlayhead::GetContainsPlayhead() const
```

AST · строки 78–85

```
80 Если (const TViewModelPtr<IPlayheadExtension> PlayheadItem = WeakItem.ImplicitPin())
82   Возвращает PlayheadItem->ContainsPlayhead()
84 Возвращает EItemContainsPlayhead::None
```

<a id="sym-323957"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 20 · function

```
UE::SequenceNavigator::SNavigationToolPlayhead::SLATE_BEGIN_ARGS(SNavigationToolPlayhead)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-323958"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 21 · prototype

```
UE::SequenceNavigator::SNavigationToolPlayhead::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323959"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::IsVisibilityWidgetEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 31 · function

```
bool UE::SequenceNavigator::SNavigationToolPlayhead::IsVisibilityWidgetEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-323960"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 33 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolPlayhead::GetBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323954)

<a id="sym-323961"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 35 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolPlayhead::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323955)

<a id="sym-323962"></a>

## UE::SequenceNavigator::SNavigationToolPlayhead::GetContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolPlayhead.h, строка 37 · prototype

```
EItemContainsPlayhead UE::SequenceNavigator::SNavigationToolPlayhead::GetContainsPlayhead() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323956)

<a id="sym-323963"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.cpp, строка 18 · function

```
void UE::SequenceNavigator::SNavigationToolRevisionControl::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolRevisionControlColumn> & InColumn,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 18–34

```
24 Записывает в WeakColumn значение InColumn
25 Записывает в WeakItem значение InItem
26 Записывает в WeakView значение InView
27 Записывает в WeakRowWidget значение InRowWidget
29 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SNavigationToolRevisionControl::GetToolTipText))
31 Вызывает SImage::Construct(SImage::FArguments() .Image(this, &SNavigationToolRevisionControl::GetBrush) .ColorAndOpacity(this, &SNavigationToolRevisionControl::GetForegroundColor))
```

<a id="sym-323964"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.cpp, строка 36 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolRevisionControl::GetForegroundColor() const
```

AST · строки 36–55

```
38 Объявляет — const TViewModelPtr<IRevisionControlExtension> Item = WeakItem.ImplicitPin();
39 Если (!Item.IsValid())
41   Возвращает FStyleColors::Transparent
44 Выбор ветви — switch (Item->GetRevisionControlState())
46   Ветка EItemRevisionControlState::None
47     Возвращает FStyleColors::Transparent
48   Ветка EItemRevisionControlState::PartiallySourceControlled
49     Возвращает FStyleColors::White25
50   Ветка EItemRevisionControlState::SourceControlled
51     Возвращает FStyleColors::Foreground
54 Возвращает FStyleColors::Transparent
```

<a id="sym-323965"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.cpp, строка 57 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolRevisionControl::GetBrush() const
```

AST · строки 57–64

```
59 Если (const TViewModelPtr<IRevisionControlExtension> Item = WeakItem.ImplicitPin())
61   Возвращает Item->GetRevisionControlStatusIcon()
63 Возвращает nullptr
```

<a id="sym-323966"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.cpp, строка 66 · function

```
FText UE::SequenceNavigator::SNavigationToolRevisionControl::GetToolTipText() const
```

AST · строки 66–73

```
68 Если (const TViewModelPtr<IRevisionControlExtension> RevisionControlItem = WeakItem.ImplicitPin())
70   Возвращает RevisionControlItem->GetRevisionControlStatusText()
72 Возвращает FText::GetEmpty()
```

<a id="sym-323967"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.h, строка 19 · function

```
UE::SequenceNavigator::SNavigationToolRevisionControl::SLATE_BEGIN_ARGS(SNavigationToolRevisionControl)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-323968"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.h, строка 20 · prototype

```
UE::SequenceNavigator::SNavigationToolRevisionControl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323969"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetForegroundColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.h, строка 29 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolRevisionControl::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323964)

<a id="sym-323970"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.h, строка 31 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolRevisionControl::GetBrush() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323965)

<a id="sym-323971"></a>

## UE::SequenceNavigator::SNavigationToolRevisionControl::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolRevisionControl.h, строка 32 · prototype

```
FText UE::SequenceNavigator::SNavigationToolRevisionControl::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323966)

<a id="sym-323972"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.cpp, строка 16 · function

```
void UE::SequenceNavigator::SNavigationToolStartFrameOffset::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 16–26

```
21 Записывает в WeakItem значение InItem
22 Записывает в WeakView значение InView
23 Записывает в WeakRowWidget значение InRowWidget
25 Вызывает SNavigationToolTime::Construct(SNavigationToolTime::FArguments(), InItem, InView, InRowWidget)
```

<a id="sym-323973"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.cpp, строка 28 · function

```
double UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetFrameTimeValue() const
```

AST · строки 28–35

```
30 Если (const UMovieSceneSubSection* const SubSection = ItemUtils::GetSequenceItemSubSection(WeakItem.Pin()))
32   Возвращает SubSection->Parameters.StartFrameOffset.Value
34 Возвращает 0.
```

<a id="sym-323974"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.cpp, строка 37 · function

```
void UE::SequenceNavigator::SNavigationToolStartFrameOffset::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 37–57

```
39 Объявляет — using namespace ItemUtils;
41 Объявляет — UMovieSceneSubSection* const SubSection = GetSequenceItemSubSection(WeakItem.Pin());
42 Если (!SubSection)
44   Завершает вызов без значения
47 Если (InNewValue == SubSection->Parameters.StartFrameOffset.Value)
49   Завершает вызов без значения
52 Объявляет — const bool bShouldTransact = !UndoTransaction.IsValid() && (InCommitType == ETextCommit::OnEnter);
53 Объявляет — const FScopedTransaction Transaction(GetTransactionText(), bShouldTransact);
55 Вызывает SubSection->Modify()
56 Записывает в SubSection->Parameters.StartFrameOffset значение static_cast<int32>(InNewValue)
```

<a id="sym-323975"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.cpp, строка 59 · function

```
FText UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetTransactionText() const
```

Возвращает результат LOCTEXT с аргументами "SetStartFrameOffsetTransaction", "Set Start Frame Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("SetStartFrameOffsetTransaction", "Set Start Frame Offset")
```

<a id="sym-323976"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 17 · function

```
UE::SequenceNavigator::SNavigationToolStartFrameOffset::SLATE_BEGIN_ARGS(SNavigationToolStartFrameOffset)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-323977"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::~SNavigationToolStartFrameOffset

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 20 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolStartFrameOffset::~SNavigationToolStartFrameOffset()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-323978"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 22 · prototype

```
void UE::SequenceNavigator::SNavigationToolStartFrameOffset::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0324.md#sym-323972)

<a id="sym-323979"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 29 · prototype

```
double UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetFrameTimeValue() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323973)

Комментарий исходника

```
~ Begin SNavigationToolTime
```

<a id="sym-323980"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 30 · prototype

```
void UE::SequenceNavigator::SNavigationToolStartFrameOffset::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323974)

<a id="sym-323981"></a>

## UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolStartFrameOffset.h, строка 31 · prototype

```
FText UE::SequenceNavigator::SNavigationToolStartFrameOffset::GetTransactionText() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323975)

<a id="sym-323982"></a>

## UE::SequenceNavigator::SNavigationToolTake::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 22 · function

```
void UE::SequenceNavigator::SNavigationToolTake::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 22–51

```
27 Записывает в WeakItem значение InItem
28 Записывает в WeakView значение InView
29 Записывает в WeakRowWidget значение InRowWidget
31 Записывает в WeakTool значение InView->GetOwnerTool()
33 Вызывает CacheTakes()
35 Если (!ActiveTakeInfo.IsValid())
37   Завершает вызов без значения
40 Операция — ChildSlot [ SNew(SComboBox<TSharedPtr<FSequenceTakeEntry>>) .OptionsSource(&CachedTakes) .InitiallySelectedItem(ActiveTakeInfo) .OnSelectionChanged(this, &SNavigationToolTake::OnSelectionChanged) .OnGenerateWidget(this, &SNavigationToolTake::GenerateTakeWidget, /*bShowTakeIndex=*/false, /*bShowNumberedOf=*/true) [ GenerateTakeWidget(ActiveTakeInfo, /*bShowTakeIndex=*/false, /*bShowNumberedOf=*/false) ] ]
```

<a id="sym-323983"></a>

## UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 53 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget(const TSharedPtr<FSequenceTakeEntry> InTakeInfo,const bool bShowTakeIndex,const bool bShowNumberedOf)
```

AST · строки 53–68

```
56 Если (InTakeInfo.IsValid())
58   Возвращает SNew(SNavigationToolTakeEntry, InTakeInfo.ToSharedRef()) .TotalTakeCount_Lambda([this]() { return CachedTakes.Num(); }) .OnEntrySelected(this, &SNavigationToolTake::OnTakeEntrySelected) .ShowTakeIndex(bShowTakeIndex) .ShowNumberedOf(bShowNumberedOf)
67 Возвращает SNullWidget::NullWidget
```

<a id="sym-323984"></a>

## UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget::__anoneb8fcfd00102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 60 · function

```
UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget::__anoneb8fcfd00102()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Возвращает CachedTakes.Num()
```

<a id="sym-323985"></a>

## UE::SequenceNavigator::SNavigationToolTake::GetBorderColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 70 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolTake::GetBorderColor() const
```

AST · строки 70–77

```
72 Если (IsHovered())
74   Возвращает FSlateColor::UseForeground()
76 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-323986"></a>

## UE::SequenceNavigator::SNavigationToolTake::OnTakeEntrySelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 79 · function

```
FReply UE::SequenceNavigator::SNavigationToolTake::OnTakeEntrySelected(const TSharedRef<FSequenceTakeEntry> InTakeInfo)
```

AST · строки 79–89

```
81 Если (const TSharedPtr<INavigationTool> Tool = WeakTool.Pin())
83   Вызывает SetActiveTake(InTakeInfo)
85   Возвращает FReply::Handled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-323987"></a>

## UE::SequenceNavigator::SNavigationToolTake::OnSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 91 · function

```
void UE::SequenceNavigator::SNavigationToolTake::OnSelectionChanged(const TSharedPtr<FSequenceTakeEntry> InTakeInfo,const ESelectInfo::Type InSelectType)
```

AST · строки 91–97

```
93 Если (InTakeInfo.IsValid())
95   Вызывает SetActiveTake(InTakeInfo)
```

<a id="sym-323988"></a>

## UE::SequenceNavigator::SNavigationToolTake::CacheTakes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 99 · function

```
void UE::SequenceNavigator::SNavigationToolTake::CacheTakes()
```

AST · строки 99–161

```
101 Вызывает CachedTakes.Reset()
103 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
104 Если (!Item.IsValid())
106   Завершает вызов без значения
109 Объявляет — const Sequencer::TViewModelPtr<FNavigationToolSequence> SequenceItem = Item.ImplicitCast();
110 Если (!SequenceItem.IsValid())
112   Завершает вызов без значения
115 Объявляет — UMovieSceneSubSection* const SubSection = SequenceItem->GetSubSection();
116 Если (!SubSection)
118   Завершает вызов без значения
121 Объявляет — TArray<FAssetData> AssetData;
122 Объявляет — uint32 CurrentTakeNumber = INDEX_NONE;
123 Вызывает MovieSceneToolHelpers::GatherTakes(SubSection, AssetData, CurrentTakeNumber)
125 Вызывает AssetData.Sort([SubSection](const FAssetData& InA, const FAssetData& InB) { uint32 TakeNumberA = INDEX_NONE; uint32 TakeNumberB = INDEX_NONE; if (MovieSceneToolHelpers::GetTakeNumber(SubSection, InA, TakeNumberA) && MovieSceneToolHelpers::GetTakeNumber(SubSection, InB, TakeNumberB)) { return TakeNumberA < TakeNumberB; } return true; })
137 Объявляет — uint32 TakeIndex = 0;
138 Перебор — for (const FAssetData& ThisAssetData : AssetData)
140   Объявляет — uint32 TakeNumber = INDEX_NONE;
141   Если (MovieSceneToolHelpers::GetTakeNumber(SubSection, ThisAssetData, TakeNumber))
143     Если (UMovieSceneSequence* const Sequence = Cast<UMovieSceneSequence>(ThisAssetData.GetAsset()))
145       Объявляет — const TSharedRef<FSequenceTakeEntry> NewTakeInfo = MakeShared<FSequenceTakeEntry>();
146       Записывает в NewTakeInfo->TakeIndex значение TakeIndex
147       Записывает в NewTakeInfo->TakeNumber значение TakeNumber
148       Записывает в NewTakeInfo->DisplayName значение Sequence->GetDisplayName()
149       Записывает в NewTakeInfo->WeakSequence значение Sequence
150       Вызывает CachedTakes.Add(NewTakeInfo)
152       Если (TakeNumber == CurrentTakeNumber)
154         Записывает в ActiveTakeInfo значение NewTakeInfo
157       Операция — ++TakeIndex
```

<a id="sym-323989"></a>

## UE::SequenceNavigator::SNavigationToolTake::CacheTakes::__anoneb8fcfd00202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 126 · function

```
UE::SequenceNavigator::SNavigationToolTake::CacheTakes::__anoneb8fcfd00202(const FAssetData& InA, const FAssetData& InB)
```

Лямбда AST · строки 126–135

```
125 Захват лямбды — [SubSection]
127 Объявляет — uint32 TakeNumberA = INDEX_NONE;
128 Объявляет — uint32 TakeNumberB = INDEX_NONE;
129 Если (MovieSceneToolHelpers::GetTakeNumber(SubSection, InA, TakeNumberA) && MovieSceneToolHelpers::GetTakeNumber(SubSection, InB, TakeNumberB))
132   Возвращает TakeNumberA < TakeNumberB
134 Возвращает true
```

<a id="sym-323990"></a>

## UE::SequenceNavigator::SNavigationToolTake::SetActiveTake

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.cpp, строка 163 · function

```
void UE::SequenceNavigator::SNavigationToolTake::SetActiveTake(const TSharedPtr<FSequenceTakeEntry> & InTakeInfo)
```

AST · строки 163–266

```
165 Объявляет — UMovieSceneSequence* const Sequence = InTakeInfo->WeakSequence.Get();
166 Если (!Sequence)
168   Завершает вызов без значения
171 Объявляет — const TSharedPtr<INavigationTool> Tool = WeakTool.Pin();
172 Если (!Tool.IsValid())
174   Завершает вызов без значения
177 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool->GetSequencer();
178 Если (!Sequencer.IsValid())
180   Завершает вызов без значения
183 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
184 Если (!Item.IsValid())
186   Завершает вызов без значения
189 Объявляет — const Sequencer::TViewModelPtr<FNavigationToolSequence> SequenceItem = Item.ImplicitCast();
190 Если (!SequenceItem.IsValid())
192   Завершает вызов без значения
195 Объявляет — const UMovieScene* const SequenceMovieScene = SequenceItem->GetSequenceMovieScene();
196 Если (!SequenceMovieScene)
198   Завершает вызов без значения
201 Объявляет — UMovieSceneSubSection* const ParentSubSection = SequenceItem->GetSubSection();
202 Если (!ParentSubSection)
204   Завершает вызов без значения
207 Объявляет — UMovieSceneSubTrack* const ParentSubTrack = Cast<UMovieSceneSubTrack>(ParentSubSection->GetOuter());
208 Если (!ParentSubTrack)
210   Завершает вызов без значения
213 Объявляет — bool bChangedTake = false;
215 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeTake_Transaction", "Change Take"));
217 Объявляет — const TRange<FFrameNumber> NewSectionRange = ParentSubSection->GetRange();
218 Объявляет — const FFrameNumber NewSectionStartOffset = ParentSubSection->Parameters.StartFrameOffset;
219 Объявляет — const int32 NewSectionPrerollFrames = ParentSubSection->GetPreRollFrames();
220 Объявляет — const int32 NewRowIndex = ParentSubSection->GetRowIndex();
221 Объявляет — const FFrameNumber NewSectionStartTime = NewSectionRange.GetLowerBound().IsClosed() ? MovieScene::DiscreteInclusiveLower(NewSectionRange) : 0;
223 Объявляет — const int32 NewSectionRowIndex = ParentSubSection->GetRowIndex();
224 Объявляет — const FColor NewSectionColorTint = ParentSubSection->GetColorTint();
226 Объявляет — const int32 Duration = (NewSectionRange.GetLowerBound().IsClosed() && NewSectionRange.GetUpperBound().IsClosed()) ? MovieScene::DiscreteSize(NewSectionRange) : 1;
229 Если (UMovieSceneSubSection* const NewSection = ParentSubTrack->AddSequence(Sequence, NewSectionStartTime, Duration))
231   Вызывает ParentSubTrack->RemoveSection(*ParentSubSection)
233   Вызывает NewSection->SetRange(NewSectionRange)
234   Записывает в NewSection->Parameters.StartFrameOffset значение NewSectionStartOffset
235   Записывает в NewSection->Parameters.TimeScale значение ParentSubSection->Parameters.TimeScale.DeepCopy(NewSection)
236   Вызывает NewSection->SetPreRollFrames(NewSectionPrerollFrames)
237   Вызывает NewSection->SetRowIndex(NewSectionRowIndex)
238   Вызывает NewSection->SetColorTint(NewSectionColorTint)
241   Объявляет — UMovieSceneCinematicShotSection* const ParentShotSection = Cast<UMovieSceneCinematicShotSection>(ParentSubSection);
242   Объявляет — UMovieSceneCinematicShotSection* const NewShotSection = Cast<UMovieSceneCinematicShotSection>(NewSection);
243   Если (NewShotSection && ParentShotSection)
245     Если (const UMovieSceneSequence* const ParentShotSequence = ParentShotSection->GetSequence())
247       Объявляет — const FString ShowDisplayName = ParentShotSection->GetShotDisplayName();
248       Если (ShowDisplayName != ParentShotSequence->GetName())
250         Вызывает NewShotSection->SetShotDisplayName(ShowDisplayName)
255   Записывает в bChangedTake значение true
258 Если (bChangedTake)
260   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
262 Иначе
264   Вызывает Transaction.Cancel()
```

<a id="sym-323991"></a>

## UE::SequenceNavigator::SNavigationToolTake::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 22 · function

```
UE::SequenceNavigator::SNavigationToolTake::SLATE_BEGIN_ARGS(SNavigationToolTake)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-323992"></a>

## UE::SequenceNavigator::SNavigationToolTake::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 23 · prototype

```
UE::SequenceNavigator::SNavigationToolTake::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-323993"></a>

## UE::SequenceNavigator::SNavigationToolTake::SetActiveTake

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 30 · prototype

```
void UE::SequenceNavigator::SNavigationToolTake::SetActiveTake(const TSharedPtr<FSequenceTakeEntry> & InTakeInfo)
```

[Разбор связанной реализации](symbols-0324.md#sym-323990)

<a id="sym-323994"></a>

## UE::SequenceNavigator::SNavigationToolTake::GetBorderColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 33 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolTake::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323985)

<a id="sym-323995"></a>

## UE::SequenceNavigator::SNavigationToolTake::OnTakeEntrySelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 35 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTake::OnTakeEntrySelected(const TSharedRef<FSequenceTakeEntry> InTakeInfo)
```

[Разбор связанной реализации](symbols-0324.md#sym-323986)

<a id="sym-323996"></a>

## UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolTake::GenerateTakeWidget(const TSharedPtr<FSequenceTakeEntry> InTakeInfo,const bool bShowTakeIndex,const bool bShowNumberedOf)
```

[Разбор связанной реализации](symbols-0324.md#sym-323983)

<a id="sym-323997"></a>

## UE::SequenceNavigator::SNavigationToolTake::OnSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 40 · prototype

```
void UE::SequenceNavigator::SNavigationToolTake::OnSelectionChanged(const TSharedPtr<FSequenceTakeEntry> InTakeInfo,const ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-0324.md#sym-323987)

<a id="sym-323998"></a>

## UE::SequenceNavigator::SNavigationToolTake::CacheTakes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTake.h, строка 42 · prototype

```
void UE::SequenceNavigator::SNavigationToolTake::CacheTakes()
```

[Разбор связанной реализации](symbols-0324.md#sym-323988)

<a id="sym-323999"></a>

## UE::SequenceNavigator::FTakeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 21 · function

```
UE::SequenceNavigator::FTakeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTakeDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 21–26

```
25 Возвращает SNullWidget::NullWidget
```

<a id="sym-324000"></a>

## UE::SequenceNavigator::FTakeDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 28 · function

```
TSharedRef<FTakeDragDropOp> UE::SequenceNavigator::FTakeDragDropOp::New(const TSharedPtr<FSequenceTakeEntry> & InTakeInfo)
```

AST · строки 28–34

```
30 Объявляет — const TSharedRef<FTakeDragDropOp> Operation = MakeShared<FTakeDragDropOp>();
31 Записывает в Operation->TakeInfo значение InTakeInfo
32 Вызывает Operation->Construct()
33 Возвращает Operation
```

