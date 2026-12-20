# Записи 1018001–1019000

[По модулям](README.md) · [Предыдущий том](symbols-1018.md) · [Следующий том](symbols-1020.md)

<a id="sym-1018001"></a>

## SPathView::Construct

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1054 · function

```
void SPathView::Construct(const FArguments & InArgs)
```

AST · строки 1054–1270

```
1056 Вызывает SetCanTick(false)
1058 Вызывает UE::PathView::AllPathViews.Add(SharedThis(this))
1060 Записывает в OwningContentBrowserName значение InArgs._OwningContentBrowserName
1061 Записывает в OnItemSelectionChanged значение InArgs._OnItemSelectionChanged
1062 Записывает в bAllowContextMenu значение InArgs._AllowContextMenu
1063 Записывает в OnGetItemContextMenu значение InArgs._OnGetItemContextMenu
1064 Записывает в InitialCategoryFilter значение InArgs._InitialCategoryFilter
1065 Записывает в bAllowClassesFolder значение InArgs._AllowClassesFolder
1066 Записывает в bAllowReadOnlyFolders значение InArgs._AllowReadOnlyFolders
1067 Записывает в bCanShowDevelopersFolder значение InArgs._CanShowDevelopersFolder
1068 Записывает в bForceShowEngineContent значение InArgs._ForceShowEngineContent
1069 Записывает в bForceShowPluginContent значение InArgs._ForceShowPluginContent
1070 Записывает в PreventTreeItemChangedDelegateCount значение 0
1071 Записывает в TreeTitle значение LOCTEXT("AssetTreeTitle", "Asset Tree")
1072 Если ( InArgs._FocusSearchBoxWhenOpened )
1074   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SPathView::SetFocusPostConstruct ) )
1077 Записывает в TreeData значение MakeShared<FPathViewData>(OwningContentBrowserName, bFlat)
1078 Вызывает TreeData->GetFolderPathTextFilter().OnChanged().AddSP(this, &SPathView::FilterUpdated)
1080 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1081 Вызывает ContentBrowserData->OnItemDataUpdated().AddSP(this, &SPathView::HandleItemDataUpdated)
1082 Вызывает ContentBrowserData->OnItemDataRefreshed().AddSP(this, &SPathView::HandleItemDataRefreshed)
1084 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1085 Записывает в FolderPermissionList значение AssetToolsModule.Get().GetFolderPermissionList()
1086 Записывает в WritableFolderPermissionList значение AssetToolsModule.Get().GetWritableFolderPermissionList()
1089 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1090 Вызывает ContentBrowserModule.GetOnContentBrowserSettingChanged().AddSP(this, &SPathView::HandleSettingChanged)
1093 Вызывает BindCommands()
1096 Записывает в PluginPathFilters значение InArgs._PluginPathFilters
1097 Если (PluginPathFilters.IsValid())
1100   Вызывает AllPluginPathFilters.Add( MakeShareable(new FContentBrowserPluginFilter_ContentOnlyPlugins()) )
1103   Перебор — for (const FContentBrowserModule::FAddPathViewPluginFilters& Delegate : ContentBrowserModule.GetAddPathViewPluginFilters())
1105     Если (Delegate.IsBound())
1107       Вызывает Delegate.Execute(AllPluginPathFilters)
1112 Объявляет — STreeView<TSharedPtr<FTreeItem>>::FArguments TreeViewArgs;
1113 Вызывает ConfigureTreeView(TreeViewArgs)
1114 Записывает в TreeViewPtr значение SArgumentNew(TreeViewArgs, STreeView<TSharedPtr<FTreeItem>>) .TreeItemsSource(TreeData->GetVisibleRootItems()) .OnGetChildren(this, &SPathView::GetChildrenForTree) .OnGenerateRow(this, &SPathView::GenerateTreeRow) .OnItemScrolledIntoView(this, &SPathView::TreeItemScrolledIntoView) .SelectionMode(InArgs._SelectionMode) .AllowInvisibleItemSelection(true) .OnSelectionChanged(this, &SPathView::TreeSelectionChanged) .OnContextMenuOpening(this, &SPathView::MakePathViewContextMenu) .ClearSelectionOnClick(false) .ShadowBoxStyle(InArgs._ShadowBoxStyle) .bEnableShadowBoxStyle(InArgs._bEnableShadowBoxStyle)
1127 Записывает в SearchPtr значение InArgs._ExternalSearch
1128 Если (!SearchPtr)
1130   Записывает в SearchPtr значение MakeShared<FSourcesSearch>()
1131   Вызывает SearchPtr->Initialize()
1132   Вызывает SearchPtr->SetHintText(LOCTEXT("AssetTreeSearchBoxHint", "Search Folders"))
1134 Вызывает SearchPtr->OnSearchChanged().AddSP(this, &SPathView::SetSearchFilterText)
1136 Объявляет — TSharedRef<SBox> SearchBox = SNew(SBox);
1137 Если (!InArgs._ExternalSearch)
1139   Вызывает SearchBox->SetContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InArgs._SearchContent.Widget ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .Visibility(InArgs._SearchBarVisibility) [ SearchPtr->GetWidget() ] ] +SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SComboButton) .Visibility(InArgs._ShowViewOptions ? EVisibility::Visible : EVisibility::Collapsed) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &SPathView::GetViewButtonContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] )
1177 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox);
1179 Если (!InArgs._ExternalSearch || InArgs._ShowTreeTitle)
1181   Операция — ContentBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(8.f) [ SNew(SVerticalBox) // Search + SVerticalBox::Slot() .AutoHeight() [ SearchBox ] // Tree title +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetFontStyle("ContentBrowser.SourceTitleFont") ) .Text(this, &SPathView::GetTreeTitle) .Visibility(InArgs._ShowTreeTitle ? EVisibility::Visible : EVisibility::Collapsed) ] ] ]
1211 Если (InArgs._ShowSeparator)
1213   Операция — ContentBox->AddSlot() .AutoHeight() .Padding(0, 0, 0, 1) [ SNew(SSeparator) ]
1221 Если (InArgs._ShowFavorites)
1223   Операция — ContentBox->AddSlot() .FillHeight(1.f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .SizeRule_Lambda([this]() { return (FavoritesArea.IsValid() && FavoritesArea->IsExpanded()) ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .MinSize(24) .Value(0.25f) [ CreateFavoritesView() ] + SSplitter::Slot() .Value(0.75f) [ TreeViewPtr.ToSharedRef() ] ]
1245 Иначе
1248   Операция — ContentBox->AddSlot() .FillHeight(1.f) [ TreeViewPtr.ToSharedRef() ]
1255 Операция — ChildSlot [ ContentBox ]
1260 Записывает в CustomFolderPermissionList значение InArgs._CustomFolderPermissionList
1262 Вызывает bShowRedirectorsAttribute.Assign(*this, InArgs._ShowRedirectors)
1263 Вызывает TreeDataVersionAttribute.Assign(*this, TAttribute<uint64>::CreateLambda([this](){return TreeData->GetVersion();}))
1266 Вызывает bInitialPopulationRequestedAttribute.Assign(*this, true)
1268 Записывает в DefaultPath значение InArgs._DefaultPath
1269 Записывает в bCreateDefaultPath значение InArgs._CreateDefaultPath
```

<a id="sym-1018002"></a>

## SPathView::Construct::__anon46e95dbf1102

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1230 · function

```
SPathView::Construct::__anon46e95dbf1102()
```

Лямбда AST · строки 1230–1232

```
1229 Захват лямбды — [this]
1231 Возвращает (FavoritesArea.IsValid() && FavoritesArea->IsExpanded()) ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1018003"></a>

## SPathView::Construct::__anon46e95dbf1202

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1263 · function

```
SPathView::Construct::__anon46e95dbf1202()
```

Лямбда AST · строки 1263–1263

```
1263 Захват лямбды — [this]
1263 Возвращает TreeData->GetVersion()
```

<a id="sym-1018004"></a>

## SPathView::ConfigureTreeView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1272 · function

```
void SPathView::ConfigureTreeView(STreeView<TSharedPtr<FTreeItem>>::FArguments & InArgs)
```

AST · строки 1272–1277

```
1274 Вызывает InArgs.OnExpansionChanged(this, &SPathView::TreeExpansionChanged) .OnSetExpansionRecursive(this, &SPathView::SetTreeItemExpansionRecursive) .HighlightParentNodesForSelection(true)
```

<a id="sym-1018005"></a>

## SPathView::OnPaint

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1279 · function

```
int32 SPathView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1279–1291

```
1281 Объявляет — SPathView* MutableThis = const_cast<SPathView*>(this);
1283 Если (IsPopulationRequested())
1285   Вызывает MutableThis->Populate()
1288 Вызывает MutableThis->UpdateLastExpandedPathsIfDirty()
1290 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1018006"></a>

## SPathView::OnKeyDown

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1293 · function

```
FReply SPathView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1293–1300

```
1295 Если (Commands->ProcessCommandBindings(InKeyEvent))
1297   Возвращает FReply::Handled()
1299 Возвращает FReply::Unhandled()
```

<a id="sym-1018007"></a>

## SPathView::IsEmpty

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1302 · function

```
bool SPathView::IsEmpty() const
```

AST · строки 1302–1305

```
1304 Возвращает TreeViewPtr->GetRootItems().IsEmpty()
```

<a id="sym-1018008"></a>

## SPathView::PopulatePathViewFiltersMenu

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1307 · function

```
void SPathView::PopulatePathViewFiltersMenu(UToolMenu * Menu)
```

AST · строки 1307–1339

```
1310 Объявляет — FToolMenuSection& Section = Menu->AddSection("Reset");
1311 Вызывает Section.AddMenuEntry( "ResetPluginPathFilters", LOCTEXT("ResetPluginPathFilters_Label", "Reset Path View Filters"), LOCTEXT("ResetPluginPathFilters_Tooltip", "Reset current path view filters state"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPathView::ResetPluginPathFilters)) )
1321 Объявляет — FToolMenuSection& Section = Menu->AddSection("Filters", LOCTEXT("PathViewFilters_Label", "Filters"));
1323 Перебор — for (const TSharedRef<FContentBrowserPluginFilter>& Filter : AllPluginPathFilters)
1325   Вызывает Section.AddMenuEntry( NAME_None, Filter->GetDisplayName(), Filter->GetToolTipText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), Filter->GetIconName()), FUIAction( FExecuteAction::CreateSP(this, &SPathView::PluginPathFilterClicked, Filter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPathView::IsPluginPathFilterChecked, Filter) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1018009"></a>

## SPathView::PluginPathFilterClicked

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1341 · function

```
void SPathView::PluginPathFilterClicked(TSharedRef<FContentBrowserPluginFilter> Filter)
```

AST · строки 1341–1346

```
1343 Вызывает SetPluginPathFilterActive(Filter, !IsPluginPathFilterInUse(Filter))
1345 Вызывает bPopulationRequestedAttribute.Assign(*this, true)
```

<a id="sym-1018010"></a>

## SPathView::IsPluginPathFilterChecked

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1348 · function

```
bool SPathView::IsPluginPathFilterChecked(TSharedRef<FContentBrowserPluginFilter> Filter) const
```

AST · строки 1348–1355

```
1350 Если (IsPluginPathFilterInUse(Filter))
1352   Возвращает !Filter->IsInverseFilter()
1354 Возвращает Filter->IsInverseFilter()
```

<a id="sym-1018011"></a>

## SPathView::IsPluginPathFilterInUse

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1357 · function

```
bool SPathView::IsPluginPathFilterInUse(TSharedRef<FContentBrowserPluginFilter> Filter) const
```

AST · строки 1357–1371

```
1359 Если (PluginPathFilters.IsValid())
1361   Перебор — for (const TSharedPtr<IFilter<FPluginFilterType>>& PluginFilter : *PluginPathFilters.Get())
1363     Если (PluginFilter == Filter)
1365       Возвращает true
1370 Возвращает false
```

<a id="sym-1018012"></a>

## SPathView::ResetPluginPathFilters

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1373 · function

```
void SPathView::ResetPluginPathFilters()
```

AST · строки 1373–1381

```
1375 Перебор — for (const TSharedRef<FContentBrowserPluginFilter>& Filter : AllPluginPathFilters)
1377   Вызывает SetPluginPathFilterActive(Filter, false)
1380 Вызывает bPopulationRequestedAttribute.Assign(*this, true)
```

<a id="sym-1018013"></a>

## SPathView::DisablePluginPathFiltersThatHideItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1383 · function

```
bool SPathView::DisablePluginPathFiltersThatHideItems(TConstArrayView<FContentBrowserItem> Items)
```

AST · строки 1383–1421

```
1385 Если (!PluginPathFilters.IsValid())
1387   Возвращает false
1390 Объявляет — TSet<TSharedRef<IPlugin>> RelevantPlugins;
1392 Перебор — for (const FContentBrowserItem& Item : Items)
1394   Объявляет — FName InternalPath = Item.GetInternalPath();
1395   Если (InternalPath.IsNone())
1397     Переходит к следующей итерации — continue;
1399   Объявляет — TStringBuilder<256> PathBuffer(InPlace, InternalPath);
1400   Объявляет — const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(PathBuffer);
1401   Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(MountPoint))
1403     Вызывает RelevantPlugins.Add(Plugin.ToSharedRef())
1407 Объявляет — bool bAnyChanges = false;
1408 Перебор — for (const TSharedRef<FContentBrowserPluginFilter>& Filter : AllPluginPathFilters)
1410   Если (Algo::AnyOf(RelevantPlugins, [&Filter](const TSharedRef<IPlugin>& Plugin) { return !Filter->PassesFilter(Plugin); }))
1413     Если (IsPluginPathFilterInUse(Filter))
1415       Вызывает SetPluginPathFilterActive(Filter, Filter->IsInverseFilter())
1416       Записывает в bAnyChanges значение true
1420 Возвращает bAnyChanges
```

<a id="sym-1018014"></a>

## SPathView::DisablePluginPathFiltersThatHideItems::__anon46e95dbf1302

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1410 · function

```
SPathView::DisablePluginPathFiltersThatHideItems::__anon46e95dbf1302(const TSharedRef<IPlugin>& Plugin)
```

Лямбда AST · строки 1410–1410

```
1410 Захват лямбды — [&Filter]
1410 Возвращает !Filter->PassesFilter(Plugin)
```

<a id="sym-1018015"></a>

## SPathView::SetPluginPathFilterActive

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1423 · function

```
void SPathView::SetPluginPathFilterActive(const TSharedRef<FContentBrowserPluginFilter> & Filter,bool bActive)
```

AST · строки 1423–1464

```
1425 Если (Filter->IsInverseFilter())
1428   Записывает в bActive значение !bActive
1431 Вызывает UE_LOGF(LogPathView, Verbose, "[%ls] Setting%ls plugin filter %ls to %ls", *WriteToString<64>(OwningContentBrowserName), Filter->IsInverseFilter() ? TEXT(" inverse") : TEXT(""), *Filter->GetName(), bActive ? TEXT("Active") : TEXT("Inactive"))
1436 Вызывает Filter->ActiveStateChanged(bActive)
1438 Если (bActive)
1440   Вызывает PluginPathFilters->Add(Filter)
1442 Иначе
1444   Вызывает PluginPathFilters->Remove(Filter)
1447 Если (FPathViewConfig* PathViewConfig = GetPathViewConfig())
1449   Объявляет — const FString FilterName = Filter->GetName();
1450   Если (bActive)
1452     Если (!PathViewConfig->PluginFilters.Contains(FilterName))
1454       Вызывает PathViewConfig->PluginFilters.Add(FilterName)
1455       Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
1458   Иначе
1460     Вызывает PathViewConfig->PluginFilters.Remove(FilterName)
1461     Вызывает UContentBrowserConfig::Get()->SaveEditorConfig()
```

<a id="sym-1018016"></a>

## SPathView::GetPathViewConfig

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1466 · function

```
FPathViewConfig * SPathView::GetPathViewConfig() const
```

Возвращает результат ContentBrowserUtils::GetPathViewConfig с аргументами OwningContentBrowserName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1469

```
1468 Возвращает ContentBrowserUtils::GetPathViewConfig(OwningContentBrowserName)
```

<a id="sym-1018017"></a>

## SPathView::GetContentBrowserConfig

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1471 · function

```
FContentBrowserInstanceConfig * SPathView::GetContentBrowserConfig() const
```

Возвращает результат ContentBrowserUtils::GetContentBrowserConfig с аргументами OwningContentBrowserName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1471–1474

```
1473 Возвращает ContentBrowserUtils::GetContentBrowserConfig(OwningContentBrowserName)
```

<a id="sym-1018018"></a>

## SPathView::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1476 · function

```
void SPathView::SetSelectedPaths(const TArray<FName> & Paths)
```

AST · строки 1476–1481

```
1478 Объявляет — TArray<FString> PathStrings;
1479 Вызывает Algo::Transform(Paths, PathStrings, [](const FName& Name) { return Name.ToString(); })
1480 Вызывает SetSelectedPaths(PathStrings)
```

<a id="sym-1018019"></a>

## SPathView::SetSelectedPaths::__anon46e95dbf1402

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1479 · function

```
SPathView::SetSelectedPaths::__anon46e95dbf1402(const FName& Name)
```

Лямбда AST · строки 1479–1479

```
1479 Захват лямбды — []
1479 Возвращает Name.ToString()
```

<a id="sym-1018020"></a>

## SPathView::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1483 · function

```
void SPathView::SetSelectedPaths(const TArray<FString> & Paths)
```

AST · строки 1483–1542

```
1485 Если (!ensure(TreeViewPtr.IsValid()))
1487   Завершает вызов без значения
1491 Объявляет — FScopedPreventTreeItemChangedDelegate DelegatePrevention( SharedThis(this) );
1494 Вызывает PendingInitialPaths.Empty()
1497 Вызывает LastSelectedPaths.Empty()
1498 Вызывает TreeViewPtr->ClearSelection()
1500 Если (ShouldDoJustInTimePopulation())
1502   Объявляет — TArray<const FName> InPathToPopulate;
1503   Перебор — for (const FString& Path : Paths)
1505     Объявляет — FName PathAsName = *Path;
1506     Объявляет — TSharedPtr<FTreeItem> Item = TreeData->FindTreeItem(PathAsName);
1507     Если (!Item)
1509       Вызывает InPathToPopulate.Add(PathAsName)
1513   Если (!InPathToPopulate.IsEmpty())
1515     Вызывает TreeData->ProcessVirtualPaths(InPathToPopulate, [this]() { return CreateCompiledFolderFilter(); })
1520 Перебор — for (const FString& Path : Paths)
1522   Объявляет — TSharedPtr<FTreeItem> BestItem = TreeData->FindBestItemForPath(Path);
1523   Если (BestItem.IsValid())
1525     Если (!BestItem->IsVisible())
1528       Вызывает SearchPtr->ClearSearch()
1531     Цикл — for (TSharedPtr<FTreeItem> Parent = BestItem->GetParent(); Parent.IsValid(); Parent = Parent->GetParent())
1533       Вызывает TreeViewPtr->SetItemExpansion(Parent, true)
1537     Вызывает LastSelectedPaths.Add(BestItem->GetItem().GetInvariantPath())
1538     Вызывает TreeViewPtr->SetItemSelection(BestItem, true)
1539     Вызывает TreeViewPtr->RequestScrollIntoView(BestItem)
```

<a id="sym-1018021"></a>

## SPathView::SetSelectedPaths::__anon46e95dbf1502

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1516 · function

```
SPathView::SetSelectedPaths::__anon46e95dbf1502()
```

Лямбда AST · строки 1516–1516

```
1516 Захват лямбды — [this]
1516 Возвращает CreateCompiledFolderFilter()
```

<a id="sym-1018022"></a>

## SPathView::ClearSelection

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1544 · function

```
void SPathView::ClearSelection()
```

AST · строки 1544–1554

```
1547 Объявляет — FScopedPreventTreeItemChangedDelegate DelegatePrevention( SharedThis(this) );
1550 Вызывает PendingInitialPaths.Empty()
1553 Вызывает TreeViewPtr->ClearSelection()
```

<a id="sym-1018023"></a>

## SPathView::GetSelectedPath

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1556 · function

```
FString SPathView::GetSelectedPath() const
```

AST · строки 1556–1566

```
1559 Объявляет — TArray<TSharedPtr<FTreeItem>> Items = TreeViewPtr->GetSelectedItems();
1560 Если ( Items.Num() > 0 )
1562   Возвращает Items[0]->GetItem().GetVirtualPath().ToString()
1565 Возвращает FString()
```

<a id="sym-1018024"></a>

## SPathView::GetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1568 · function

```
TArray<FString> SPathView::GetSelectedPaths() const
```

AST · строки 1568–1580

```
1570 Объявляет — TArray<FString> RetArray;
1573 Объявляет — TArray<TSharedPtr<FTreeItem>> Items = TreeViewPtr->GetSelectedItems();
1574 Цикл — for ( int32 ItemIdx = 0; ItemIdx < Items.Num(); ++ItemIdx )
1576   Вызывает RetArray.Add(Items[ItemIdx]->GetItem().GetVirtualPath().ToString())
1579 Возвращает RetArray
```

<a id="sym-1018025"></a>

## SPathView::GetSelectedFolderItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1582 · function

```
TArray<FContentBrowserItem> SPathView::GetSelectedFolderItems() const
```

AST · строки 1582–1595

```
1584 Объявляет — TArray<TSharedPtr<FTreeItem>> SelectedViewItems = TreeViewPtr->GetSelectedItems();
1586 Объявляет — TArray<FContentBrowserItem> SelectedFolders;
1587 Перебор — for (const TSharedPtr<FTreeItem>& SelectedViewItem : SelectedViewItems)
1589   Если (!SelectedViewItem->GetItem().IsTemporary())
1591     Вызывает SelectedFolders.Emplace(SelectedViewItem->GetItem())
1594 Возвращает SelectedFolders
```

<a id="sym-1018026"></a>

## SPathView::RenameFolderItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1597 · function

```
void SPathView::RenameFolderItem(const FContentBrowserItem & InItem)
```

AST · строки 1597–1623

```
1599 Если (!ensure(TreeViewPtr.IsValid()))
1602   Завершает вызов без значения
1605 Если (!InItem.IsFolder())
1608   Завершает вызов без значения
1612 Если (TSharedPtr<FTreeItem> ItemToRename = TreeData->FindTreeItem(InItem.GetVirtualPath()))
1614   Если (!ItemToRename->IsVisible())
1616     Вызывает SearchPtr->ClearSearch()
1618   Вызывает ItemToRename->SetNamingFolder(true)
1620   Вызывает TreeViewPtr->SetSelection(ItemToRename)
1621   Вызывает TreeViewPtr->RequestScrollIntoView(ItemToRename)
```

<a id="sym-1018027"></a>

## SPathView::CreateCompiledFolderFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1625 · function

```
FContentBrowserDataCompiledFilter SPathView::CreateCompiledFolderFilter() const
```

AST · строки 1625–1700

```
1627 Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Creating folder filter", *WriteToString<256>(OwningContentBrowserName))
1629 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1630 Объявляет — bool bDisplayPluginFolders = ContentBrowserSettings->GetDisplayPluginFolders();
1632 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
1634   Записывает в bDisplayPluginFolders значение EditorConfig->bShowPluginContent
1637 Объявляет — FContentBrowserDataFilter DataFilter;
1638 Записывает в DataFilter.bRecursivePaths значение true
1639 Записывает в DataFilter.ItemTypeFilter значение EContentBrowserItemTypeFilter::IncludeFolders
1640 Записывает в DataFilter.ItemCategoryFilter значение GetContentBrowserItemCategoryFilter()
1641 Записывает в DataFilter.ItemAttributeFilter значение GetContentBrowserItemAttributeFilter()
1643 Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] bDisplayPluginFolders:%d ItemCategoryFilter:%d ItemAttributeFilter:%d", *WriteToString<256>(OwningContentBrowserName), bDisplayPluginFolders, EnumToUnderlyingType(DataFilter.ItemCategoryFilter), EnumToUnderlyingType(DataFilter.ItemAttributeFilter))
1646 Объявляет — TSharedPtr<FPathPermissionList> CombinedFolderPermissionList = ContentBrowserUtils::GetCombinedFolderPermissionList(FolderPermissionList, bAllowReadOnlyFolders ? nullptr : WritableFolderPermissionList);
1648 Если (CustomFolderPermissionList.IsValid())
1650   Если (!CombinedFolderPermissionList.IsValid())
1652     Записывает в CombinedFolderPermissionList значение MakeShared<FPathPermissionList>()
1654   Вызывает CombinedFolderPermissionList->Append(*CustomFolderPermissionList)
1657 Если (PluginPathFilters.IsValid() && PluginPathFilters->Num() > 0 && bDisplayPluginFolders)
1659   Вызывает UE_SUPPRESS(LogPathView, VeryVerbose, { FString PluginFiltersString; for (int32 i=0; i < PluginPathFilters->Num(); ++i) { if (i != 0) { PluginFiltersString += TEXT(", "); } PluginFiltersString += PluginPathFilters->GetFilterAtIndex(i)->GetName(); } UE_LOGF(LogPathView, VeryVerbose, "[%ls] Active plugin filters: %ls", *WriteToString<256>(OwningContentBrowserName), *PluginFiltersString); })
1672   Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetEnabledPluginsWithContent();
1673   Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1675     Если (!PluginPathFilters->PassesAllFilters(Plugin))
1677       Объявляет — FString MountedAssetPath = Plugin->GetMountedAssetPath();
1678       Вызывает MountedAssetPath.RemoveFromEnd(TEXT("/"), ESearchCase::CaseSensitive)
1680       Если (!CombinedFolderPermissionList.IsValid())
1682         Записывает в CombinedFolderPermissionList значение MakeShared<FPathPermissionList>()
1684       Вызывает CombinedFolderPermissionList->AddDenyListItem("PluginPathFilters", MountedAssetPath)
1689 Вызывает UE_LOGF(LogPathView, VeryVerbose, "Compiled folder permission list: %ls", CombinedFolderPermissionList.IsValid() ? *CombinedFolderPermissionList->ToString() : TEXT("null"))
1691 Вызывает ContentBrowserUtils::AppendAssetFilterToContentBrowserFilter(FARFilter(), nullptr, CombinedFolderPermissionList, DataFilter)
1693 Объявляет — FContentBrowserDataCompiledFilter CompiledDataFilter;
1695 Объявляет — static const FName RootPath = "/";
1696 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1697 Вызывает ContentBrowserData->CompileFilter(RootPath, DataFilter, CompiledDataFilter)
1699 Возвращает CompiledDataFilter
```

<a id="sym-1018028"></a>

## SPathView::GetContentBrowserItemCategoryFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1702 · function

```
EContentBrowserItemCategoryFilter SPathView::GetContentBrowserItemCategoryFilter() const
```

AST · строки 1702–1732

```
1704 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1705 Объявляет — bool bDisplayCppFolders = ContentBrowserSettings->GetDisplayCppFolders();
1707 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
1709   Записывает в bDisplayCppFolders значение EditorConfig->bShowCppFolders
1712 Объявляет — EContentBrowserItemCategoryFilter ItemCategoryFilter = InitialCategoryFilter;
1713 Если (bAllowClassesFolder && bDisplayCppFolders)
1715   Обновляет ItemCategoryFilter операцией |= с EContentBrowserItemCategoryFilter::IncludeClasses
1717 Иначе
1719   Обновляет ItemCategoryFilter операцией &= с ~EContentBrowserItemCategoryFilter::IncludeClasses
1721 Обновляет ItemCategoryFilter операцией &= с ~EContentBrowserItemCategoryFilter::IncludeCollections
1722 Если (bShowRedirectorsAttribute.Get())
1724   Обновляет ItemCategoryFilter операцией |= с EContentBrowserItemCategoryFilter::IncludeRedirectors
1726 Иначе
1728   Обновляет ItemCategoryFilter операцией &= с ~EContentBrowserItemCategoryFilter::IncludeRedirectors
1731 Возвращает ItemCategoryFilter
```

<a id="sym-1018029"></a>

## SPathView::GetContentBrowserItemAttributeFilter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1734 · function

```
EContentBrowserItemAttributeFilter SPathView::GetContentBrowserItemAttributeFilter() const
```

AST · строки 1734–1756

```
1736 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1737 Объявляет — bool bDisplayEngineContent = ContentBrowserSettings->GetDisplayEngineFolder();
1738 Объявляет — bool bDisplayPluginContent = ContentBrowserSettings->GetDisplayPluginFolders();
1739 Объявляет — bool bDisplayDevelopersContent = ContentBrowserSettings->GetDisplayDevelopersFolder();
1740 Объявляет — bool bDisplayL10NContent = ContentBrowserSettings->GetDisplayL10NFolder();
1743 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
1745   Записывает в bDisplayEngineContent значение EditorConfig->bShowEngineContent
1746   Записывает в bDisplayPluginContent значение EditorConfig->bShowPluginContent
1747   Записывает в bDisplayDevelopersContent значение EditorConfig->bShowDeveloperContent
1748   Записывает в bDisplayL10NContent значение EditorConfig->bShowLocalizedContent
1751 Возвращает EContentBrowserItemAttributeFilter::IncludeProject | (bDisplayEngineContent || bForceShowEngineContent ? EContentBrowserItemAttributeFilter::IncludeEngine : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayPluginContent || bForceShowPluginContent ? EContentBrowserItemAttributeFilter::IncludePlugins : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayDevelopersContent && bCanShowDevelopersFolder ? EContentBrowserItemAttributeFilter::IncludeDeveloper : EContentBrowserItemAttributeFilter::IncludeNone) | (bDisplayL10NContent ? EContentBrowserItemAttributeFilter::IncludeLocalized : EContentBrowserItemAttributeFilter::IncludeNone)
```

<a id="sym-1018030"></a>

## SPathView::GetScrollDistance

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1758 · function

```
FVector2D SPathView::GetScrollDistance()
```

AST · строки 1758–1766

```
1760 Если (!TreeViewPtr.IsValid())
1762   Возвращает FVector2D::ZeroVector
1765 Возвращает TreeViewPtr->GetScrollDistance()
```

<a id="sym-1018031"></a>

## SPathView::GetScrollDistanceRemaining

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1768 · function

```
FVector2D SPathView::GetScrollDistanceRemaining()
```

AST · строки 1768–1776

```
1770 Если (!TreeViewPtr.IsValid())
1772   Возвращает FVector2D::ZeroVector
1775 Возвращает TreeViewPtr->GetScrollDistanceRemaining()
```

<a id="sym-1018032"></a>

## SPathView::GetScrollWidget

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1778 · function

```
TSharedRef<SWidget> SPathView::GetScrollWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1781

```
1780 Возвращает SharedThis(this)
```

<a id="sym-1018033"></a>

## SPathView::InternalPathPassesBlockLists

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1783 · function

```
bool SPathView::InternalPathPassesBlockLists(const FStringView InInternalPath,const int32 InAlreadyCheckedDepth) const
```

AST · строки 1783–1829

```
1785 Объявляет — TArray<const FPathPermissionList*, TInlineAllocator<2>> BlockLists;
1786 Если (FolderPermissionList.IsValid() && FolderPermissionList->HasFiltering())
1788   Вызывает BlockLists.Add(FolderPermissionList.Get())
1791 Если (!bAllowReadOnlyFolders && WritableFolderPermissionList.IsValid() && WritableFolderPermissionList->HasFiltering())
1793   Вызывает BlockLists.Add(WritableFolderPermissionList.Get())
1796 Перебор — for (const FPathPermissionList* Filter : BlockLists)
1798   Если (!Filter->PassesStartsWithFilter(InInternalPath, /*bAllowParentPaths*/true))
1800     Возвращает false
1804 Если (InAlreadyCheckedDepth < 1 && PluginPathFilters.IsValid() && PluginPathFilters->Num() > 0)
1806   Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
1807   Объявляет — bool bDisplayPluginFolders = ContentBrowserSettings->GetDisplayPluginFolders();
1810   Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
1812     Записывает в bDisplayPluginFolders значение EditorConfig->bShowPluginContent
1815   Если (bDisplayPluginFolders)
1817     Объявляет — const FStringView FirstFolderName = FPathViews::GetMountPointNameFromPath(InInternalPath);
1818     Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(FirstFolderName))
1820       Если (!PluginPathFilters->PassesAllFilters(Plugin.ToSharedRef()))
1822         Возвращает false
1828 Возвращает true
```

<a id="sym-1018034"></a>

## SPathView::SyncToItems

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1831 · function

```
void SPathView::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync)
```

AST · строки 1831–1925

```
1833 Объявляет — TSet<TSharedRef<FTreeItem>> SyncTreeItems;
1834 Объявляет — TArray<const FName> VirtualPathsNotFound;
1835 Перебор — for (const FContentBrowserItem& ItemToSync : ItemsToSync)
1837   Объявляет — FName VirtualPathToSync;
1838   Если (ItemToSync.IsFile())
1841     Записывает в VirtualPathToSync значение FName(*FPaths::GetPath(ItemToSync.GetVirtualPath().ToString()))
1843   Иначе
1845     Записывает в VirtualPathToSync значение ItemToSync.GetVirtualPath()
1848   Объявляет — bool bShouldDoJustInTimePopulation = ShouldDoJustInTimePopulation();
1850   Объявляет — TSharedPtr<FTreeItem> Item = TreeData->FindTreeItem(VirtualPathToSync);
1851   Если (Item.IsValid())
1853     Вызывает SyncTreeItems.Add(Item.ToSharedRef())
1855   Иначе
1855     Если (bShouldDoJustInTimePopulation)
1857       Вызывает VirtualPathsNotFound.Add(VirtualPathToSync)
1861 Если (!VirtualPathsNotFound.IsEmpty())
1863   Вызывает TreeData->ProcessVirtualPaths(VirtualPathsNotFound, [this]() { return CreateCompiledFolderFilter(); }, SyncTreeItems)
1868 Если (Algo::AnyOf(SyncTreeItems, [](const TSharedRef<FTreeItem>& Item) { return !Item->IsVisible(); }))
1871   Вызывает SearchPtr->ClearSearch()
1874 Если (SyncTreeItems.Num() > 0)
1877   Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this));
1879   Если (bAllowImplicitSync)
1883     Объявляет — TSet<TSharedPtr<FTreeItem>> SelectedTreeItems{ TreeViewPtr->GetSelectedItems() };
1884     Объявляет — TSet<TSharedRef<FTreeItem>> FinalItems;
1885     Перебор — for (const TSharedRef<FTreeItem>& ItemToSelect : SyncTreeItems)
1889       Объявляет — TSharedPtr<FTreeItem> It = ItemToSelect;
1890       Цикл с условием — while (It.IsValid() && !SelectedTreeItems.Contains(It))
1892         Записывает в It значение It->GetParent()
1895       Если (It.IsValid())
1897         Вызывает FinalItems.Add(It.ToSharedRef())
1899       Иначе
1902         Вызывает FinalItems.Add(ItemToSelect)
1905     Записывает в SyncTreeItems значение FinalItems
1909   Вызывает TreeViewPtr->ClearSelection()
1912   Перебор — for (const TSharedRef<FTreeItem>& Item : SyncTreeItems)
1914     Вызывает RecursiveExpandParents(Item)
1915     Вызывает TreeViewPtr->SetItemSelection(Item, true)
1920 Если (SyncTreeItems.Num() > 0)
1923   Вызывает TreeViewPtr->RequestScrollIntoView(*SyncTreeItems.CreateConstIterator())
```

<a id="sym-1018035"></a>

## SPathView::SyncToItems::__anon46e95dbf1602

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1864 · function

```
SPathView::SyncToItems::__anon46e95dbf1602()
```

Лямбда AST · строки 1864–1864

```
1864 Захват лямбды — [this]
1864 Возвращает CreateCompiledFolderFilter()
```

<a id="sym-1018036"></a>

## SPathView::SyncToItems::__anon46e95dbf1702

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1868 · function

```
SPathView::SyncToItems::__anon46e95dbf1702(const TSharedRef<FTreeItem>& Item)
```

Лямбда AST · строки 1868–1868

```
1868 Захват лямбды — []
1868 Возвращает !Item->IsVisible()
```

<a id="sym-1018037"></a>

## SPathView::ApplyHistoryData

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1927 · function

```
void SPathView::ApplyHistoryData(const FHistoryData & History)
```

AST · строки 1927–1939

```
1930 Объявляет — FScopedPreventTreeItemChangedDelegate DelegatePrevention( SharedThis(this) );
1933 Объявляет — TArray<FString> SelectedPaths;
1934 Перебор — for (const FName& HistoryPath : History.ContentSources.GetVirtualPaths())
1936   Вызывает SelectedPaths.Add(HistoryPath.ToString())
1938 Вызывает SetSelectedPaths(SelectedPaths)
```

<a id="sym-1018038"></a>

## SPathView::SaveSettings

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 1941 · function

```
void SPathView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & InstanceName) const
```

AST · строки 1941–1998

```
1943 Объявляет — FString SelectedPathsString;
1945 Объявляет — UContentBrowserDataSubsystem* DataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
1947 Объявляет — TArray< TSharedPtr<FTreeItem> > PathItems = TreeViewPtr->GetSelectedItems();
1949 Перебор — for (const TSharedPtr<FTreeItem>& Item : PathItems)
1951   Если (!SelectedPathsString.IsEmpty())
1953     Обновляет SelectedPathsString операцией += с TEXT(",")
1956   Объявляет — FName InvariantPath;
1957   Вызывает DataSubsystem->TryConvertVirtualPath(Item->GetItem().GetVirtualPath(), InvariantPath)
1958   Вызывает InvariantPath.AppendString(SelectedPathsString)
1962 Если (SelectedPathsString.IsEmpty())
1968   Перебор — for (FName SelectedPath : PendingInitialPaths)
1970     Если (!SelectedPathsString.IsEmpty())
1972       Обновляет SelectedPathsString операцией += с TEXT(",")
1975     Объявляет — FName InvariantPath;
1976     Вызывает DataSubsystem->TryConvertVirtualPath(SelectedPath, InvariantPath)
1977     Вызывает InvariantPath.AppendString(SelectedPathsString)
1981 Вызывает GConfig->SetString(*IniSection, *(InstanceName + TEXT(".SelectedPaths")), *SelectedPathsString, IniFilename)
1983 Объявляет — FString PluginFiltersString;
1984 Если (PluginPathFilters.IsValid())
1986   Перебор — for (const TSharedPtr<IFilter<FPluginFilterType>>& Filter : *PluginPathFilters.Get())
1988     Если (PluginFiltersString.Len() > 0)
1990       Обновляет PluginFiltersString операцией += с TEXT(",")
1993     Объявляет — TSharedPtr<FContentBrowserPluginFilter> PluginFilter = StaticCastSharedPtr<FContentBrowserPluginFilter>(Filter);
1994     Обновляет PluginFiltersString операцией += с PluginFilter->GetName()
1996   Вызывает GConfig->SetString(*IniSection, *(InstanceName + TEXT(".PluginFilters")), *PluginFiltersString, IniFilename)
```

<a id="sym-1018039"></a>

## SPathView::LoadSettings

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2000 · function

```
void SPathView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 2000–2097

```
2003 Объявляет — TArray<FName> NewSelectedPaths;
2005 Объявляет — FString SelectedPathsString;
2006 Если (GConfig->GetString(*IniSection, *(SettingsString + TEXT(".SelectedPaths")), SelectedPathsString, IniFilename))
2008   Объявляет — TArray<FString> ParsedPaths;
2009   Вызывает SelectedPathsString.ParseIntoArray(ParsedPaths, TEXT(","), /*bCullEmpty*/true)
2011   Вызывает Algo::Transform(ParsedPaths, NewSelectedPaths, [](const FString& Str) { return *Str; })
2016 Перебор — for (FName& Path : NewSelectedPaths)
2018   Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(Path, Path)
2021 Вызывает UE_LOGF(LogPathView, Verbose, "[%ls] LoadSettings: SelectedPaths: %ls", *WriteToString<256>(OwningContentBrowserName), *FString::JoinBy(NewSelectedPaths, TEXT(", "), UE_PROJECTION_MEMBER(FName, ToString)))
2026 Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this));
2028 Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2029 Если (ContentBrowserData->IsDiscoveringItems())
2031   Записывает в PendingInitialPaths значение NewSelectedPaths
2035   Если (Algo::AnyOf(NewSelectedPaths, [this](FName VirtualPath) { return TreeData->FindTreeItem(VirtualPath, /* bVisibleOnly */ true).IsValid(); }))
2040     Вызывает LastSelectedPaths.Empty()
2041     Вызывает TreeViewPtr->ClearSelection()
2046   Перебор — for (const FName& Path : NewSelectedPaths)
2048     Вызывает ExplicitlyAddPathToSelection(Path)
2052   Записывает в PendingInitialPaths значение NewSelectedPaths
2054 Иначе
2056   Вызывает PendingInitialPaths.Reset()
2058   Вызывает SetSelectedPaths(NewSelectedPaths)
2063 Если (PluginPathFilters.IsValid())
2065   Объявляет — TArray<FString> NewSelectedFilters;
2066   Если (FPathViewConfig* PathViewConfig = GetPathViewConfig())
2068     Вызывает UE_LOGF(LogPathView, Verbose, "[%ls] LoadSettings: Loading plugin filters from editor config: %ls", *WriteToString<256>(OwningContentBrowserName), *FString::Join(NewSelectedFilters, TEXT(", ")))
2070     Записывает в NewSelectedFilters значение PathViewConfig->PluginFilters
2072   Иначе
2074     Объявляет — FString PluginFiltersString;
2075     Если (GConfig->GetString(*IniSection, *(SettingsString + TEXT(".PluginFilters")), PluginFiltersString, IniFilename))
2077       Вызывает UE_LOGF(LogPathView, Verbose, "[%ls] LoadSettings: Loading plugin filters from ini: %ls", *WriteToString<256>(OwningContentBrowserName), *PluginFiltersString)
2079       Вызывает PluginFiltersString.ParseIntoArray(NewSelectedFilters, TEXT(","), /*bCullEmpty*/ true)
2083   Объявляет — bool bAnyFiltersActive = false;
2084   Перебор — for (const TSharedRef<FContentBrowserPluginFilter>& Filter : AllPluginPathFilters)
2086     Объявляет — bool bFilterActive = NewSelectedFilters.Contains(Filter->GetName());
2087     Вызывает SetPluginPathFilterActive(Filter, bFilterActive)
2089     Обновляет bAnyFiltersActive операцией |= с bFilterActive
2092   Если (bAnyFiltersActive)
2094     Вызывает Populate()
```

<a id="sym-1018040"></a>

## SPathView::LoadSettings::__anon46e95dbf1802

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2011 · function

```
SPathView::LoadSettings::__anon46e95dbf1802(const FString& Str)
```

Лямбда AST · строки 2011–2011

```
2011 Захват лямбды — []
2011 Возвращает *Str
```

<a id="sym-1018041"></a>

## SPathView::LoadSettings::__anon46e95dbf1902

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2035 · function

```
SPathView::LoadSettings::__anon46e95dbf1902(FName VirtualPath)
```

Лямбда AST · строки 2035–2037

```
2035 Захват лямбды — [this]
2036 Возвращает TreeData->FindTreeItem(VirtualPath, /* bVisibleOnly */ true).IsValid()
```

<a id="sym-1018042"></a>

## SPathView::SetFocusPostConstruct

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2099 · function

```
EActiveTimerReturnType SPathView::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 2099–2106

```
2101 Объявляет — FWidgetPath WidgetToFocusPath;
2102 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( SearchPtr->GetWidget(), WidgetToFocusPath )
2103 Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocusPath, EFocusCause::SetDirectly )
2105 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1018043"></a>

## SPathView::MakePathViewContextMenu

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2108 · function

```
TSharedPtr<SWidget> SPathView::MakePathViewContextMenu()
```

AST · строки 2108–2122

```
2110 Если (!bAllowContextMenu || !OnGetItemContextMenu.IsBound())
2112   Возвращает nullptr
2115 Объявляет — const TArray<FContentBrowserItem> CurrentSelectedItems = GetSelectedFolderItems();
2116 Если (CurrentSelectedItems.Num() == 0)
2118   Возвращает nullptr
2121 Возвращает OnGetItemContextMenu.Execute(CurrentSelectedItems)
```

<a id="sym-1018044"></a>

## SPathView::NewFolderItemRequested

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2124 · function

```
void SPathView::NewFolderItemRequested(const FContentBrowserItemTemporaryContext & NewItemContext)
```

AST · строки 2124–2145

```
2126 Объявляет — bool bAddedTemporaryFolder = false;
2127 Объявляет — TSharedPtr<FTreeItem> NewItem;
2129 Перебор — for (const FContentBrowserItemData& NewItemData : NewItemContext.GetItem().GetInternalItems())
2131   Записывает в NewItem значение TreeData->AddFolderItem(CopyTemp(NewItemData))
2134 Если (NewItem.IsValid())
2136   Записывает в PendingNewFolderContext значение NewItemContext
2138   Вызывает PendingInitialPaths.Reset()
2140   Вызывает RecursiveExpandParents(NewItem)
2141   Вызывает TreeViewPtr->SetSelection(NewItem)
2142   Вызывает NewItem->SetNamingFolder(true)
2143   Вызывает TreeViewPtr->RequestScrollIntoView(NewItem)
```

<a id="sym-1018045"></a>

## SPathView::ExplicitlyAddPathToSelection

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2147 · function

```
bool SPathView::ExplicitlyAddPathToSelection(const FName Path)
```

AST · строки 2147–2176

```
2149 Если ( !ensure(TreeViewPtr.IsValid()) )
2151   Возвращает false
2154 Если (TSharedPtr<FTreeItem> FoundItem = TreeData->FindTreeItem(Path))
2156   Если (TreeViewPtr->IsItemSelected(FoundItem))
2158     Возвращает true
2161   Если (!FoundItem->IsVisible())
2163     Вызывает SearchPtr->ClearSearch()
2167   Вызывает RecursiveExpandParents(FoundItem)
2168   Вызывает LastSelectedPaths.Add(FoundItem->GetItem().GetInvariantPath())
2169   Вызывает TreeViewPtr->SetItemSelection(FoundItem, true)
2170   Вызывает TreeViewPtr->RequestScrollIntoView(FoundItem)
2172   Возвращает true
2175 Возвращает false
```

<a id="sym-1018046"></a>

## SPathView::ShouldAllowTreeItemChangedDelegate

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2178 · function

```
bool SPathView::ShouldAllowTreeItemChangedDelegate() const
```

Результат определяет оператор == для левого операнда PreventTreeItemChangedDelegateCount и правого операнда 0.

AST · строки 2178–2181

```
2180 Возвращает PreventTreeItemChangedDelegateCount == 0
```

<a id="sym-1018047"></a>

## SPathView::RecursiveExpandParents

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2183 · function

```
void SPathView::RecursiveExpandParents(const TSharedPtr<FTreeItem> & Item)
```

AST · строки 2183–2190

```
2185 Если (TSharedPtr<FTreeItem> Parent = Item->GetParent())
2187   Вызывает RecursiveExpandParents(Parent)
2188   Вызывает TreeViewPtr->SetItemExpansion(Parent, true)
```

<a id="sym-1018048"></a>

## SPathView::GenerateTreeRow

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2192 · function

```
TSharedRef<ITableRow> SPathView::GenerateTreeRow(TSharedPtr<FTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 2192–2208

```
2194 Вызывает check(TreeItem.IsValid())
2196 Возвращает SNew(STableRow<TSharedPtr<FTreeItem>>, OwnerTable) .OnDragDetected(this, &SPathView::OnFolderDragDetected) [ SNew(SAssetTreeItem) .TreeItem(TreeItem) .OnNameChanged(this, &SPathView::FolderNameChanged) .OnVerifyNameChanged(this, &SPathView::VerifyFolderNameChanged) .IsItemExpanded(this, &SPathView::IsTreeItemExpanded, TreeItem) .HighlightText(this, &SPathView::GetHighlightText) .IsSelected(this, &SPathView::IsTreeItemSelected, TreeItem) ]
```

<a id="sym-1018049"></a>

## SPathView::TreeItemScrolledIntoView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2210 · function

```
void SPathView::TreeItemScrolledIntoView(TSharedPtr<FTreeItem> TreeItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 2210–2216

```
2212 Если ( TreeItem->IsNamingFolder() && Widget.IsValid() && Widget->GetContent().IsValid() )
2214   Вызывает TreeItem->OnRenameRequested().Broadcast()
```

<a id="sym-1018050"></a>

## SPathView::GetChildrenForTree

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2218 · function

```
void SPathView::GetChildrenForTree(TSharedPtr<FTreeItem> TreeItem,TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

Передаёт управление TreeItem->GetSortedVisibleChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 2218–2221

```
2220 Вызывает TreeItem->GetSortedVisibleChildren(OutChildren)
```

<a id="sym-1018051"></a>

## SPathView::SetTreeItemExpansionRecursive

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2223 · function

```
void SPathView::SetTreeItemExpansionRecursive(TSharedPtr<FTreeItem> TreeItem,bool bInExpansionState)
```

AST · строки 2223–2230

```
2225 Вызывает TreeViewPtr->SetItemExpansion(TreeItem, bInExpansionState)
2227 Вызывает TreeItem->ForAllChildrenRecursive([this, bInExpansionState](const TSharedRef<FTreeItem>& Child) { TreeViewPtr->SetItemExpansion(Child, bInExpansionState); })
```

<a id="sym-1018052"></a>

## SPathView::SetTreeItemExpansionRecursive::__anon46e95dbf1a02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2227 · function

```
SPathView::SetTreeItemExpansionRecursive::__anon46e95dbf1a02(const TSharedRef<FTreeItem>& Child)
```

Лямбда AST · строки 2227–2229

```
2227 Захват лямбды — [this, bInExpansionState]
2228 Вызывает TreeViewPtr->SetItemExpansion(Child, bInExpansionState)
```

<a id="sym-1018053"></a>

## SPathView::TreeSelectionChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2232 · function

```
void SPathView::TreeSelectionChanged(TSharedPtr<FTreeItem> TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2232–2276

```
2234 Если (SelectInfo != ESelectInfo::Direct)
2236   Вызывает PendingInitialPaths.Reset()
2239 Если ( ShouldAllowTreeItemChangedDelegate() )
2241   Объявляет — const TArray<TSharedPtr<FTreeItem>> NewSelectedItems = TreeViewPtr->GetSelectedItems();
2243   Вызывает LastSelectedPaths.Empty()
2244   Цикл — for (int32 ItemIdx = 0; ItemIdx < NewSelectedItems.Num(); ++ItemIdx)
2246     Объявляет — const TSharedPtr<FTreeItem> Item = NewSelectedItems[ItemIdx];
2247     Если ( !ensure(Item.IsValid()) )
2250       Переходит к следующей итерации — continue;
2254     Вызывает LastSelectedPaths.Add(Item->GetItem().GetInvariantPath())
2257   Если ( OnItemSelectionChanged.IsBound() )
2259     Если ( TreeItem.IsValid() )
2261       Вызывает OnItemSelectionChanged.Execute(TreeItem->GetItem(), SelectInfo)
2263     Иначе
2265       Вызывает OnItemSelectionChanged.Execute(FContentBrowserItem(), SelectInfo)
2270 Если (TreeItem.IsValid())
2273   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2274   Вызывает ContentBrowserData->PrioritizeSearchPath(TreeItem->GetItem().GetVirtualPath())
```

<a id="sym-1018054"></a>

## SPathView::TreeExpansionChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2278 · function

```
void SPathView::TreeExpansionChanged(TSharedPtr<FTreeItem> TreeItem,bool bIsExpanded)
```

AST · строки 2278–2306

```
2280 Если ( ShouldAllowTreeItemChangedDelegate() )
2282   Вызывает DirtyLastExpandedPaths()
2284   Если (!bIsExpanded)
2286     Объявляет — const TArray<TSharedPtr<FTreeItem>> CurrentSelectedItems = TreeViewPtr->GetSelectedItems();
2287     Объявляет — bool bSelectTreeItem = false;
2291     Перебор — for (const TSharedPtr<FTreeItem>& SelectedItem : CurrentSelectedItems)
2293       Если (SelectedItem->IsChildOf(*TreeItem.Get()))
2295         Записывает в bSelectTreeItem значение true
2296         Выходит из ближайшего цикла или switch — break;
2300     Если (bSelectTreeItem)
2302       Вызывает TreeViewPtr->SetItemSelection(TreeItem, true)
```

<a id="sym-1018055"></a>

## SPathView::FilterUpdated

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2308 · function

```
void SPathView::FilterUpdated()
```

AST · строки 2308–2361

```
2310 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPathView::FilterUpdated)
2314 Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this), false);
2316 Если (TreeData->GetFolderPathTextFilter().GetRawFilterText().IsEmpty())
2318   Вызывает TreeData->ClearItemFilterState()
2319   Вызывает TreeViewPtr->ClearExpandedItems()
2322   Перебор — for (const FName PathToExpand : GetDefaultPathsToExpand())
2324     Если (TSharedPtr<FTreeItem> FoundItem = TreeData->FindTreeItem(PathToExpand))
2326       Вызывает RecursiveExpandParents(FoundItem)
2327       Вызывает TreeViewPtr->SetItemExpansion(FoundItem, true)
2331   Объявляет — TArray<TSharedPtr<FTreeItem>> SelectedItems = TreeViewPtr->GetSelectedItems();
2332   Если (!SelectedItems.IsEmpty())
2334     Перебор — for (const TSharedPtr<FTreeItem>& SelectedItem : SelectedItems)
2336       Цикл — for (TSharedPtr<FTreeItem> Parent = SelectedItem->GetParent(); Parent.IsValid(); Parent = Parent->GetParent())
2339         Вызывает TreeViewPtr->SetItemExpansion(Parent, true)
2343     Вызывает TreeViewPtr->RequestScrollIntoView(SelectedItems[0])
2346 Иначе
2348   Вызывает TreeData->FilterFullFolderTree()
2349   Вызывает TreeViewPtr->ClearExpandedItems()
2350   Перебор — for (const TSharedPtr<FTreeItem>& Root : *TreeData->GetVisibleRootItems())
2352     Вызывает TreeViewPtr->SetItemExpansion(Root, true)
2353     Вызывает Root->ForAllChildrenRecursive([this](const TSharedPtr<FTreeItem> Descendant) { if (Descendant->GetHasVisibleDescendants()) { TreeViewPtr->SetItemExpansion(Descendant, true); } })
```

<a id="sym-1018056"></a>

## SPathView::FilterUpdated::__anon46e95dbf1b02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2353 · function

```
SPathView::FilterUpdated::__anon46e95dbf1b02(const TSharedPtr<FTreeItem> Descendant)
```

Лямбда AST · строки 2353–2358

```
2353 Захват лямбды — [this]
2354 Если (Descendant->GetHasVisibleDescendants())
2356   Вызывает TreeViewPtr->SetItemExpansion(Descendant, true)
```

<a id="sym-1018057"></a>

## SPathView::SetSearchFilterText

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2363 · function

```
void SPathView::SetSearchFilterText(const FText & InSearchText,TArray<FText> & OutErrors)
```

AST · строки 2363–2372

```
2365 Вызывает TreeData->GetFolderPathTextFilter().SetRawFilterText(InSearchText)
2367 Объявляет — const FText ErrorText = TreeData->GetFolderPathTextFilter().GetFilterErrorText();
2368 Если (!ErrorText.IsEmpty())
2370   Вызывает OutErrors.Add(ErrorText)
```

<a id="sym-1018058"></a>

## SPathView::GetHighlightText

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2374 · function

```
FText SPathView::GetHighlightText() const
```

AST · строки 2374–2377

```
2376 Возвращает TreeData->GetFolderPathTextFilter().GetRawFilterText()
```

<a id="sym-1018059"></a>

## SPathView::RequestPopulation

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2379 · function

```
void SPathView::RequestPopulation(FSimpleMulticastDelegate::FDelegate && AfterPopulation)
```

AST · строки 2379–2387

```
2381 Вызывает bPopulationRequestedAttribute.Assign(*this, true)
2383 Если (AfterPopulation.IsBound())
2385   Вызывает OnNextPopulate.Add(MoveTemp(AfterPopulation))
```

<a id="sym-1018060"></a>

## SPathView::Populate

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2390 · function

```
void SPathView::Populate(const bool bIsRefreshingFilter)
```

AST · строки 2390–2425

```
2392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPathView::Populate)
2393 Вызывает UE_LOGF(LogPathView, Verbose, "Repopulating path view")
2395 Объявляет — const bool bFilteringByText = !TreeData->GetFolderPathTextFilter().GetRawFilterText().IsEmpty();
2399 Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this), !bFilteringByText && !bIsRefreshingFilter);
2401 Вызывает TreeData->PopulateFullFolderTree(CreateCompiledFolderFilter())
2402 Вызывает TreeData->FilterFullFolderTree()
2403 Вызывает TreeData->SortRootItems()
2405 Если (bPopulationForSettingChangeRequestedAttribute.Get())
2407   Вызывает PostPopulateHandleSettingChanged(!ScopedSelectionChangedEvent.IsInitialSelectionEmpty())
2410 Если (bInitialPopulationRequestedAttribute.Get())
2412   Вызывает PostInitialPopulation()
2416 Если (Algo::AllOf(PendingInitialPaths, [this](FName VirtualPath) { return ExplicitlyAddPathToSelection(VirtualPath); }))
2420   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Resetting pending initial paths as all are selected", *WriteToString<256>(OwningContentBrowserName))
2421   Вызывает PendingInitialPaths.Reset()
2424 Вызывает SharedPostPopulate()
```

<a id="sym-1018061"></a>

## SPathView::Populate::__anon46e95dbf1c02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2416 · function

```
SPathView::Populate::__anon46e95dbf1c02(FName VirtualPath)
```

Лямбда AST · строки 2416–2418

```
2416 Захват лямбды — [this]
2417 Возвращает ExplicitlyAddPathToSelection(VirtualPath)
```

<a id="sym-1018062"></a>

## SPathView::SharedPostPopulate

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2427 · function

```
void SPathView::SharedPostPopulate()
```

AST · строки 2427–2435

```
2429 Вызывает OnNextPopulate.Broadcast()
2430 Вызывает OnNextPopulate.Clear()
2432 Вызывает bPopulationRequestedAttribute.Assign(*this, false)
2433 Вызывает bInitialPopulationRequestedAttribute.Assign(*this, false)
2434 Вызывает bPopulationForSettingChangeRequestedAttribute.Assign(*this, false)
```

<a id="sym-1018063"></a>

## SPathView::OnFolderDragDetected

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2438 · function

```
FReply SPathView::OnFolderDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 2438–2449

```
2440 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
2442   Если (TSharedPtr<FDragDropOperation> DragDropOp = DragDropHandler::CreateDragOperation(GetSelectedFolderItems()))
2444     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
2448 Возвращает FReply::Unhandled()
```

<a id="sym-1018064"></a>

## SPathView::VerifyFolderNameChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2451 · function

```
bool SPathView::VerifyFolderNameChanged(const TSharedPtr<FTreeItem> & TreeItem,const FString & ProposedName,FText & OutErrorMessage) const
```

AST · строки 2451–2467

```
2453 Если (PendingNewFolderContext.IsValid())
2455   Вызывает checkf(FContentBrowserItemKey(TreeItem->GetItem()) == FContentBrowserItemKey(PendingNewFolderContext.GetItem()), TEXT("PendingNewFolderContext was still set when attempting to rename a different item!"))
2457   Возвращает PendingNewFolderContext.ValidateItem(ProposedName, &OutErrorMessage)
2459 Иначе
2459   Если (!TreeItem->GetItem().GetItemName().ToString().Equals(ProposedName))
2461     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2463     Возвращает TreeItem->GetItem().CanRename(&ProposedName, ContentBrowserData->CreateHideFolderIfEmptyFilter().Get(), &OutErrorMessage)
2466 Возвращает true
```

<a id="sym-1018065"></a>

## SPathView::FolderNameChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2469 · function

```
void SPathView::FolderNameChanged(const TSharedPtr<FTreeItem> & TreeItem,const FString & ProposedName,const UE::Slate::FDeprecateVector2DParameter & MessageLocation,const ETextCommit::Type CommitType)
```

AST · строки 2469–2557

```
2474 Если (!TreeItem.IsValid())
2476   Завершает вызов без значения
2479 Объявляет — bool bSuccess = false;
2480 Объявляет — FText ErrorMessage;
2483 Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this));
2484 Объявляет — FContentBrowserItem NewItem;
2485 Если (PendingNewFolderContext.IsValid())
2487   Вызывает checkf(FContentBrowserItemKey(TreeItem->GetItem()) == FContentBrowserItemKey(PendingNewFolderContext.GetItem()), TEXT("PendingNewFolderContext was still set when attempting to rename a different item!"))
2490   Вызывает TreeData->RemoveFolderItem(TreeItem.ToSharedRef())
2491   Вызывает TreeViewPtr->SetItemSelection(TreeItem.ToSharedRef(), false)
2494   Если (CommitType == ETextCommit::OnCleared)
2497     Если (TSharedPtr<FTreeItem> ParentTreeItem = TreeItem->GetParent())
2499       Вызывает TreeViewPtr->SetItemSelection(ParentTreeItem, true)
2501     Иначе
2503       Вызывает TreeViewPtr->ClearSelection()
2506   Иначе
2508     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2509     Объявляет — FScopedSuppressContentBrowserDataTick TickSuppression(ContentBrowserData);
2511     Если (PendingNewFolderContext.ValidateItem(ProposedName, &ErrorMessage))
2513       Записывает в NewItem значение PendingNewFolderContext.FinalizeItem(ProposedName, &ErrorMessage)
2514       Если (NewItem.IsValid())
2516         Записывает в bSuccess значение true
2521   Записывает в PendingNewFolderContext значение FContentBrowserItemTemporaryContext()
2523 Иначе
2523   Если (CommitType != ETextCommit::OnCleared && !TreeItem->GetItem().GetItemName().ToString().Equals(ProposedName))
2525     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2526     Объявляет — FScopedSuppressContentBrowserDataTick TickSuppression(ContentBrowserData);
2528     Если (TreeItem->GetItem().CanRename(&ProposedName, ContentBrowserData->CreateHideFolderIfEmptyFilter().Get(), &ErrorMessage) && TreeItem->GetItem().Rename(ProposedName, &NewItem))
2530       Записывает в bSuccess значение true
2534 Если (bSuccess && NewItem.IsValid())
2537   Объявляет — TSharedPtr<FTreeItem> NewTreeItem;
2538   Перебор — for (const FContentBrowserItemData& NewItemData : NewItem.GetInternalItems())
2540     Записывает в NewTreeItem значение TreeData->AddFolderItem(CopyTemp(NewItemData))
2544   Если (NewTreeItem)
2546     Вызывает TreeViewPtr->SetItemSelection(NewTreeItem, true)
2547     Вызывает TreeViewPtr->RequestScrollIntoView(NewTreeItem)
2551 Если (!bSuccess && !ErrorMessage.IsEmpty())
2554   Объявляет — FSlateRect MessageAnchor(MessageLocation.X, MessageLocation.Y, MessageLocation.X, MessageLocation.Y);
2555   Вызывает ContentBrowserUtils::DisplayMessage(ErrorMessage, MessageAnchor, SharedThis(this), ContentBrowserUtils::EDisplayMessageType::Error)
```

<a id="sym-1018066"></a>

## SPathView::IsTreeItemExpanded

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2559 · function

```
bool SPathView::IsTreeItemExpanded(TSharedPtr<FTreeItem> TreeItem) const
```

Возвращает результат TreeViewPtr->IsItemExpanded с аргументами TreeItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2559–2562

```
2561 Возвращает TreeViewPtr->IsItemExpanded(TreeItem)
```

<a id="sym-1018067"></a>

## SPathView::IsTreeItemSelected

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2564 · function

```
bool SPathView::IsTreeItemSelected(TSharedPtr<FTreeItem> TreeItem) const
```

Возвращает результат TreeViewPtr->IsItemSelected с аргументами TreeItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2564–2567

```
2566 Возвращает TreeViewPtr->IsItemSelected(TreeItem)
```

<a id="sym-1018068"></a>

## SPathView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2569 · function

```
void SPathView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

AST · строки 2569–2616

```
2571 Если (IsPopulationRequested())
2577   Завершает вызов без значения
2580 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPathView::HandleItemDataUpdated)
2582 Если (InUpdatedItems.Num() == 0)
2584   Завершает вызов без значения
2588 Если (!Algo::AnyOf(InUpdatedItems, [](const FContentBrowserItemDataUpdate& Update) { return Update.GetItemData().IsFolder(); }))
2591   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Skipping item data update because there were no folders present", *WriteToString<256>(OwningContentBrowserName))
2592   Завершает вызов без значения
2595 Объявляет — const bool bFilteringByText = !TreeData->GetFolderPathTextFilter().GetRawFilterText().IsEmpty();
2599 Объявляет — FScopedSelectionChangedEvent ScopedSelectionChangedEvent(SharedThis(this), !bFilteringByText);
2601 Объявляет — const double HandleItemDataUpdatedStartTime = FPlatformTime::Seconds();
2602 Вызывает TreeData->ProcessDataUpdates(InUpdatedItems, CreateCompiledFolderFilter())
2603 Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] PathView - HandleItemDataUpdated completed in %0.4f seconds for %d items", *WriteToString<256>(OwningContentBrowserName), FPlatformTime::Seconds() - HandleItemDataUpdatedStartTime, InUpdatedItems.Num())
2609 Если (Algo::AllOf(PendingInitialPaths, [this](FName VirtualPath) { return ExplicitlyAddPathToSelection(VirtualPath); }))
2613   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Resetting pending initial paths as all are selected", *WriteToString<256>(OwningContentBrowserName))
2614   Вызывает PendingInitialPaths.Reset()
```

<a id="sym-1018069"></a>

## SPathView::HandleItemDataUpdated::__anon46e95dbf1d02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2589 · function

```
SPathView::HandleItemDataUpdated::__anon46e95dbf1d02(const FContentBrowserItemDataUpdate& Update)
```

Лямбда AST · строки 2589–2589

```
2589 Захват лямбды — []
2589 Возвращает Update.GetItemData().IsFolder()
```

<a id="sym-1018070"></a>

## SPathView::HandleItemDataUpdated::__anon46e95dbf1e02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2609 · function

```
SPathView::HandleItemDataUpdated::__anon46e95dbf1e02(FName VirtualPath)
```

Лямбда AST · строки 2609–2611

```
2609 Захват лямбды — [this]
2610 Возвращает ExplicitlyAddPathToSelection(VirtualPath)
```

<a id="sym-1018071"></a>

## SPathView::HandleItemDataRefreshed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2618 · function

```
void SPathView::HandleItemDataRefreshed()
```

Передаёт управление bPopulationRequestedAttribute.Assign с аргументами *this, true. Сам вызов записан как отдельная инструкция.

AST · строки 2618–2621

```
2620 Вызывает bPopulationRequestedAttribute.Assign(*this, true)
```

<a id="sym-1018072"></a>

## SPathView::HandleSettingChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2623 · function

```
void SPathView::HandleSettingChanged(FName PropertyName)
```

AST · строки 2623–2645

```
2625 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, DisplayEmptyFolders)) || (PropertyName == "ShowRedirectors") || (PropertyName == "DisplayDevelopersFolder") || (PropertyName == "DisplayEngineFolder") || (PropertyName == "DisplayPluginFolders") || (PropertyName == "DisplayL10NFolder") || (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, bDisplayContentFolderSuffix)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UContentBrowserSettings, bDisplayFriendlyNameForPluginFolders)) || (PropertyName == NAME_None))
2635   Вызывает UE_LOGF(LogPathView, Log, "[%ls][PathView] HandleSettingChanged %ls", *WriteToString<256>(OwningContentBrowserName), *WriteToString<256>(PropertyName))
2640   Объявляет — const bool bHadSelectedPath = TreeViewPtr->GetNumItemsSelected() > 0;
2643   Вызывает bPopulationForSettingChangeRequestedAttribute.Assign(*this, true)
```

<a id="sym-1018073"></a>

## SPathView::PostPopulateHandleSettingChanged

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2647 · function

```
void SPathView::PostPopulateHandleSettingChanged(bool bHadSelectedPath)
```

AST · строки 2647–2695

```
2650 Если (TreeViewPtr->GetNumItemsSelected() == 0 && bHadSelectedPath)
2652   Перебор — for (const FName VirtualPath : GetDefaultPathsToSelect())
2654     Если (TSharedPtr<FTreeItem> TreeItemToSelect = TreeData->FindTreeItem(VirtualPath))
2656       Вызывает TreeViewPtr->SetSelection(TreeItemToSelect)
2657       Выходит из ближайшего цикла или switch — break;
2663 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
2664 Объявляет — bool bDisplayDev = ContentBrowserSettings->GetDisplayDevelopersFolder();
2665 Объявляет — bool bDisplayEngine = ContentBrowserSettings->GetDisplayEngineFolder();
2666 Объявляет — bool bDisplayPlugins = ContentBrowserSettings->GetDisplayPluginFolders();
2667 Объявляет — bool bDisplayL10N = ContentBrowserSettings->GetDisplayL10NFolder();
2669 Если (FContentBrowserInstanceConfig* EditorConfig = GetContentBrowserConfig())
2671   Записывает в bDisplayDev значение EditorConfig->bShowDeveloperContent
2672   Записывает в bDisplayEngine значение EditorConfig->bShowEngineContent
2673   Записывает в bDisplayPlugins значение EditorConfig->bShowPluginContent
2674   Записывает в bDisplayL10N значение EditorConfig->bShowLocalizedContent
2677 Если (bDisplayDev || bDisplayEngine || bDisplayPlugins || bDisplayL10N)
2679   Объявляет — const TArray<FContentBrowserItem> NewSelectedItems = GetSelectedFolderItems();
2680   Если (NewSelectedItems.Num() > 0)
2682     Объявляет — const FContentBrowserItem& NewSelectedItem = NewSelectedItems[0];
2684     Если ((bDisplayDev && ContentBrowserUtils::IsItemDeveloperContent(NewSelectedItem)) || (bDisplayEngine && ContentBrowserUtils::IsItemEngineContent(NewSelectedItem)) || (bDisplayPlugins && ContentBrowserUtils::IsItemPluginContent(NewSelectedItem)) || (bDisplayL10N && ContentBrowserUtils::IsItemLocalizedContent(NewSelectedItem)) )
2691       Вызывает OnItemSelectionChanged.ExecuteIfBound(NewSelectedItem, ESelectInfo::Direct)
```

<a id="sym-1018074"></a>

## SPathView::PostInitialPopulation

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2697 · function

```
void SPathView::PostInitialPopulation()
```

AST · строки 2697–2733

```
2699 Перебор — for (const FName PathToExpand : GetDefaultPathsToExpand())
2701   Если (TSharedPtr<FTreeItem> FoundItem = TreeData->FindTreeItem(PathToExpand))
2703     Вызывает RecursiveExpandParents(FoundItem)
2704     Вызывает TreeViewPtr->SetItemExpansion(FoundItem, true)
2708 Если (!DefaultPath.IsEmpty() && InternalPathPassesBlockLists(DefaultPath))
2710   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
2711   Объявляет — const FName VirtualPath = ContentBrowserData->ConvertInternalPathToVirtual(*DefaultPath);
2712   Объявляет — FName InternalPath;
2713   Если (ContentBrowserData->TryConvertVirtualPath(VirtualPath, InternalPath) != EContentBrowserPathType::Internal)
2715     Записывает в InternalPath значение FName()
2717   Если (bCreateDefaultPath && !TreeData->FindTreeItem(VirtualPath))
2719     Объявляет — const FString DefaultPathLeafName = FPaths::GetPathLeaf(VirtualPath.ToString());
2720     Вызывает TreeData->AddFolderItem(FContentBrowserItemData(nullptr, EContentBrowserItemFlags::Type_Folder, VirtualPath, *DefaultPathLeafName, FText(), nullptr, InternalPath))
2729   Вызывает SetSelectedPaths({ VirtualPath.ToString() })
2732 Вызывает DefaultPath.Empty()
```

<a id="sym-1018075"></a>

## SPathView::IsPopulationRequested

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2735 · function

```
bool SPathView::IsPopulationRequested() const
```

AST · строки 2735–2738

```
2737 Возвращает bPopulationRequestedAttribute.Get() || bPopulationForSettingChangeRequestedAttribute.Get() || bInitialPopulationRequestedAttribute.Get()
```

<a id="sym-1018076"></a>

## SPathView::GetDefaultPathsToSelect

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2740 · function

```
TArray<FName> SPathView::GetDefaultPathsToSelect() const
```

AST · строки 2740–2750

```
2742 Объявляет — TArray<FName> VirtualPaths;
2743 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2744 Если (!ContentBrowserModule.GetDefaultSelectedPathsDelegate().ExecuteIfBound(VirtualPaths))
2746   Вызывает VirtualPaths.Add(IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(TEXT("/Game")))
2749 Возвращает VirtualPaths
```

<a id="sym-1018077"></a>

## SPathView::GetRootPathItemNames

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2752 · function

```
TArray<FName> SPathView::GetRootPathItemNames() const
```

AST · строки 2752–2765

```
2754 Объявляет — TArray<FName> RootPathItemNames;
2755 Вызывает RootPathItemNames.Reserve(TreeData->GetVisibleRootItems()->Num())
2756 Перебор — for (const TSharedPtr<FTreeItem>& RootItem : *TreeData->GetVisibleRootItems())
2758   Если (RootItem.IsValid())
2760     Вызывает RootPathItemNames.Add(RootItem->GetItem().GetItemName())
2764 Возвращает RootPathItemNames
```

<a id="sym-1018078"></a>

## SPathView::GetDefaultPathsToExpand

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2767 · function

```
TArray<FName> SPathView::GetDefaultPathsToExpand() const
```

AST · строки 2767–2777

```
2769 Объявляет — TArray<FName> VirtualPaths;
2770 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
2771 Если (!ContentBrowserModule.GetDefaultPathsToExpandDelegate().ExecuteIfBound(VirtualPaths))
2773   Вызывает VirtualPaths.Add(IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(TEXT("/Game")))
2776 Возвращает VirtualPaths
```

<a id="sym-1018079"></a>

## SPathView::DirtyLastExpandedPaths

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2779 · function

```
void SPathView::DirtyLastExpandedPaths()
```

AST · строки 2779–2783

```
2781 Записывает в bLastExpandedPathsDirty значение true
2782 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1018080"></a>

## SPathView::UpdateLastExpandedPathsIfDirty

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2785 · function

```
void SPathView::UpdateLastExpandedPathsIfDirty()
```

AST · строки 2785–2807

```
2787 Если (bLastExpandedPathsDirty)
2789   Объявляет — TSet<TSharedPtr<FTreeItem>> ExpandedItemSet;
2790   Вызывает TreeViewPtr->GetExpandedItems(ExpandedItemSet)
2792   Вызывает LastExpandedPaths.Empty(ExpandedItemSet.Num())
2793   Перебор — for (const TSharedPtr<FTreeItem>& Item : ExpandedItemSet)
2795     Если (!ensure(Item.IsValid()))
2798       Переходит к следующей итерации — continue;
2802     Вызывает LastExpandedPaths.Add(Item->GetItem().GetInvariantPath())
2805   Записывает в bLastExpandedPathsDirty значение false
```

<a id="sym-1018081"></a>

## SPathView::CreateFavoritesView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2809 · function

```
TSharedRef<SWidget> SPathView::CreateFavoritesView()
```

AST · строки 2809–2840

```
2811 Возвращает SAssignNew(FavoritesArea, SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 4.0f)) .Padding(0.f) .AllowAnimatedTransition(false) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Favorites", "Favorites")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] .BodyContent() [ SNew(SFavoritePathView) .OnItemSelectionChanged(OnItemSelectionChanged) .OnGetItemContextMenu(OnGetItemContextMenu) .FocusSearchBoxWhenOpened(false) .ShowTreeTitle(false) .ShowSeparator(false) .AllowClassesFolder(bAllowClassesFolder) .CanShowDevelopersFolder(bCanShowDevelopersFolder) .AllowReadOnlyFolders(bAllowReadOnlyFolders) .AllowContextMenu(bAllowContextMenu) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ContentBrowserFavorites"))) .ExternalSearch(SearchPtr) ]
```

<a id="sym-1018082"></a>

## SPathView::RegisterGetViewButtonMenu

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2842 · function

```
void SPathView::RegisterGetViewButtonMenu()
```

AST · строки 2842–2874

```
2844 Если (!UToolMenus::Get()->IsMenuRegistered("ContentBrowser.PathViewOptions"))
2846   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("ContentBrowser.PathViewOptions");
2847   Записывает в Menu->bCloseSelfOnly значение true
2848   Вызывает Menu->AddDynamicSection("DynamicContent", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FName ContextOwningContentBrowserName = NAME_None; FFiltersAdditionalParams Params; if (UContentBrowserPathViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserPathViewContextMenuContext>()) { if (Context->PathView.IsValid()) { TSharedPtr<SPathView> PathView = Context->PathView.Pin(); PathView->PopulateFilterAdditionalParams(Params); if (!PathView->OwningContentBrowserName.IsNone()) { ContextOwningContentBrowserName = PathView->OwningContentBrowserName; } } if (ContextOwningContentBrowserName.IsNone() && !Context->OwningContentBrowserName.IsNone()) { ContextOwningContentBrowserName = Context->OwningContentBrowserName; } ContentBrowserMenuUtils::AddFiltersToMenu(InMenu, ContextOwningContentBrowserName, Params); } }))
```

<a id="sym-1018083"></a>

## SPathView::RegisterGetViewButtonMenu::__anon46e95dbf1f02

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2849 · function

```
SPathView::RegisterGetViewButtonMenu::__anon46e95dbf1f02(UToolMenu* InMenu)
```

Лямбда AST · строки 2849–2872

```
2848 Захват лямбды — []
2850 Объявляет — FName ContextOwningContentBrowserName = NAME_None;
2851 Объявляет — FFiltersAdditionalParams Params;
2852 Если (UContentBrowserPathViewContextMenuContext* Context = InMenu->FindContext<UContentBrowserPathViewContextMenuContext>())
2854   Если (Context->PathView.IsValid())
2856     Объявляет — TSharedPtr<SPathView> PathView = Context->PathView.Pin();
2857     Вызывает PathView->PopulateFilterAdditionalParams(Params)
2859     Если (!PathView->OwningContentBrowserName.IsNone())
2861       Записывает в ContextOwningContentBrowserName значение PathView->OwningContentBrowserName
2865   Если (ContextOwningContentBrowserName.IsNone() && !Context->OwningContentBrowserName.IsNone())
2867     Записывает в ContextOwningContentBrowserName значение Context->OwningContentBrowserName
2870   Вызывает ContentBrowserMenuUtils::AddFiltersToMenu(InMenu, ContextOwningContentBrowserName, Params)
```

<a id="sym-1018084"></a>

## SPathView::PopulateFilterAdditionalParams

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2876 · function

```
void SPathView::PopulateFilterAdditionalParams(FFiltersAdditionalParams & OutParams)
```

AST · строки 2876–2883

```
2878 Записывает в OutParams.CanShowCPPClasses значение FCanExecuteAction::CreateSP(this, &SPathView::IsToggleShowCppContentAllowed)
2879 Записывает в OutParams.CanShowDevelopersContent значение FCanExecuteAction::CreateSP(this, &SPathView::IsToggleShowDevelopersContentAllowed)
2880 Записывает в OutParams.CanShowEngineFolder значение FCanExecuteAction::CreateSP(this, &SPathView::IsToggleShowEngineContentAllowed)
2881 Записывает в OutParams.CanShowPluginFolder значение FCanExecuteAction::CreateSP(this, &SPathView::IsToggleShowPluginContentAllowed)
2882 Записывает в OutParams.CanShowLocalizedContent значение FCanExecuteAction::CreateSP(this, &SPathView::IsToggleShowLocalizedContentAllowed)
```

<a id="sym-1018085"></a>

## SPathView::IsToggleShowCppContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2885 · function

```
bool SPathView::IsToggleShowCppContentAllowed() const
```

AST · строки 2885–2888

```
2887 Возвращает bAllowClassesFolder
```

<a id="sym-1018086"></a>

## SPathView::IsToggleShowDevelopersContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2890 · function

```
bool SPathView::IsToggleShowDevelopersContentAllowed() const
```

AST · строки 2890–2893

```
2892 Возвращает bCanShowDevelopersFolder
```

<a id="sym-1018087"></a>

## SPathView::IsToggleShowEngineContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2895 · function

```
bool SPathView::IsToggleShowEngineContentAllowed() const
```

Возвращает результат применения оператора ! к bForceShowEngineContent.

AST · строки 2895–2898

```
2897 Возвращает !bForceShowEngineContent
```

<a id="sym-1018088"></a>

## SPathView::IsToggleShowPluginContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2900 · function

```
bool SPathView::IsToggleShowPluginContentAllowed() const
```

Возвращает результат применения оператора ! к bForceShowPluginContent.

AST · строки 2900–2903

```
2902 Возвращает !bForceShowPluginContent
```

<a id="sym-1018089"></a>

## SPathView::IsToggleShowLocalizedContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2905 · function

```
bool SPathView::IsToggleShowLocalizedContentAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2905–2908

```
2907 Возвращает true
```

<a id="sym-1018090"></a>

## SPathView::GetViewButtonContent

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2910 · function

```
TSharedRef<SWidget> SPathView::GetViewButtonContent()
```

AST · строки 2910–2921

```
2912 Вызывает SPathView::RegisterGetViewButtonMenu()
2914 Объявляет — UContentBrowserPathViewContextMenuContext* Context = NewObject<UContentBrowserPathViewContextMenuContext>();
2915 Записывает в Context->PathView значение SharedThis(this)
2916 Записывает в Context->OwningContentBrowserName значение OwningContentBrowserName
2918 Объявляет — const FToolMenuContext MenuContext(Context);
2920 Возвращает UToolMenus::Get()->GenerateWidget("ContentBrowser.PathViewOptions", MenuContext)
```

<a id="sym-1018091"></a>

## SPathView::CopySelectedFolder

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2923 · function

```
void SPathView::CopySelectedFolder() const
```

AST · строки 2923–2926

```
2925 Вызывает ContentBrowserUtils::CopyFolderReferencesToClipboard(GetSelectedFolderItems())
```

<a id="sym-1018092"></a>

## SPathView::BindCommands

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2928 · function

```
void SPathView::BindCommands()
```

AST · строки 2928–2935

```
2930 Записывает в Commands значение TSharedPtr<FUICommandList>(new FUICommandList)
2932 Вызывает Commands->MapAction(FGenericCommands::Get().Copy, FUIAction( FExecuteAction::CreateSP(this, &SPathView::CopySelectedFolder) ))
```

<a id="sym-1018093"></a>

## SFavoritePathView::Construct

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2937 · function

```
void SFavoritePathView::Construct(const FArguments & InArgs)
```

AST · строки 2937–2946

```
2940 Вызывает AssetViewUtils::OnFolderPathChanged().AddSP(this, &SFavoritePathView::FixupFavoritesFromExternalChange)
2942 Записывает в OnFavoritesChangedHandle значение FContentBrowserSingleton::Get().RegisterOnFavoritesChangedHandler( FOnFavoritesChanged::FDelegate::CreateSP(this, &SFavoritePathView::OnFavoriteAdded))
2945 Вызывает SPathView::Construct(InArgs)
```

<a id="sym-1018094"></a>

## SFavoritePathView::ConfigureTreeView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2948 · function

```
void SFavoritePathView::ConfigureTreeView(STreeView<TSharedPtr<FTreeItem>>::FArguments & InArgs)
```

AST · строки 2948–2951

```
2949 Пустое тело функции.
```

<a id="sym-1018095"></a>

## SFavoriteAssetTreeItem::Construct

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2953 · function

```
void SFavoriteAssetTreeItem::Construct(const FArguments & InArgs)
```

AST · строки 2953–2963

```
2955 Вызывает SAssetTreeItem::Construct(InArgs._Parent)
2957 Вызывает UpdateItem(InArgs._Parent._TreeItem->GetItem().GetItemPath())
2960 Вызывает FContentBrowserSingleton::Get().RegisterOnFavoritesChangedHandler( FOnFavoritesChanged::FDelegate::CreateSP(this, &SFavoriteAssetTreeItem::OnFavoriteUpdated) )
```

<a id="sym-1018096"></a>

## SFavoriteAssetTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2965 · function

```
FText SFavoriteAssetTreeItem::GetNameText() const
```

AST · строки 2965–2973

```
2967 Если (!Alias.IsEmpty())
2969   Возвращает FText::Format(LOCTEXT("FavoriteAlias", "@{0}"), Alias)
2972 Возвращает SAssetTreeItem::GetNameText()
```

<a id="sym-1018097"></a>

## SFavoriteAssetTreeItem::GetToolTipText

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2975 · function

```
FText SFavoriteAssetTreeItem::GetToolTipText() const
```

AST · строки 2975–2985

```
2977 Объявляет — FText BaseTooltip = SAssetTreeItem::GetToolTipText();
2979 Если (!Shortcut.IsEmpty())
2981   Возвращает FText::Format(LOCTEXT("FavoriteTooltip", "{0}\nShortcut : {1}"), BaseTooltip, Shortcut)
2984 Возвращает BaseTooltip
```

<a id="sym-1018098"></a>

## SFavoriteAssetTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2987 · function

```
void SFavoriteAssetTreeItem::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 2987–2997

```
2989 Если (const TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = GetFavoriteMoveOperation(InDragDropEvent))
2991   Вызывает DragDropOp->SetToolTip(LOCTEXT("AddOrReorderFavoriteFolder", "Add or Reorder favorite folder"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
2993 Иначе
2995   Вызывает SAssetTreeItem::OnDragEnter(InGeometry, InDragDropEvent)
```

<a id="sym-1018099"></a>

## SFavoriteAssetTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 2999 · function

```
void SFavoriteAssetTreeItem::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 2999–3010

```
3001 Если (const TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = GetFavoriteMoveOperation(InDragDropEvent))
3003   Вызывает DragDropOp->SetToolTip(FText::GetEmpty(), nullptr)
3004   Записывает в bDraggedOver значение false
3006 Иначе
3008   Вызывает SAssetTreeItem::OnDragLeave(InDragDropEvent)
```

<a id="sym-1018100"></a>

## SFavoriteAssetTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3012 · function

```
FReply SFavoriteAssetTreeItem::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 3012–3021

```
3014 Если (!GetFavoriteMoveOperation(InDragDropEvent))
3016   Возвращает SAssetTreeItem::OnDragOver(InGeometry, InDragDropEvent)
3020 Возвращает FReply::Unhandled()
```

<a id="sym-1018101"></a>

## SFavoriteAssetTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3023 · function

```
FReply SFavoriteAssetTreeItem::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 3023–3032

```
3025 Если (!GetFavoriteMoveOperation(InDragDropEvent))
3027   Возвращает SAssetTreeItem::OnDrop(InGeometry, InDragDropEvent)
3031 Возвращает FReply::Unhandled()
```

<a id="sym-1018102"></a>

## SFavoriteAssetTreeItem::OnFavoriteUpdated

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3034 · function

```
void SFavoriteAssetTreeItem::OnFavoriteUpdated(const FContentBrowserItemPath & InItemPath,bool bInAdded)
```

AST · строки 3034–3043

```
3036 Если (const TSharedPtr<FTreeItem> Item = TreeItem.Pin())
3038   Если (Item->GetItem().GetItemPath().GetVirtualPathName() == InItemPath.GetVirtualPathName())
3040     Вызывает UpdateItem(InItemPath)
```

<a id="sym-1018103"></a>

## SFavoriteAssetTreeItem::UpdateItem

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3045 · function

```
void SFavoriteAssetTreeItem::UpdateItem(const FContentBrowserItemPath & InPath)
```

AST · строки 3045–3066

```
3047 Если (const FContentBrowserFavoriteItem* FavoriteItem = ContentBrowserUtils::FindFavoriteFolder(InPath))
3049   Записывает в Alias значение FText::FromString(FavoriteItem->Alias)
3051   Объявляет — FContentBrowserCommands& ContentBrowserCommands = FContentBrowserCommands::Get();
3052   Объявляет — const TSharedPtr<FUICommandInfo>* FavoriteShortcut = ContentBrowserCommands.FavoriteShortcuts.FindByPredicate([CommandName = FavoriteItem->ShortcutCommandName](const TSharedPtr<FUICommandInfo>& InCommand) { return CommandName == InCommand->GetCommandName(); });
3057   Если (FavoriteShortcut && FavoriteShortcut->IsValid())
3059     Записывает в Shortcut значение (*FavoriteShortcut)->GetInputText()
3061   Иначе
3063     Записывает в Shortcut значение FText::GetEmpty()
```

<a id="sym-1018104"></a>

## SFavoriteAssetTreeItem::UpdateItem::__anon46e95dbf2002

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3053 · function

```
SFavoriteAssetTreeItem::UpdateItem::__anon46e95dbf2002(const TSharedPtr<FUICommandInfo>& InCommand)
```

Лямбда AST · строки 3053–3055

```
3052 Захват лямбды — [CommandName = FavoriteItem->ShortcutCommandName]
3054 Возвращает CommandName == InCommand->GetCommandName()
```

<a id="sym-1018105"></a>

## SFavoriteAssetTreeItem::GetFavoriteMoveOperation

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3068 · function

```
TSharedPtr<FContentBrowserDataDragDropOp> SFavoriteAssetTreeItem::GetFavoriteMoveOperation(const FDragDropEvent & InDragDropEvent)
```

AST · строки 3068–3083

```
3070 Если (const TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
3073   Если (!FSlateApplication::Get().GetModifierKeys().IsControlDown() && !DragDropOp->GetDraggedFolders().IsEmpty() && DragDropOp->GetDraggedFiles().IsEmpty())
3077     Возвращает DragDropOp
3082 Возвращает nullptr
```

<a id="sym-1018106"></a>

## SFavoritePathView::SFavoritePathView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3085 · function

```
SFavoritePathView::SFavoritePathView()
```

Выполняет присваивание bFlat из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3085–3088

```
3087 Записывает в bFlat значение true
```

<a id="sym-1018107"></a>

## SFavoritePathView::~SFavoritePathView

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3090 · function

```
SFavoritePathView::~SFavoritePathView()
```

AST · строки 3090–3093

```
3092 Вызывает FContentBrowserSingleton::Get().UnregisterOnFavoritesChangedDelegate(OnFavoritesChangedHandle)
```

<a id="sym-1018108"></a>

## SFavoritePathView::Populate

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3095 · function

```
void SFavoritePathView::Populate(const bool bIsRefreshingFilter)
```

AST · строки 3095–3105

```
3097 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SFavoritePathView::Populate)
3100 Объявляет — FScopedPreventTreeItemChangedDelegate DelegatePrevention(SharedThis(this));
3101 Вызывает TreeData->PopulateWithFavorites(CreateCompiledFolderFilter())
3102 Вызывает TreeData->FilterFullFolderTree()
3104 Вызывает SharedPostPopulate()
```

<a id="sym-1018109"></a>

## SFavoritePathView::LoadSettings

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3107 · function

```
void SFavoritePathView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST с фрагментами · строки 3107–3152

```
3109 Объявляет — TGuardValue<bool> Guard(bIsLoadingSettings, true);
3110 Вызывает SPathView::LoadSettings(IniFilename, IniSection, SettingsString)
3113 Если (UContentBrowserFavoriteProjectSettings* FavoriteSettings = UContentBrowserFavoriteProjectSettings::Get())
3116   Вызывает ClearSelection()
3118   Если (FavoriteSettings->FavoriteItems.IsEmpty())
3121     Объявляет — FString FavoritePathsString;
3122     Объявляет — TArray<FString> NewFavoritePaths;
3123     Если (GConfig->GetString(*IniSection, TEXT("FavoritePaths"), FavoritePathsString, IniFilename))
3125       Вызывает FavoritePathsString.ParseIntoArray(NewFavoritePaths, TEXT(","), /*bCullEmpty*/true)
3130     Вызывает FavoriteSettings->FavoriteItems.Reserve(NewFavoritePaths.Num())
3131     Перебор — for (const FString& InvariantPath : NewFavoritePaths)
3133       Объявляет — FStringView InvariantPathView(InvariantPath);
3134       Вызывает InvariantPathView.TrimStartAndEndInline()
3135       Если (!InvariantPathView.IsEmpty() && InvariantPathView != TEXT("None"))
3137         Вызывает ContentBrowserUtils::AddFavoriteFolder(FContentBrowserItemPath(InvariantPathView, EContentBrowserPathType::Internal))
3141     Вызывает UE_LOGF(LogContentBrowser, Log, "Migrated %i editor favorites to project favorites", FavoriteSettings->FavoriteItems.Num()) // Discard previous data GConfig->RemoveKey(*IniSection, TEXT("FavoritePaths"), IniFilename)
3147   Если (!FavoriteSettings->FavoriteItems.IsEmpty())
3149     Вызывает Populate()
```

<a id="sym-1018110"></a>

## SFavoritePathView::GetContentBrowserDragDropOpFromEvent

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3154 · function

```
TSharedPtr<FContentBrowserDataDragDropOp> SFavoritePathView::GetContentBrowserDragDropOpFromEvent(const FDragDropEvent & DragDropEvent) const
```

AST · строки 3154–3174

```
3156 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3157 Если (Operation.IsValid() && OnFolderFavoriteUpdated.IsBound())
3159   Если (Operation->IsOfType<FContentBrowserDataDragDropOp>())
3161     Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = StaticCastSharedPtr<FContentBrowserDataDragDropOp>(Operation);
3164     Если (DragDropOp && !DragDropOp->GetDraggedFolders().IsEmpty() && DragDropOp->GetDraggedFiles().IsEmpty())
3168       Возвращает DragDropOp
3173 Возвращает {}
```

<a id="sym-1018111"></a>

## SFavoritePathView::OnDragEnter

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3176 · function

```
void SFavoritePathView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3176–3183

```
3179 Если (!GetContentBrowserDragDropOpFromEvent(DragDropEvent))
3181   Вызывает DragDropEvent.GetOperation()->SetCursorOverride(EMouseCursor::SlashedCircle)
```

<a id="sym-1018112"></a>

## SFavoritePathView::OnDragLeave

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3185 · function

```
void SFavoritePathView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 3185–3192

```
3187 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3188 Если (Operation.IsValid())
3190   Вызывает Operation->SetCursorOverride(TOptional<EMouseCursor::Type>())
```

<a id="sym-1018113"></a>

## SFavoritePathView::OnDrop

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3194 · function

```
FReply SFavoritePathView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3194–3222

```
3196 Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = GetContentBrowserDragDropOpFromEvent(DragDropEvent);
3197 Если (!DragDropOp.IsValid() || !TreeData.IsValid())
3199   Возвращает FReply::Unhandled()
3202 Если (OnFolderFavoriteUpdated.IsBound())
3204   Объявляет — TArray<FString> FolderPaths;
3205   Вызывает FolderPaths.Reserve(DragDropOp->GetDraggedFolders().Num())
3206   Перебор — for (const FContentBrowserItem& BrowserItem: DragDropOp->GetDraggedFolders())
3208     Объявляет — const FName VirtualPath = BrowserItem.GetVirtualPath();
3209     Если (!TreeData->FindTreeItem(VirtualPath))
3211       Вызывает FolderPaths.Add(VirtualPath.ToString())
3215   Если (!FolderPaths.IsEmpty())
3217     Вызывает OnFolderFavoriteUpdated.Execute(FolderPaths, FString(), EItemDropZone::BelowItem)
3221 Возвращает FReply::Handled()
```

<a id="sym-1018114"></a>

## SFavoritePathView::SetOnFolderFavoriteUpdated

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3224 · function

```
void SFavoritePathView::SetOnFolderFavoriteUpdated(const FOnFolderFavoriteUpdated & InOnFolderFavoriteUpdated)
```

Выполняет присваивание OnFolderFavoriteUpdated из InOnFolderFavoriteUpdated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3224–3227

```
3226 Записывает в OnFolderFavoriteUpdated значение InOnFolderFavoriteUpdated
```

<a id="sym-1018115"></a>

## SFavoritePathView::GenerateTreeRow

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3229 · function

```
TSharedRef<ITableRow> SFavoritePathView::GenerateTreeRow(TSharedPtr<FTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 3229–3252

```
3231 Вызывает check(TreeItem.IsValid())
3233 Объявляет — SAssetTreeItem::FArguments Arguments;
3234 Вызывает Arguments .TreeItem(TreeItem) .OnNameChanged(this, &SFavoritePathView::FolderNameChanged) .OnVerifyNameChanged(this, &SFavoritePathView::VerifyFolderNameChanged) .IsItemExpanded(false) .HighlightText(this, &SFavoritePathView::GetHighlightText) .IsSelected(this, &SFavoritePathView::IsTreeItemSelected, TreeItem) .FontOverride(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetFontStyle("ContentBrowser.SourceTreeItemFont"))
3243 Возвращает SNew(STableRow<TSharedPtr<FTreeItem>>, OwnerTable) .OnDragDetected(this, &SFavoritePathView::OnFolderDragDetected) .OnCanAcceptDrop(this, &SFavoritePathView::OnFolderCanAcceptDrop) .OnAcceptDrop(this, &SFavoritePathView::OnFolderAcceptDrop) [ SNew(SFavoriteAssetTreeItem) .Parent(Arguments) ]
```

<a id="sym-1018116"></a>

## SFavoritePathView::OnFolderCanAcceptDrop

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3254 · function

```
TOptional<EItemDropZone> SFavoritePathView::OnFolderCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FTreeItem> InTreeItem)
```

AST · строки 3254–3329

```
3256 Если (InItemDropZone == EItemDropZone::OntoItem)
3258   Возвращает TOptional<EItemDropZone>()
3261 Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = GetContentBrowserDragDropOpFromEvent(InDragDropEvent);
3262 Если (!DragDropOp.IsValid() || !InTreeItem.IsValid() || !TreeData.IsValid())
3264   Возвращает TOptional<EItemDropZone>()
3267 Объявляет — const int32 TargetIndex = TreeData->GetVisibleRootItems()->Find(InTreeItem);
3268 Если (TargetIndex == INDEX_NONE)
3270   Возвращает TOptional<EItemDropZone>()
3273 Объявляет — TSet<FContentBrowserItemKey> DisallowDropItemKeys { // Don't allow drop on itself FContentBrowserItemKey(InTreeItem->GetItem()) };
3279 Если (InItemDropZone == EItemDropZone::BelowItem)
3289   Если (TreeData->GetVisibleRootItems()->IsValidIndex(TargetIndex + 1))
3291     Если (const TSharedPtr<FTreeItem> NextItem = (*TreeData->GetVisibleRootItems())[TargetIndex + 1])
3293       Объявляет — const FContentBrowserItemKey NextItemKey(NextItem->GetItem());
3294       Вызывает DisallowDropItemKeys.Add(NextItemKey)
3298 Иначе
3308   Если (TreeData->GetVisibleRootItems()->IsValidIndex(TargetIndex - 1))
3310     Если (const TSharedPtr<FTreeItem> PrevItem = (*TreeData->GetVisibleRootItems())[TargetIndex - 1])
3312       Объявляет — const FContentBrowserItemKey PrevItemKey(PrevItem->GetItem());
3313       Вызывает DisallowDropItemKeys.Add(PrevItemKey)
3318 Объявляет — const bool bDropZoneDisallowed = DragDropOp->GetDraggedFolders().ContainsByPredicate([&DisallowDropItemKeys](const FContentBrowserItem& InDraggedFolder) { return DisallowDropItemKeys.Contains(FContentBrowserItemKey(InDraggedFolder)); });
3323 Если (bDropZoneDisallowed)
3325   Возвращает TOptional<EItemDropZone>()
3328 Возвращает InItemDropZone
```

<a id="sym-1018117"></a>

## SFavoritePathView::OnFolderCanAcceptDrop::__anon46e95dbf2102

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3319 · function

```
SFavoritePathView::OnFolderCanAcceptDrop::__anon46e95dbf2102(const FContentBrowserItem& InDraggedFolder)
```

Лямбда AST · строки 3319–3321

```
3318 Захват лямбды — [&DisallowDropItemKeys]
3320 Возвращает DisallowDropItemKeys.Contains(FContentBrowserItemKey(InDraggedFolder))
```

<a id="sym-1018118"></a>

## SFavoritePathView::OnFolderAcceptDrop

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3331 · function

```
FReply SFavoritePathView::OnFolderAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FTreeItem> InTreeItem)
```

AST · строки 3331–3353

```
3333 Объявляет — TSharedPtr<FContentBrowserDataDragDropOp> DragDropOp = GetContentBrowserDragDropOpFromEvent(InDragDropEvent);
3334 Если (!DragDropOp.IsValid() || !InTreeItem.IsValid())
3336   Возвращает FReply::Unhandled()
3339 Если (OnFolderFavoriteUpdated.IsBound())
3341   Объявляет — TArray<FString> FolderPaths;
3342   Вызывает FolderPaths.Reserve(DragDropOp->GetDraggedFolders().Num())
3343   Перебор — for (const FContentBrowserItem& BrowserItem: DragDropOp->GetDraggedFolders())
3345     Вызывает FolderPaths.Add(BrowserItem.GetVirtualPath().ToString())
3348   Объявляет — const FString FolderContext = InTreeItem->GetItem().GetVirtualPath().ToString();
3349   Вызывает OnFolderFavoriteUpdated.Execute(FolderPaths, FolderContext, InItemDropZone)
3352 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-1018119"></a>

## SFavoritePathView::OnFavoriteAdded

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3355 · function

```
void SFavoritePathView::OnFavoriteAdded(const FContentBrowserItemPath &,bool)
```

AST · строки 3355–3361

```
3357 Если (!bIsLoadingSettings)
3359   Вызывает Populate()
```

<a id="sym-1018120"></a>

## SFavoritePathView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3363 · function

```
void SFavoritePathView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

AST · строки 3363–3439

```
3365 Если (InUpdatedItems.Num() == 0)
3367   Завершает вызов без значения
3370 Если (!Algo::AnyOf(InUpdatedItems, [](const FContentBrowserItemDataUpdate& Update) { return Update.GetItemData().IsFolder(); }))
3373   Завершает вызов без значения
3376 Объявляет — TSet<FName> FavoritePaths;
3378 Объявляет — const TArray<FString>& FavoritePathStrs = ContentBrowserUtils::GetFavoriteFolders();
3379 Перебор — for (const FString& InvariantPath : FavoritePathStrs)
3381   Объявляет — FName VirtualPath;
3382   Вызывает IContentBrowserDataModule::Get().GetSubsystem()->ConvertInternalPathToVirtual(InvariantPath, VirtualPath)
3383   Вызывает FavoritePaths.Add(VirtualPath)
3386 Если (FavoritePaths.Num() == 0)
3388   Вызывает UE_LOGF(LogPathView, VeryVerbose, "[%ls] Skipping item data update because there were no favorites present", *WriteToString<256>(OwningContentBrowserName))
3389   Завершает вызов без значения
3393 Объявляет — FScopedPreventTreeItemChangedDelegate DelegatePrevention(SharedThis(this));
3394 Объявляет — const double HandleItemDataUpdatedStartTime = FPlatformTime::Seconds();
3397 Объявляет — TArray<FContentBrowserItemDataUpdate> FilteredUpdates;
3398 Вызывает Algo::CopyIf(InUpdatedItems, FilteredUpdates, [FavoritePaths](const FContentBrowserItemDataUpdate& Update) { return FavoritePaths.Contains(Update.GetItemData().GetVirtualPath()); })
3401 Если (FilteredUpdates.Num())
3403   Вызывает TreeData->ProcessDataUpdates(MakeArrayView(FilteredUpdates), CreateCompiledFolderFilter())
3407 Перебор — for (const FContentBrowserItemDataUpdate& ItemDataUpdate : InUpdatedItems)
3409   Объявляет — const FContentBrowserItemData& ItemData = ItemDataUpdate.GetItemData();
3410   Если (!ItemData.IsFolder())
3412     Переходит к следующей итерации — continue;
3415   Выбор ветви — switch (ItemDataUpdate.GetUpdateType())
3417     Ветка EContentBrowserItemUpdateType::Added
3418       Выходит из ближайшего цикла или switch — break;
3419     Ветка EContentBrowserItemUpdateType::Modified
3420       Выходит из ближайшего цикла или switch — break;
3421     Ветка EContentBrowserItemUpdateType::Moved
3422       Вызывает ContentBrowserUtils::RemoveFavoriteFolder( FContentBrowserItemPath(ItemDataUpdate.GetPreviousVirtualPath(), EContentBrowserPathType::Virtual))
3424       Выходит из ближайшего цикла или switch — break;
3425     Ветка EContentBrowserItemUpdateType::Removed
3426       Вызывает ContentBrowserUtils::RemoveFavoriteFolder( FContentBrowserItemPath(ItemData.GetVirtualPath(), EContentBrowserPathType::Virtual))
3428       Выходит из ближайшего цикла или switch — break;
3429     Ветка EContentBrowserItemUpdateType::Unmounted
3431       Выходит из ближайшего цикла или switch — break;
3432     Ветка default
3433       Вызывает checkf(false, TEXT("Unexpected EContentBrowserItemUpdateType!"))
3434       Выходит из ближайшего цикла или switch — break;
3438 Вызывает UE_LOGF(LogPathView, VeryVerbose, "FavoritePathView - HandleItemDataUpdated completed in %0.4f seconds for %d items", FPlatformTime::Seconds() - HandleItemDataUpdatedStartTime, InUpdatedItems.Num())
```

<a id="sym-1018121"></a>

## SFavoritePathView::HandleItemDataUpdated::__anon46e95dbf2202

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3371 · function

```
SFavoritePathView::HandleItemDataUpdated::__anon46e95dbf2202(const FContentBrowserItemDataUpdate& Update)
```

Лямбда AST · строки 3371–3371

```
3371 Захват лямбды — []
3371 Возвращает Update.GetItemData().IsFolder()
```

<a id="sym-1018122"></a>

## SFavoritePathView::HandleItemDataUpdated::__anon46e95dbf2302

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3398 · function

```
SFavoritePathView::HandleItemDataUpdated::__anon46e95dbf2302(const FContentBrowserItemDataUpdate& Update)
```

Лямбда AST · строки 3398–3400

```
3398 Захват лямбды — [FavoritePaths]
3399 Возвращает FavoritePaths.Contains(Update.GetItemData().GetVirtualPath())
```

<a id="sym-1018123"></a>

## SFavoritePathView::FixupFavoritesFromExternalChange

Source/Editor/ContentBrowser/Private/SPathView.cpp, строка 3441 · function

```
void SFavoritePathView::FixupFavoritesFromExternalChange(TArrayView<const AssetViewUtils::FMovedContentFolder> MovedFolders)
```

AST · строки 3441–3464

```
3443 Перебор — for (const AssetViewUtils::FMovedContentFolder& MovedFolder : MovedFolders)
3445   Объявляет — FContentBrowserItemPath ItemPath(MovedFolder.Key, EContentBrowserPathType::Virtual);
3446   Объявляет — const bool bWasFavorite = ContentBrowserUtils::IsFavoriteFolder(ItemPath);
3447   Если (bWasFavorite)
3450     Вызывает ContentBrowserUtils::RemoveFavoriteFolder(ItemPath)
3453     Объявляет — const FString& NewPath = MovedFolder.Value;
3454     Вызывает ContentBrowserUtils::AddFavoriteFolder(FContentBrowserItemPath(NewPath, EContentBrowserPathType::Virtual))
3455     Объявляет — TSharedPtr<FTreeItem> Item = TreeData->FindTreeItem(*NewPath);
3456     Если (Item.IsValid())
3458       Вызывает TreeViewPtr->SetItemSelection(Item, true)
3459       Вызывает TreeViewPtr->RequestScrollIntoView(Item)
3463 Вызывает Populate()
```

<a id="sym-1018124"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 67 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1018125"></a>

## SPathView::DECLARE_DELEGATE

Source/Editor/ContentBrowser/Private/SPathView.h, строка 81 · prototype

```
SPathView::DECLARE_DELEGATE(FOnFrontendPluginFilterChanged)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFrontendPluginFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018126"></a>

## SPathView::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SPathView.h, строка 83 · function

```
SPathView::SLATE_BEGIN_ARGS(SPathView)
```

AST · строки 83–99

```
84 Инициализирует — : _bEnableShadowBoxStyle(false) , _InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAll) , _FocusSearchBoxWhenOpened(true) , _ShowTreeTitle(false) , _SearchBarVisibility(EVisibility::Visible) , _ShowSeparator(true) , _AllowContextMenu(true) , _AllowClassesFolder(false) , _AllowReadOnlyFolders(true) , _ShowFavorites(false) , _CanShowDevelopersFolder(false) , _ForceShowEngineContent(false) , _ForceShowPluginContent(false) , _ShowViewOptions(false) , _SelectionMode( ESelectionMode::Multi )
99 Пустое тело функции.
```

<a id="sym-1018127"></a>

## SPathView::SLATE_NAMED_SLOT

Source/Editor/ContentBrowser/Private/SPathView.h, строка 102 · prototype

```
SPathView::SLATE_NAMED_SLOT(FArguments,SearchContent)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
Content displayed to the left of the search bar
```

<a id="sym-1018128"></a>

## SPathView::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SPathView.h, строка 144 · prototype

```
SPathView::SLATE_ARGUMENT(bool,CanShowDevelopersFolder)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Indicates if the 'Show Developers' option should be enabled or disabled
```

<a id="sym-1018129"></a>

## SPathView::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SPathView.h, строка 159 · prototype

```
SPathView::SLATE_ARGUMENT(ESelectionMode::Type,SelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The selection mode for the tree view
```

<a id="sym-1018130"></a>

## SPathView::~SPathView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 184 · prototype

```
SPathView::~SPathView()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017999)

Комментарий исходника

```
Destructor
```

<a id="sym-1018131"></a>

## SPathView::Construct

Source/Editor/ContentBrowser/Private/SPathView.h, строка 187 · prototype

```
void SPathView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018001)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1018132"></a>

## SPathView::OnPaint

Source/Editor/ContentBrowser/Private/SPathView.h, строка 190 · prototype

```
int32 SPathView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018005)

Комментарий исходника

```
Paint to poll attributes. This avoids the need for the widget to tick each frame
```

<a id="sym-1018133"></a>

## SPathView::OnKeyDown

Source/Editor/ContentBrowser/Private/SPathView.h, строка 193 · prototype

```
FReply SPathView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018006)

Комментарий исходника

```
Process the Commands of the PathView
```

<a id="sym-1018134"></a>

## SPathView::IsEmpty

Source/Editor/ContentBrowser/Private/SPathView.h, строка 196 · prototype

```
bool SPathView::IsEmpty() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018007)

Комментарий исходника

```
Returns true if there are no items being presented in this widget.
```

<a id="sym-1018135"></a>

## SPathView::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.h, строка 199 · prototype

```
void SPathView::SetSelectedPaths(const TArray<FName> & Paths)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018018)

Комментарий исходника

```
Selects the closest matches to the supplied paths in the tree. "/" delimited
```

<a id="sym-1018136"></a>

## SPathView::SetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.h, строка 202 · prototype

```
void SPathView::SetSelectedPaths(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018020)

Комментарий исходника

```
Selects the closest matches to the supplied paths in the tree. "/" delimited
```

<a id="sym-1018137"></a>

## SPathView::ClearSelection

Source/Editor/ContentBrowser/Private/SPathView.h, строка 205 · prototype

```
void SPathView::ClearSelection()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018022)

Комментарий исходника

```
Clears selection of all paths
```

<a id="sym-1018138"></a>

## SPathView::GetSelectedPath

Source/Editor/ContentBrowser/Private/SPathView.h, строка 208 · prototype

```
FString SPathView::GetSelectedPath() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018023)

Комментарий исходника

```
Returns the first selected path in the tree view
```

<a id="sym-1018139"></a>

## SPathView::GetSelectedPaths

Source/Editor/ContentBrowser/Private/SPathView.h, строка 211 · prototype

```
TArray<FString> SPathView::GetSelectedPaths() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018024)

Комментарий исходника

```
Returns all selected paths in the tree view
```

<a id="sym-1018140"></a>

## SPathView::GetSelectedFolderItems

Source/Editor/ContentBrowser/Private/SPathView.h, строка 214 · prototype

```
TArray<FContentBrowserItem> SPathView::GetSelectedFolderItems() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018025)

Комментарий исходника

```
Returns all the folder items currently selected in the view
```

<a id="sym-1018141"></a>

## SPathView::NewFolderItemRequested

Source/Editor/ContentBrowser/Private/SPathView.h, строка 217 · prototype

```
void SPathView::NewFolderItemRequested(const FContentBrowserItemTemporaryContext & NewItemContext)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018044)

Комментарий исходника

```
Called when "new folder" is selected in the context menu
```

<a id="sym-1018142"></a>

## SPathView::RenameFolderItem

Source/Editor/ContentBrowser/Private/SPathView.h, строка 220 · prototype

```
void SPathView::RenameFolderItem(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018026)

Комментарий исходника

```
Sets up an inline rename for the specified folder
```

<a id="sym-1018143"></a>

## SPathView::SyncToItems

Source/Editor/ContentBrowser/Private/SPathView.h, строка 230 · prototype

```
void SPathView::SyncToItems(TArrayView<const FContentBrowserItem> ItemsToSync,const bool bAllowImplicitSync=false)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018034)

Комментарий исходника

```
Selects the paths containing or corresponding to the specified items.

@param ItemsToSync			- A list of items to sync the view to

@param bAllowImplicitSync	- true to allow the view to sync to parent folders if they are already selected,
							  false to force the view to select the explicit Parent folders of each asset
```

<a id="sym-1018144"></a>

## SPathView::ApplyHistoryData

Source/Editor/ContentBrowser/Private/SPathView.h, строка 233 · prototype

```
void SPathView::ApplyHistoryData(const FHistoryData & History)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018037)

Комментарий исходника

```
Sets the state of the path view to the one described by the history data
```

<a id="sym-1018145"></a>

## SPathView::SaveSettings

Source/Editor/ContentBrowser/Private/SPathView.h, строка 236 · prototype

```
void SPathView::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & InstanceName) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018038)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-1018146"></a>

## SPathView::LoadSettings

Source/Editor/ContentBrowser/Private/SPathView.h, строка 239 · prototype

```
void SPathView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & InstanceName)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018039)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-1018147"></a>

## SPathView::InternalPathPassesBlockLists

Source/Editor/ContentBrowser/Private/SPathView.h, строка 247 · prototype

```
bool SPathView::InternalPathPassesBlockLists(const FStringView InInternalPath,const int32 InAlreadyCheckedDepth=0) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018033)

Комментарий исходника

```
Return true if passes path block lists

@param InInternalPath			- Internal Path (e.g. /Game)
@param InAlreadyCheckedDepth	- Folder depth that has already been checked, 0 if no parts of path already checked
```

<a id="sym-1018148"></a>

## SPathView::DisablePluginPathFiltersThatHideItems

Source/Editor/ContentBrowser/Private/SPathView.h, строка 253 · prototype

```
bool SPathView::DisablePluginPathFiltersThatHideItems(TConstArrayView<FContentBrowserItem> Items)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018013)

Комментарий исходника

```
Disable any filters which would prevent us from syncing to the given items in the content browser.
Returns true if any filtering changed.
```

<a id="sym-1018149"></a>

## SPathView::RequestPopulation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 258 · prototype

```
void SPathView::RequestPopulation(FSimpleMulticastDelegate::FDelegate && AfterPopulation=FSimpleMulticastDelegate::FDelegate ())
```

[Разбор связанной реализации](symbols-1019.md#sym-1018059)

Комментарий исходника

```
Request a population of the path view the next time the widget is ticked.
```

<a id="sym-1018150"></a>

## SPathView::Populate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 264 · prototype

```
void SPathView::Populate(const bool bIsRefreshingFilter=false)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018060)

Комментарий исходника

```
Populates the tree with all folders that are not filtered out
Note: This can be very long in large project. prefer calling request population to avoid multiple population in one frame.
```

<a id="sym-1018151"></a>

## SPathView::SetTreeTitle

Source/Editor/ContentBrowser/Private/SPathView.h, строка 267 · function

```
void SPathView::SetTreeTitle(FText InTitle)
```

AST · строки 267–270

```
269 Записывает в TreeTitle значение MoveTemp(InTitle)
```

<a id="sym-1018152"></a>

## SPathView::GetTreeTitle

Source/Editor/ContentBrowser/Private/SPathView.h, строка 272 · function

```
FText SPathView::GetTreeTitle() const
```

AST · строки 272–275

```
274 Возвращает TreeTitle
```

<a id="sym-1018153"></a>

## SPathView::PopulatePathViewFiltersMenu

Source/Editor/ContentBrowser/Private/SPathView.h, строка 277 · prototype

```
void SPathView::PopulatePathViewFiltersMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018008)

<a id="sym-1018154"></a>

## SPathView::GetDefaultPathsToSelect

Source/Editor/ContentBrowser/Private/SPathView.h, строка 280 · prototype

```
TArray<FName> SPathView::GetDefaultPathsToSelect() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018076)

Комментарий исходника

```
Get paths to select by default
```

<a id="sym-1018155"></a>

## SPathView::GetRootPathItemNames

Source/Editor/ContentBrowser/Private/SPathView.h, строка 283 · prototype

```
TArray<FName> SPathView::GetRootPathItemNames() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018077)

Комментарий исходника

```
Get list of root path item names
```

<a id="sym-1018156"></a>

## SPathView::GetContentBrowserItemCategoryFilter

Source/Editor/ContentBrowser/Private/SPathView.h, строка 286 · prototype

```
EContentBrowserItemCategoryFilter SPathView::GetContentBrowserItemCategoryFilter() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018028)

Комментарий исходника

```
Get current item category filter enum
```

<a id="sym-1018157"></a>

## SPathView::GetContentBrowserItemAttributeFilter

Source/Editor/ContentBrowser/Private/SPathView.h, строка 289 · prototype

```
EContentBrowserItemAttributeFilter SPathView::GetContentBrowserItemAttributeFilter() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018029)

Комментарий исходника

```
Get current item attribute filter enum
```

<a id="sym-1018158"></a>

## SPathView::GetScrollDistance

Source/Editor/ContentBrowser/Private/SPathView.h, строка 292 · prototype

```
FVector2D SPathView::GetScrollDistance()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018030)

Комментарий исходника

```
~ Begin IScrollableWidget
```

<a id="sym-1018159"></a>

## SPathView::GetScrollDistanceRemaining

Source/Editor/ContentBrowser/Private/SPathView.h, строка 293 · prototype

```
FVector2D SPathView::GetScrollDistanceRemaining()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018031)

<a id="sym-1018160"></a>

## SPathView::GetScrollWidget

Source/Editor/ContentBrowser/Private/SPathView.h, строка 294 · prototype

```
TSharedRef<SWidget> SPathView::GetScrollWidget()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018032)

<a id="sym-1018161"></a>

## SPathView::RecursiveExpandParents

Source/Editor/ContentBrowser/Private/SPathView.h, строка 299 · prototype

```
void SPathView::RecursiveExpandParents(const TSharedPtr<FTreeItem> & Item)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018047)

Комментарий исходника

```
Expands all parents of the specified item
```

<a id="sym-1018162"></a>

## SPathView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SPathView.h, строка 302 · prototype

```
void SPathView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018068)

Комментарий исходника

```
Handles updating the view when content items are changed
```

<a id="sym-1018163"></a>

## SPathView::HandleItemDataRefreshed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 305 · prototype

```
void SPathView::HandleItemDataRefreshed()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018071)

Комментарий исходника

```
Handles updating the view when content items are refreshed
```

<a id="sym-1018164"></a>

## SPathView::GenerateTreeRow

Source/Editor/ContentBrowser/Private/SPathView.h, строка 308 · prototype

```
TSharedRef<ITableRow> SPathView::GenerateTreeRow(TSharedPtr<FTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018048)

Комментарий исходника

```
Creates a list item for the tree view
```

<a id="sym-1018165"></a>

## SPathView::TreeItemScrolledIntoView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 311 · prototype

```
void SPathView::TreeItemScrolledIntoView(TSharedPtr<FTreeItem> TreeItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018049)

Комментарий исходника

```
Handles focusing a folder widget after it has been created with the intent to rename
```

<a id="sym-1018166"></a>

## SPathView::TreeSelectionChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 314 · prototype

```
void SPathView::TreeSelectionChanged(TSharedPtr<FTreeItem> TreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018053)

Комментарий исходника

```
Handler for tree view selection changes
```

<a id="sym-1018167"></a>

## SPathView::MakePathViewContextMenu

Source/Editor/ContentBrowser/Private/SPathView.h, строка 317 · prototype

```
TSharedPtr<SWidget> SPathView::MakePathViewContextMenu()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018043)

Комментарий исходника

```
Gets the content for a context menu
```

<a id="sym-1018168"></a>

## SPathView::GetChildrenForTree

Source/Editor/ContentBrowser/Private/SPathView.h, строка 320 · prototype

```
void SPathView::GetChildrenForTree(TSharedPtr<FTreeItem> TreeItem,TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018050)

Комментарий исходника

```
Handler for returning a list of children associated with a particular tree node
```

<a id="sym-1018169"></a>

## SPathView::FolderNameChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 323 · prototype

```
void SPathView::FolderNameChanged(const TSharedPtr<FTreeItem> & TreeItem,const FString & ProposedName,const UE::Slate::FDeprecateVector2DParameter & MessageLocation,const ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018065)

Комментарий исходника

```
Handler for when a name was given to a new folder
```

<a id="sym-1018170"></a>

## SPathView::VerifyFolderNameChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 326 · prototype

```
bool SPathView::VerifyFolderNameChanged(const TSharedPtr<FTreeItem> & TreeItem,const FString & ProposedName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018064)

Комментарий исходника

```
Handler used to verify the name of a new folder
```

<a id="sym-1018171"></a>

## SPathView::SetSearchFilterText

Source/Editor/ContentBrowser/Private/SPathView.h, строка 329 · prototype

```
void SPathView::SetSearchFilterText(const FText & InSearchText,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018057)

Комментарий исходника

```
Set the active filter text
```

<a id="sym-1018172"></a>

## SPathView::GetHighlightText

Source/Editor/ContentBrowser/Private/SPathView.h, строка 332 · prototype

```
FText SPathView::GetHighlightText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018058)

Комментарий исходника

```
Gets the string to highlight in tree items (used in folder searching)
```

<a id="sym-1018173"></a>

## SPathView::IsTreeItemSelected

Source/Editor/ContentBrowser/Private/SPathView.h, строка 335 · prototype

```
bool SPathView::IsTreeItemSelected(TSharedPtr<FTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018067)

Комментарий исходника

```
True if the specified item is selected in the asset tree
```

<a id="sym-1018174"></a>

## SPathView::OnFolderDragDetected

Source/Editor/ContentBrowser/Private/SPathView.h, строка 338 · prototype

```
FReply SPathView::OnFolderDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018063)

Комментарий исходника

```
Handler for tree view folders are dragged
```

<a id="sym-1018175"></a>

## SPathView::CreateCompiledFolderFilter

Source/Editor/ContentBrowser/Private/SPathView.h, строка 340 · prototype

```
FContentBrowserDataCompiledFilter SPathView::CreateCompiledFolderFilter() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018027)

<a id="sym-1018176"></a>

## SPathView::GetPathViewConfig

Source/Editor/ContentBrowser/Private/SPathView.h, строка 343 · prototype

```
FPathViewConfig * SPathView::GetPathViewConfig() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018016)

Комментарий исходника

```
Get this path view's editor config if OwningContentBrowserName is set.
```

<a id="sym-1018177"></a>

## SPathView::GetContentBrowserConfig

Source/Editor/ContentBrowser/Private/SPathView.h, строка 346 · prototype

```
FContentBrowserInstanceConfig * SPathView::GetContentBrowserConfig() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018017)

Комментарий исходника

```
Get this path view's content browser instance config if OwningContentBrowserName is set.
```

<a id="sym-1018178"></a>

## SPathView::ConfigureTreeView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 348 · prototype

```
void SPathView::ConfigureTreeView(STreeView<TSharedPtr<FTreeItem>>::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018004)

<a id="sym-1018179"></a>

## SPathView::SharedPostPopulate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 351 · prototype

```
void SPathView::SharedPostPopulate()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018062)

Комментарий исходника

```
Should be call after a populate
```

<a id="sym-1018180"></a>

## SPathView::ShouldDoJustInTimePopulation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 353 · function

```
bool SPathView::ShouldDoJustInTimePopulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 353–356

```
355 Возвращает true
```

<a id="sym-1018181"></a>

## SPathView::ExplicitlyAddPathToSelection

Source/Editor/ContentBrowser/Private/SPathView.h, строка 360 · prototype

```
bool SPathView::ExplicitlyAddPathToSelection(const FName Path)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018045)

Комментарий исходника

```
Selects the given path only if it exists. Returns true if selected.
```

<a id="sym-1018182"></a>

## SPathView::ShouldAllowTreeItemChangedDelegate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 363 · prototype

```
bool SPathView::ShouldAllowTreeItemChangedDelegate() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018046)

Комментарий исходника

```
Returns true if the selection changed delegate should be allowed
```

<a id="sym-1018183"></a>

## SPathView::SetTreeItemExpansionRecursive

Source/Editor/ContentBrowser/Private/SPathView.h, строка 366 · prototype

```
void SPathView::SetTreeItemExpansionRecursive(TSharedPtr<FTreeItem> TreeItem,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018051)

Комментарий исходника

```
Handler for recursively expanding/collapsing items in the tree view
```

<a id="sym-1018184"></a>

## SPathView::TreeExpansionChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 369 · prototype

```
void SPathView::TreeExpansionChanged(TSharedPtr<FTreeItem> TreeItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018054)

Комментарий исходника

```
Handler for tree view expansion changes
```

<a id="sym-1018185"></a>

## SPathView::FilterUpdated

Source/Editor/ContentBrowser/Private/SPathView.h, строка 372 · prototype

```
void SPathView::FilterUpdated()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018055)

Комментарий исходника

```
Handler for when the search box filter has changed
```

<a id="sym-1018186"></a>

## SPathView::FolderAlreadyExists

Source/Editor/ContentBrowser/Private/SPathView.h, строка 375 · prototype

```
bool SPathView::FolderAlreadyExists(const TSharedPtr<FTreeItem> & TreeItem,TSharedPtr<FTreeItem> & ExistingItem)
```

Комментарий исходника

```
Returns true if the supplied folder item already exists in the tree. If so, ExistingItem will be set to the found item.
```

<a id="sym-1018187"></a>

## SPathView::IsTreeItemExpanded

Source/Editor/ContentBrowser/Private/SPathView.h, строка 378 · prototype

```
bool SPathView::IsTreeItemExpanded(TSharedPtr<FTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018066)

Комментарий исходника

```
True if the specified item is expanded in the asset tree
```

<a id="sym-1018188"></a>

## SPathView::HandleSettingChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 381 · prototype

```
void SPathView::HandleSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018072)

Комментарий исходника

```
Delegate called when an editor setting is changed
```

<a id="sym-1018189"></a>

## SPathView::PostPopulateHandleSettingChanged

Source/Editor/ContentBrowser/Private/SPathView.h, строка 384 · prototype

```
void SPathView::PostPopulateHandleSettingChanged(bool bHadSelectedPath)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018073)

Комментарий исходника

```
Handle the logic that is done after population when requested by a setting change
```

<a id="sym-1018190"></a>

## SPathView::PostInitialPopulation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 387 · prototype

```
void SPathView::PostInitialPopulation()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018074)

Комментарий исходника

```
Handle the logic that is done after the initial population of the view
```

<a id="sym-1018191"></a>

## SPathView::IsPopulationRequested

Source/Editor/ContentBrowser/Private/SPathView.h, строка 390 · prototype

```
bool SPathView::IsPopulationRequested() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018075)

Комментарий исходника

```
Is the view waiting for a population of its tree
```

<a id="sym-1018192"></a>

## SPathView::SetFocusPostConstruct

Source/Editor/ContentBrowser/Private/SPathView.h, строка 393 · prototype

```
EActiveTimerReturnType SPathView::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018042)

Комментарий исходника

```
One-off active timer to focus the widget post-construct
```

<a id="sym-1018193"></a>

## SPathView::SetPluginPathFilterActive

Source/Editor/ContentBrowser/Private/SPathView.h, строка 396 · prototype

```
void SPathView::SetPluginPathFilterActive(const TSharedRef<FContentBrowserPluginFilter> & Filter,bool bActive)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018015)

Комментарий исходника

```
Sets the active state of a filter.
```

<a id="sym-1018194"></a>

## SPathView::ResetPluginPathFilters

Source/Editor/ContentBrowser/Private/SPathView.h, строка 399 · prototype

```
void SPathView::ResetPluginPathFilters()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018012)

Комментарий исходника

```
Unchecks all plugin filters.
```

<a id="sym-1018195"></a>

## SPathView::PluginPathFilterClicked

Source/Editor/ContentBrowser/Private/SPathView.h, строка 402 · prototype

```
void SPathView::PluginPathFilterClicked(TSharedRef<FContentBrowserPluginFilter> Filter)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018009)

Комментарий исходника

```
Toggle plugin filter.
```

<a id="sym-1018196"></a>

## SPathView::IsPluginPathFilterChecked

Source/Editor/ContentBrowser/Private/SPathView.h, строка 405 · prototype

```
bool SPathView::IsPluginPathFilterChecked(TSharedRef<FContentBrowserPluginFilter> Filter) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018010)

Комментарий исходника

```
Return whether the given filter should be shown enabled in the UI.
```

<a id="sym-1018197"></a>

## SPathView::IsPluginPathFilterInUse

Source/Editor/ContentBrowser/Private/SPathView.h, строка 411 · prototype

```
bool SPathView::IsPluginPathFilterInUse(TSharedRef<FContentBrowserPluginFilter> Filter) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018011)

Комментарий исходника

```
Returns true if filter is being used. Note that because some filters are 'inverse' this is not the same as whether
the filter should be visibly checked in the UI to be shown as 'enabled' to the user.
```

<a id="sym-1018198"></a>

## SPathView::GetDefaultPathsToExpand

Source/Editor/ContentBrowser/Private/SPathView.h, строка 413 · prototype

```
TArray<FName> SPathView::GetDefaultPathsToExpand() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018078)

<a id="sym-1018199"></a>

## SPathView::DirtyLastExpandedPaths

Source/Editor/ContentBrowser/Private/SPathView.h, строка 416 · prototype

```
void SPathView::DirtyLastExpandedPaths()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018079)

Комментарий исходника

```
Tell the tree that the LastExpandedPath set should be refreshed
```

<a id="sym-1018200"></a>

## SPathView::UpdateLastExpandedPathsIfDirty

Source/Editor/ContentBrowser/Private/SPathView.h, строка 419 · prototype

```
void SPathView::UpdateLastExpandedPathsIfDirty()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018080)

Комментарий исходника

```
Update the LastExpandedPath if required
```

<a id="sym-1018201"></a>

## SPathView::CreateFavoritesView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 422 · prototype

```
TSharedRef<SWidget> SPathView::CreateFavoritesView()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018081)

Комментарий исходника

```
Create a favorites view.
```

<a id="sym-1018202"></a>

## SPathView::RegisterGetViewButtonMenu

Source/Editor/ContentBrowser/Private/SPathView.h, строка 425 · prototype

```
void SPathView::RegisterGetViewButtonMenu()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018082)

Комментарий исходника

```
Register menu for when the view combo button is clicked
```

<a id="sym-1018203"></a>

## SPathView::PopulateFilterAdditionalParams

Source/Editor/ContentBrowser/Private/SPathView.h, строка 428 · prototype

```
void SPathView::PopulateFilterAdditionalParams(FFiltersAdditionalParams & OutParams)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018084)

Комментарий исходника

```
Populate the given params for this PathView
```

<a id="sym-1018204"></a>

## SPathView::IsToggleShowCppContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 431 · prototype

```
bool SPathView::IsToggleShowCppContentAllowed() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018085)

Комментарий исходника

```
Whether or not it's possible to show C++ content
```

<a id="sym-1018205"></a>

## SPathView::IsToggleShowDevelopersContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 434 · prototype

```
bool SPathView::IsToggleShowDevelopersContentAllowed() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018086)

Комментарий исходника

```
Whether or not it's possible to toggle developers content
```

<a id="sym-1018206"></a>

## SPathView::IsToggleShowEngineContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 437 · prototype

```
bool SPathView::IsToggleShowEngineContentAllowed() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018087)

Комментарий исходника

```
Whether or not it's possible to toggle engine content
```

<a id="sym-1018207"></a>

## SPathView::IsToggleShowPluginContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 440 · prototype

```
bool SPathView::IsToggleShowPluginContentAllowed() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018088)

Комментарий исходника

```
Whether or not it's possible to toggle plugin content
```

<a id="sym-1018208"></a>

## SPathView::IsToggleShowLocalizedContentAllowed

Source/Editor/ContentBrowser/Private/SPathView.h, строка 443 · prototype

```
bool SPathView::IsToggleShowLocalizedContentAllowed() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018089)

Комментарий исходника

```
Whether or not it's possible to show localized content
```

<a id="sym-1018209"></a>

## SPathView::GetViewButtonContent

Source/Editor/ContentBrowser/Private/SPathView.h, строка 446 · prototype

```
TSharedRef<SWidget> SPathView::GetViewButtonContent()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018090)

Комментарий исходника

```
Handler for when the view combo button is clicked
```

<a id="sym-1018210"></a>

## SPathView::CopySelectedFolder

Source/Editor/ContentBrowser/Private/SPathView.h, строка 449 · prototype

```
void SPathView::CopySelectedFolder() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018091)

Комментарий исходника

```
Callback for the Copy command for the PathView
```

<a id="sym-1018211"></a>

## SPathView::BindCommands

Source/Editor/ContentBrowser/Private/SPathView.h, строка 452 · prototype

```
void SPathView::BindCommands()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018092)

Комментарий исходника

```
Bind our UI commands
```

<a id="sym-1018212"></a>

## SPathView::FScopedPreventTreeItemChangedDelegate::FScopedPreventTreeItemChangedDelegate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 459 · function

```
SPathView::FScopedPreventTreeItemChangedDelegate::FScopedPreventTreeItemChangedDelegate(const TSharedRef<SPathView> & InPathView)
```

AST · строки 459–463

```
460 Инициализирует — : PathView(InPathView)
462 Операция — PathView->PreventTreeItemChangedDelegateCount++
```

<a id="sym-1018213"></a>

## SPathView::FScopedPreventTreeItemChangedDelegate::~FScopedPreventTreeItemChangedDelegate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 465 · function

```
SPathView::FScopedPreventTreeItemChangedDelegate::~FScopedPreventTreeItemChangedDelegate()
```

AST · строки 465–469

```
467 Вызывает check(PathView->PreventTreeItemChangedDelegateCount > 0)
468 Операция — PathView->PreventTreeItemChangedDelegateCount--
```

<a id="sym-1018214"></a>

## SPathView::FScopedSelectionChangedEvent::FScopedSelectionChangedEvent

Source/Editor/ContentBrowser/Private/SPathView.h, строка 479 · prototype

```
SPathView::FScopedSelectionChangedEvent::FScopedSelectionChangedEvent(const TSharedRef<SPathView> & InPathView,const bool InShouldEmitEvent=true)
```

[Разбор связанной реализации](symbols-1018.md#sym-1017993)

<a id="sym-1018215"></a>

## SPathView::FScopedSelectionChangedEvent::~FScopedSelectionChangedEvent

Source/Editor/ContentBrowser/Private/SPathView.h, строка 480 · prototype

```
SPathView::FScopedSelectionChangedEvent::~FScopedSelectionChangedEvent()
```

[Разбор связанной реализации](symbols-1018.md#sym-1017994)

<a id="sym-1018216"></a>

## SPathView::FScopedSelectionChangedEvent::IsInitialSelectionEmpty

Source/Editor/ContentBrowser/Private/SPathView.h, строка 482 · prototype

```
bool SPathView::FScopedSelectionChangedEvent::IsInitialSelectionEmpty() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017995)

<a id="sym-1018217"></a>

## SPathView::FScopedSelectionChangedEvent::GetSelectionSet

Source/Editor/ContentBrowser/Private/SPathView.h, строка 485 · prototype

```
TSet<FName> SPathView::FScopedSelectionChangedEvent::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-1018.md#sym-1017996)

<a id="sym-1018218"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 605 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 605–605

```
605 Возвращает true
```

<a id="sym-1018219"></a>

## SFavoriteAssetTreeItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SPathView.h, строка 611 · function

```
SFavoriteAssetTreeItem::SLATE_BEGIN_ARGS(SFavoriteAssetTreeItem)
```

AST · строки 611–611

```
611 Пустое тело функции.
```

<a id="sym-1018220"></a>

## SFavoriteAssetTreeItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SPathView.h, строка 612 · prototype

```
SFavoriteAssetTreeItem::SLATE_ARGUMENT(SAssetTreeItem::FArguments,Parent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1018221"></a>

## SFavoriteAssetTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SPathView.h, строка 619 · prototype

```
FText SFavoriteAssetTreeItem::GetNameText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018096)

Комментарий исходника

```
~ Begin SAssetTreeItem
```

<a id="sym-1018222"></a>

## SFavoriteAssetTreeItem::GetToolTipText

Source/Editor/ContentBrowser/Private/SPathView.h, строка 620 · prototype

```
FText SFavoriteAssetTreeItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018097)

<a id="sym-1018223"></a>

## SFavoriteAssetTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SPathView.h, строка 624 · prototype

```
void SFavoriteAssetTreeItem::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018098)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1018224"></a>

## SFavoriteAssetTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SPathView.h, строка 625 · prototype

```
void SFavoriteAssetTreeItem::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018099)

<a id="sym-1018225"></a>

## SFavoriteAssetTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SPathView.h, строка 626 · prototype

```
FReply SFavoriteAssetTreeItem::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018100)

<a id="sym-1018226"></a>

## SFavoriteAssetTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SPathView.h, строка 627 · prototype

```
FReply SFavoriteAssetTreeItem::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018101)

<a id="sym-1018227"></a>

## SFavoriteAssetTreeItem::OnFavoriteUpdated

Source/Editor/ContentBrowser/Private/SPathView.h, строка 630 · prototype

```
void SFavoriteAssetTreeItem::OnFavoriteUpdated(const FContentBrowserItemPath & InItemPath,bool bInAdded)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018102)

<a id="sym-1018228"></a>

## SFavoriteAssetTreeItem::UpdateItem

Source/Editor/ContentBrowser/Private/SPathView.h, строка 631 · prototype

```
void SFavoriteAssetTreeItem::UpdateItem(const FContentBrowserItemPath & InPath)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018103)

<a id="sym-1018229"></a>

## SFavoriteAssetTreeItem::GetFavoriteMoveOperation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 635 · prototype

```
TSharedPtr<FContentBrowserDataDragDropOp> SFavoriteAssetTreeItem::GetFavoriteMoveOperation(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018105)

Комментарий исходника

```
Retrieves only drag operation that favorites view will handle
```

<a id="sym-1018230"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 644 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 644–644

```
644 Возвращает true
```

<a id="sym-1018231"></a>

## SFavoritePathView::SFavoritePathView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 653 · prototype

```
SFavoritePathView::SFavoritePathView()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018106)

<a id="sym-1018232"></a>

## SFavoritePathView::Construct

Source/Editor/ContentBrowser/Private/SPathView.h, строка 657 · prototype

```
void SFavoritePathView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018093)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1018233"></a>

## SFavoritePathView::Populate

Source/Editor/ContentBrowser/Private/SPathView.h, строка 659 · prototype

```
void SFavoritePathView::Populate(const bool bIsRefreshingFilter=false)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018108)

<a id="sym-1018234"></a>

## SFavoritePathView::LoadSettings

Source/Editor/ContentBrowser/Private/SPathView.h, строка 662 · prototype

```
void SFavoritePathView::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018109)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-1018235"></a>

## SFavoritePathView::OnDragEnter

Source/Editor/ContentBrowser/Private/SPathView.h, строка 665 · prototype

```
void SFavoritePathView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018111)

Комментарий исходника

```
Validate that the drop operation is valid for the favorites. Accept FAssetDragDropOp objects with folders only.
```

<a id="sym-1018236"></a>

## SFavoritePathView::OnDragLeave

Source/Editor/ContentBrowser/Private/SPathView.h, строка 668 · prototype

```
void SFavoritePathView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018112)

Комментарий исходника

```
Restore any cursor overrides, in case once was set for invalid drop in OnDragEnter.
```

<a id="sym-1018237"></a>

## SFavoritePathView::OnDrop

Source/Editor/ContentBrowser/Private/SPathView.h, строка 671 · prototype

```
FReply SFavoritePathView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018113)

Комментарий исходника

```
Detect if a folder was dropped in the favorites view and add that folder (or folders) to favorites
```

<a id="sym-1018238"></a>

## SFavoritePathView::FixupFavoritesFromExternalChange

Source/Editor/ContentBrowser/Private/SPathView.h, строка 674 · prototype

```
void SFavoritePathView::FixupFavoritesFromExternalChange(TArrayView<const AssetViewUtils::FMovedContentFolder> MovedFolders)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018123)

Комментарий исходника

```
Updates favorites based on an external change.
```

<a id="sym-1018239"></a>

## SFavoritePathView::DECLARE_DELEGATE_ThreeParams

Source/Editor/ContentBrowser/Private/SPathView.h, строка 676 · prototype

```
SFavoritePathView::DECLARE_DELEGATE_ThreeParams(FOnFolderFavoriteUpdated,const TArray<FString> &,const FString &,EItemDropZone)
```

Явное объявление · строки 676–676

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFolderFavoriteUpdated,const TArray<FString> &,const FString &,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1018240"></a>

## SFavoritePathView::ShouldDoJustInTimePopulation

Source/Editor/ContentBrowser/Private/SPathView.h, строка 680 · function

```
bool SFavoritePathView::ShouldDoJustInTimePopulation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 680–683

```
682 Возвращает false
```

<a id="sym-1018241"></a>

## SFavoritePathView::GenerateTreeRow

Source/Editor/ContentBrowser/Private/SPathView.h, строка 686 · prototype

```
TSharedRef<ITableRow> SFavoritePathView::GenerateTreeRow(TSharedPtr<FTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018115)

<a id="sym-1018242"></a>

## SFavoritePathView::OnFolderCanAcceptDrop

Source/Editor/ContentBrowser/Private/SPathView.h, строка 689 · prototype

```
TOptional<EItemDropZone> SFavoritePathView::OnFolderCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018116)

Комментарий исходника

```
Handler for tree view to accept drop
```

<a id="sym-1018243"></a>

## SFavoritePathView::OnFolderAcceptDrop

Source/Editor/ContentBrowser/Private/SPathView.h, строка 692 · prototype

```
FReply SFavoritePathView::OnFolderAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018118)

Комментарий исходника

```
Handler for tree view when dropping items
```

<a id="sym-1018244"></a>

## SFavoritePathView::OnFavoriteAdded

Source/Editor/ContentBrowser/Private/SPathView.h, строка 694 · prototype

```
void SFavoritePathView::OnFavoriteAdded(const FContentBrowserItemPath & ChangedItem,bool bAdded)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018119)

<a id="sym-1018245"></a>

## SFavoritePathView::HandleItemDataUpdated

Source/Editor/ContentBrowser/Private/SPathView.h, строка 697 · prototype

```
void SFavoritePathView::HandleItemDataUpdated(TArrayView<const FContentBrowserItemDataUpdate> InUpdatedItems)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018120)

Комментарий исходника

```
Handles updating the view when content items are changed
```

<a id="sym-1018246"></a>

## SFavoritePathView::ConfigureTreeView

Source/Editor/ContentBrowser/Private/SPathView.h, строка 699 · prototype

```
void SFavoritePathView::ConfigureTreeView(STreeView<TSharedPtr<FTreeItem>>::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018094)

<a id="sym-1018247"></a>

## SFavoritePathView::GetContentBrowserDragDropOpFromEvent

Source/Editor/ContentBrowser/Private/SPathView.h, строка 702 · prototype

```
TSharedPtr<FContentBrowserDataDragDropOp> SFavoritePathView::GetContentBrowserDragDropOpFromEvent(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018110)

Комментарий исходника

```
Returns an FContentBrowserDataDragDropOp object but only if it qualifies as a proper droppable content browser drag drop op
```

<a id="sym-1018248"></a>

## SRenameEditableTextBox::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 15 · function

```
SRenameEditableTextBox::SLATE_BEGIN_ARGS(SRenameEditableTextBox)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1018249"></a>

## SRenameEditableTextBox::SLATE_EVENT

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 18 · function

```
SRenameEditableTextBox::SLATE_EVENT(FOnTextCommitted,OnTextCommitted)
```

Границы Ctags · строки 18–34

```
26 Записывает в OwnerWindow значение InOwnerWindow
27 Записывает в OnRenameCommittedDelegate значение InArgs._OnTextCommitted
29 Вызывает SEditableTextBox::Construct(SEditableTextBox::FArguments() .SelectAllTextWhenFocused(true) .OnVerifyTextChanged(InArgs._OnVerifyTextChanged) .Text(InArgs._InitialText) .OnTextCommitted(this, &SRenameEditableTextBox::OnRenameTextCommitted))
```

<a id="sym-1018250"></a>

## SRenameEditableTextBox::EndRename

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 36 · function

```
void SRenameEditableTextBox::EndRename(bool bForceRename=false)
```

AST · строки 36–43

```
38 Если (!bOnTextCommittedCalled)
40   Записывает в bOnTextCommittedCalled значение true
41   Вызывает OnRenameCommittedDelegate.ExecuteIfBound(GetText(), bForceRename ? ETextCommit::OnEnter : ETextCommit::OnCleared)
```

<a id="sym-1018251"></a>

## SRenameEditableTextBox::OnKeyDown

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 45 · function

```
FReply SRenameEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 45–57

```
47 Если (InKeyEvent.GetKey() == EKeys::Escape)
49   Вызывает EndRename()
50   Если (const TSharedPtr<SWindow>& Window = OwnerWindow.Pin())
52     Вызывает Window->RequestDestroyWindow()
54   Возвращает FReply::Handled()
56 Возвращает SEditableTextBox::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1018252"></a>

## SRenameEditableTextBox::OnRenameTextCommitted

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 60 · function

```
void SRenameEditableTextBox::OnRenameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 60–71

```
62 Если (!bOnTextCommittedCalled)
64   Записывает в bOnTextCommittedCalled значение true
65   Вызывает OnRenameCommittedDelegate.ExecuteIfBound(InText, InCommitType)
66   Если (const TSharedPtr<SWindow>& Window = OwnerWindow.Pin())
68     Вызывает Window->RequestDestroyWindow()
```

<a id="sym-1018253"></a>

## SRenameWindow::Construct

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 84 · function

```
void SRenameWindow::Construct(const FArguments & InArgs)
```

AST · строки 84–125

```
86 Объявляет — float DPIScale = 1.f;
88 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
89 Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
90 Если (MainFrameParentWindow.IsValid())
92   Записывает в DPIScale значение MainFrameParentWindow->GetDPIScaleFactor()
96 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
97 Объявляет — constexpr float RenameWindowMinWidth = 100.f;
98 Объявляет — constexpr float RenameWindowFixedHeight = 30.f;
100 Вызывает SWindow::Construct(SWindow::FArguments() .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .ScreenPosition(InArgs._ScreenPosition * (1.f/DPIScale)) .Type(EWindowType::ToolTip) .LayoutBorder(0) .ActivationPolicy(EWindowActivationPolicy::FirstShown) .bDragAnywhere(false) .CreateTitleBar(false) .FocusWhenFirstShown(true) .MinWidth(RenameWindowMinWidth * AppScale * DPIScale) .MinHeight(RenameWindowFixedHeight * AppScale * DPIScale) .MaxHeight(RenameWindowFixedHeight * AppScale * DPIScale) [ SAssignNew(RenameEditableTextBox, SRenameEditableTextBox, StaticCastSharedRef<SWindow>(AsShared())) .OnVerifyTextChanged(InArgs._OnVerifyTextChanged) .InitialText(InArgs._InitialText) .OnTextCommitted(InArgs._OnTextCommitted) ])
121 Вызывает InArgs._OnBeginTextEdit.ExecuteIfBound(InArgs._InitialText)
123 Вызывает SetWidgetToFocusOnActivate(RenameEditableTextBox)
124 Вызывает GetOnWindowDeactivatedEvent().AddSP(this, &SRenameWindow::DeactivateWindow)
```

<a id="sym-1018254"></a>

## SRenameWindow::DeactivateWindow

Source/Editor/ContentBrowser/Private/SRenameWindow.cpp, строка 127 · function

```
void SRenameWindow::DeactivateWindow()
```

AST · строки 127–138

```
129 Вызывает GetOnWindowDeactivatedEvent().RemoveAll(this)
131 Если (RenameEditableTextBox.IsValid())
135   Вызывает RenameEditableTextBox->EndRename(true)
137 Вызывает RequestDestroyWindow()
```

<a id="sym-1018255"></a>

## SRenameWindow::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SRenameWindow.h, строка 15 · function

```
SRenameWindow::SLATE_BEGIN_ARGS(SRenameWindow)
```

AST · строки 15–21

```
16 Инициализирует — : _ScreenPosition(FVector2D(0.f, 0.f)) , _OnTextCommitted() , _OnVerifyTextChanged() , _OnBeginTextEdit() , _InitialText()
21 Пустое тело функции.
```

<a id="sym-1018256"></a>

## SRenameWindow::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SRenameWindow.h, строка 23 · prototype

```
SRenameWindow::SLATE_ARGUMENT(UE::Slate::FDeprecateVector2DParameter,ScreenPosition)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1018257"></a>

## SRenameWindow::DeactivateWindow

Source/Editor/ContentBrowser/Private/SRenameWindow.h, строка 38 · prototype

```
void SRenameWindow::DeactivateWindow()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018254)

<a id="sym-1018258"></a>

## SThumbnailEditModeTools::Construct

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 49 · function

```
void SThumbnailEditModeTools::Construct(const FArguments & InArgs,const TSharedPtr<FAssetThumbnail> & InAssetThumbnail)
```

AST · строки 49–96

```
51 Записывает в AssetThumbnail значение InAssetThumbnail
52 Записывает в bModifiedThumbnailWhileDragging значение false
53 Записывает в DragStartLocation значение FIntPoint(ForceInitToZero)
54 Записывает в bInSmallView значение InArgs._SmallView
56 Операция — ChildSlot [ SNew(SHorizontalBox) // Primitive tools +SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(1.f) [ SNew(SButton) .Visibility(this, &SThumbnailEditModeTools::GetPrimitiveToolsVisibility) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SThumbnailEditModeTools::ChangePrimitive) .ToolTipText(LOCTEXT("CyclePrimitiveThumbnailShapes", "Cycle through primitive shape for this thumbnail")) .Content() [ SNew(SImage).Image(this, &SThumbnailEditModeTools::GetCurrentPrimitiveBrush) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(1.f) [ SNew(SButton) .Visibility(this, &SThumbnailEditModeTools::GetPrimitiveToolsResetToDefaultVisibility) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SThumbnailEditModeTools::ResetToDefault) .ToolTipText(LOCTEXT("ResetThumbnailToDefault", "Resets thumbnail to the default")) .Content() [ SNew(SImage) .Image(UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetBrush("ContentBrowser.ResetPrimitiveToDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1018259"></a>

## SThumbnailEditModeTools::GetPrimitiveToolsVisibility

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 98 · function

```
EVisibility SThumbnailEditModeTools::GetPrimitiveToolsVisibility() const
```

AST · строки 98–102

```
100 Объявляет — const bool bIsVisible = !bInSmallView && (GetSceneThumbnailInfo() != nullptr);
101 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1018260"></a>

## SThumbnailEditModeTools::GetPrimitiveToolsResetToDefaultVisibility

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 104 · function

```
EVisibility SThumbnailEditModeTools::GetPrimitiveToolsResetToDefaultVisibility() const
```

AST · строки 104–115

```
106 Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo();
108 Объявляет — EVisibility ResetToDefaultVisibility = EVisibility::Collapsed;
109 Если (ThumbnailInfo)
111   Записывает в ResetToDefaultVisibility значение ThumbnailInfo && ThumbnailInfo->DiffersFromDefault() ? EVisibility::Visible : EVisibility::Collapsed
114 Возвращает ResetToDefaultVisibility
```

<a id="sym-1018261"></a>

## SThumbnailEditModeTools::GetCurrentPrimitiveBrush

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 117 · function

```
const FSlateBrush * SThumbnailEditModeTools::GetCurrentPrimitiveBrush() const
```

AST · строки 117–140

```
119 Объявляет — const FSlateStyleSet& ContentBrowserStyle = UE::ContentBrowser::Private::FContentBrowserStyle::Get();
121 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = GetSceneThumbnailInfoWithPrimitive();
122 Если ( ThumbnailInfo )
125   Объявляет — EThumbnailPrimType PrimType = ThumbnailInfo->bUserModifiedShape ? ThumbnailInfo->PrimitiveType.GetValue() : (EThumbnailPrimType)ThumbnailInfo->DefaultPrimitiveType.Get(EThumbnailPrimType::TPT_Sphere);
126   Выбор ветви — switch (PrimType)
128     Ветка TPT_None
128       Возвращает ContentBrowserStyle.GetBrush("ContentBrowser.PrimitiveCustom")
129     Ветка TPT_Sphere
129       Возвращает ContentBrowserStyle.GetBrush("ContentBrowser.PrimitiveSphere")
130     Ветка TPT_Cube
130       Возвращает ContentBrowserStyle.GetBrush("ContentBrowser.PrimitiveCube")
131     Ветка TPT_Cylinder
131       Возвращает ContentBrowserStyle.GetBrush("ContentBrowser.PrimitiveCylinder")
132     Ветка TPT_Plane
133     Ветка default
135       Выходит из ближайшего цикла или switch — break;
139 Возвращает ContentBrowserStyle.GetBrush( "ContentBrowser.PrimitivePlane" )
```

<a id="sym-1018262"></a>

## SThumbnailEditModeTools::ChangePrimitive

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 142 · function

```
FReply SThumbnailEditModeTools::ChangePrimitive()
```

AST · строки 142–172

```
144 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = GetSceneThumbnailInfoWithPrimitive();
145 Если ( ThumbnailInfo )
147   Объявляет — uint8 PrimitiveIdx = ThumbnailInfo->PrimitiveType.GetIntValue() + 1;
148   Если ( PrimitiveIdx >= TPT_MAX )
150     Если ( ThumbnailInfo->PreviewMesh.IsValid() )
152       Записывает в PrimitiveIdx значение TPT_None
154     Иначе
156       Записывает в PrimitiveIdx значение TPT_None + 1
160   Записывает в ThumbnailInfo->PrimitiveType значение TEnumAsByte<EThumbnailPrimType>(PrimitiveIdx)
161   Записывает в ThumbnailInfo->bUserModifiedShape значение true
163   Если ( AssetThumbnail.IsValid() )
165     Вызывает AssetThumbnail.Pin()->RefreshThumbnail()
168   Вызывает ThumbnailInfo->MarkPackageDirty()
171 Возвращает FReply::Handled()
```

<a id="sym-1018263"></a>

## SThumbnailEditModeTools::ResetToDefault

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 174 · function

```
FReply SThumbnailEditModeTools::ResetToDefault()
```

AST · строки 174–191

```
176 Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo();
177 Если (ThumbnailInfo)
179   Вызывает ThumbnailInfo->ResetToDefault()
181   Если (AssetThumbnail.IsValid())
183     Вызывает AssetThumbnail.Pin()->RefreshThumbnail()
186   Вызывает ThumbnailInfo->MarkPackageDirty()
190 Возвращает FReply::Handled()
```

<a id="sym-1018264"></a>

## SThumbnailEditModeTools::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 193 · function

```
FReply SThumbnailEditModeTools::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 193–223

```
195 Если ( AssetThumbnail.IsValid() && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.GetEffectingButton() == EKeys::RightMouseButton) )
200   Объявляет — const FAssetData& AssetData = AssetThumbnail.Pin()->GetAssetData();
203   Объявляет — UObject* Asset = AssetData.GetAsset();
205   Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo();
206   Если ( ThumbnailInfo )
208     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Asset);
209     Если (RenderInfo != nullptr && RenderInfo->Renderer != nullptr)
211       Записывает в bModifiedThumbnailWhileDragging значение false
212       Записывает в DragStartLocation значение FIntPoint(FMath::TruncToInt32(MouseEvent.GetScreenSpacePosition().X), FMath::TruncToInt32(MouseEvent.GetScreenSpacePosition().Y))
214       Возвращает FReply::Handled().CaptureMouse(AsShared()).UseHighPrecisionMouseMovement(AsShared()).PreventThrottling()
219   Возвращает FReply::Handled()
222 Возвращает FReply::Unhandled()
```

<a id="sym-1018265"></a>

## SThumbnailEditModeTools::OnMouseButtonUp

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 225 · function

```
FReply SThumbnailEditModeTools::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 225–244

```
227 Если ( HasMouseCapture() )
229   Если ( bModifiedThumbnailWhileDragging )
231     Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo();
232     Если ( ThumbnailInfo )
234       Вызывает ThumbnailInfo->MarkPackageDirty()
237     Записывает в bModifiedThumbnailWhileDragging значение false
240   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(DragStartLocation)
243 Возвращает FReply::Unhandled()
```

<a id="sym-1018266"></a>

## SThumbnailEditModeTools::OnMouseMove

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 246 · function

```
FReply SThumbnailEditModeTools::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 246–303

```
248 Если ( HasMouseCapture() )
250   Если ( !MouseEvent.GetCursorDelta().IsZero() )
252     Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo();
253     Если ( ThumbnailInfo )
255       Объявляет — const bool bLeftMouse = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
256       Объявляет — const bool bRightMouse = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
258       Если ( bLeftMouse )
260         Обновляет ThumbnailInfo->OrbitYaw операцией += с -MouseEvent.GetCursorDelta().X
261         Обновляет ThumbnailInfo->OrbitPitch операцией += с -MouseEvent.GetCursorDelta().Y
264         Если ( ThumbnailInfo->OrbitYaw > 180 )
266           Обновляет ThumbnailInfo->OrbitYaw операцией -= с 360
268         Иначе
268           Если ( ThumbnailInfo->OrbitYaw < -180 )
270             Обновляет ThumbnailInfo->OrbitYaw операцией += с 360
273         Если ( ThumbnailInfo->OrbitPitch > 90 )
275           Записывает в ThumbnailInfo->OrbitPitch значение 90
277         Иначе
277           Если ( ThumbnailInfo->OrbitPitch < -90 )
279             Записывает в ThumbnailInfo->OrbitPitch значение -90
282       Иначе
282         Если ( bRightMouse )
285           Обновляет ThumbnailInfo->OrbitZoom операцией += с MouseEvent.GetCursorDelta().Y
289       Записывает в bModifiedThumbnailWhileDragging значение true
294   Если ( AssetThumbnail.IsValid() )
296     Вызывает AssetThumbnail.Pin()->RefreshThumbnail()
299   Возвращает FReply::Handled().PreventThrottling()
302 Возвращает FReply::Unhandled()
```

<a id="sym-1018267"></a>

## SThumbnailEditModeTools::OnCursorQuery

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 305 · function

```
FCursorReply SThumbnailEditModeTools::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 305–310

```
307 Возвращает HasMouseCapture() ? FCursorReply::Cursor( EMouseCursor::None ) : FCursorReply::Cursor( EMouseCursor::Default )
```

<a id="sym-1018268"></a>

## SThumbnailEditModeTools::GetSceneThumbnailInfo

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 312 · function

```
USceneThumbnailInfo * SThumbnailEditModeTools::GetSceneThumbnailInfo() const
```

AST · строки 312–334

```
314 Объявляет — USceneThumbnailInfo* SceneThumbnailInfo = SceneThumbnailInfoPtr.Get();
316 Если (!SceneThumbnailInfo)
318   Если ( AssetThumbnail.IsValid() )
320     Если ( UObject* Asset = AssetThumbnail.Pin()->GetAsset() )
322       Объявляет — static const FName AssetToolsName("AssetTools");
323       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(AssetToolsName);
324       Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass( Asset->GetClass() );
325       Если ( AssetTypeActions.IsValid() )
327         Записывает в SceneThumbnailInfo значение Cast<USceneThumbnailInfo>(AssetTypeActions.Pin()->GetThumbnailInfo(Asset))
333 Возвращает SceneThumbnailInfo
```

<a id="sym-1018269"></a>

## SThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.cpp, строка 336 · function

```
USceneThumbnailInfoWithPrimitive * SThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive() const
```

AST · строки 336–339

```
338 Возвращает Cast<USceneThumbnailInfoWithPrimitive>( GetSceneThumbnailInfo() )
```

<a id="sym-1018270"></a>

## SThumbnailEditModeTools::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 27 · function

```
SThumbnailEditModeTools::SLATE_BEGIN_ARGS(SThumbnailEditModeTools)
```

AST · строки 27–29

```
28 Инициализирует — : _SmallView(false)
29 Пустое тело функции.
```

<a id="sym-1018271"></a>

## SThumbnailEditModeTools::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 31 · prototype

```
SThumbnailEditModeTools::SLATE_ARGUMENT(bool,SmallView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1018272"></a>

## SThumbnailEditModeTools::OnMouseButtonDown

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 39 · prototype

```
FReply SThumbnailEditModeTools::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018264)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1018273"></a>

## SThumbnailEditModeTools::OnMouseButtonUp

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 40 · prototype

```
FReply SThumbnailEditModeTools::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018265)

<a id="sym-1018274"></a>

## SThumbnailEditModeTools::OnMouseMove

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 41 · prototype

```
FReply SThumbnailEditModeTools::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018266)

<a id="sym-1018275"></a>

## SThumbnailEditModeTools::OnCursorQuery

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 42 · prototype

```
FCursorReply SThumbnailEditModeTools::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018267)

<a id="sym-1018276"></a>

## SThumbnailEditModeTools::GetPrimitiveToolsVisibility

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 46 · prototype

```
EVisibility SThumbnailEditModeTools::GetPrimitiveToolsVisibility() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018259)

Комментарий исходника

```
Gets the visibility for the primitives toolbar
```

<a id="sym-1018277"></a>

## SThumbnailEditModeTools::GetPrimitiveToolsResetToDefaultVisibility

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 49 · prototype

```
EVisibility SThumbnailEditModeTools::GetPrimitiveToolsResetToDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018260)

Комментарий исходника

```
Gets the visibility for the the thumbnail reset to default button
```

<a id="sym-1018278"></a>

## SThumbnailEditModeTools::GetCurrentPrimitiveBrush

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 52 · prototype

```
const FSlateBrush * SThumbnailEditModeTools::GetCurrentPrimitiveBrush() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018261)

Комментарий исходника

```
Gets the brush used to display the currently used primitive
```

<a id="sym-1018279"></a>

## SThumbnailEditModeTools::ChangePrimitive

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 55 · prototype

```
FReply SThumbnailEditModeTools::ChangePrimitive()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018262)

Комментарий исходника

```
Sets the primitive type for the supplied thumbnail, if possible
```

<a id="sym-1018280"></a>

## SThumbnailEditModeTools::ResetToDefault

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 58 · prototype

```
FReply SThumbnailEditModeTools::ResetToDefault()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018263)

Комментарий исходника

```
Resets the primitive to default
```

<a id="sym-1018281"></a>

## SThumbnailEditModeTools::GetSceneThumbnailInfo

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 61 · prototype

```
USceneThumbnailInfo * SThumbnailEditModeTools::GetSceneThumbnailInfo() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018268)

Комментарий исходника

```
Helper accessors for ThumbnailInfo objects
```

<a id="sym-1018282"></a>

## SThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 62 · prototype

```
USceneThumbnailInfoWithPrimitive * SThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018269)

<a id="sym-1018283"></a>

## SThumbnailEditModeTools::GetDefaultThumbnailType

Source/Editor/ContentBrowser/Private/SThumbnailEditModeTools.h, строка 64 · prototype

```
EThumbnailPrimType SThumbnailEditModeTools::GetDefaultThumbnailType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1018284"></a>

## FSourcesSearch::Initialize

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 11 · function

```
void FSourcesSearch::Initialize()
```

AST · строки 11–16

```
13 Записывает в SearchBox значение SNew(SSearchBox) .OnTextChanged(this, &FSourcesSearch::OnSearchBoxTextChanged) .OnTextCommitted(this, &FSourcesSearch::OnSearchBoxTextCommitted)
```

<a id="sym-1018285"></a>

## FSourcesSearch::ClearSearch

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 18 · function

```
void FSourcesSearch::ClearSearch()
```

AST · строки 18–28

```
20 Если (!SearchBox->GetText().IsEmpty())
22   Если (SearchBox->HasKeyboardFocus())
24     Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
26   Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-1018286"></a>

## FSourcesSearch::SetHintText

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 30 · function

```
void FSourcesSearch::SetHintText(const TAttribute<FText> & InHintText)
```

Передаёт управление SearchBox->SetHintText с аргументами InHintText. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает SearchBox->SetHintText(InHintText)
```

<a id="sym-1018287"></a>

## FSourcesSearch::GetWidget

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 35 · function

```
TSharedRef<SSearchBox> FSourcesSearch::GetWidget() const
```

Возвращает результат SearchBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-1018288"></a>

## FSourcesSearch::OnSearchBoxTextChanged

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 40 · function

```
void FSourcesSearch::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 40–62

```
42 Объявляет — TArray<FText> SearchErrors;
43 Вызывает OnSearchChangedDelegate.Broadcast(InSearchText, SearchErrors)
45 Если (SearchErrors.Num() == 0)
47   Вызывает SearchBox->SetError(FText::GetEmpty())
49 Иначе
49   Если (SearchErrors.Num() == 1)
51     Вызывает SearchBox->SetError(SearchErrors[0])
53   Иначе
55     Объявляет — FTextBuilder CombinedError;
56     Перебор — for (const FText& SearchError : SearchErrors)
58       Вызывает CombinedError.AppendLine(SearchError)
60     Вызывает SearchBox->SetError(CombinedError.ToText())
```

<a id="sym-1018289"></a>

## FSourcesSearch::OnSearchBoxTextCommitted

Source/Editor/ContentBrowser/Private/SourcesSearch.cpp, строка 64 · function

```
void FSourcesSearch::OnSearchBoxTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

AST · строки 64–72

```
66 Если (InCommitType == ETextCommit::OnCleared)
69   Вызывает ClearSearch()
70   Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
```

<a id="sym-1018290"></a>

## FSourcesSearch::Initialize

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 19 · prototype

```
void FSourcesSearch::Initialize()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018284)

Комментарий исходника

```
Initialize the search widget
```

<a id="sym-1018291"></a>

## FSourcesSearch::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 22 · prototype

```
FSourcesSearch::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSearchChanged,const FText &,TArray<FText> &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSearchChanged,const FText &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018292"></a>

## FSourcesSearch::OnSearchChanged

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 23 · function

```
FOnSearchChanged & FSourcesSearch::OnSearchChanged()
```

Границы Ctags · строки 23–26

```
25 Возвращает OnSearchChangedDelegate
```

<a id="sym-1018293"></a>

## FSourcesSearch::ClearSearch

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 29 · prototype

```
void FSourcesSearch::ClearSearch()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018285)

Комментарий исходника

```
Clear the current search text
```

<a id="sym-1018294"></a>

## FSourcesSearch::SetHintText

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 32 · prototype

```
void FSourcesSearch::SetHintText(const TAttribute<FText> & InHintText)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018286)

Комментарий исходника

```
Set the active hint text for the underlying search widget
```

<a id="sym-1018295"></a>

## FSourcesSearch::GetWidget

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 35 · prototype

```
TSharedRef<SSearchBox> FSourcesSearch::GetWidget() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018287)

Комментарий исходника

```
Get the underlying search widget
```

<a id="sym-1018296"></a>

## FSourcesSearch::OnSearchBoxTextChanged

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 39 · prototype

```
void FSourcesSearch::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018288)

Комментарий исходника

```
Handler for when search term changes
```

<a id="sym-1018297"></a>

## FSourcesSearch::OnSearchBoxTextCommitted

Source/Editor/ContentBrowser/Private/SourcesSearch.h, строка 42 · prototype

```
void FSourcesSearch::OnSearchBoxTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018289)

Комментарий исходника

```
Handler for when search term is committed
```

<a id="sym-1018298"></a>

## FAssetTreeItemBrushes::FAssetTreeItemBrushes

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 61 · function

```
FAssetTreeItemBrushes::FAssetTreeItemBrushes()
```

AST · строки 61–75

```
63 Объявляет — const FSlateStyleSet& ContentBrowserStyle = UE::ContentBrowser::Private::FContentBrowserStyle::Get();
65 Записывает в FolderOpenBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderOpen")
66 Записывает в FolderClosedBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderClosed")
67 Записывает в FolderOpenVirtualBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderOpenVirtual")
68 Записывает в FolderClosedVirtualBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderClosedVirtual")
69 Записывает в FolderOpenCodeBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderOpenCode")
70 Записывает в FolderClosedCodeBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderClosedCode")
71 Записывает в FolderOpenDeveloperBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderOpenDeveloper")
72 Записывает в FolderClosedDeveloperBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderClosedDeveloper")
73 Записывает в FolderOpenPluginRootBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderOpenPluginRoot")
74 Записывает в FolderClosedPluginRootBrush значение ContentBrowserStyle.GetBrush("ContentBrowser.AssetTreeFolderClosedPluginRoot")
```

<a id="sym-1018299"></a>

## FAssetTreeItemBrushes::Get

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 77 · function

```
FAssetTreeItemBrushes & FAssetTreeItemBrushes::Get()
```

Границы Ctags · строки 77–81

```
79 Объявляет — static FAssetTreeItemBrushes Instance;
80 Возвращает Instance
```

<a id="sym-1018300"></a>

## SAssetTreeItem::Construct

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 90 · function

```
void SAssetTreeItem::Construct(const FArguments & InArgs)
```

AST · строки 90–184

```
92 Записывает в TreeItem значение InArgs._TreeItem
93 Записывает в OnNameChanged значение InArgs._OnNameChanged
94 Записывает в OnVerifyNameChanged значение InArgs._OnVerifyNameChanged
95 Записывает в IsItemExpanded значение InArgs._IsItemExpanded
96 Записывает в bDraggedOver значение false
98 Записывает в IsSelected значение InArgs._IsSelected
100 Записывает в FolderType значение EFolderType::Normal
101 Объявляет — const FContentBrowserItem& Item = InArgs._TreeItem->GetItem();
102 Если (ContentBrowserUtils::IsItemDeveloperContent(Item))
104   Записывает в FolderType значение EFolderType::Developer
106 Иначе
106   Если (EnumHasAnyFlags(Item.GetItemCategory(), EContentBrowserItemFlags::Category_Class))
108     Записывает в FolderType значение EFolderType::Code
110   Иначе
112     Если (ContentBrowserUtils::ShouldShowPluginFolderIcon() && Item.IsInPlugin())
114       Объявляет — TSharedPtr<FTreeItem> Parent = InArgs._TreeItem->GetParent();
115       Если (!Parent.IsValid() || !Parent->GetItem().IsInPlugin())
117         Записывает в FolderType значение EFolderType::PluginRoot
119       Иначе
121         Записывает в FolderType значение EFolderType::Normal
124     Иначе
124       Если (ContentBrowserUtils::ShouldShowCustomVirtualFolderIcon())
126         Объявляет — FContentBrowserItemDataAttributeValue VirtualAttributeValue = Item.GetItemAttribute(ContentBrowserItemAttributes::ItemIsCustomVirtualFolder);
127         Если (VirtualAttributeValue.IsValid() && VirtualAttributeValue.GetValue<bool>())
129           Записывает в FolderType значение EFolderType::CustomVirtual
134 Объявляет — bool bIsRoot = !InArgs._TreeItem->GetParent().IsValid();
136 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SAssetTreeItem::GetBorderImage) .Padding( FMargin( 0, bIsRoot ? 3 : 0, 0, 0 ) ) // For root items in the tree, give them a little breathing room on the top [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) [ // Folder Icon SNew(SImage) .Image(this, &SAssetTreeItem::GetFolderIcon) .ColorAndOpacity(this, &SAssetTreeItem::GetFolderColor) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineRenameWidget, SInlineEditableTextBlock) .Text(this, &SAssetTreeItem::GetNameText) .ToolTipText(this, &SAssetTreeItem::GetToolTipText) .Font( InArgs._FontOverride.IsSet() ? InArgs._FontOverride : UE::ContentBrowser::Private::FContentBrowserStyle::Get().GetFontStyle(bIsRoot ? "ContentBrowser.SourceTreeRootItemFont" : "ContentBrowser.SourceTreeItemFont") ) .HighlightText( InArgs._HighlightText ) .OnTextCommitted(this, &SAssetTreeItem::HandleNameCommitted) .OnVerifyTextChanged(this, &SAssetTreeItem::VerifyNameChanged) .IsSelected( InArgs._IsSelected ) .IsReadOnly( this, &SAssetTreeItem::IsReadOnly ) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ GenerateStateIcons() ] ] ]
177 Если ( InlineRenameWidget.IsValid() )
179   Если ( const TSharedPtr<FTreeItem> TreeItemPtr = TreeItem.Pin() )
181     Записывает в EnterEditingModeDelegateHandle значение TreeItemPtr->OnRenameRequested().AddSP( InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode )
```

<a id="sym-1018301"></a>

## SAssetTreeItem::GenerateStateIcons

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 186 · function

```
TSharedRef<SWidget> SAssetTreeItem::GenerateStateIcons()
```

AST · строки 186–224

```
188 Объявляет — TSharedRef<SBox> ContainingBox = SNew(SBox);
189 Объявляет — TSharedPtr<SHorizontalBox> HorizonalBox;
190 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
191 Если (const TSharedPtr<FTreeItem> TreeItemPinned = TreeItem.Pin())
193   Объявляет — const FContentBrowserItem& ContentBrowserItem = TreeItemPinned->GetItem();
194   Перебор — for(const FPathViewStateIconGenerator& Generator: ContentBrowserModule.GetAllPathViewStateIconGenerators())
196     Если (Generator.IsBound())
198       Если (TSharedPtr<SWidget> IconWidget = Generator.Execute(ContentBrowserItem))
200         Если (!HorizonalBox)
202           Записывает в HorizonalBox значение SNew(SHorizontalBox)
205         Операция — HorizonalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ IconWidget.ToSharedRef() ]
217   Если (HorizonalBox)
219     Вызывает ContainingBox->SetContent(HorizonalBox.ToSharedRef())
220     Вызывает ContainingBox->SetPadding(FMargin(2, 0, 4, 0))
223 Возвращает ContainingBox
```

<a id="sym-1018302"></a>

## SAssetTreeItem::~SAssetTreeItem

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 226 · function

```
SAssetTreeItem::~SAssetTreeItem()
```

AST · строки 226–235

```
228 Если ( InlineRenameWidget.IsValid() )
230   Если ( const TSharedPtr<FTreeItem> TreeItemPtr = TreeItem.Pin() )
232     Вызывает TreeItemPtr->OnRenameRequested().Remove( EnterEditingModeDelegateHandle )
```

<a id="sym-1018303"></a>

## SAssetTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 237 · function

```
void SAssetTreeItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 237–241

```
239 Объявляет — TSharedPtr<FTreeItem> TreeItemPinned = TreeItem.Pin();
240 Записывает в bDraggedOver значение TreeItemPinned && DragDropHandler::HandleDragEnterItem(TreeItemPinned->GetItem(), DragDropEvent)
```

<a id="sym-1018304"></a>

## SAssetTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 243 · function

```
void SAssetTreeItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 243–250

```
245 Если (TSharedPtr<FTreeItem> TreeItemPinned = TreeItem.Pin())
247   Вызывает DragDropHandler::HandleDragLeaveItem(TreeItemPinned->GetItem(), DragDropEvent)
249 Записывает в bDraggedOver значение false
```

<a id="sym-1018305"></a>

## SAssetTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 252 · function

```
FReply SAssetTreeItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 252–257

```
254 Объявляет — TSharedPtr<FTreeItem> TreeItemPinned = TreeItem.Pin();
255 Записывает в bDraggedOver значение TreeItemPinned && DragDropHandler::HandleDragOverItem(TreeItemPinned->GetItem(), DragDropEvent)
256 Возвращает (bDraggedOver) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1018306"></a>

## SAssetTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 259 · function

```
FReply SAssetTreeItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 259–276

```
261 Объявляет — TSharedPtr<FTreeItem> TreeItemPinned = TreeItem.Pin();
262 Если (TreeItemPinned && DragDropHandler::HandleDragDropOnItem(TreeItemPinned->GetItem(), DragDropEvent, AsShared()))
264   Записывает в bDraggedOver значение false
265   Возвращает FReply::Handled()
268 Если (bDraggedOver)
271   Записывает в bDraggedOver значение false
272   Возвращает FReply::Handled()
275 Возвращает FReply::Unhandled()
```

<a id="sym-1018307"></a>

## SAssetTreeItem::VerifyNameChanged

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 278 · function

```
bool SAssetTreeItem::VerifyNameChanged(const FText & InName,FText & OutError) const
```

AST · строки 278–289

```
280 Если ( TSharedPtr<FTreeItem> TreeItemPtr = TreeItem.Pin() )
282   Если (OnVerifyNameChanged.IsBound())
284     Возвращает OnVerifyNameChanged.Execute(TreeItemPtr, InName.ToString(), OutError)
288 Возвращает true
```

<a id="sym-1018308"></a>

## SAssetTreeItem::HandleNameCommitted

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 291 · function

```
void SAssetTreeItem::HandleNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 291–307

```
293 Если ( const TSharedPtr<FTreeItem> TreeItemPtr = TreeItem.Pin() )
295   Если ( TreeItemPtr->IsNamingFolder() )
297     Вызывает TreeItemPtr->SetNamingFolder(false)
299     Объявляет — const FGeometry LastGeometry = GetTickSpaceGeometry();
300     Объявляет — FVector2D MessageLoc;
301     Записывает в MessageLoc.X значение LastGeometry.AbsolutePosition.X
302     Записывает в MessageLoc.Y значение LastGeometry.AbsolutePosition.Y + LastGeometry.Size.Y * LastGeometry.Scale
304     Вызывает OnNameChanged.ExecuteIfBound(TreeItemPtr, NewText.ToString(), MessageLoc, CommitInfo)
```

<a id="sym-1018309"></a>

## SAssetTreeItem::IsReadOnly

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 309 · function

```
bool SAssetTreeItem::IsReadOnly() const
```

AST · строки 309–319

```
311 Если ( const TSharedPtr<FTreeItem> TreeItemPtr = TreeItem.Pin() )
313   Возвращает !TreeItemPtr->IsNamingFolder()
315 Иначе
317   Возвращает true
```

<a id="sym-1018310"></a>

## SAssetTreeItem::GetFolderIcon

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 321 · function

```
const FSlateBrush * SAssetTreeItem::GetFolderIcon() const
```

AST · строки 321–355

```
323 Объявляет — const bool bIsItemExpanded = IsItemExpanded.Get(false);
325 Если (TSharedPtr<FTreeItem> TreeItemPin = TreeItem.Pin())
327   Объявляет — FContentBrowserItemDataAttributeValue FolderAttributeValue = TreeItemPin->GetItem().GetItemAttribute(bIsItemExpanded ? ContentBrowserItemAttributes::ItemAssetTreeFolderOpenBrush : ContentBrowserItemAttributes::ItemAssetTreeFolderClosedBrush);
328   Если (FolderAttributeValue.IsValid())
330     Объявляет — FName BrushName = FolderAttributeValue.GetValue<FName>();
332     Объявляет — const FSlateStyleSet& ContentBrowserStyle = UE::ContentBrowser::Private::FContentBrowserStyle::Get();
333     Возвращает ContentBrowserStyle.GetBrush(BrushName)
338 Объявляет — FAssetTreeItemBrushes& Brushes = FAssetTreeItemBrushes::Get();
339 Выбор ветви — switch( FolderType )
341   Ветка EFolderType::Code
342     Возвращает bIsItemExpanded ? Brushes.FolderOpenCodeBrush : Brushes.FolderClosedCodeBrush
344   Ветка EFolderType::Developer
345     Возвращает bIsItemExpanded ? Brushes.FolderOpenDeveloperBrush : Brushes.FolderClosedDeveloperBrush
347   Ветка EFolderType::CustomVirtual
348     Возвращает bIsItemExpanded ? Brushes.FolderOpenVirtualBrush : Brushes.FolderClosedVirtualBrush
349   Ветка EFolderType::PluginRoot
350     Возвращает bIsItemExpanded ? Brushes.FolderOpenPluginRootBrush : Brushes.FolderClosedPluginRootBrush
352   Ветка default
353     Возвращает bIsItemExpanded ? Brushes.FolderOpenBrush : Brushes.FolderClosedBrush
```

<a id="sym-1018311"></a>

## SAssetTreeItem::GetFolderColor

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 357 · function

```
FSlateColor SAssetTreeItem::GetFolderColor() const
```

AST · строки 357–386

```
359 Если (TSharedPtr<FTreeItem> TreeItemPin = TreeItem.Pin())
361   Объявляет — FLinearColor FoundColor;
362   Объявляет — FContentBrowserItemDataAttributeValue ColorAttributeValue = TreeItemPin->GetItem().GetItemAttribute(ContentBrowserItemAttributes::ItemColor);
363   Если (ColorAttributeValue.IsValid())
365     Объявляет — const FString ColorStr = ColorAttributeValue.GetValue<FString>();
367     Объявляет — FLinearColor Color;
368     Если (Color.InitFromString(ColorStr))
370       Записывает в FoundColor значение Color
373   Иначе
375     Объявляет — TOptional<FLinearColor> Color = ContentBrowserUtils::GetPathColor(TreeItemPin->GetItem().GetInvariantPath().ToString());
376     Если (Color.IsSet())
378       Записывает в FoundColor значение Color.GetValue()
382   Возвращает FoundColor
385 Возвращает ContentBrowserUtils::GetDefaultColor()
```

<a id="sym-1018312"></a>

## SAssetTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 388 · function

```
FText SAssetTreeItem::GetNameText() const
```

AST · строки 388–395

```
390 Если (TSharedPtr<FTreeItem> TreeItemPin = TreeItem.Pin())
392   Возвращает TreeItemPin->GetItem().GetDisplayName()
394 Возвращает FText()
```

<a id="sym-1018313"></a>

## SAssetTreeItem::GetToolTipText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 397 · function

```
FText SAssetTreeItem::GetToolTipText() const
```

AST · строки 397–423

```
399 Если (TSharedPtr<FTreeItem> TreeItemPin = TreeItem.Pin())
402   Объявляет — const FContentBrowserItem& Item = TreeItemPin->GetItem();
403   Объявляет — FText PathText = IContentBrowserDataModule::Get().GetSubsystem()->ConvertVirtualPathToDisplay(Item);
404   Если (Item.IsInPlugin())
406     Объявляет — FNameBuilder ItemPath{Item.GetInternalPath()};
407     Объявляет — FStringView PluginName = FPathViews::GetMountPointNameFromPath(ItemPath.ToView());
408     Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
410       Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
411       Если (!Descriptor.Description.IsEmpty())
413         Возвращает FText::Format(LOCTEXT("TwoLineTooltip", "{0}\n{1}"), PathText, FText::FromString(Descriptor.Description) )
420   Возвращает PathText
422 Возвращает FText()
```

<a id="sym-1018314"></a>

## SAssetTreeItem::GetBorderImage

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 425 · function

```
const FSlateBrush * SAssetTreeItem::GetBorderImage() const
```

AST · строки 425–430

```
427 Объявляет — static const FName NAME_DraggedBorderImage = TEXT("Menu.Background");
428 Объявляет — static const FName NAME_NoBorderImage = TEXT("NoBorder");
429 Возвращает bDraggedOver ? FAppStyle::GetBrush(NAME_DraggedBorderImage) : FAppStyle::GetBrush(NAME_NoBorderImage)
```

<a id="sym-1018315"></a>

## SCollectionTreeItem::Construct

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 438 · function

```
void SCollectionTreeItem::Construct(const FArguments & InArgs)
```

AST · строки 438–473

```
440 Записывает в ParentWidget значение InArgs._ParentWidget
441 Записывает в CollectionItem значение InArgs._CollectionItem
442 Записывает в OnBeginNameChange значение InArgs._OnBeginNameChange
443 Записывает в OnNameChangeCommit значение InArgs._OnNameChangeCommit
444 Записывает в OnVerifyRenameCommit значение InArgs._OnVerifyRenameCommit
445 Записывает в OnValidateDragDrop значение InArgs._OnValidateDragDrop
446 Записывает в OnHandleDragDrop значение InArgs._OnHandleDragDrop
447 Записывает в bDraggedOver значение false
449 Объявляет — TSharedPtr<SAssetTagItem> AssetTagItem;
451 Операция — ChildSlot [ SAssignNew(AssetTagItem, SAssetTagItem) .ViewMode(EAssetTagItemViewMode::Compact) .BaseColor(this, &SCollectionTreeItem::GetCollectionColor) .DisplayName(this, &SCollectionTreeItem::GetNameText) .CountText(this, &SCollectionTreeItem::GetCollectionObjectCountText) .WarningText(this, &SCollectionTreeItem::GetCollectionWarningText) .HighlightText(InArgs._HighlightText) .OnBeginNameEdit(this, &SCollectionTreeItem::HandleBeginNameChange) .OnNameCommitted(this, &SCollectionTreeItem::HandleNameCommitted) .OnVerifyName(this, &SCollectionTreeItem::HandleVerifyNameChanged) .IsSelected(InArgs._IsSelected) .IsNameReadOnly(InArgs._IsReadOnly) .IsCheckBoxEnabled(InArgs._IsCheckBoxEnabled) .IsChecked(InArgs._IsCollectionChecked) .OnCheckStateChanged(InArgs._OnCollectionCheckStateChanged) .OnBuildToolTipInfo(this, &SCollectionTreeItem::BuildToolTipInfo) ]
472 Вызывает InArgs._CollectionItem->OnRenamedRequestEvent.AddSP(AssetTagItem.Get(), &SAssetTagItem::RequestRename)
```

<a id="sym-1018316"></a>

## SCollectionTreeItem::Tick

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 475 · function

```
void SCollectionTreeItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Выполняет присваивание CachedGeometry из AllottedGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 475–479

```
478 Записывает в CachedGeometry значение AllottedGeometry
```

<a id="sym-1018317"></a>

## SCollectionTreeItem::ValidateDragDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 481 · function

```
bool SCollectionTreeItem::ValidateDragDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation) const
```

AST · строки 481–492

```
483 Записывает в OutIsKnownDragOperation значение false
485 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
486 Если (OnValidateDragDrop.IsBound() && CollectionItemPtr.IsValid())
488   Возвращает OnValidateDragDrop.Execute( CollectionItemPtr.ToSharedRef(), MyGeometry, DragDropEvent, OutIsKnownDragOperation )
491 Возвращает false
```

<a id="sym-1018318"></a>

## SCollectionTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 494 · function

```
void SCollectionTreeItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление ValidateDragDrop с аргументами MyGeometry, DragDropEvent, bDraggedOver. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает ValidateDragDrop(MyGeometry, DragDropEvent, bDraggedOver)
```

<a id="sym-1018319"></a>

## SCollectionTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 499 · function

```
void SCollectionTreeItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 499–514

```
501 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
502 Если (Operation.IsValid())
504   Вызывает Operation->SetCursorOverride(TOptional<EMouseCursor::Type>())
506   Если (Operation->IsOfType<FCollectionDragDropOp>() || Operation->IsOfType<FAssetDragDropOp>())
508     Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOp = StaticCastSharedPtr<FDecoratedDragDropOp>(Operation);
509     Вызывает DragDropOp->ResetToDefaultToolTip()
513 Записывает в bDraggedOver значение false
```

<a id="sym-1018320"></a>

## SCollectionTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 516 · function

```
FReply SCollectionTreeItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 516–520

```
518 Вызывает ValidateDragDrop(MyGeometry, DragDropEvent, bDraggedOver)
519 Возвращает (bDraggedOver) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1018321"></a>

## SCollectionTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 522 · function

```
FReply SCollectionTreeItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 522–538

```
524 Если (ValidateDragDrop(MyGeometry, DragDropEvent, bDraggedOver) && OnHandleDragDrop.IsBound())
526   Записывает в bDraggedOver значение false
527   Возвращает OnHandleDragDrop.Execute( CollectionItem.Pin().ToSharedRef(), MyGeometry, DragDropEvent )
530 Если (bDraggedOver)
533   Записывает в bDraggedOver значение false
534   Возвращает FReply::Handled()
537 Возвращает FReply::Unhandled()
```

<a id="sym-1018322"></a>

## SCollectionTreeItem::HandleBeginNameChange

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 540 · function

```
void SCollectionTreeItem::HandleBeginNameChange(const FText & OldText)
```

AST · строки 540–552

```
542 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
544 Если ( CollectionItemPtr.IsValid() )
548   Записывает в CollectionItemPtr->bRenaming значение true
550   Вызывает OnBeginNameChange.ExecuteIfBound( CollectionItemPtr )
```

<a id="sym-1018323"></a>

## SCollectionTreeItem::HandleNameCommitted

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 554 · function

```
void SCollectionTreeItem::HandleNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 554–579

```
556 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
558 Если ( CollectionItemPtr.IsValid() )
560   Если ( CollectionItemPtr->bRenaming )
562     Записывает в CollectionItemPtr->bRenaming значение false
564     Если ( OnNameChangeCommit.IsBound() )
566       Объявляет — FText WarningMessage;
567       Объявляет — bool bIsCommitted = (CommitInfo != ETextCommit::OnCleared);
568       Если ( !OnNameChangeCommit.Execute(CollectionItemPtr, NewText.ToString(), bIsCommitted, WarningMessage) && bIsCommitted )
570         Если (TSharedPtr<SWidget> PinnedParentWidget = ParentWidget.Pin())
573           Вызывает ContentBrowserUtils::DisplayMessage(WarningMessage, CachedGeometry.GetLayoutBoundingRect(), PinnedParentWidget.ToSharedRef(), ContentBrowserUtils::EDisplayMessageType::Error)
```

<a id="sym-1018324"></a>

## SCollectionTreeItem::HandleVerifyNameChanged

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 581 · function

```
bool SCollectionTreeItem::HandleVerifyNameChanged(const FText & NewText,FText & OutErrorMessage)
```

AST · строки 581–591

```
583 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
585 Если (CollectionItemPtr.IsValid())
587   Возвращает !OnVerifyRenameCommit.IsBound() || OnVerifyRenameCommit.Execute(CollectionItemPtr, NewText.ToString(), CachedGeometry.GetLayoutBoundingRect(), OutErrorMessage)
590 Возвращает true
```

<a id="sym-1018325"></a>

## SCollectionTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 593 · function

```
FText SCollectionTreeItem::GetNameText() const
```

AST · строки 593–605

```
595 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
597 Если ( CollectionItemPtr.IsValid() )
599   Возвращает FText::FromName(CollectionItemPtr->CollectionName)
601 Иначе
603   Возвращает FText()
```

<a id="sym-1018326"></a>

## SCollectionTreeItem::GetCollectionColor

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 607 · function

```
FLinearColor SCollectionTreeItem::GetCollectionColor() const
```

AST · строки 607–617

```
609 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
611 Если ( CollectionItemPtr.IsValid() )
613   Возвращает CollectionItemPtr->CollectionColor
616 Возвращает CollectionViewUtils::GetDefaultColor()
```

<a id="sym-1018327"></a>

## SCollectionTreeItem::GetCollectionObjectCountText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 619 · function

```
FText SCollectionTreeItem::GetCollectionObjectCountText() const
```

AST · строки 619–636

```
621 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
623 Если (CollectionItemPtr)
625   Если (CollectionItemPtr->StorageMode == ECollectionStorageMode::Static)
627     Возвращает CollectionItemPtr->NumObjects > 999 ? NSLOCTEXT("ContentBrowser", "999+", "999+") : FText::AsNumber(CollectionItemPtr->NumObjects)
632   Возвращает NSLOCTEXT("ContentBrowser", "InfinitySymbol", "\u221E")
635 Возвращает FText::GetEmpty()
```

<a id="sym-1018328"></a>

## SCollectionTreeItem::GetCollectionWarningText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 638 · function

```
FText SCollectionTreeItem::GetCollectionWarningText() const
```

AST · строки 638–667

```
640 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
642 Если (CollectionItemPtr)
644   Выбор ветви — switch (CollectionItemPtr->CurrentStatus)
646     Ветка ECollectionItemStatus::IsOutOfDate
647       Возвращает NSLOCTEXT("ContentBrowser", "CollectionStatus_IsOutOfDate", "Collection is not at the latest revision")
649     Ветка ECollectionItemStatus::IsCheckedOutByAnotherUser
650       Возвращает NSLOCTEXT("ContentBrowser", "CollectionStatus_IsCheckedOutByAnotherUser", "Collection is checked out by another user")
652     Ветка ECollectionItemStatus::IsConflicted
653       Возвращает NSLOCTEXT("ContentBrowser", "CollectionStatus_IsConflicted", "Collection is conflicted - please use your external revision control provider to resolve this conflict")
655     Ветка ECollectionItemStatus::IsMissingSCCProvider
656       Возвращает NSLOCTEXT("ContentBrowser", "CollectionStatus_IsMissingSCCProvider", "Collection is missing its revision control provider - please check your revision control settings")
658     Ветка ECollectionItemStatus::HasLocalChanges
659       Возвращает NSLOCTEXT("ContentBrowser", "CollectionStatus_HasLocalChanges", "Collection has local unsaved or uncomitted changes")
661     Ветка default
662       Выходит из ближайшего цикла или switch — break;
666 Возвращает FText::GetEmpty()
```

<a id="sym-1018329"></a>

## SCollectionTreeItem::BuildToolTipInfo

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.cpp, строка 669 · function

```
void SCollectionTreeItem::BuildToolTipInfo(const FOnBuildAssetTagItemToolTipInfoEntry & InCallback) const
```

AST · строки 669–682

```
671 Объявляет — TSharedPtr<FCollectionItem> CollectionItemPtr = CollectionItem.Pin();
673 Если (CollectionItemPtr)
675   Вызывает InCallback(LOCTEXT("CollectionShareTypeKey", "Share Type"), ECollectionShareType::ToText(CollectionItemPtr->CollectionType))
676   Вызывает InCallback(LOCTEXT("CollectionStorageModeKey", "Storage Mode"), ECollectionStorageMode::ToText(CollectionItemPtr->StorageMode))
677   Если (CollectionItemPtr->StorageMode == ECollectionStorageMode::Static)
679     Вызывает InCallback(LOCTEXT("CollectionObjectCountKey", "Object Count"), FText::AsNumber(CollectionItemPtr->NumObjects))
```

<a id="sym-1018330"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 38 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1018331"></a>

## SAssetTreeItem::DECLARE_DELEGATE_FourParams

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 45 · prototype

```
SAssetTreeItem::DECLARE_DELEGATE_FourParams(FOnNameChanged,const TSharedPtr<FTreeItem> &,const FString &,const UE::Slate::FDeprecateVector2DParameter &,const ETextCommit::Type)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNameChanged,const TSharedPtr<FTreeItem> &,const FString &,const UE::Slate::FDeprecateVector2DParameter &,const ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1018332"></a>

## SAssetTreeItem::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 46 · prototype

```
SAssetTreeItem::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnVerifyNameChanged,const TSharedPtr<FTreeItem> &,const FString &,FText &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnVerifyNameChanged,const TSharedPtr<FTreeItem> &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1018333"></a>

## SAssetTreeItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 48 · function

```
SAssetTreeItem::SLATE_BEGIN_ARGS(SAssetTreeItem)
```

AST · строки 48–51

```
49 Инициализирует — : _TreeItem( TSharedPtr<FTreeItem>() ) , _IsItemExpanded( false )
51 Пустое тело функции.
```

<a id="sym-1018334"></a>

## SAssetTreeItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 54 · prototype

```
SAssetTreeItem::SLATE_ARGUMENT(TSharedPtr<FTreeItem>,TreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the folder this item represents
```

<a id="sym-1018335"></a>

## SAssetTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 80 · prototype

```
void SAssetTreeItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018303)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1018336"></a>

## SAssetTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 81 · prototype

```
void SAssetTreeItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018304)

<a id="sym-1018337"></a>

## SAssetTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 82 · prototype

```
FReply SAssetTreeItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018305)

<a id="sym-1018338"></a>

## SAssetTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 83 · prototype

```
FReply SAssetTreeItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018306)

<a id="sym-1018339"></a>

## SAssetTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 88 · prototype

```
FText SAssetTreeItem::GetNameText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018312)

Комментарий исходника

```
Returns the text of the folder name
```

<a id="sym-1018340"></a>

## SAssetTreeItem::VerifyNameChanged

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 91 · prototype

```
bool SAssetTreeItem::VerifyNameChanged(const FText & InName,FText & OutError) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018307)

Комментарий исходника

```
Handles verifying name changes
```

<a id="sym-1018341"></a>

## SAssetTreeItem::HandleNameCommitted

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 94 · prototype

```
void SAssetTreeItem::HandleNameCommitted(const FText & NewText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018308)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018342"></a>

## SAssetTreeItem::IsReadOnly

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 97 · prototype

```
bool SAssetTreeItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018309)

Комментарий исходника

```
Returns false if this folder is in the process of being created
```

<a id="sym-1018343"></a>

## SAssetTreeItem::GetFolderIcon

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 100 · prototype

```
const FSlateBrush * SAssetTreeItem::GetFolderIcon() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018310)

Комментарий исходника

```
Gets the brush used to draw the folder icon
```

<a id="sym-1018344"></a>

## SAssetTreeItem::GetFolderColor

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 103 · prototype

```
FSlateColor SAssetTreeItem::GetFolderColor() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018311)

Комментарий исходника

```
Gets the color used to draw the folder icon
```

<a id="sym-1018345"></a>

## SAssetTreeItem::GetToolTipText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 106 · prototype

```
FText SAssetTreeItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018313)

Комментарий исходника

```
Returns the text to use for the folder tooltip
```

<a id="sym-1018346"></a>

## SAssetTreeItem::GetBorderImage

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 109 · prototype

```
const FSlateBrush * SAssetTreeItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018314)

Комментарий исходника

```
Returns the image for the border around this item. Used for drag/drop operations
```

<a id="sym-1018347"></a>

## SAssetTreeItem::GenerateStateIcons

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 112 · prototype

```
TSharedRef<SWidget> SAssetTreeItem::GenerateStateIcons()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018301)

Комментарий исходника

```
Returns a widget that combines the results of calling all registered PathViewStateIconGenerators *
```

<a id="sym-1018348"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 148 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-1018349"></a>

## SCollectionTreeItem::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 156 · prototype

```
SCollectionTreeItem::DECLARE_DELEGATE_OneParam(FOnBeginNameChange,const TSharedPtr<FCollectionItem> &)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeginNameChange,const TSharedPtr<FCollectionItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018350"></a>

## SCollectionTreeItem::DECLARE_DELEGATE_RetVal_FourParams

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 157 · prototype

```
SCollectionTreeItem::DECLARE_DELEGATE_RetVal_FourParams(bool,FOnNameChangeCommit,const TSharedPtr<FCollectionItem> &,const FString &,bool,FText &)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNameChangeCommit,const TSharedPtr<FCollectionItem> &,const FString &,bool,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1018351"></a>

## SCollectionTreeItem::DECLARE_DELEGATE_RetVal_FourParams

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 158 · prototype

```
SCollectionTreeItem::DECLARE_DELEGATE_RetVal_FourParams(bool,FOnVerifyRenameCommit,const TSharedPtr<FCollectionItem> &,const FString &,const FSlateRect &,FText &)
```

Явное объявление · строки 158–158

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnVerifyRenameCommit,const TSharedPtr<FCollectionItem> &,const FString &,const FSlateRect &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1018352"></a>

## SCollectionTreeItem::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 162 · prototype

```
SCollectionTreeItem::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnHandleDragDrop,TSharedRef<FCollectionItem>,const FGeometry &,const FDragDropEvent &)
```

Явное объявление · строки 162–162

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnHandleDragDrop,TSharedRef<FCollectionItem>,const FGeometry &,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1018353"></a>

## SCollectionTreeItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 164 · function

```
SCollectionTreeItem::SLATE_BEGIN_ARGS(SCollectionTreeItem)
```

AST · строки 164–167

```
165 Инициализирует — : _CollectionItem( TSharedPtr<FCollectionItem>() ) , _ParentWidget()
167 Пустое тело функции.
```

<a id="sym-1018354"></a>

## SCollectionTreeItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 170 · prototype

```
SCollectionTreeItem::SLATE_ARGUMENT(TSharedPtr<FCollectionItem>,CollectionItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the collection this item represents
```

<a id="sym-1018355"></a>

## SCollectionTreeItem::Tick

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 213 · prototype

```
void SCollectionTreeItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018316)

<a id="sym-1018356"></a>

## SCollectionTreeItem::OnDragEnter

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 214 · prototype

```
void SCollectionTreeItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018318)

<a id="sym-1018357"></a>

## SCollectionTreeItem::OnDragLeave

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 215 · prototype

```
void SCollectionTreeItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018319)

<a id="sym-1018358"></a>

## SCollectionTreeItem::OnDragOver

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 216 · prototype

```
FReply SCollectionTreeItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018320)

<a id="sym-1018359"></a>

## SCollectionTreeItem::OnDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 217 · prototype

```
FReply SCollectionTreeItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018321)

<a id="sym-1018360"></a>

## SCollectionTreeItem::IsDraggedOver

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 220 · function

```
bool SCollectionTreeItem::IsDraggedOver() const
```

AST · строки 220–223

```
222 Возвращает bDraggedOver
```

<a id="sym-1018361"></a>

## SCollectionTreeItem::ValidateDragDrop

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 227 · prototype

```
bool SCollectionTreeItem::ValidateDragDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,bool & OutIsKnownDragOperation) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018317)

Комментарий исходника

```
Used by OnDragEnter, OnDragOver, and OnDrop to check and update the validity of the drag operation
```

<a id="sym-1018362"></a>

## SCollectionTreeItem::HandleBeginNameChange

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 230 · prototype

```
void SCollectionTreeItem::HandleBeginNameChange(const FText & OldText)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018322)

Комментарий исходника

```
Handles beginning a name change
```

<a id="sym-1018363"></a>

## SCollectionTreeItem::HandleNameCommitted

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 233 · prototype

```
void SCollectionTreeItem::HandleNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018323)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018364"></a>

## SCollectionTreeItem::HandleVerifyNameChanged

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 236 · prototype

```
bool SCollectionTreeItem::HandleVerifyNameChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018324)

Комментарий исходника

```
Handles verifying a name change
```

<a id="sym-1018365"></a>

## SCollectionTreeItem::GetNameText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 239 · prototype

```
FText SCollectionTreeItem::GetNameText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018325)

Комментарий исходника

```
Returns the text of the collection name
```

<a id="sym-1018366"></a>

## SCollectionTreeItem::GetCollectionColor

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 242 · prototype

```
FLinearColor SCollectionTreeItem::GetCollectionColor() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018326)

Комментарий исходника

```
Returns the color of the collection name
```

<a id="sym-1018367"></a>

## SCollectionTreeItem::GetCollectionObjectCountText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 245 · prototype

```
FText SCollectionTreeItem::GetCollectionObjectCountText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018327)

Комментарий исходника

```
Get the object count text for the current collection item
```

<a id="sym-1018368"></a>

## SCollectionTreeItem::GetCollectionWarningText

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 248 · prototype

```
FText SCollectionTreeItem::GetCollectionWarningText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018328)

Комментарий исходника

```
Get the warning message for the current collection item
```

<a id="sym-1018369"></a>

## SCollectionTreeItem::BuildToolTipInfo

Source/Editor/ContentBrowser/Private/SourcesViewWidgets.h, строка 251 · prototype

```
void SCollectionTreeItem::BuildToolTipInfo(const FOnBuildAssetTagItemToolTipInfoEntry & InCallback) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018329)

Комментарий исходника

```
Build the tooltip info for this collection
```

<a id="sym-1018370"></a>

## UTextFilterKeyValueHandlers::HandleTextFilterKeyValue

Source/Editor/ContentBrowser/Private/TextFilterKeyValueHandlers.cpp, строка 13 · function

```
bool UTextFilterKeyValueHandlers::HandleTextFilterKeyValue(const FContentBrowserItem & InContentBrowserItem,const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–16

```
15 Возвращает false
```

<a id="sym-1018371"></a>

## UTextFilterKeyValueHandlers::HandleTextFilterKeyValue

Source/Editor/ContentBrowser/Private/TextFilterKeyValueHandlers.h, строка 44 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UTextFilterKeyValueHandlers::HandleTextFilterKeyValue(const FContentBrowserItem & InContentBrowserItem,const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018370)

<a id="sym-1018372"></a>

## UTextFilterValueHandlers::HandleTextFilterValue

Source/Editor/ContentBrowser/Private/TextFilterValueHandlers.cpp, строка 13 · function

```
bool UTextFilterValueHandlers::HandleTextFilterValue(const FContentBrowserItem & InContentBrowserItem,const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–17

```
16 Возвращает false
```

<a id="sym-1018373"></a>

## UTextFilterValueHandlers::HandleTextFilterValue

Source/Editor/ContentBrowser/Private/TextFilterValueHandlers.h, строка 29 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UTextFilterValueHandlers::HandleTextFilterValue(const FContentBrowserItem & InContentBrowserItem,const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018372)

<a id="sym-1018374"></a>

## UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::~FWidgetParentSwitcher

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 16 · prototype

```
UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::~FWidgetParentSwitcher()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018375"></a>

## UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::FWidgetParentSwitcher

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 18 · function

```
UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::FWidgetParentSwitcher(const TSharedPtr<SWidget> & InSubjectWidget,const TArray<TSharedPtr<SBox>> & InParentWidgets)
```

AST · строки 18–24

```
21 Инициализирует — : SubjectWidget(InSubjectWidget) , ParentWidgets(InParentWidgets)
23 Пустое тело функции.
```

<a id="sym-1018376"></a>

## UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::Update

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 27 · function

```
bool UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::Update()
```

AST · строки 27–44

```
29 Объявляет — const int32 TargetParentIdx = GetParentIndex();
30 Если (CurrentSubjectWidgetParentIdx == TargetParentIdx)
32   Возвращает false
35 Вызывает check(ParentWidgets.IsValidIndex(CurrentSubjectWidgetParentIdx))
36 Вызывает check(ParentWidgets.IsValidIndex(TargetParentIdx))
38 Вызывает ParentWidgets[CurrentSubjectWidgetParentIdx]->SetContent(SNullWidget::NullWidget)
39 Вызывает ParentWidgets[TargetParentIdx]->SetContent(SubjectWidget.ToSharedRef())
41 Записывает в CurrentSubjectWidgetParentIdx значение TargetParentIdx
43 Возвращает true
```

<a id="sym-1018377"></a>

## UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::GetParentWidget

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 46 · function

```
TSharedPtr<SWidget> UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::GetParentWidget() const
```

AST · строки 46–50

```
48 Вызывает check(ParentWidgets.IsValidIndex(CurrentSubjectWidgetParentIdx))
49 Возвращает ParentWidgets[CurrentSubjectWidgetParentIdx]
```

<a id="sym-1018378"></a>

## UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::GetParentIndex

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 53 · prototype

```
int32 UE::Editor::ContentBrowser::Private::FWidgetParentSwitcher::GetParentIndex() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018379"></a>

## UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::~TWidgetSizeParentSwitcher

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 67 · prototype

```
UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::~TWidgetSizeParentSwitcher()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018380"></a>

## UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::TWidgetSizeParentSwitcher

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 69 · function

```
UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::TWidgetSizeParentSwitcher(const TSharedPtr<SWidget> & InSubjectWidget,const TArray<TSharedPtr<SBox>> & InParentWidgets,const TArray<FInt16Range> & InSwitchSizeRanges,TUniqueFunction<float ()> && InSizeGetter)
```

AST · строки 69–79

```
74 Инициализирует — : FWidgetParentSwitcher(InSubjectWidget, InParentWidgets) , SwitchSizeRanges(InSwitchSizeRanges) , SizeGetter(MoveTemp(InSizeGetter))
78 Вызывает check(SwitchSizeRanges.Num() == ParentWidgets.Num())
```

<a id="sym-1018381"></a>

## UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::GetParentIndex

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 82 · function

```
int32 UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::GetParentIndex() const
```

AST · строки 82–137

```
84 Объявляет — const float CurrentSize = SizeGetter();
85 Объявляет — int32 TargetIdx = CurrentSubjectWidgetParentIdx;
88 Объявляет — auto InRange = [&](const int32 Idx, const int32 Value) { const FInt16Range& Range = SwitchSizeRanges[Idx]; if (Value <= Range.GetLowerBoundValue()) { return -1; } if (Value > Range.GetUpperBoundValue()) { return 1; } return 0; };
105 Объявляет — int32 NumIterations = 0;
106 Цикл с условием — while (NumIterations < SwitchSizeRanges.Num())
108   Объявляет — const int32 InRangeResult = InRange(TargetIdx, FMath::FloorToInt(CurrentSize - UE_KINDA_SMALL_NUMBER));
109   Если (InRangeResult <= 0)
112     Если (TargetIdx == 0 || InRangeResult == 0)
114       Возвращает TargetIdx
118     Обновляет TargetIdx операцией -= с 1
120   Иначе
123     Если (TargetIdx == SwitchSizeRanges.Num() - 1)
125       Возвращает TargetIdx
129     Обновляет TargetIdx операцией += с 1
132   Операция — ++NumIterations
135 Вызывает checkNoEntry()
136 Возвращает INDEX_NONE
```

<a id="sym-1018382"></a>

## UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::GetParentIndex::__anone9af11e60102

Source/Editor/ContentBrowser/Private/Widgets/ParentWidgetSwitcher.h, строка 89 · function

```
UE::Editor::ContentBrowser::Private::TWidgetSizeParentSwitcher::GetParentIndex::__anone9af11e60102(const int32 Idx, const int32 Value)
```

Лямбда AST · строки 89–102

```
88 Захват лямбды — [&]
90 Объявляет — const FInt16Range& Range = SwitchSizeRanges[Idx];
91 Если (Value <= Range.GetLowerBoundValue())
93   Возвращает -1
96 Если (Value > Range.GetUpperBoundValue())
98   Возвращает 1
101 Возвращает 0
```

<a id="sym-1018383"></a>

## SAssetMenuIcon::Construct

Source/Editor/ContentBrowser/Private/Widgets/SAssetMenuIcon.cpp, строка 12 · function

```
void SAssetMenuIcon::Construct(const FArguments & InArgs,const UClass * InAssetClass,const FName InIconOverride)
```

AST · строки 12–128

```
14 Вызывает check(InAssetClass)
16 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
17 Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(InAssetClass);
19 Объявляет — FLinearColor AssetColor = FLinearColor::White;
20 Если (AssetTypeActions.IsValid())
22   Записывает в AssetColor значение AssetTypeActions.Pin()->GetTypeColor()
25 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
27   Объявляет — constexpr float AssetLineHeight = 2.0f;
29   Объявляет — const FName ClassIconBrushOverride = InIconOverride;
30   Объявляет — const FSlateBrush* ClassIcon = nullptr;
31   Если (ClassIconBrushOverride.IsNone())
33     Записывает в ClassIcon значение FSlateIconFinder::FindIconBrushForClass(InAssetClass)
35   Иначе
40     Записывает в ClassIcon значение FSlateIconFinder::FindIconBrushForClass(nullptr, ClassIconBrushOverride)
43   Операция — ChildSlot [ SNew(SBox) .WidthOverride(static_cast<float>(InArgs._IconContainerSize.X)) .HeightOverride(static_cast<float>(InArgs._IconContainerSize.Y)) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(FStyleColors::Background)) .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(InArgs._IconSize.X, InArgs._IconSize.X)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ClassIcon) ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(0) [ SNew(SColorBlock) .Size(FVector2D(1.0f, AssetLineHeight)) // The X size is ignored/overridden by HAlign_Fill .Color(AssetColor) ] ] ]
79 Иначе
81   Объявляет — const FName ClassThumbnailBrushOverride = InIconOverride;
82   Объявляет — const FSlateBrush* ClassThumbnail = nullptr;
83   Если (ClassThumbnailBrushOverride.IsNone())
85     Записывает в ClassThumbnail значение FClassIconFinder::FindThumbnailForClass(InAssetClass)
87   Иначе
92     Записывает в ClassThumbnail значение FClassIconFinder::FindThumbnailForClass(nullptr, ClassThumbnailBrushOverride)
95   Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .WidthOverride(static_cast<float>(InArgs._IconContainerSize.X)) .HeightOverride(static_cast<float>(InArgs._IconContainerSize.Y)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.AssetBackground")) .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(ClassThumbnail) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(AssetColor) .Padding(FMargin(0, FMath::Max(FMath::CeilToFloat(InArgs._IconSize.X * 0.025f), 3.0f), 0, 0)) ] ]
```

<a id="sym-1018384"></a>

## SContentBrowserFavoriteItem::CreateAndShowWindow

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 18 · function

```
TSharedRef<SWindow> SContentBrowserFavoriteItem::CreateAndShowWindow(const FArguments & InArguments,const FContentBrowserFavoriteItem & InItemToEdit)
```

AST · строки 18–35

```
20 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("EditFavoriteItemWindow", "Edit Favorite Item")) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(400, 150));
28 Объявляет — const TSharedRef<SContentBrowserFavoriteItem> Content = SArgumentNew(InArguments, SContentBrowserFavoriteItem, InItemToEdit);
29 Записывает в Content->ParentWindowWeak значение NewWindow
31 Вызывает NewWindow->SetContent(Content)
32 Вызывает FSlateApplication::Get().AddWindow(NewWindow)
34 Возвращает NewWindow
```

<a id="sym-1018385"></a>

## SContentBrowserFavoriteItem::GetAliasText

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 37 · function

```
FText SContentBrowserFavoriteItem::GetAliasText() const
```

Возвращает результат FText::FromString с аргументами FavoriteItemEdited.Alias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FText::FromString(FavoriteItemEdited.Alias)
```

<a id="sym-1018386"></a>

## SContentBrowserFavoriteItem::OnAliasTextChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 42 · function

```
void SContentBrowserFavoriteItem::OnAliasTextChanged(const FText & InText)
```

AST · строки 42–46

```
44 Записывает в FavoriteItemEdited.Alias значение InText.ToString()
45 Записывает в bAnyChanges значение true
```

<a id="sym-1018387"></a>

## SContentBrowserFavoriteItem::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 48 · function

```
void SContentBrowserFavoriteItem::Construct(const FArguments & InArgs,const FContentBrowserFavoriteItem & InItemToEdit)
```

AST · строки 48–179

```
50 Записывает в FavoriteItemEdited значение InItemToEdit
51 Записывает в CommandOptions значение InArgs._CommandOptions
52 Записывает в OnConfirmClicked значение InArgs._OnConfirm
53 Записывает в OnCancelClicked значение InArgs._OnCancel
54 Записывает в bAnyChanges значение false
57 Вызывает CommandOptions.Add(MakeShared<FUICommandInfo>(NAME_None))
58 Объявляет — const TSharedPtr<FUICommandInfo>* SelectedCommandPtr = CommandOptions.FindByPredicate([this, CommandName = FavoriteItemEdited.ShortcutCommandName](const TSharedPtr<FUICommandInfo>& InCommand) { return CommandName == InCommand->GetCommandName(); });
63 Записывает в SelectedCommand значение SelectedCommandPtr ? *SelectedCommandPtr : nullptr
65 Объявляет — constexpr float HPadding = 20.f;
66 Объявляет — constexpr float VPadding = 10.f;
68 Операция — ChildSlot .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) // Path (read-only) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(HPadding, VPadding, HPadding, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f) [ SNew(STextBlock) .Text(LOCTEXT("PathText", "Path")) .ToolTipText(LOCTEXT("PathTooltip", "Path of this favorite item")) ] + SHorizontalBox::Slot() .FillWidth(2.f) .Padding(0.f) [ SNew(STextBlock) .Text(FText::FromString(FavoriteItemEdited.Path)) ] ] // Alias + SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(HPadding, VPadding, HPadding, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f) [ SNew(STextBlock) .Text(LOCTEXT("AliasText", "Alias")) .ToolTipText(LOCTEXT("AliasTooltip", "Alias of this favorite item")) ] + SHorizontalBox::Slot() .FillWidth(2.f) .Padding(0.f) [ SNew(SEditableTextBox) .Text(this, &SContentBrowserFavoriteItem::GetAliasText) .OnTextChanged(this, &SContentBrowserFavoriteItem::OnAliasTextChanged) ] ] // Shortcut + SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(HPadding, VPadding, HPadding, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f) [ SNew(STextBlock) .Text(LOCTEXT("ShortcutText", "Shortcut")) .ToolTipText(LOCTEXT("ShortcutTooltip", "Keyboard shortcut assigned to navigate to this favorite item")) ] + SHorizontalBox::Slot() .FillWidth(2.f) .Padding(0.f) [ SNew(SComboBox<TSharedPtr<FUICommandInfo>>) .OptionsSource(&CommandOptions) .InitiallySelectedItem(SelectedCommand) .OnGenerateWidget(this, &SContentBrowserFavoriteItem::OnCommandGenerateWidget) .OnSelectionChanged(this, &SContentBrowserFavoriteItem::OnCommandSelectionChanged) [ SNew(STextBlock) .Text(this, &SContentBrowserFavoriteItem::GetItemCommandLabel) ] ] ] // Buttons + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(HPadding, VPadding, HPadding, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5.f) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SContentBrowserFavoriteItem::OnCancelButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f) .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .Text(LOCTEXT("ConfirmButton", "Confirm")) .OnClicked(this, &SContentBrowserFavoriteItem::OnConfirmButtonClicked) ] ] ] ]
```

<a id="sym-1018388"></a>

## SContentBrowserFavoriteItem::Construct::__anon7c7f87eb0102

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 59 · function

```
SContentBrowserFavoriteItem::Construct::__anon7c7f87eb0102(const TSharedPtr<FUICommandInfo>& InCommand)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this, CommandName = FavoriteItemEdited.ShortcutCommandName]
60 Возвращает CommandName == InCommand->GetCommandName()
```

<a id="sym-1018389"></a>

## SContentBrowserFavoriteItem::OnCommandGenerateWidget

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 181 · function

```
TSharedRef<SWidget> SContentBrowserFavoriteItem::OnCommandGenerateWidget(TSharedPtr<FUICommandInfo> InCommand)
```

AST · строки 181–184

```
183 Возвращает SNew(STextBlock).Text(GetCommandLabel(InCommand))
```

<a id="sym-1018390"></a>

## SContentBrowserFavoriteItem::OnCommandSelectionChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 186 · function

```
void SContentBrowserFavoriteItem::OnCommandSelectionChanged(TSharedPtr<FUICommandInfo> InCommand,ESelectInfo::Type InSelectType)
```

AST · строки 186–191

```
188 Записывает в SelectedCommand значение InCommand
189 Записывает в FavoriteItemEdited.ShortcutCommandName значение InCommand ? InCommand->GetCommandName() : NAME_None
190 Записывает в bAnyChanges значение true
```

<a id="sym-1018391"></a>

## SContentBrowserFavoriteItem::GetItemCommandLabel

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 193 · function

```
FText SContentBrowserFavoriteItem::GetItemCommandLabel() const
```

Возвращает результат GetCommandLabel с аргументами SelectedCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает GetCommandLabel(SelectedCommand)
```

<a id="sym-1018392"></a>

## SContentBrowserFavoriteItem::GetCommandLabel

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 198 · function

```
FText SContentBrowserFavoriteItem::GetCommandLabel(TSharedPtr<FUICommandInfo> InCommand) const
```

AST · строки 198–206

```
200 Если (!InCommand || InCommand->GetCommandName().IsNone())
202   Возвращает LOCTEXT("NoFavoriteShortcutLabel", "No shortcut")
205 Возвращает InCommand->GetInputText()
```

<a id="sym-1018393"></a>

## SContentBrowserFavoriteItem::OnConfirmButtonClicked

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 208 · function

```
FReply SContentBrowserFavoriteItem::OnConfirmButtonClicked() const
```

AST · строки 208–216

```
210 Вызывает OnConfirmClicked.ExecuteIfBound(FavoriteItemEdited, bAnyChanges)
211 Если (const TSharedPtr<SWindow> ParentWindow = ParentWindowWeak.Pin())
213   Вызывает ParentWindow->RequestDestroyWindow()
215 Возвращает FReply::Handled()
```

<a id="sym-1018394"></a>

## SContentBrowserFavoriteItem::OnCancelButtonClicked

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.cpp, строка 218 · function

```
FReply SContentBrowserFavoriteItem::OnCancelButtonClicked() const
```

AST · строки 218–226

```
220 Вызывает OnCancelClicked.ExecuteIfBound()
221 Если (const TSharedPtr<SWindow> ParentWindow = ParentWindowWeak.Pin())
223   Вызывает ParentWindow->RequestDestroyWindow()
225 Возвращает FReply::Handled()
```

<a id="sym-1018395"></a>

## SContentBrowserFavoriteItem::DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 22 · prototype

```
SContentBrowserFavoriteItem::DECLARE_DELEGATE_TwoParams(FOnConfirmClicked,const FContentBrowserFavoriteItem &,bool)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConfirmClicked,const FContentBrowserFavoriteItem &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018396"></a>

## SContentBrowserFavoriteItem::DECLARE_DELEGATE

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 23 · prototype

```
SContentBrowserFavoriteItem::DECLARE_DELEGATE(FOnCancelClicked)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018397"></a>

## SContentBrowserFavoriteItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 25 · function

```
SContentBrowserFavoriteItem::SLATE_BEGIN_ARGS(SContentBrowserFavoriteItem)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1018398"></a>

## SContentBrowserFavoriteItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 28 · prototype

```
SContentBrowserFavoriteItem::SLATE_ARGUMENT(TArray<TSharedPtr<FUICommandInfo>>,CommandOptions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Commands to pick from for this item
```

<a id="sym-1018399"></a>

## SContentBrowserFavoriteItem::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 38 · prototype

```
void SContentBrowserFavoriteItem::Construct(const FArguments & InArgs,const FContentBrowserFavoriteItem & InItemToEdit)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018387)

<a id="sym-1018400"></a>

## SContentBrowserFavoriteItem::OnCommandGenerateWidget

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 41 · prototype

```
TSharedRef<SWidget> SContentBrowserFavoriteItem::OnCommandGenerateWidget(TSharedPtr<FUICommandInfo> InCommand)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018389)

<a id="sym-1018401"></a>

## SContentBrowserFavoriteItem::OnCommandSelectionChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 42 · prototype

```
void SContentBrowserFavoriteItem::OnCommandSelectionChanged(TSharedPtr<FUICommandInfo> InCommand,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018390)

<a id="sym-1018402"></a>

## SContentBrowserFavoriteItem::GetItemCommandLabel

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 43 · prototype

```
FText SContentBrowserFavoriteItem::GetItemCommandLabel() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018391)

<a id="sym-1018403"></a>

## SContentBrowserFavoriteItem::GetCommandLabel

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 44 · prototype

```
FText SContentBrowserFavoriteItem::GetCommandLabel(TSharedPtr<FUICommandInfo> InCommand) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018392)

<a id="sym-1018404"></a>

## SContentBrowserFavoriteItem::GetAliasText

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 46 · prototype

```
FText SContentBrowserFavoriteItem::GetAliasText() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018385)

<a id="sym-1018405"></a>

## SContentBrowserFavoriteItem::OnAliasTextChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 47 · prototype

```
void SContentBrowserFavoriteItem::OnAliasTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018386)

<a id="sym-1018406"></a>

## SContentBrowserFavoriteItem::OnConfirmButtonClicked

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 50 · prototype

```
FReply SContentBrowserFavoriteItem::OnConfirmButtonClicked() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018393)

Комментарий исходника

```
Called when cancel button is clicked
```

<a id="sym-1018407"></a>

## SContentBrowserFavoriteItem::OnCancelButtonClicked

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserFavoriteItem.h, строка 53 · prototype

```
FReply SContentBrowserFavoriteItem::OnCancelButtonClicked() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018394)

Комментарий исходника

```
Called when cancel button is clicked
```

<a id="sym-1018408"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 30 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 30–62

```
32 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
34 Вызывает check(EntryWidget.IsValid() || InArgs._AreaWidget.IsValid())
36 Записывает в EntryWidget значение InArgs._AreaWidget
38 Записывает в ExpandedSizeRule значение InArgs._ExpandedSizeRule.Get(SSplitter::ESizeRule::FractionOfParent)
40 Если (InArgs._Visibility.IsSet())
42   Записывает в EntryVisibility значение InArgs._Visibility
44 Иначе
46   Записывает в EntryVisibility значение EVisibility::Visible
49 Если (InArgs._HeaderHeight.IsSet())
51   Записывает в HeaderHeight значение InArgs._HeaderHeight.GetValue()
53 Иначе
55   Записывает в HeaderHeight значение IsNewStyleEnabled() ? 36.0f : 26.0f + 3.0f
61 Записывает в SlotSize значение InitialSlotSize = InArgs._Size.Get(0.5f)
```

<a id="sym-1018409"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 64 · function

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetExpandedSizeRule() const
```

Границы Ctags · строки 64–71

```
67 Возвращает EntryWidget->IsExpanded() && IsVisible() ? EntryWidget->IsEmpty() ? EmptyExpandedSizeRule : ExpandedSizeRule : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-1018410"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEmptyExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 73 · function

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEmptyExpandedSizeRule() const
```

Границы Ctags · строки 73–76

```
75 Возвращает EmptyExpandedSizeRule
```

<a id="sym-1018411"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetMinHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 78 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetMinHeight() const
```

Границы Ctags · строки 78–83

```
80 Возвращает IsVisible() ? EntryWidget->IsExpanded() ? HeaderHeight + MinBodyHeight : HeaderHeight : 0.0f
```

<a id="sym-1018412"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 85 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetHeaderHeight() const
```

Границы Ctags · строки 85–88

```
87 Возвращает HeaderHeight
```

<a id="sym-1018413"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetInitialSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 90 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetInitialSlotSize() const
```

Границы Ctags · строки 90–93

```
92 Возвращает InitialSlotSize
```

<a id="sym-1018414"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 95 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetSlotSize() const
```

Границы Ctags · строки 95–98

```
97 Возвращает SlotSize
```

<a id="sym-1018415"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEntryWidget

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 100 · function

```
TSharedPtr<SContentBrowserSourceTreeArea> UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEntryWidget() const
```

Границы Ctags · строки 100–103

```
102 Возвращает EntryWidget
```

<a id="sym-1018416"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::IsVisible

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 105 · function

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::IsVisible() const
```

Границы Ctags · строки 105–108

```
107 Возвращает EntryVisibility.Get() == EVisibility::Visible
```

<a id="sym-1018417"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::OnSlotResized

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 110 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::OnSlotResized(float InNewSize)
```

Выполняет присваивание SlotSize из InNewSize. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 110–113

```
112 Записывает в SlotSize значение InNewSize
```

<a id="sym-1018418"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Slot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 115 · function

```
SContentBrowserSourceTree::FSlot::FSlotArguments UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Slot()
```

AST · строки 115–118

```
117 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1018419"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 120 · function

```
SContentBrowserSourceTree::FScopedWidgetSlotArguments UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot(const int32 InAtIndex)
```

AST · строки 120–137

```
122 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Slots, InAtIndex, [this, HostSplitter = Splitter](const FSlot* InSlotAdded, int32 InSlotIdx) { // When the slot is added, also add it to the splitter HostSplitter->AddSlot(InSlotIdx) .Value(InSlotAdded->GetInitialSlotSize()) .SizeRule(this, &SContentBrowserSourceTree::GetExpandedSizeRule, InSlotAdded->GetEntryWidget()) .MinSize(this, &SContentBrowserSourceTree::GetMinHeight, InSlotAdded->GetEntryWidget()) [ InSlotAdded->GetEntryWidget().ToSharedRef() ]; // ... and re-calculate total header height UpdateTotalHeaderHeight(); }}
```

<a id="sym-1018420"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot::__anon3e4cdadd0102

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 124 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot::__anon3e4cdadd0102()
```

Лямбда AST · строки 124–136

```
123 Захват лямбды — [this, HostSplitter = Splitter]
126 Операция — HostSplitter->AddSlot(InSlotIdx) .Value(InSlotAdded->GetInitialSlotSize()) .SizeRule(this, &SContentBrowserSourceTree::GetExpandedSizeRule, InSlotAdded->GetEntryWidget()) .MinSize(this, &SContentBrowserSourceTree::GetMinHeight, InSlotAdded->GetEntryWidget()) [ InSlotAdded->GetEntryWidget().ToSharedRef() ]
135 Вызывает UpdateTotalHeaderHeight()
```

<a id="sym-1018421"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 139 · function

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlot(const TSharedRef<SWidget> & InSlotWidget)
```

AST · строки 139–156

```
141 Если (!Splitter.IsValid())
143   Возвращает INDEX_NONE
146 Если (Slots.Remove(InSlotWidget) != INDEX_NONE)
148   Объявляет — const int32 RemovedIndex = Splitter->RemoveSlot(InSlotWidget);
150   Вызывает UpdateTotalHeaderHeight()
152   Возвращает RemovedIndex
155 Возвращает INDEX_NONE
```

<a id="sym-1018422"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlotAt

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 158 · function

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlotAt(int32 InIndex)
```

AST · строки 158–177

```
160 Если (!Splitter.IsValid())
162   Возвращает INDEX_NONE
165 Если (Slots.IsValidIndex(InIndex))
167   Вызывает Slots.RemoveAt(InIndex)
169   Вызывает Splitter->RemoveAt(InIndex)
171   Вызывает UpdateTotalHeaderHeight()
173   Возвращает InIndex
176 Возвращает INDEX_NONE
```

<a id="sym-1018423"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::ClearChildren

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 179 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::ClearChildren()
```

AST · строки 179–185

```
181 Вызывает Slots.Empty()
182 Вызывает Splitter->ClearChildren()
184 Вызывает UpdateTotalHeaderHeight()
```

<a id="sym-1018424"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::NumSlots

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 187 · function

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::NumSlots() const
```

Возвращает результат Slots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Slots.Num()
```

<a id="sym-1018425"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::IsValidSlotIndex

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 192 · function

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::IsValidSlotIndex(int32 InIndex) const
```

Возвращает результат Slots.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Slots.IsValidIndex(InIndex)
```

<a id="sym-1018426"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetMinHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 197 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetMinHeight(TSharedPtr<SContentBrowserSourceTreeArea> InEntryWidget) const
```

AST · строки 197–208

```
199 Цикл — for (int32 SlotIdx = 0; SlotIdx < Slots.Num(); ++SlotIdx)
201   Если (Slots[SlotIdx].GetEntryWidget() == InEntryWidget)
203     Возвращает Slots[SlotIdx].GetMinHeight()
207 Возвращает 0.0f
```

<a id="sym-1018427"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetTotalHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 210 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetTotalHeaderHeight() const
```

AST · строки 210–213

```
212 Возвращает TotalHeaderHeight
```

<a id="sym-1018428"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 215 · function

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetExpandedSizeRule(TSharedPtr<SContentBrowserSourceTreeArea> InEntryWidget) const
```

AST · строки 215–226

```
217 Цикл — for (int32 SlotIdx = 0; SlotIdx < Slots.Num(); ++SlotIdx)
219   Если (Slots[SlotIdx].GetEntryWidget() == InEntryWidget)
221     Возвращает Slots[SlotIdx].GetExpandedSizeRule()
225 Возвращает SSplitter::FractionOfParent
```

<a id="sym-1018429"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 228 · function

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSlotSize(const int32 InSlotIdx) const
```

AST · строки 228–236

```
230 Если (Slots.IsValidIndex(InSlotIdx))
232   Возвращает Slots[InSlotIdx].GetSlotSize()
235 Возвращает 0.0f
```

<a id="sym-1018430"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::OnSlotResized

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 238 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::OnSlotResized(float InNewSize,const int32 InSlotIdx)
```

AST · строки 238–244

```
240 Если (Slots.IsValidIndex(InSlotIdx))
242   Вызывает Slots[InSlotIdx].OnSlotResized(InNewSize)
```

<a id="sym-1018431"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::UpdateTotalHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 246 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::UpdateTotalHeaderHeight()
```

AST · строки 246–253

```
248 Записывает в TotalHeaderHeight значение 0.0f
249 Цикл — for (int32 SlotIdx = 0; SlotIdx < Slots.Num(); ++SlotIdx)
251   Обновляет TotalHeaderHeight операцией += с Slots[SlotIdx].GetHeaderHeight()
```

<a id="sym-1018432"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 255 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Construct(const FArguments & InArgs)
```

AST · строки 255–308

```
257 Объявляет — using namespace UE::ContentBrowser::Private;
259 Объявляет — constexpr float SourceTreeSectionPadding = 2.0f;
260 Объявляет — constexpr float SourceTreeSectionHandleSize = 8.0f;
261 Объявляет — constexpr float SourceTreeHeaderHeight = 32.0f;
263 Вызывает SAssignNew(Splitter, SSplitter) .Style(&FContentBrowserStyle::Get().GetWidgetStyle<FSplitterStyle>("ContentBrowser.Splitter")) .Clipping(EWidgetClipping::ClipToBounds) .PhysicalSplitterHandleSize(SourceTreeSectionPadding) .HitDetectionSplitterHandleSize(SourceTreeSectionHandleSize) .Orientation(EOrientation::Orient_Vertical) .MinimumSlotHeight(SourceTreeHeaderHeight)
271 Перебор — for (const FSlot::FSlotArguments& Slot : InArgs._Slots)
273   Вызывает AddSlot() .AreaWidget(Slot._AreaWidget) .HeaderHeight(SourceTreeHeaderHeight) .Size(Slot._Size) .Visibility(Slot._Visibility)
280 Объявляет — const TAttribute<float> TotalHeaderHeightAttribute = TAttribute<float>::Create( TAttribute<float>::FGetter::CreateSP( this, &SContentBrowserSourceTree::GetTotalHeaderHeight));
285 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinHeight(TotalHeaderHeightAttribute) .FillHeight(1.0f) [ Splitter.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .AutoHeight() [ SNullWidget::NullWidget ] ]
```

<a id="sym-1018433"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 310 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct(const FArguments & InArgs,const FName InId,const TSharedPtr<FSourcesSearch> & InSearch,TSharedRef<IScrollableWidget> InBody)
```

AST с фрагментами · строки 310–483

```
316 Объявляет — using namespace UE::ContentBrowser::Private;
318 Вызывает check(!InId.IsNone())
320 Записывает в Id значение InId
321 Записывает в bIsEmpty значение InArgs._IsEmpty
322 Записывает в bExpandedByDefault значение InArgs._ExpandedByDefault
323 Записывает в OnExpansionChanged значение InArgs._OnExpansionChanged
324 Записывает в BodyScrollableWidget значение InBody
326 Объявляет — const float HorizontalPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 10.0f : 4.0f;
331 Объявляет — const float VerticalHeaderPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? HorizontalPadding - 6.0f : 0.0f;
336 Объявляет — const float SearchButtonRightPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? 0.0f : 4.0f;
341 Объявляет — constexpr float EmptyBodyLabelPadding = 8.0f;
343 Объявляет — const FMargin HeaderPadding = FMargin(HorizontalPadding, VerticalHeaderPadding);
344 Объявляет — const FMargin ExpandableAreaPadding = FMargin(0.f, 1.f, 0.f , 0.f);
346 Объявляет — TSharedPtr<SWidget> SearchButtonWidget = SNullWidget::NullWidget;
347 Если (InSearch.IsValid())
349   Записывает в Search значение InSearch
350   Записывает в SearchButtonWidget значение SAssignNew(SearchToggleButton, SSearchToggleButton, Search->GetWidget()) .Visibility(this, &SContentBrowserSourceTreeArea::GetHeaderSearchActionVisibility) .OnSearchBoxShown(FOnSearchBoxShown::CreateSPLambda(this, [this]() { SetExpanded(true); }))
356 Объявляет — TAttribute<int32> BodyContentIndexAttribute;
357 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled() && (InArgs._IsEmpty.IsSet() || InArgs._IsEmpty.IsBound()))
360   Записывает в BodyContentIndexAttribute значение MakeAttributeSPLambda( this, [this]() { return IsEmpty() ? 1 : 0; })
367 Иначе
369   Вызывает BodyContentIndexAttribute.Set(0)
372 Операция — ChildSlot [ SAssignNew(ExpandableArea, SExpandableArea) .Style(&FContentBrowserStyle::Get().GetWidgetStyle<FExpandableAreaStyle>("ContentBrowser.AssetTreeExpandableArea")) .BorderImage(FContentBrowserStyle::Get().GetBrush("ContentBrowser.AssetTreeHeaderBrush")) .BodyBorderImage(FContentBrowserStyle::Get().GetBrush("ContentBrowser.AssetTreeBodyBrush")) .HeaderPadding(HeaderPadding) .Visibility(InArgs._Visibility) .Padding(ExpandableAreaPadding) .AllowAnimatedTransition(true) .OnAreaExpansionChanged(this, &SContentBrowserSourceTreeArea::OnAreaExpansionChanged) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) // Allows click-through to the expander button .Text(InArgs._Label) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() .Padding(0.0f) [ InArgs._HeaderContent.Widget ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(HorizontalPadding, 0.0f, SearchButtonRightPadding, 0.0f)) [ SearchButtonWidget.ToSharedRef() ] ] .BodyContent() [ SNew(SWidgetSwitcher) .WidgetIndex(BodyContentIndexAttribute) + SWidgetSwitcher::Slot() .Padding(0) [ SNew(SVerticalBox) // Search bar (if applicable) + SVerticalBox::Slot() .AutoHeight() [ // Should blend in visually with the header but technically acts like part of the body SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(FMargin(HorizontalPadding, 2.0f)) [ Search->GetWidget() ] ] + SVerticalBox::Slot() .Padding(FMargin(0, 1)) [ #if UE_SLATE_WITH_DYNAMIC_INVALIDATION SNew(SInvalidationPanel) .UseDynamicInvalidation(true) [ #endif // Surround scrollable with a scrollbox (adds drop shadows) SNew(SScrollBorder, InBody) [ BodyScrollableWidget->GetScrollWidget() ] .Style(InArgs._bEnableShadowBoxStyle ? InArgs._ShadowBoxStyle : &FCoreStyle::Get().GetWidgetStyle<FScrollBorderStyle>("ScrollBorder")) #if UE_SLATE_WITH_DYNAMIC_INVALIDATION ] #endif ] ] + SWidgetSwitcher::Slot() .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) .Padding(0) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .HeightOverride(MinBodyHeight) .Padding(EmptyBodyLabelPadding) [ SNew(SRichTextBlock) .Text(InArgs._EmptyBodyLabel) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("RichTextBlock.Italic")) .AutoWrapText(true) .Justification(ETextJustify::Center) .DecoratorStyleSet(&FAppStyle::Get()) + SRichTextBlock::ImageDecorator() ] ] ] ] ]
```

<a id="sym-1018434"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct::__anon3e4cdadd0202

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 353 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct::__anon3e4cdadd0202()
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Вызывает SetExpanded(true)
```

<a id="sym-1018435"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct::__anon3e4cdadd0302

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 363 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::Construct::__anon3e4cdadd0302()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this]
364 Возвращает IsEmpty() ? 1 : 0
```

<a id="sym-1018436"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsExpanded

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 485 · function

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsExpanded() const
```

Возвращает результат ExpandableArea->IsExpanded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает ExpandableArea->IsExpanded()
```

<a id="sym-1018437"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SetExpanded

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 490 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SetExpanded(bool bInExpanded)
```

Передаёт управление ExpandableArea->SetExpanded с аргументами bInExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает ExpandableArea->SetExpanded(bInExpanded)
```

<a id="sym-1018438"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsEmpty

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 495 · function

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsEmpty() const
```

Возвращает результат bIsEmpty.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает bIsEmpty.Get()
```

<a id="sym-1018439"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SaveSettings

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 500 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SaveSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString) const
```

AST · строки 500–510

```
502 Объявляет — const FString& IdString = Id.ToString();
504 Вызывает GConfig->SetBool(*InIniSection, *(InSettingsString + TEXT(".") + IdString + TEXT("AreaExpanded")), IsExpanded(), InIniFilename)
506 Если (Search.IsValid())
508   Вызывает GConfig->SetBool(*InIniSection, *(InSettingsString + TEXT(".") + IdString + TEXT("SearchAreaExpanded")), SearchToggleButton->IsExpanded(), InIniFilename)
```

<a id="sym-1018440"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::LoadSettings

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 512 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::LoadSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString)
```

AST · строки 512–526

```
514 Объявляет — const FString& IdString = Id.ToString();
516 Объявляет — bool bAreaExpanded = bExpandedByDefault;
517 Вызывает GConfig->GetBool(*InIniSection, *(InSettingsString + TEXT(".") + IdString + TEXT("AreaExpanded")), bAreaExpanded, InIniFilename)
518 Вызывает SetExpanded(bAreaExpanded)
520 Если (Search.IsValid())
522   Объявляет — bool bSearchAreaExpanded = false;
523   Вызывает GConfig->GetBool(*InIniSection, *(InSettingsString + TEXT(".") + IdString + TEXT("SearchAreaExpanded")), bSearchAreaExpanded, InIniFilename)
524   Вызывает SearchToggleButton->SetExpanded(bSearchAreaExpanded)
```

<a id="sym-1018441"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragEnter

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 528 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 528–534

```
530 Если (BodyScrollableWidget.IsValid())
532   Вызывает BodyScrollableWidget->GetScrollWidget()->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1018442"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragLeave

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 536 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 536–542

```
538 Если (BodyScrollableWidget.IsValid())
540   Вызывает BodyScrollableWidget->GetScrollWidget()->OnDragLeave(DragDropEvent)
```

<a id="sym-1018443"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDrop

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 544 · function

```
FReply UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 544–551

```
546 Если (BodyScrollableWidget.IsValid())
548   Возвращает BodyScrollableWidget->GetScrollWidget()->OnDrop(MyGeometry, DragDropEvent)
550 Возвращает FReply::Unhandled()
```

<a id="sym-1018444"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetSearchToggleButton

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 553 · function

```
TSharedPtr<SSearchToggleButton> UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetSearchToggleButton() const
```

AST · строки 553–556

```
555 Возвращает SearchToggleButton
```

<a id="sym-1018445"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetHeaderSearchActionVisibility

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 558 · function

```
EVisibility UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetHeaderSearchActionVisibility() const
```

AST · строки 558–561

```
560 Возвращает EVisibility::Visible
```

<a id="sym-1018446"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnAreaExpansionChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.cpp, строка 563 · function

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnAreaExpansionChanged(bool bInIsExpanded)
```

AST · строки 563–571

```
565 Если (SearchToggleButton.IsValid() && !bInIsExpanded)
567   Вызывает SearchToggleButton->SetExpanded(false)
570 Вызывает OnExpansionChanged.ExecuteIfBound(bInIsExpanded)
```

<a id="sym-1018447"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 36 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1018448"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 42 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1018449"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 57 · prototype

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TSlotBase<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1018450"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 68 · prototype

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetExpandedSizeRule() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018409)

<a id="sym-1018451"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEmptyExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 69 · prototype

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEmptyExpandedSizeRule() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018410)

<a id="sym-1018452"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetMinHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 70 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetMinHeight() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018411)

<a id="sym-1018453"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 71 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetHeaderHeight() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018412)

<a id="sym-1018454"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetInitialSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 72 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetInitialSlotSize() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018413)

<a id="sym-1018455"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 73 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetSlotSize() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018414)

<a id="sym-1018456"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEntryWidget

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 74 · prototype

```
TSharedPtr<SContentBrowserSourceTreeArea> UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::GetEntryWidget() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018415)

<a id="sym-1018457"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::IsVisible

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 76 · prototype

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::IsVisible() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018416)

<a id="sym-1018458"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::OnSlotResized

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 78 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::FSlot::OnSlotResized(float InNewSize)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018417)

<a id="sym-1018459"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Slot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 92 · prototype

```
FSlot::FSlotArguments UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Slot()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018418)

Комментарий исходника

```
@return Add a new FSlot().
```

<a id="sym-1018460"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 94 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::SLATE_BEGIN_ARGS(SContentBrowserSourceTree)
```

AST · строки 94–95

```
95 Пустое тело функции.
```

<a id="sym-1018461"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::SLATE_SLOT_ARGUMENT

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 96 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

Границы Ctags · строки 96–103

```
102 Пустое тело функции.
```

<a id="sym-1018462"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Construct

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 108 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018432)

Комментарий исходника

```
Constructs this widget with InArgs.
```

<a id="sym-1018463"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSplitter

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 110 · function

```
TSharedPtr<SSplitter> UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSplitter() const
```

AST · строки 110–110

```
110 Возвращает Splitter
```

<a id="sym-1018464"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 114 · prototype

```
FScopedWidgetSlotArguments UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::AddSlot(const int32 InAtIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018419)

<a id="sym-1018465"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlot

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 121 · prototype

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlot(const TSharedRef<SWidget> & InSlotWidget)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018421)

Комментарий исходника

```
Removes a slot from this panel which contains the specified SWidget

@param InSlotWidget The widget to match when searching through the slots
@returns The index in the children array where the slot was removed and INDEX_NONE if no slot was found matching the widget
```

<a id="sym-1018466"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlotAt

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 128 · prototype

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::RemoveSlotAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018422)

Комментарий исходника

```
Removes a slot from this panel at the specified slot index

@param InIndex The index of the slot to remove
@returns The index in the children array where the slot was removed and INDEX_NONE if there was no slot at that index
```

<a id="sym-1018467"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::ClearChildren

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 131 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::ClearChildren()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018423)

Комментарий исходника

```
Removes all children from the panel.
```

<a id="sym-1018468"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::NumSlots

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 134 · prototype

```
int32 UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::NumSlots() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018424)

Комментарий исходника

```
@return the number of slots.
```

<a id="sym-1018469"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::IsValidSlotIndex

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 137 · prototype

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::IsValidSlotIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018425)

Комментарий исходника

```
@return if it's a valid index slot index.
```

<a id="sym-1018470"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetMinHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 140 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetMinHeight(TSharedPtr<SContentBrowserSourceTreeArea> InEntryWidget) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018426)

<a id="sym-1018471"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetTotalHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 141 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetTotalHeaderHeight() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018427)

<a id="sym-1018472"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetExpandedSizeRule

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 142 · prototype

```
SSplitter::ESizeRule UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetExpandedSizeRule(TSharedPtr<SContentBrowserSourceTreeArea> InEntryWidget) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018428)

<a id="sym-1018473"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSlotSize

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 143 · prototype

```
float UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::GetSlotSize(const int32 InSlotIdx) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018429)

<a id="sym-1018474"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::OnSlotResized

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 144 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::OnSlotResized(float InNewSize,const int32 InSlotIdx)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018430)

<a id="sym-1018475"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::UpdateTotalHeaderHeight

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 145 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTree::UpdateTotalHeaderHeight()
```

[Разбор связанной реализации](symbols-1019.md#sym-1018431)

<a id="sym-1018476"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 161 · function

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SLATE_BEGIN_ARGS(SContentBrowserSourceTreeArea)
```

AST · строки 161–164

```
162 Инициализирует — : _IsEmpty(false) , _bEnableShadowBoxStyle(false)
164 Пустое тело функции.
```

<a id="sym-1018477"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SLATE_ATTRIBUTE

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 166 · prototype

```
UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SLATE_ATTRIBUTE(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Label to display in the header, ie. "Favorites"
```

<a id="sym-1018478"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsExpanded

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 198 · prototype

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsExpanded() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018436)

<a id="sym-1018479"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SetExpanded

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 199 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SetExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018437)

<a id="sym-1018480"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsEmpty

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 202 · prototype

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::IsEmpty() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018438)

Комментарий исходника

```
Returns true if the contents is "Empty", regardless of expansion state.
```

<a id="sym-1018481"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SaveSettings

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 205 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::SaveSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString) const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018439)

Комментарий исходника

```
Saves all persistent settings to config.
```

<a id="sym-1018482"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::LoadSettings

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 208 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::LoadSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018440)

Комментарий исходника

```
Loads settings from config based on the browser's InstanceName.
```

<a id="sym-1018483"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::HasSearch

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 210 · function

```
bool UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::HasSearch() const
```

Возвращает результат Search.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает Search.IsValid()
```

<a id="sym-1018484"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragEnter

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 212 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018441)

<a id="sym-1018485"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragLeave

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 213 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018442)

<a id="sym-1018486"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDrop

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 214 · prototype

```
FReply UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018443)

<a id="sym-1018487"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetSearchToggleButton

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 216 · prototype

```
TSharedPtr<SSearchToggleButton> UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetSearchToggleButton() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018444)

<a id="sym-1018488"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetHeaderSearchActionVisibility

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 219 · prototype

```
EVisibility UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::GetHeaderSearchActionVisibility() const
```

[Разбор связанной реализации](symbols-1019.md#sym-1018445)

<a id="sym-1018489"></a>

## UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnAreaExpansionChanged

Source/Editor/ContentBrowser/Private/Widgets/SContentBrowserSourceTree.h, строка 221 · prototype

```
void UE::Editor::ContentBrowser::Private::SContentBrowserSourceTreeArea::OnAreaExpansionChanged(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-1019.md#sym-1018446)

<a id="sym-1018490"></a>

## UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::~TWidgetDesiredSizeSwitcher

Source/Editor/ContentBrowser/Private/Widgets/WidgetSizeSwitcher.h, строка 23 · prototype

```
UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::~TWidgetDesiredSizeSwitcher()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018491"></a>

## UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::TWidgetDesiredSizeSwitcher

Source/Editor/ContentBrowser/Private/Widgets/WidgetSizeSwitcher.h, строка 25 · function

```
UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::TWidgetDesiredSizeSwitcher(const TSharedPtr<SWidget> & InSubjectWidget,const TSharedPtr<SWidget> & InMaxSizeReferenceWidget,const FInt16Range & InSizeRange)
```

AST · строки 25–33

```
29 Инициализирует — : SubjectWidget(InSubjectWidget) , MaxSizeReferenceWidget(InMaxSizeReferenceWidget) , SizeRange(InSizeRange)
32 Пустое тело функции.
```

<a id="sym-1018492"></a>

## UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::SetMaxSizeReferenceWidget

Source/Editor/ContentBrowser/Private/Widgets/WidgetSizeSwitcher.h, строка 35 · function

```
void UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::SetMaxSizeReferenceWidget(const TSharedPtr<SWidget> & InWidget)
```

AST · строки 35–41

```
37 Если (InWidget != MaxSizeReferenceWidget)
39   Записывает в MaxSizeReferenceWidget значение InWidget
```

<a id="sym-1018493"></a>

## UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::SetSizeRange

Source/Editor/ContentBrowser/Private/Widgets/WidgetSizeSwitcher.h, строка 43 · function

```
void UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::SetSizeRange(const FInt16Range & InRange)
```

AST · строки 43–49

```
45 Если (SizeRange != InRange)
47   Записывает в SizeRange значение InRange
```

<a id="sym-1018494"></a>

## UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::GetDesiredSizeOverride

Source/Editor/ContentBrowser/Private/Widgets/WidgetSizeSwitcher.h, строка 51 · function

```
float UE::Editor::ContentBrowser::Private::TWidgetDesiredSizeSwitcher::GetDesiredSizeOverride()
```

AST · строки 51–74

```
53 Объявляет — const int16 CurrentSubjectWidgetDesiredSize = static_cast<int16>(FMath::FloorToInt(SubjectWidget->GetDesiredSize()[Axis - 1] - UE_KINDA_SMALL_NUMBER));
54 Объявляет — const int16 MaxSize = MaxSizeReferenceWidget.IsValid() ? static_cast<int16>(FMath::FloorToInt(MaxSizeReferenceWidget->GetPaintSpaceGeometry().Size[Axis - 1] - UE_KINDA_SMALL_NUMBER)) : SizeRange.GetUpperBound().GetValue();
60 Если (CurrentSubjectWidgetDesiredSize == LastSubjectWidgetDesiredSize && MaxSize == LastMaxSize)
63   Возвращает LastDesiredSizeOverride
66 Записывает в LastMaxSize значение MaxSize
67 Записывает в LastSubjectWidgetDesiredSize значение CurrentSubjectWidgetDesiredSize
69 Объявляет — const int16 MinSize = SizeRange.GetLowerBound().GetValue();
71 Записывает в LastDesiredSizeOverride значение LastSubjectWidgetDesiredSize > MinSize ? MaxSize : MinSize
73 Возвращает LastDesiredSizeOverride
```

<a id="sym-1018495"></a>

## FAssetTextFilter::FAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 23 · prototype

```
FAssetTextFilter::FAssetTextFilter()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015447)

<a id="sym-1018496"></a>

## FAssetTextFilter::~FAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 24 · prototype

```
FAssetTextFilter::~FAssetTextFilter()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015448)

<a id="sym-1018497"></a>

## FAssetTextFilter::FAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 27 · prototype

```
FAssetTextFilter::FAssetTextFilter(FAssetTextFilter && Other)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1018498"></a>

## FAssetTextFilter::operator =

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 28 · prototype

```
FAssetTextFilter & FAssetTextFilter::operator =(FAssetTextFilter && Other)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1018499"></a>

## FAssetTextFilter::FAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 30 · prototype

```
FAssetTextFilter::FAssetTextFilter(const FAssetTextFilter & Other)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1018500"></a>

## FAssetTextFilter::operator =

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 31 · prototype

```
FAssetTextFilter & FAssetTextFilter::operator =(const FAssetTextFilter & Other)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1018501"></a>

## FAssetTextFilter::Compile

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 38 · prototype

```
TSharedPtr<FCompiledAssetTextFilter> FAssetTextFilter::Compile()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015450)

Комментарий исходника

```
Create a compiled filter which can safely be used on other threads.
Combines the primary text filter with custom saved filters.
```

<a id="sym-1018502"></a>

## FAssetTextFilter::IsEmpty

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 41 · prototype

```
bool FAssetTextFilter::IsEmpty() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015449)

Комментарий исходника

```
Returns true if the filter contains no primary text and no custom saved queries
```

<a id="sym-1018503"></a>

## FAssetTextFilter::SetCustomTextFilters

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 44 · prototype

```
void FAssetTextFilter::SetCustomTextFilters(TArray<FText> InQueries)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015451)

Комментарий исходника

```
Provides a set of saved filters/queries to be performed asynchronously alongside the main text filtering.
```

<a id="sym-1018504"></a>

## FAssetTextFilter::GetRawFilterText

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 47 · prototype

```
FText FAssetTextFilter::GetRawFilterText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015453)

Комментарий исходника

```
Returns the unsanitized and unsplit filter terms
```

<a id="sym-1018505"></a>

## FAssetTextFilter::SetRawFilterText

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 50 · prototype

```
void FAssetTextFilter::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015454)

Комментарий исходника

```
Set the Text to be used as the Filter's restrictions
```

<a id="sym-1018506"></a>

## FAssetTextFilter::GetFilterErrorText

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 53 · prototype

```
FText FAssetTextFilter::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015455)

Комментарий исходника

```
Get the last error returned from lexing or compiling the current filter text
```

<a id="sym-1018507"></a>

## FAssetTextFilter::SetIncludeClassName

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 56 · prototype

```
void FAssetTextFilter::SetIncludeClassName(const bool InIncludeClassName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015456)

Комментарий исходника

```
If bIncludeClassName is true, the text filter will include an asset's class name in the search
```

<a id="sym-1018508"></a>

## FAssetTextFilter::SetIncludeAssetPath

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 59 · prototype

```
void FAssetTextFilter::SetIncludeAssetPath(const bool InIncludeAssetPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015457)

Комментарий исходника

```
If bIncludeAssetPath is true, the text filter will match against full Asset path
```

<a id="sym-1018509"></a>

## FAssetTextFilter::GetIncludeAssetPath

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 62 · prototype

```
bool FAssetTextFilter::GetIncludeAssetPath() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015458)

Комментарий исходника

```
Returns the last value set with SetIncludeAssetPath
```

<a id="sym-1018510"></a>

## FAssetTextFilter::SetIncludeCollectionNames

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 65 · prototype

```
void FAssetTextFilter::SetIncludeCollectionNames(const bool InIncludeCollectionNames)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015459)

Комментарий исходника

```
If bIncludeCollectionNames is true, the text filter will match against collection names as well
```

<a id="sym-1018511"></a>

## FAssetTextFilter::GetIncludeCollectionNames

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 68 · prototype

```
bool FAssetTextFilter::GetIncludeCollectionNames() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015460)

Комментарий исходника

```
Returns the last value set with SetIncludeCollectionNames
```

<a id="sym-1018512"></a>

## FAssetTextFilter::OnChanged

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 71 · function

```
FSimpleMulticastDelegate & FAssetTextFilter::OnChanged()
```

Границы Ctags · строки 71–71

```
71 Возвращает ChangedEvent
```

<a id="sym-1018513"></a>

## FAssetTextFilter::HandleCollectionContainerCreated

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 75 · prototype

```
void FAssetTextFilter::HandleCollectionContainerCreated(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015461)

Комментарий исходника

```
Handles an on collection container created event
```

<a id="sym-1018514"></a>

## FAssetTextFilter::HandleCollectionContainerDestroyed

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 78 · prototype

```
void FAssetTextFilter::HandleCollectionContainerDestroyed(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015462)

Комментарий исходника

```
Handles an on collection container destroyed event
```

<a id="sym-1018515"></a>

## FAssetTextFilter::HandleIsHiddenChanged

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 81 · prototype

```
void FAssetTextFilter::HandleIsHiddenChanged(ICollectionContainer & CollectionContainer,bool bIsHidden)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015464)

Комментарий исходника

```
Handles an on collection container is hidden changed event
```

<a id="sym-1018516"></a>

## FAssetTextFilter::HandleCollectionCreated

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 84 · prototype

```
void FAssetTextFilter::HandleCollectionCreated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015466)

Комментарий исходника

```
Handles an on collection created event
```

<a id="sym-1018517"></a>

## FAssetTextFilter::HandleCollectionDestroyed

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 87 · prototype

```
void FAssetTextFilter::HandleCollectionDestroyed(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015467)

Комментарий исходника

```
Handles an on collection destroyed event
```

<a id="sym-1018518"></a>

## FAssetTextFilter::HandleCollectionRenamed

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 90 · prototype

```
void FAssetTextFilter::HandleCollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015469)

Комментарий исходника

```
Handles an on collection renamed event
```

<a id="sym-1018519"></a>

## FAssetTextFilter::HandleCollectionUpdated

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 93 · prototype

```
void FAssetTextFilter::HandleCollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015470)

Комментарий исходника

```
Handles an on collection updated event
```

<a id="sym-1018520"></a>

## FAssetTextFilter::BroadcastChangedEvent

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 95 · function

```
void FAssetTextFilter::BroadcastChangedEvent() const
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1018521"></a>

## FCompiledAssetTextFilter::FPrivateToken::FPrivateToken

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 146 · prototype

```
FCompiledAssetTextFilter::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018522"></a>

## FCompiledAssetTextFilter::FCompiledAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 149 · prototype

```
FCompiledAssetTextFilter::FCompiledAssetTextFilter(FPrivateToken,TSharedRef<const FTextFilterExpressionEvaluator> InSharedEvaluator,TSharedPtr<const TArray<FCollectionRef>> InReferencedDynamicCollections,TSharedPtr<const TArray<TSharedPtr<ICollectionContainer>>> InCollectionContainers,bool InIncludeClassName,bool InIncludeAssetPath,bool InIncludeCollectionNames)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 354](symbols-1016.md#sym-1015472)

<a id="sym-1018523"></a>

## FCompiledAssetTextFilter::~FCompiledAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 157 · prototype

```
FCompiledAssetTextFilter::~FCompiledAssetTextFilter()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018524"></a>

## FCompiledAssetTextFilter::FCompiledAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 159 · prototype

```
FCompiledAssetTextFilter::FCompiledAssetTextFilter(FCompiledAssetTextFilter &&)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018525"></a>

## FCompiledAssetTextFilter::operator =

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 160 · prototype

```
FCompiledAssetTextFilter & FCompiledAssetTextFilter::operator =(FCompiledAssetTextFilter &&)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1018526"></a>

## FCompiledAssetTextFilter::CloneForThreading

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 166 · prototype

```
FCompiledAssetTextFilter FCompiledAssetTextFilter::CloneForThreading()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015472)

Комментарий исходника

```
Clone a copy of this which shares filtering data but can be used on a different thread to the original. 
Each FCompiledAssetTextFilter should only be used on a single thread at once.
```

<a id="sym-1018527"></a>

## FCompiledAssetTextFilter::PassesFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 172 · prototype

```
bool FCompiledAssetTextFilter::PassesFilter(FAssetFilterType InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015473)

Комментарий исходника

```
Non-const method to check an item against the filter, using member fields to amortize memory allocations for
many such checks
```

<a id="sym-1018528"></a>

## FCompiledAssetTextFilter::PassesFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 173 · prototype

```
bool FCompiledAssetTextFilter::PassesFilter(FAssetFilterType InItem,FStringView InItemVersePath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015474)

<a id="sym-1018529"></a>

## FCompiledAssetTextFilter::TestBasicStringExpression

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 176 · prototype

```
bool FCompiledAssetTextFilter::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015475)

Комментарий исходника

```
Test the given value against the strings extracted from the current item
```

<a id="sym-1018530"></a>

## FCompiledAssetTextFilter::TestComplexExpression

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 180 · prototype

```
bool FCompiledAssetTextFilter::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015477)

Комментарий исходника

```
Perform a complex expression test for the current item
```

<a id="sym-1018531"></a>

## FCompiledAssetTextFilter::FCompiledAssetTextFilter

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 187 · prototype

```
FCompiledAssetTextFilter::FCompiledAssetTextFilter(FCompiledAssetTextFilter &)
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018532"></a>

## FCompiledAssetTextFilter::operator =

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 188 · prototype

```
FCompiledAssetTextFilter & FCompiledAssetTextFilter::operator =(const FCompiledAssetTextFilter &)
```

Явное объявление · строки 188–188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1018533"></a>

## IAssetTextFilterHandler::~IAssetTextFilterHandler

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 244 · prototype

```
IAssetTextFilterHandler::~IAssetTextFilterHandler()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018534"></a>

## IAssetTextFilterHandler::HandleTextFilterValue

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 256 · prototype

```
bool IAssetTextFilterHandler::HandleTextFilterValue(const FContentBrowserItem & InContentBrowserItem,const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018535"></a>

## IAssetTextFilterHandler::HandleTextFilterKeyValue

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 273 · prototype

```
bool IAssetTextFilterHandler::HandleTextFilterKeyValue(const FContentBrowserItem & InContentBrowserItem,const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,bool & bOutIsMatch)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018536"></a>

## IAssetTextFilterHandler::RegisterHandler

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 281 · prototype

```
void IAssetTextFilterHandler::RegisterHandler()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015479)

Комментарий исходника

```
Call on your derived instance of IAssetTextFilterHandler to have it participate in asset text filtering.
```

<a id="sym-1018537"></a>

## IAssetTextFilterHandler::UnregisterHandler

Source/Editor/ContentBrowser/Public/AssetTextFilter.h, строка 283 · prototype

```
void IAssetTextFilterHandler::UnregisterHandler()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015480)

Комментарий исходника

```
Call on your derived instance of IAssetTextFilterHandler to remove it from asset text filtering.
```

<a id="sym-1018538"></a>

## FAssetViewContentSources::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 10 · prototype

```
FAssetViewContentSources::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnEnumerateCustomSourceItemDatas,TFunctionRef<bool (class FContentBrowserItemData &&)>)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnEnumerateCustomSourceItemDatas,TFunctionRef<bool (class FContentBrowserItemData &&)>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018539"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 15 · prototype

```
FAssetViewContentSources::FAssetViewContentSources()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018540"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 17 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(FName InVirtualPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015486)

<a id="sym-1018541"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 18 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(TArray<FName> InVirtualPaths)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015487)

<a id="sym-1018542"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 20 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(FCollectionRef InCollection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015488)

<a id="sym-1018543"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 21 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(TArray<FCollectionRef> InCollections)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015489)

<a id="sym-1018544"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 23 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(TArray<FName> InVirtualPaths,TArray<FCollectionRef> InCollections)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015490)

<a id="sym-1018545"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 25 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(const FAssetViewContentSources &)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018546"></a>

## FAssetViewContentSources::FAssetViewContentSources

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 26 · prototype

```
FAssetViewContentSources::FAssetViewContentSources(FAssetViewContentSources &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018547"></a>

## FAssetViewContentSources::operator =

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 28 · prototype

```
FAssetViewContentSources & FAssetViewContentSources::operator =(const FAssetViewContentSources &)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1018548"></a>

## FAssetViewContentSources::operator =

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 29 · prototype

```
FAssetViewContentSources & FAssetViewContentSources::operator =(FAssetViewContentSources &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1018549"></a>

## FAssetViewContentSources::IsEmpty

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 31 · function

```
bool FAssetViewContentSources::IsEmpty() const
```

AST · строки 31–34

```
33 Возвращает VirtualPaths.IsEmpty() && Collections.IsEmpty()
```

<a id="sym-1018550"></a>

## FAssetViewContentSources::HasVirtualPaths

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 36 · function

```
bool FAssetViewContentSources::HasVirtualPaths() const
```

AST · строки 36–39

```
38 Возвращает !VirtualPaths.IsEmpty()
```

<a id="sym-1018551"></a>

## FAssetViewContentSources::GetVirtualPaths

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 41 · function

```
const TArray<FName> & FAssetViewContentSources::GetVirtualPaths() const
```

Границы Ctags · строки 41–44

```
43 Возвращает VirtualPaths
```

<a id="sym-1018552"></a>

## FAssetViewContentSources::SetVirtualPath

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 46 · prototype

```
void FAssetViewContentSources::SetVirtualPath(FName InVirtualPath)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015491)

<a id="sym-1018553"></a>

## FAssetViewContentSources::SetVirtualPaths

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 47 · prototype

```
void FAssetViewContentSources::SetVirtualPaths(const TArray<FName> & InVirtualPaths)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015492)

<a id="sym-1018554"></a>

## FAssetViewContentSources::HasCollections

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 49 · function

```
bool FAssetViewContentSources::HasCollections() const
```

AST · строки 49–52

```
51 Возвращает !Collections.IsEmpty()
```

<a id="sym-1018555"></a>

## FAssetViewContentSources::GetCollections

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 54 · function

```
const TArray<FCollectionRef> & FAssetViewContentSources::GetCollections() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Collections
```

<a id="sym-1018556"></a>

## FAssetViewContentSources::SetCollection

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 59 · prototype

```
void FAssetViewContentSources::SetCollection(const FCollectionRef & InCollection)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015493)

<a id="sym-1018557"></a>

## FAssetViewContentSources::SetCollections

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 60 · prototype

```
void FAssetViewContentSources::SetCollections(const TArray<FCollectionRef> & InCollections)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015494)

<a id="sym-1018558"></a>

## FAssetViewContentSources::IsIncludingVirtualPaths

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 62 · function

```
bool FAssetViewContentSources::IsIncludingVirtualPaths() const
```

AST · строки 62–65

```
64 Возвращает bIncludeVirtualPaths
```

<a id="sym-1018559"></a>

## FAssetViewContentSources::IsDynamicCollection

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 67 · prototype

```
bool FAssetViewContentSources::IsDynamicCollection() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015495)

<a id="sym-1018560"></a>

## FAssetViewContentSources::Reset

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 69 · prototype

```
void FAssetViewContentSources::Reset()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015496)

<a id="sym-1018561"></a>

## FAssetViewContentSources::SanitizeCollections

Source/Editor/ContentBrowser/Public/AssetViewContentSources.h, строка 72 · prototype

```
void FAssetViewContentSources::SanitizeCollections()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015497)

<a id="sym-1018562"></a>

## FAssetViewSortManager::FAssetViewSortManager

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 25 · prototype

```
UE_API FAssetViewSortManager::FAssetViewSortManager()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015545)

Комментарий исходника

```
Constructor
```

<a id="sym-1018563"></a>

## FAssetViewSortManager::ResetSort

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 28 · prototype

```
UE_API void FAssetViewSortManager::ResetSort()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015546)

Комментарий исходника

```
Reset the sort mode back to default
```

<a id="sym-1018564"></a>

## FAssetViewSortManager::SortList

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 31 · prototype

```
UE_API void FAssetViewSortManager::SortList(TArray<TSharedPtr<FAssetViewItem>> & AssetItems,const FName & MajorityAssetType,const TArray<FAssetViewCustomColumn> & CustomColumns) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015549)

Комментарий исходника

```
Sorts a list using the current ColumnId and Mode. Supply a MajorityAssetType to help discover sorting type (numerical vs alphabetical)
```

<a id="sym-1018565"></a>

## FAssetViewSortManager::ExportColumnsToCSV

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 34 · prototype

```
UE_API void FAssetViewSortManager::ExportColumnsToCSV(TArray<TSharedPtr<FAssetViewItem>> & AssetItems,TArray<FName> & ColumnList,const TArray<FAssetViewCustomColumn> & CustomColumns,FString & OutString) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015553)

Комментарий исходника

```
Exports the list of asset items to CSV, in order and with the listed columns
```

<a id="sym-1018566"></a>

## FAssetViewSortManager::SetOrToggleSortColumn

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 37 · prototype

```
UE_API bool FAssetViewSortManager::SetOrToggleSortColumn(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015556)

Комментарий исходника

```
Sets the sort mode based on the column that was clicked, returns true if newly assigned
```

<a id="sym-1018567"></a>

## FAssetViewSortManager::SetSortColumnId

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 40 · prototype

```
UE_API void FAssetViewSortManager::SetSortColumnId(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015554)

Комментарий исходника

```
Sets the column to sort
```

<a id="sym-1018568"></a>

## FAssetViewSortManager::SetSortMode

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 43 · prototype

```
UE_API void FAssetViewSortManager::SetSortMode(const EColumnSortPriority::Type InSortPriority,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015555)

Комментарий исходника

```
Sets the current sort mode
```

<a id="sym-1018569"></a>

## FAssetViewSortManager::GetSortMode

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 46 · function

```
EColumnSortMode::Type FAssetViewSortManager::GetSortMode(const EColumnSortPriority::Type InSortPriority) const
```

AST · строки 46–46

```
46 Вызывает check(InSortPriority < EColumnSortPriority::Max)
46 Возвращает SortMode[InSortPriority]
```

<a id="sym-1018570"></a>

## FAssetViewSortManager::GetSortColumnId

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 49 · function

```
FName FAssetViewSortManager::GetSortColumnId(const EColumnSortPriority::Type InSortPriority) const
```

AST · строки 49–49

```
49 Вызывает check(InSortPriority < EColumnSortPriority::Max)
49 Возвращает SortColumnId[InSortPriority]
```

<a id="sym-1018571"></a>

## FAssetViewSortManager::FindAndRefreshCustomColumn

Source/Editor/ContentBrowser/Public/AssetViewSortManager.h, строка 52 · prototype

```
UE_API bool FAssetViewSortManager::FindAndRefreshCustomColumn(const TArray<TSharedPtr<FAssetViewItem>> & AssetItems,const FName ColumnName,const TArray<FAssetViewCustomColumn> & CustomColumns,UObject::FAssetRegistryTag::ETagType & TagType) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015547)

Комментарий исходника

```
Refresh a custom column if needed.  If found, returns true with TagType parameter set
```

<a id="sym-1018572"></a>

## FAssetViewItem::FAssetViewItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 37 · prototype

```
FAssetViewItem::FAssetViewItem(int32 Index)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015557)

<a id="sym-1018573"></a>

## FAssetViewItem::FAssetViewItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 39 · prototype

```
FAssetViewItem::FAssetViewItem(int32 Index,FContentBrowserItem && InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015558)

<a id="sym-1018574"></a>

## FAssetViewItem::FAssetViewItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 40 · prototype

```
FAssetViewItem::FAssetViewItem(int32 Index,const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015559)

<a id="sym-1018575"></a>

## FAssetViewItem::FAssetViewItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 42 · prototype

```
FAssetViewItem::FAssetViewItem(int32 Index,FContentBrowserItemData && InItemData)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015560)

<a id="sym-1018576"></a>

## FAssetViewItem::FAssetViewItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 43 · prototype

```
FAssetViewItem::FAssetViewItem(int32 Index,const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015561)

<a id="sym-1018577"></a>

## FAssetViewItem::ResetItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 46 · prototype

```
void FAssetViewItem::ResetItemData(int32 OldIndex,int32 Index,FContentBrowserItemData InItemData)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015562)

Комментарий исходника

```
When recycling an object, clear the item data and replace it with the given data.
```

<a id="sym-1018578"></a>

## FAssetViewItem::AppendItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 48 · prototype

```
void FAssetViewItem::AppendItemData(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015564)

<a id="sym-1018579"></a>

## FAssetViewItem::AppendItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 50 · prototype

```
void FAssetViewItem::AppendItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015565)

<a id="sym-1018580"></a>

## FAssetViewItem::RemoveItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 52 · prototype

```
void FAssetViewItem::RemoveItemData(const FContentBrowserItem & InItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015566)

<a id="sym-1018581"></a>

## FAssetViewItem::RemoveItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 54 · prototype

```
void FAssetViewItem::RemoveItemData(const FContentBrowserItemData & InItemData)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015567)

<a id="sym-1018582"></a>

## FAssetViewItem::RemoveItemData

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 56 · prototype

```
void FAssetViewItem::RemoveItemData(const FContentBrowserMinimalItemData & InItemKey)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015568)

<a id="sym-1018583"></a>

## FAssetViewItem::ConfigureAssetPathText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 59 · prototype

```
UE_INTERNAL void FAssetViewItem::ConfigureAssetPathText(bool bInShowingContentVersePath)
```

Комментарий исходника

```
Configures the type of path GetAssetPathText should return.
```

<a id="sym-1018584"></a>

## FAssetViewItem::CacheVersePathTextForTextFiltering

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 62 · prototype

```
UE_INTERNAL void FAssetViewItem::CacheVersePathTextForTextFiltering()
```

Комментарий исходника

```
Caches the Verse path to use when filtering items.
```

<a id="sym-1018585"></a>

## FAssetViewItem::GetAssetClassText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 65 · prototype

```
UE_INTERNAL FText FAssetViewItem::GetAssetClassText() const
```

Комментарий исходника

```
Gets the asset class name to use when viewing.
```

<a id="sym-1018586"></a>

## FAssetViewItem::GetAssetPathText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 68 · prototype

```
UE_INTERNAL const FText & FAssetViewItem::GetAssetPathText() const
```

Комментарий исходника

```
Gets the asset path to use when viewing or sorting the path column.
```

<a id="sym-1018587"></a>

## FAssetViewItem::GetVersePathTextForTextFiltering

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 71 · prototype

```
UE_INTERNAL const FText & FAssetViewItem::GetVersePathTextForTextFiltering() const
```

Комментарий исходника

```
Gets the Verse path to use when filtering items. Requires a call to CacheVersePathTextForTextFiltering first.
```

<a id="sym-1018588"></a>

## FAssetViewItem::ClearCachedCustomColumns

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 74 · prototype

```
void FAssetViewItem::ClearCachedCustomColumns()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015574)

Комментарий исходника

```
Clear cached custom column data
```

<a id="sym-1018589"></a>

## FAssetViewItem::CacheCustomColumns

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 80 · prototype

```
void FAssetViewItem::CacheCustomColumns(TArrayView<const FAssetViewCustomColumn> CustomColumns,const bool bUpdateSortData,const bool bUpdateDisplayText,const bool bUpdateExisting)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015575)

Комментарий исходника

```
Updates cached custom column data (only does something for files) 
@param bUpdateExisting If true, only updates existing columns, if false only adds missing columns
```

<a id="sym-1018590"></a>

## FAssetViewItem::GetCustomColumnDisplayValue

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 83 · prototype

```
bool FAssetViewItem::GetCustomColumnDisplayValue(const FName ColumnName,FText & OutText) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015576)

Комментарий исходника

```
Get the display value of a custom column on this item
```

<a id="sym-1018591"></a>

## FAssetViewItem::GetCustomColumnValue

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 86 · prototype

```
bool FAssetViewItem::GetCustomColumnValue(const FName ColumnName,FString & OutString,UObject::FAssetRegistryTag::ETagType * OutType=nullptr) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015577)

Комментарий исходника

```
Get the value (and optionally also the type) of a custom column on this item
```

<a id="sym-1018592"></a>

## FAssetViewItem::GetTagValue

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 89 · prototype

```
bool FAssetViewItem::GetTagValue(const FName Tag,FString & OutString,UObject::FAssetRegistryTag::ETagType * OutType=nullptr) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015578)

Комментарий исходника

```
Get the value (and optionally also the type) of a named tag on this item
```

<a id="sym-1018593"></a>

## FAssetViewItem::GetItemAssetAccessSpecifier

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 98 · prototype

```
bool FAssetViewItem::GetItemAssetAccessSpecifier(EAssetAccessSpecifier & OutAssetAccessSpecifier) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015579)

Комментарий исходника

```
Query the EAssetAccessSpecifier of the item.

@param OutAssetAccessSpecifier The EAssetAccessSpecifier reference that will be filled.

@return True if OutAssetAccessSpecifier was filled.
```

<a id="sym-1018594"></a>

## FAssetViewItem::GetItemAssetAccessSpecifierText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 105 · prototype

```
FText FAssetViewItem::GetItemAssetAccessSpecifierText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015580)

Комментарий исходника

```
Query a readable FText of the EAssetAccessSpecifier for the item.

@return If the item has a modifiable EAssetAccessSpecifier, then a readable text version. Otherwise blank.
```

<a id="sym-1018595"></a>

## FAssetViewItem::GetItemAssetAccessSpecifierIconStyleName

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 112 · prototype

```
FName FAssetViewItem::GetItemAssetAccessSpecifierIconStyleName(const TCHAR * InSizeSuffix=TEXT ("")) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015581)

Комментарий исходника

```
Query the icon brush style name to use for the EAssetAccessSpecifier of the item.

@return If the item has a modifiable EAssetAccessSpecifier, then the style name of the brush to use. Otherwise NAME_None.
```

<a id="sym-1018596"></a>

## FAssetViewItem::CanModifyItemAssetAccessSpecifier

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 119 · prototype

```
bool FAssetViewItem::CanModifyItemAssetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015585)

Комментарий исходника

```
Query the item's ability to modify its EAssetAccessSpecifier.

@return True if the item has an EAssetAccessSpecifier that can be modified.
```

<a id="sym-1018597"></a>

## FAssetViewItem::GetPublicAssetAccessSpecifierIconStyleName

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 122 · prototype

```
FName FAssetViewItem::GetPublicAssetAccessSpecifierIconStyleName(const TCHAR * InSizeSuffix=TEXT (""))
```

[Разбор связанной реализации](symbols-1016.md#sym-1015582)

Комментарий исходника

```
Returns the brush style name to use for a public asset access specifier
```

<a id="sym-1018598"></a>

## FAssetViewItem::GetPrivateAssetAccessSpecifierIconStyleName

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 125 · prototype

```
FName FAssetViewItem::GetPrivateAssetAccessSpecifierIconStyleName(const TCHAR * InSizeSuffix=TEXT (""))
```

[Разбор связанной реализации](symbols-1016.md#sym-1015583)

Комментарий исходника

```
Returns the brush style name to use for a private asset access specifier
```

<a id="sym-1018599"></a>

## FAssetViewItem::GetEpicInternalAssetAccessSpecifierIconStyleName

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 128 · prototype

```
FName FAssetViewItem::GetEpicInternalAssetAccessSpecifierIconStyleName(const TCHAR * InSizeSuffix=TEXT (""))
```

[Разбор связанной реализации](symbols-1016.md#sym-1015584)

Комментарий исходника

```
Returns the brush style name to use for an Epic Internal asset access specifier
```

<a id="sym-1018600"></a>

## FAssetViewItem::GetItem

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 131 · prototype

```
const FContentBrowserItem & FAssetViewItem::GetItem() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015586)

Комментарий исходника

```
Get the underlying Content Browser item
```

<a id="sym-1018601"></a>

## FAssetViewItem::IsFolder

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 133 · prototype

```
bool FAssetViewItem::IsFolder() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015587)

<a id="sym-1018602"></a>

## FAssetViewItem::IsFile

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 135 · prototype

```
bool FAssetViewItem::IsFile() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015588)

<a id="sym-1018603"></a>

## FAssetViewItem::IsTemporary

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 137 · prototype

```
bool FAssetViewItem::IsTemporary() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015589)

<a id="sym-1018604"></a>

## FAssetViewItem::BroadcastItemDataChanged

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 142 · prototype

```
void FAssetViewItem::BroadcastItemDataChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015563)

Комментарий исходника

```
Called when the view explicitly wants to notify widgets of changes
Not called during bulk rebuilds when the view will be re-populated even if items are being recycled
Updates cached paths then raises the OnItemDataChanged event.
```

<a id="sym-1018605"></a>

## FAssetViewItem::OnItemDataChanged

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 145 · prototype

```
FSimpleMulticastDelegate & FAssetViewItem::OnItemDataChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015590)

Комментарий исходника

```
Get the event fired when the data for this item changes
```

<a id="sym-1018606"></a>

## FAssetViewItem::OnRenameRequested

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 148 · prototype

```
FSimpleDelegate & FAssetViewItem::OnRenameRequested()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015591)

Комментарий исходника

```
Get the event fired whenever a rename is requested
```

<a id="sym-1018607"></a>

## FAssetViewItem::OnRenameCanceled

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 151 · prototype

```
FSimpleDelegate & FAssetViewItem::OnRenameCanceled()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015592)

Комментарий исходника

```
Get the event fired whenever a rename is canceled
```

<a id="sym-1018608"></a>

## FAssetViewItem::ItemToString_Debug

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 154 · prototype

```
FString FAssetViewItem::ItemToString_Debug(TSharedPtr<FAssetViewItem> AssetItem)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015593)

Комментарий исходника

```
Helper function to turn an item into a string for debugging
```

<a id="sym-1018609"></a>

## FAssetViewItem::CacheAssetPathText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 157 · prototype

```
void FAssetViewItem::CacheAssetPathText()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015594)

<a id="sym-1018610"></a>

## FAssetViewItem::CacheVersePathText

Source/Editor/ContentBrowser/Public/AssetViewTypes.h, строка 158 · prototype

```
void FAssetViewItem::CacheVersePathText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015595)

<a id="sym-1018611"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 64 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnRenameBegin,const TSharedPtr<FAssetViewItem> &,const FString &,const FSlateRect &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameBegin,const TSharedPtr<FAssetViewItem> &,const FString &,const FSlateRect &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1018612"></a>

## FAssetViewItemHelper::CreateListItemContents

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 75 · prototype

```
TSharedRef<SWidget> FAssetViewItemHelper::CreateListItemContents(SAssetListItem * const InListItem,const TSharedRef<SWidget> & InThumbnail,FName & OutItemShadowBorder,const FMargin & InFolderOverlayPadding=FMargin (0.f))
```

[Разбор связанной реализации](symbols-1016.md#sym-1015598)

<a id="sym-1018613"></a>

## FAssetViewItemHelper::CreateTileItemContents

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 76 · prototype

```
TSharedRef<SWidget> FAssetViewItemHelper::CreateTileItemContents(SAssetTileItem * const InTileItem,const TSharedRef<SWidget> & InThumbnail,FName & OutItemShadowBorder,const FMargin & InFolderOverlayPadding=FMargin (0.f),bool bShowAssetAccessSpecifier=false)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015599)

<a id="sym-1018614"></a>

## FAssetViewItemHelper::CreateListTileItemContents

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 80 · prototype

```
TSharedRef<SWidget> FAssetViewItemHelper::CreateListTileItemContents(T * const InTileOrListItem,const TSharedRef<SWidget> & InThumbnail,FName & OutItemShadowBorder,const FMargin & InFolderOverlayPadding,bool bShowAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015600)

<a id="sym-1018615"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 87 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1018616"></a>

## SAssetTileView::SupportsKeyboardFocus

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 94 · function

```
bool SAssetTileView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1018617"></a>

## SAssetTileView::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 95 · prototype

```
void SAssetTileView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015608)

<a id="sym-1018618"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 102 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1018619"></a>

## SAssetListView::SupportsKeyboardFocus

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 109 · function

```
bool SAssetListView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1018620"></a>

## SAssetListView::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 110 · prototype

```
void SAssetListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015609)

<a id="sym-1018621"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 117 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-1018622"></a>

## SAssetColumnView::SupportsKeyboardFocus

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 124 · function

```
bool SAssetColumnView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1018623"></a>

## SAssetColumnView::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 125 · prototype

```
void SAssetColumnView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015610)

<a id="sym-1018624"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 132 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–132

```
132 Возвращает true
```

<a id="sym-1018625"></a>

## SAssetViewItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 142 · function

```
SAssetViewItem::SLATE_BEGIN_ARGS(SAssetViewItem)
```

AST · строки 142–146

```
143 Инициализирует — : _ShouldAllowToolTip(true) , _ThumbnailEditMode(false) , _ShowAssetAccessSpecifier(false)
146 Пустое тело функции.
```

<a id="sym-1018626"></a>

## SAssetViewItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 149 · prototype

```
SAssetViewItem::SLATE_ARGUMENT(TSharedPtr<FAssetViewItem>,AssetItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the asset this item represents
```

<a id="sym-1018627"></a>

## SAssetViewItem::Construct

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 196 · prototype

```
void SAssetViewItem::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015612)

Комментарий исходника

```
Performs common initialization logic for all asset view items
```

<a id="sym-1018628"></a>

## SAssetViewItem::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 199 · prototype

```
void SAssetViewItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015613)

Комментарий исходника

```
NOTE: Any functions overridden from the base widget classes *must* also be overridden by SAssetColumnViewRow and forwarded on to its internal item
```

<a id="sym-1018629"></a>

## SAssetViewItem::GetToolTip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 200 · prototype

```
TSharedPtr<IToolTip> SAssetViewItem::GetToolTip()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015614)

<a id="sym-1018630"></a>

## SAssetViewItem::OnDragEnter

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 201 · prototype

```
void SAssetViewItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015615)

<a id="sym-1018631"></a>

## SAssetViewItem::OnDragLeave

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 202 · prototype

```
void SAssetViewItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015616)

<a id="sym-1018632"></a>

## SAssetViewItem::OnDragOver

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 203 · prototype

```
FReply SAssetViewItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015617)

<a id="sym-1018633"></a>

## SAssetViewItem::OnDrop

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 204 · prototype

```
FReply SAssetViewItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015619)

<a id="sym-1018634"></a>

## SAssetViewItem::OnDrop

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 205 · prototype

```
FReply SAssetViewItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,const TSharedRef<SWidget> & InParentWidget)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015618)

<a id="sym-1018635"></a>

## SAssetViewItem::OnVisualizeTooltip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 206 · prototype

```
bool SAssetViewItem::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015657)

<a id="sym-1018636"></a>

## SAssetViewItem::OnToolTipClosing

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 207 · prototype

```
void SAssetViewItem::OnToolTipClosing()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015658)

<a id="sym-1018637"></a>

## SAssetViewItem::GetAssetColor

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 210 · prototype

```
FSlateColor SAssetViewItem::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015656)

Комментарий исходника

```
Returns the color this item should be tinted with
```

<a id="sym-1018638"></a>

## SAssetViewItem::GetBorderImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 213 · prototype

```
const FSlateBrush * SAssetViewItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015653)

Комментарий исходника

```
Get the border image to display
```

<a id="sym-1018639"></a>

## SAssetViewItem::GetNameText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 216 · prototype

```
FText SAssetViewItem::GetNameText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015655)

Комментарий исходника

```
Get the name text to be displayed for this item
```

<a id="sym-1018640"></a>

## SAssetViewItem::IsNameReadOnly

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 220 · prototype

```
bool SAssetViewItem::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015620)

Комментарий исходника

```
Check to see if the name should be read-only
```

<a id="sym-1018641"></a>

## SAssetViewItem::HandleBeginNameChange

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 223 · prototype

```
void SAssetViewItem::HandleBeginNameChange(const FText & OriginalText)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015621)

Комментарий исходника

```
Handles starting a name change
```

<a id="sym-1018642"></a>

## SAssetViewItem::HandleNameCommitted

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 226 · prototype

```
void SAssetViewItem::HandleNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015622)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018643"></a>

## SAssetViewItem::HandleVerifyNameChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 229 · prototype

```
bool SAssetViewItem::HandleVerifyNameChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015623)

Комментарий исходника

```
Handles verifying a name change
```

<a id="sym-1018644"></a>

## SAssetViewItem::OnAssetDataChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 232 · prototype

```
void SAssetViewItem::OnAssetDataChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015624)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018645"></a>

## SAssetViewItem::DirtyStateChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 235 · prototype

```
void SAssetViewItem::DirtyStateChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015625)

Комментарий исходника

```
Notification for when the dirty flag changes
```

<a id="sym-1018646"></a>

## SAssetViewItem::GetAssetClassText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 238 · prototype

```
FText SAssetViewItem::GetAssetClassText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015626)

Комментарий исходника

```
Gets the name of the class of this asset
```

<a id="sym-1018647"></a>

## SAssetViewItem::GetDirtyImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 241 · prototype

```
const FSlateBrush * SAssetViewItem::GetDirtyImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015632)

Комментарий исходника

```
Gets the brush for the dirty indicator image
```

<a id="sym-1018648"></a>

## SAssetViewItem::GenerateSourceControlIconWidget

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 244 · prototype

```
TSharedRef<SWidget> SAssetViewItem::GenerateSourceControlIconWidget()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015633)

Комментарий исходника

```
Generates the source control icon widget
```

<a id="sym-1018649"></a>

## SAssetViewItem::GenerateExtraStateIconWidget

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 247 · prototype

```
TSharedRef<SWidget> SAssetViewItem::GenerateExtraStateIconWidget(TAttribute<float> InMaxExtraStateIconWidth) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015634)

Комментарий исходника

```
Generate a widget to inject extra external state indicator on the asset.
```

<a id="sym-1018650"></a>

## SAssetViewItem::GenerateExtraStateTooltipWidget

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 250 · prototype

```
TSharedRef<SWidget> SAssetViewItem::GenerateExtraStateTooltipWidget() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015635)

Комментарий исходника

```
Generate a widget to inject extra external state indicator on the asset tooltip.
```

<a id="sym-1018651"></a>

## SAssetViewItem::GenerateExtraStateTooltipWidgetNewStyle

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 253 · prototype

```
TSharedPtr<SWidget> SAssetViewItem::GenerateExtraStateTooltipWidgetNewStyle() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015636)

Комментарий исходника

```
Generate a widget to inject extra external state indicator on the asset tooltip. Need to be TSharedPtr for AssetThumbnail
```

<a id="sym-1018652"></a>

## SAssetViewItem::GetThumbnailEditModeUIVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 256 · prototype

```
EVisibility SAssetViewItem::GetThumbnailEditModeUIVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015637)

Комментарий исходника

```
Gets the visibility for the thumbnail edit mode UI
```

<a id="sym-1018653"></a>

## SAssetViewItem::CreateToolTipWidget

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 259 · prototype

```
TSharedRef<SWidget> SAssetViewItem::CreateToolTipWidget() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015638)

Комментарий исходника

```
Creates a tooltip widget for this item
```

<a id="sym-1018654"></a>

## SAssetViewItem::GetSourceControlTextVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 262 · prototype

```
EVisibility SAssetViewItem::GetSourceControlTextVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015643)

Комментарий исходника

```
Gets the visibility of the source control text block in the tooltip
```

<a id="sym-1018655"></a>

## SAssetViewItem::GetSourceControlText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 265 · prototype

```
FText SAssetViewItem::GetSourceControlText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015644)

Комментарий исходника

```
Gets the text for the source control text block in the tooltip
```

<a id="sym-1018656"></a>

## SAssetViewItem::GetExternalPackagesText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 268 · prototype

```
FText SAssetViewItem::GetExternalPackagesText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015645)

Комментарий исходника

```
Gets the text detailing all the modified external packages (and their contained objects)
```

<a id="sym-1018657"></a>

## SAssetViewItem::GetAssetUserDescription

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 271 · prototype

```
FText SAssetViewItem::GetAssetUserDescription() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015646)

Комментарий исходника

```
Helper function for CreateToolTipWidget. Gets the user description for the asset, if it exists.
```

<a id="sym-1018658"></a>

## SAssetViewItem::AddToToolTipInfoBox

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 274 · prototype

```
void SAssetViewItem::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,const FText & Value,bool bImportant) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015647)

Комментарий исходника

```
Helper function for CreateToolTipWidget. Adds a key value pair to the info box of the tooltip
```

<a id="sym-1018659"></a>

## SAssetViewItem::UpdateDirtyState

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 277 · prototype

```
void SAssetViewItem::UpdateDirtyState()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015648)

Комментарий исходника

```
Updates the bPackageDirty flag
```

<a id="sym-1018660"></a>

## SAssetViewItem::IsDirty

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 280 · prototype

```
bool SAssetViewItem::IsDirty() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015649)

Комментарий исходника

```
Returns true if the item is dirty.
```

<a id="sym-1018661"></a>

## SAssetViewItem::UpdateSourceControlState

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 283 · prototype

```
void SAssetViewItem::UpdateSourceControlState(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015650)

Комментарий исходника

```
Update the source control state of this item if required
```

<a id="sym-1018662"></a>

## SAssetViewItem::CacheDisplayTags

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 286 · prototype

```
void SAssetViewItem::CacheDisplayTags()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015651)

Комментарий исходника

```
Cache the display tags for this item
```

<a id="sym-1018663"></a>

## SAssetViewItem::IsFolder

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 289 · prototype

```
bool SAssetViewItem::IsFolder() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015654)

Комментарий исходника

```
Whether this item is a folder
```

<a id="sym-1018664"></a>

## SAssetViewItem::HandleSourceControlProviderChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 292 · prototype

```
void SAssetViewItem::HandleSourceControlProviderChanged(class ISourceControlProvider & OldProvider,class ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015627)

Комментарий исходника

```
Delegate handler for when the source control provider changes
```

<a id="sym-1018665"></a>

## SAssetViewItem::HandleSourceControlStateChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 295 · prototype

```
void SAssetViewItem::HandleSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015628)

Комментарий исходника

```
Delegate handler for when source control state changes
```

<a id="sym-1018666"></a>

## SAssetViewItem::GetNameTextWrapWidth

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 298 · function

```
float SAssetViewItem::GetNameTextWrapWidth() const
```

AST · строки 298–298

```
298 Возвращает 0.0f
```

<a id="sym-1018667"></a>

## SAssetViewItem::CacheDirtyExternalPackageInfo

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 301 · prototype

```
void SAssetViewItem::CacheDirtyExternalPackageInfo()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015629)

Комментарий исходника

```
Caches the ExternalPackagesText
```

<a id="sym-1018668"></a>

## SAssetViewItem::ShouldExpandTooltip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 304 · prototype

```
bool SAssetViewItem::ShouldExpandTooltip() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015631)

Комментарий исходника

```
If true it will expand the tooltip by default
```

<a id="sym-1018669"></a>

## SAssetViewItem::GetAssetAccessSpecifierIconBox

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 307 · prototype

```
TSharedRef<SWidget> SAssetViewItem::GetAssetAccessSpecifierIconBox() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015659)

Комментарий исходника

```
Returns the SBox that will hold the AssetAccessSpecifierIcon
```

<a id="sym-1018670"></a>

## SAssetViewItem::UpdateAssetAccessSpecifierIcon

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 310 · prototype

```
void SAssetViewItem::UpdateAssetAccessSpecifierIcon()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015660)

Комментарий исходника

```
Renders the appropriate AssetAccessSpecifierIcon based on the EAssetAccessSpecifier of the asset
```

<a id="sym-1018671"></a>

## SAssetViewItem::GetAssetAccessSpecifierText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 313 · prototype

```
FText SAssetViewItem::GetAssetAccessSpecifierText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015661)

Комментарий исходника

```
Gets the AssetAccessSpecifier as FText.
```

<a id="sym-1018672"></a>

## SAssetViewItem::FTagDisplayItem::FTagDisplayItem

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 319 · function

```
SAssetViewItem::FTagDisplayItem::FTagDisplayItem(FName InTagKey,FText InDisplayKey,FText InDisplayValue,const bool InImportant)
```

AST · строки 319–325

```
320 Инициализирует — : TagKey(InTagKey) , DisplayKey(MoveTemp(InDisplayKey)) , DisplayValue(MoveTemp(InDisplayValue)) , bImportant(InImportant)
324 Пустое тело функции.
```

<a id="sym-1018673"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 425 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 425–425

```
425 Возвращает true
```

<a id="sym-1018674"></a>

## SAssetListItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 434 · function

```
SAssetListItem::SLATE_BEGIN_ARGS(SAssetListItem)
```

AST · строки 434–444

```
435 Инициализирует — : _ThumbnailPadding(0) , _ThumbnailLabel( EThumbnailLabel::ClassName ) , _CurrentThumbnailSize(EThumbnailSize::Medium) , _ThumbnailHintColorAndOpacity( FLinearColor( 0.0f, 0.0f, 0.0f, 0.0f ) ) , _ItemHeight(16) , _ShouldAllowToolTip(true) , _ThumbnailEditMode(false) , _AllowThumbnailHintLabel(false) , _ShowAssetAccessSpecifier(false)
444 Пустое тело функции.
```

<a id="sym-1018675"></a>

## SAssetListItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 447 · prototype

```
SAssetListItem::SLATE_ARGUMENT(TSharedPtr<FAssetThumbnail>,AssetThumbnail)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The handle to the thumbnail this item should render
```

<a id="sym-1018676"></a>

## SAssetListItem::Construct

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 518 · prototype

```
void SAssetListItem::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1018677"></a>

## SAssetListItem::OnAssetDataChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 521 · prototype

```
void SAssetListItem::OnAssetDataChanged()
```

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018678"></a>

## SAssetListItem::OnMouseEnter

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 524 · prototype

```
void SAssetListItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015665)

Комментарий исходника

```
Handles realtime thumbnails
```

<a id="sym-1018679"></a>

## SAssetListItem::OnMouseLeave

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 527 · prototype

```
void SAssetListItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015666)

Комментарий исходника

```
Handles realtime thumbnails
```

<a id="sym-1018680"></a>

## SAssetListItem::CanDisplayPrimitiveTools

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 530 · function

```
bool SAssetListItem::CanDisplayPrimitiveTools() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 530–530

```
530 Возвращает false
```

<a id="sym-1018681"></a>

## SAssetListItem::GenerateWidgetForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 533 · prototype

```
TSharedRef<SWidget> SAssetListItem::GenerateWidgetForColumn(const FName & ColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015673)

Комментарий исходника

```
Generates a widget for a particular column
```

<a id="sym-1018682"></a>

## SAssetListItem::GetGenericThumbnailSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 537 · prototype

```
int32 SAssetListItem::GetGenericThumbnailSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015674)

Комментарий исходника

```
Generic ThumbnailSize for the Thumbnail
```

<a id="sym-1018683"></a>

## SAssetListItem::ShouldAllowAssetStatusOverlay

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 540 · prototype

```
bool SAssetListItem::ShouldAllowAssetStatusOverlay(bool bForceGenericThumbnail) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015675)

Комментарий исходника

```
Get if AssetStatus should be visible
```

<a id="sym-1018684"></a>

## SAssetListItem::ShouldAllowAssetActionOverlay

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 543 · prototype

```
bool SAssetListItem::ShouldAllowAssetActionOverlay(bool bForceGenericThumbnail) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015676)

Комментарий исходника

```
Get if AssetAction should be visible
```

<a id="sym-1018685"></a>

## SAssetListItem::ShouldAllowAssetActionOverlayIndicator

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 546 · prototype

```
bool SAssetListItem::ShouldAllowAssetActionOverlayIndicator(bool bForceGenericThumbnail) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015677)

Комментарий исходника

```
Get if the AssetAction indicator should be visible
```

<a id="sym-1018686"></a>

## SAssetListItem::GenerateWidgetForColumnNewStyle

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 550 · prototype

```
TSharedRef<SWidget> SAssetListItem::GenerateWidgetForColumnNewStyle(const FName & ColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015678)

Комментарий исходника

```
New Style columns generation
```

<a id="sym-1018687"></a>

## SAssetListItem::GetExtraStateIconWidth

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 553 · prototype

```
float SAssetListItem::GetExtraStateIconWidth() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015679)

Комментарий исходника

```
Get the expected width of an extra state icon.
```

<a id="sym-1018688"></a>

## SAssetListItem::GetExtraStateIconMaxSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 556 · prototype

```
FOptionalSize SAssetListItem::GetExtraStateIconMaxSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015680)

Комментарий исходника

```
Returns the max size to be used by extra state icons.
```

<a id="sym-1018689"></a>

## SAssetListItem::GetStateIconImageSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 559 · prototype

```
FOptionalSize SAssetListItem::GetStateIconImageSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015681)

Комментарий исходника

```
Returns the size of the state icon box widget (i.e dirty image, scc)
```

<a id="sym-1018690"></a>

## SAssetListItem::GetThumbnailBoxSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 562 · prototype

```
FOptionalSize SAssetListItem::GetThumbnailBoxSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015682)

Комментарий исходника

```
Returns the size of the thumbnail widget
```

<a id="sym-1018691"></a>

## SAssetListItem::GetColumnTextColor

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 565 · prototype

```
FSlateColor SAssetListItem::GetColumnTextColor(FIsSelected InIsSelected) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015667)

Комментарий исходника

```
Get the text color for the columns
```

<a id="sym-1018692"></a>

## SAssetListItem::GetAssetPathText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 568 · prototype

```
FText SAssetListItem::GetAssetPathText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015668)

Комментарий исходника

```
Gets the path to this asset
```

<a id="sym-1018693"></a>

## SAssetListItem::GetAssetTagText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 571 · prototype

```
FText SAssetListItem::GetAssetTagText(FName InTag) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015669)

Комментарий исходника

```
Gets the value for the specified tag in this asset
```

<a id="sym-1018694"></a>

## SAssetListItem::GetWidgetSwitcherIndex

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 574 · prototype

```
int32 SAssetListItem::GetWidgetSwitcherIndex() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015671)

Комментарий исходника

```
Get the index to use for the Thumbnail WidgetSwitcher, based on the ThumbnailSize
```

<a id="sym-1018695"></a>

## SAssetListItem::GetDirtyBadgeVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 577 · prototype

```
EVisibility SAssetListItem::GetDirtyBadgeVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015672)

Комментарий исходника

```
Get the visibility of the dirty badge in the list view based on the current size
```

<a id="sym-1018696"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 609 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–609

```
609 Возвращает true
```

<a id="sym-1018697"></a>

## SAssetListViewRow::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 615 · function

```
SAssetListViewRow::SLATE_BEGIN_ARGS(SAssetListViewRow)
```

AST · строки 615–617

```
616 Инициализирует — : _Padding(FMargin(0.f))
617 Пустое тело функции.
```

<a id="sym-1018698"></a>

## SAssetListViewRow::SLATE_STYLE_ARGUMENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 619 · function

```
SAssetListViewRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

Границы Ctags · строки 619–639

```
629 Записывает в this->AssetListItem значение InArgs._AssetListItem
630 Вызывает ensure(this->AssetListItem.IsValid())
632 Вызывает SMultiColumnTableRow< TSharedPtr<FAssetViewItem> >::Construct( FSuperRowType::FArguments() .Style(InArgs._Style) .Padding(InArgs._Padding) .OnDragDetected(InArgs._OnDragDetected), InOwnerTableView)
638 Записывает в Content значение this->AssetListItem
```

<a id="sym-1018699"></a>

## SAssetListViewRow::GenerateWidgetForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 641 · function

```
TSharedRef<SWidget> SAssetListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 641–652

```
643 Если ( this->AssetListItem.IsValid() )
645   Возвращает this->AssetListItem->GenerateWidgetForColumn(ColumnName, FIsSelected::CreateSP( this, &SAssetListViewRow::IsSelectedExclusively ))
647 Иначе
649   Возвращает SNew(STextBlock) .Text( NSLOCTEXT("AssetView", "ListViewInvalidColumnId", "Invalid Column Item") )
```

<a id="sym-1018700"></a>

## SAssetListViewRow::GetRowSizeForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 654 · function

```
FVector2D SAssetListViewRow::GetRowSizeForColumn(const FName & InColumnName) const
```

AST · строки 654–664

```
656 Объявляет — const TSharedRef<SWidget>* ColumnWidget = GetWidgetFromColumnId(InColumnName);
658 Если (ColumnWidget != nullptr)
660   Возвращает (*ColumnWidget)->GetDesiredSize()
663 Возвращает FVector2D::ZeroVector
```

<a id="sym-1018701"></a>

## SAssetListViewRow::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 666 · function

```
void SAssetListViewRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление this->AssetListItem->Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает this->AssetListItem->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1018702"></a>

## SAssetListViewRow::GetToolTip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 671 · function

```
TSharedPtr<IToolTip> SAssetListViewRow::GetToolTip()
```

Возвращает результат AssetListItem->GetToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает AssetListItem->GetToolTip()
```

<a id="sym-1018703"></a>

## SAssetListViewRow::OnDragEnter

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 676 · function

```
void SAssetListViewRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление AssetListItem->OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает AssetListItem->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1018704"></a>

## SAssetListViewRow::OnDragLeave

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 681 · function

```
void SAssetListViewRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление AssetListItem->OnDragLeave с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает AssetListItem->OnDragLeave(DragDropEvent)
```

<a id="sym-1018705"></a>

## SAssetListViewRow::OnDragOver

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 686 · function

```
FReply SAssetListViewRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат AssetListItem->OnDragOver с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает AssetListItem->OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1018706"></a>

## SAssetListViewRow::OnDrop

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 691 · function

```
FReply SAssetListViewRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 691–694

```
693 Возвращает AssetListItem->OnDrop(MyGeometry, DragDropEvent, AsShared())
```

<a id="sym-1018707"></a>

## SAssetListViewRow::OnVisualizeTooltip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 696 · function

```
bool SAssetListViewRow::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

Возвращает результат AssetListItem->OnVisualizeTooltip с аргументами TooltipContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–701

```
700 Возвращает AssetListItem->OnVisualizeTooltip(TooltipContent)
```

<a id="sym-1018708"></a>

## SAssetListViewRow::OnToolTipClosing

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 703 · function

```
void SAssetListViewRow::OnToolTipClosing()
```

Передаёт управление AssetListItem->OnToolTipClosing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает AssetListItem->OnToolTipClosing()
```

<a id="sym-1018709"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 714 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 714–714

```
714 Возвращает true
```

<a id="sym-1018710"></a>

## SAssetTileItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 723 · function

```
SAssetTileItem::SLATE_BEGIN_ARGS(SAssetTileItem)
```

AST · строки 723–736

```
724 Инициализирует — : _ThumbnailPadding(0) /** Default Size of the Small Thumbnail Size */ , _ThumbnailDimension(64) , _ThumbnailLabel( EThumbnailLabel::ClassName ) , _ThumbnailHintColorAndOpacity( FLinearColor( 0.0f, 0.0f, 0.0f, 0.0f ) ) , _AllowThumbnailHintLabel(true) , _CurrentThumbnailSize(EThumbnailSize::Medium) , _ItemWidth(16) , _ShouldAllowToolTip(true) , _ShowType(true) , _ThumbnailEditMode(false) , _ShowAssetAccessSpecifier(false)
736 Пустое тело функции.
```

<a id="sym-1018711"></a>

## SAssetTileItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 739 · prototype

```
SAssetTileItem::SLATE_ARGUMENT(TSharedPtr<FAssetThumbnail>,AssetThumbnail)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The handle to the thumbnail this item should render
```

<a id="sym-1018712"></a>

## SAssetTileItem::Construct

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 816 · prototype

```
void SAssetTileItem::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015684)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1018713"></a>

## SAssetTileItem::OnAssetDataChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 819 · prototype

```
void SAssetTileItem::OnAssetDataChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015685)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018714"></a>

## SAssetTileItem::OnMouseEnter

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 822 · prototype

```
void SAssetTileItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015686)

Комментарий исходника

```
Handles realtime thumbnails
```

<a id="sym-1018715"></a>

## SAssetTileItem::OnMouseLeave

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 825 · prototype

```
void SAssetTileItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015687)

Комментарий исходника

```
Handles realtime thumbnails
```

<a id="sym-1018716"></a>

## SAssetTileItem::CanDisplayPrimitiveTools

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 828 · function

```
bool SAssetTileItem::CanDisplayPrimitiveTools() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 828–828

```
828 Возвращает true
```

<a id="sym-1018717"></a>

## SAssetTileItem::GetBorderImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 831 · prototype

```
const FSlateBrush * SAssetTileItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015688)

Комментарий исходника

```
Get the border image to display
```

<a id="sym-1018718"></a>

## SAssetTileItem::InitializeAssetNameHeights

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 833 · prototype

```
void SAssetTileItem::InitializeAssetNameHeights()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015710)

<a id="sym-1018719"></a>

## SAssetTileItem::GetRegularFontHeight

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 834 · function

```
float SAssetTileItem::GetRegularFontHeight()
```

AST · строки 834–834

```
834 Возвращает RegularFontHeight
```

<a id="sym-1018720"></a>

## SAssetTileItem::GetSmallFontHeight

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 835 · function

```
float SAssetTileItem::GetSmallFontHeight()
```

AST · строки 835–835

```
835 Возвращает SmallFontHeight
```

<a id="sym-1018721"></a>

## SAssetTileItem::OnRequestingRename

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 839 · prototype

```
void SAssetTileItem::OnRequestingRename()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015689)

Комментарий исходника

```
Called when requesting renaming
```

<a id="sym-1018722"></a>

## SAssetTileItem::GetNameTextWrapWidth

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 842 · function

```
float SAssetTileItem::GetNameTextWrapWidth() const
```

AST · строки 842–842

```
842 Возвращает LastGeometry.GetLocalSize().X - 15.f
```

<a id="sym-1018723"></a>

## SAssetTileItem::GetExtraStateIconWidth

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 845 · prototype

```
float SAssetTileItem::GetExtraStateIconWidth() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015690)

Комментарий исходника

```
Get the expected width of an extra state icon.
```

<a id="sym-1018724"></a>

## SAssetTileItem::GetExtraStateIconMaxSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 848 · prototype

```
FOptionalSize SAssetTileItem::GetExtraStateIconMaxSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015691)

Комментарий исходника

```
Returns the max size to be used by extra state icons.
```

<a id="sym-1018725"></a>

## SAssetTileItem::GetStateIconImageSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 851 · prototype

```
FOptionalSize SAssetTileItem::GetStateIconImageSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015692)

Комментарий исходника

```
Returns the size of the state icon box widget (i.e dirty image, scc)
```

<a id="sym-1018726"></a>

## SAssetTileItem::GetThumbnailBoxSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 854 · prototype

```
FOptionalSize SAssetTileItem::GetThumbnailBoxSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015693)

Комментарий исходника

```
Returns the size of the thumbnail widget
```

<a id="sym-1018727"></a>

## SAssetTileItem::GetTinyFolderNameWidth

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 857 · prototype

```
FOptionalSize SAssetTileItem::GetTinyFolderNameWidth() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015694)

Комментарий исходника

```
Returns the width of the tiny folder name overlay widget
```

<a id="sym-1018728"></a>

## SAssetTileItem::GetTinyFolderNameOverlayVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 860 · prototype

```
EVisibility SAssetTileItem::GetTinyFolderNameOverlayVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015695)

Комментарий исходника

```
Gets the visibility of the folder name overlay on the folder icon
```

<a id="sym-1018729"></a>

## SAssetTileItem::GetAssetClassLabelVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 863 · prototype

```
EVisibility SAssetTileItem::GetAssetClassLabelVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015696)

Комментарий исходника

```
Gets the visibility of the asset class label in thumbnails
```

<a id="sym-1018730"></a>

## SAssetTileItem::GetAssetClassLabelTextColor

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 866 · prototype

```
FSlateColor SAssetTileItem::GetAssetClassLabelTextColor() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015697)

Комментарий исходника

```
Gets the color of the asset class label in thumbnails
```

<a id="sym-1018731"></a>

## SAssetTileItem::GetThumbnailFont

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 869 · prototype

```
FSlateFontInfo SAssetTileItem::GetThumbnailFont() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015698)

Комментарий исходника

```
Returns the font to use for the thumbnail label
```

<a id="sym-1018732"></a>

## SAssetTileItem::GetFolderSlotBackgroundImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 871 · prototype

```
const FSlateBrush * SAssetTileItem::GetFolderSlotBackgroundImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015699)

<a id="sym-1018733"></a>

## SAssetTileItem::GetFolderBackgroundImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 872 · prototype

```
const FSlateBrush * SAssetTileItem::GetFolderBackgroundImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015700)

<a id="sym-1018734"></a>

## SAssetTileItem::GetFolderBackgroundShadowImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 873 · prototype

```
const FSlateBrush * SAssetTileItem::GetFolderBackgroundShadowImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015701)

<a id="sym-1018735"></a>

## SAssetTileItem::GetNameAreaBackgroundImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 875 · prototype

```
const FSlateBrush * SAssetTileItem::GetNameAreaBackgroundImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015702)

<a id="sym-1018736"></a>

## SAssetTileItem::GetAssetAreaOverlayBackgroundImage

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 876 · prototype

```
const FSlateBrush * SAssetTileItem::GetAssetAreaOverlayBackgroundImage() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015703)

<a id="sym-1018737"></a>

## SAssetTileItem::GetNameAreaTextColor

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 877 · prototype

```
FSlateColor SAssetTileItem::GetNameAreaTextColor() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015704)

<a id="sym-1018738"></a>

## SAssetTileItem::GetNameAreaMaxDesiredHeight

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 879 · prototype

```
FOptionalSize SAssetTileItem::GetNameAreaMaxDesiredHeight() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015705)

<a id="sym-1018739"></a>

## SAssetTileItem::GetGenericThumbnailSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 882 · prototype

```
int32 SAssetTileItem::GetGenericThumbnailSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015706)

Комментарий исходника

```
Generic ThumbnailSize for the Thumbnail
```

<a id="sym-1018740"></a>

## SAssetTileItem::GetSCCIconVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 885 · prototype

```
EVisibility SAssetTileItem::GetSCCIconVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015707)

Комментарий исходника

```
Gets the visibility of the SCC icons
```

<a id="sym-1018741"></a>

## SAssetTileItem::GetNameAreaVisibility

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 888 · prototype

```
EVisibility SAssetTileItem::GetNameAreaVisibility() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015708)

Комментарий исходника

```
Get the visibility for the name area, collapsed if Tiny
```

<a id="sym-1018742"></a>

## SAssetTileItem::GetSourceControlIconSize

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 891 · prototype

```
FOptionalSize SAssetTileItem::GetSourceControlIconSize() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015709)

Комментарий исходника

```
Return the size of the class text at the bottom, based on the current ThumbnailSize
```

<a id="sym-1018743"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 928 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 928–928

```
928 Возвращает true
```

<a id="sym-1018744"></a>

## SAssetColumnItem::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 935 · function

```
SAssetColumnItem::SLATE_BEGIN_ARGS(SAssetColumnItem)
```

AST · строки 935–937

```
936 Инициализирует — : _ShowAssetAccessSpecifier(false)
937 Пустое тело функции.
```

<a id="sym-1018745"></a>

## SAssetColumnItem::SLATE_ARGUMENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 940 · prototype

```
SAssetColumnItem::SLATE_ARGUMENT(TSharedPtr<FAssetViewItem>,AssetItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the asset this item represents
```

<a id="sym-1018746"></a>

## SAssetColumnItem::GenerateWidgetForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 978 · prototype

```
TSharedRef<SWidget> SAssetColumnItem::GenerateWidgetForColumn(const FName & ColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015719)

Комментарий исходника

```
Generates a widget for a particular column
```

<a id="sym-1018747"></a>

## SAssetColumnItem::OnAssetDataChanged

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 981 · prototype

```
void SAssetColumnItem::OnAssetDataChanged()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015720)

Комментарий исходника

```
Handles committing a name change
```

<a id="sym-1018748"></a>

## SAssetColumnItem::GetAssetPathText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 985 · prototype

```
FText SAssetColumnItem::GetAssetPathText() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015721)

Комментарий исходника

```
Gets the path to this asset
```

<a id="sym-1018749"></a>

## SAssetColumnItem::GetAssetTagText

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 988 · prototype

```
FText SAssetColumnItem::GetAssetTagText(FName Tag) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015722)

Комментарий исходника

```
Gets the value for the specified tag in this asset
```

<a id="sym-1018750"></a>

## SAssetColumnItem::GetColumnTextColor

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 991 · prototype

```
FSlateColor SAssetColumnItem::GetColumnTextColor(FIsSelected InIsSelected) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015718)

Комментарий исходника

```
Get the text color for the columns
```

<a id="sym-1018751"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1004 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1004–1004

```
1004 Возвращает true
```

<a id="sym-1018752"></a>

## SAssetColumnViewRow::SLATE_BEGIN_ARGS

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1010 · function

```
SAssetColumnViewRow::SLATE_BEGIN_ARGS(SAssetColumnViewRow)
```

AST · строки 1010–1011

```
1011 Пустое тело функции.
```

<a id="sym-1018753"></a>

## SAssetColumnViewRow::SLATE_EVENT

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1013 · function

```
SAssetColumnViewRow::SLATE_EVENT(FOnDragDetected,OnDragDetected)
```

Границы Ctags · строки 1013–1030

```
1021 Записывает в this->AssetColumnItem значение InArgs._AssetColumnItem
1022 Вызывает ensure(this->AssetColumnItem.IsValid())
1024 Вызывает SMultiColumnTableRow< TSharedPtr<FAssetViewItem> >::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "ContentBrowser.AssetListView.ColumnListTableRow") .OnDragDetected(InArgs._OnDragDetected), InOwnerTableView)
1029 Записывает в Content значение this->AssetColumnItem
```

<a id="sym-1018754"></a>

## SAssetColumnViewRow::GenerateWidgetForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1032 · function

```
TSharedRef<SWidget> SAssetColumnViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1032–1043

```
1034 Если ( this->AssetColumnItem.IsValid() )
1036   Возвращает this->AssetColumnItem->GenerateWidgetForColumn(ColumnName, FIsSelected::CreateSP( this, &SAssetColumnViewRow::IsSelectedExclusively ))
1038 Иначе
1040   Возвращает SNew(STextBlock) .Text( NSLOCTEXT("AssetView", "InvalidColumnId", "Invalid Column Item") )
```

<a id="sym-1018755"></a>

## SAssetColumnViewRow::GetRowSizeForColumn

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1045 · function

```
FVector2D SAssetColumnViewRow::GetRowSizeForColumn(const FName & InColumnName) const
```

AST · строки 1045–1055

```
1047 Объявляет — const TSharedRef<SWidget>* ColumnWidget = GetWidgetFromColumnId(InColumnName);
1049 Если (ColumnWidget != nullptr)
1051   Возвращает (*ColumnWidget)->GetDesiredSize()
1054 Возвращает FVector2D::ZeroVector
```

<a id="sym-1018756"></a>

## SAssetColumnViewRow::Tick

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1057 · function

```
void SAssetColumnViewRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление this->AssetColumnItem->Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает this->AssetColumnItem->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1018757"></a>

## SAssetColumnViewRow::GetToolTip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1062 · function

```
TSharedPtr<IToolTip> SAssetColumnViewRow::GetToolTip()
```

Возвращает результат AssetColumnItem->GetToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает AssetColumnItem->GetToolTip()
```

<a id="sym-1018758"></a>

## SAssetColumnViewRow::OnDragEnter

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1067 · function

```
void SAssetColumnViewRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление AssetColumnItem->OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1070

```
1069 Вызывает AssetColumnItem->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1018759"></a>

## SAssetColumnViewRow::OnDragLeave

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1072 · function

```
void SAssetColumnViewRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление AssetColumnItem->OnDragLeave с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1072–1075

```
1074 Вызывает AssetColumnItem->OnDragLeave(DragDropEvent)
```

<a id="sym-1018760"></a>

## SAssetColumnViewRow::OnDragOver

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1077 · function

```
FReply SAssetColumnViewRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат AssetColumnItem->OnDragOver с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает AssetColumnItem->OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1018761"></a>

## SAssetColumnViewRow::OnDrop

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1082 · function

```
FReply SAssetColumnViewRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1082–1085

```
1084 Возвращает AssetColumnItem->OnDrop(MyGeometry, DragDropEvent, AsShared())
```

<a id="sym-1018762"></a>

## SAssetColumnViewRow::OnVisualizeTooltip

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1087 · function

```
bool SAssetColumnViewRow::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

Возвращает результат AssetColumnItem->OnVisualizeTooltip с аргументами TooltipContent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1092

```
1091 Возвращает AssetColumnItem->OnVisualizeTooltip(TooltipContent)
```

<a id="sym-1018763"></a>

## SAssetColumnViewRow::OnToolTipClosing

Source/Editor/ContentBrowser/Public/AssetViewWidgets.h, строка 1094 · function

```
void SAssetColumnViewRow::OnToolTipClosing()
```

Передаёт управление AssetColumnItem->OnToolTipClosing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1094–1097

```
1096 Вызывает AssetColumnItem->OnToolTipClosing()
```

<a id="sym-1018764"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnContentBrowserItemRenameCommitted,TArrayView<const FContentBrowserItem>)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentBrowserItemRenameCommitted,TArrayView<const FContentBrowserItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018765"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnContentBrowserItemSelectionChanged,const FContentBrowserItem &,ESelectInfo::Type)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentBrowserItemSelectionChanged,const FContentBrowserItem &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018766"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 28 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnContentBrowserItemsActivated,TArrayView<const FContentBrowserItem>,EAssetTypeActivationMethod::Type)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentBrowserItemsActivated,TArrayView<const FContentBrowserItem>,EAssetTypeActivationMethod::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018767"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnContentBrowserItemsDragged,TArrayView<const FContentBrowserItem>)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentBrowserItemsDragged,TArrayView<const FContentBrowserItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018768"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FOnGetContentBrowserItemContextMenu,TArrayView<const FContentBrowserItem>)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnGetContentBrowserItemContextMenu,TArrayView<const FContentBrowserItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018769"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCollectionSelected,const FCollectionNameType &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectionSelected,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018770"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 40 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SToolTip>,FConstructToolTipForAsset,const FAssetData &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SToolTip>,FConstructToolTipForAsset,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018771"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 43 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterAsset,const FAssetData &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterAsset,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018772"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 46 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterItem,const FContentBrowserItem &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterItem,const FContentBrowserItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018773"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnShouldDisplayAssetTag,FName,FName)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldDisplayAssetTag,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1018774"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 52 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSearchTextChanged,const FText &)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSearchTextChanged,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018775"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 58 · prototype

```
DECLARE_DELEGATE_OneParam(FOnThumbnailScaleChanged,const float)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnThumbnailScaleChanged,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018776"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 61 · prototype

```
DECLARE_DELEGATE_RetVal(TArray<FAssetData>,FGetCurrentSelectionDelegate)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FAssetData>,FGetCurrentSelectionDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1018777"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 64 · prototype

```
DECLARE_DELEGATE_OneParam(FSyncToAssetsDelegate,const TArray<FAssetData> &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FSyncToAssetsDelegate,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018778"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 67 · prototype

```
DECLARE_DELEGATE_OneParam(FRefreshAssetViewDelegate,bool)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FRefreshAssetViewDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018779"></a>

## DECLARE_DELEGATE

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 70 · prototype

```
DECLARE_DELEGATE(FSaveAssetViewSettingsDelegate)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FSaveAssetViewSettingsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018780"></a>

## DECLARE_DELEGATE

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 73 · prototype

```
DECLARE_DELEGATE(FLoadAssetViewSettingsDelegate)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoadAssetViewSettingsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018781"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 76 · prototype

```
DECLARE_DELEGATE_OneParam(FSetARFilterDelegate,const FARFilter &)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetARFilterDelegate,const FARFilter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018782"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 79 · prototype

```
DECLARE_DELEGATE_OneParam(FSetPathPickerPathsDelegate,const TArray<FString> &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetPathPickerPathsDelegate,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018783"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 82 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetSelected,const FAssetData &)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetSelected,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018784"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 85 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnAssetsActivated,const TArray<FAssetData> &,EAssetTypeActivationMethod::Type)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsActivated,const TArray<FAssetData> &,EAssetTypeActivationMethod::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018785"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 88 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetsDragged,const TArray<FAssetData> &)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsDragged,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018786"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 91 · prototype

```
DECLARE_DELEGATE_OneParam(FOnColumnVisibilityChanged,const TArray<FString> &)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColumnVisibilityChanged,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018787"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 94 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetDoubleClicked,const FAssetData &)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetDoubleClicked,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018788"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 97 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetEnterPressed,const TArray<FAssetData> &)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetEnterPressed,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018789"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 100 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCreateNewFolder,const FContentBrowserItemTemporaryContext &)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateNewFolder,const FContentBrowserItemTemporaryContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018790"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 103 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDeleteFolders,const TArray<FContentBrowserItemPath> &)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteFolders,const TArray<FContentBrowserItemPath> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018791"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 106 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FOnGetAssetContextMenu,const TArray<FAssetData> &)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnGetAssetContextMenu,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018792"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 109 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPathSelected,const FString &)
```

Явное объявление · строки 109–109

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPathSelected,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018793"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 112 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnContentBrowserGetSelection,TArray<FAssetData> &,TArray<FString> &)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentBrowserGetSelection,TArray<FAssetData> &,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018794"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 113 · prototype

```
DECLARE_DELEGATE_TwoParams(FContentBrowserCommandExtender,TSharedRef<FUICommandList>,FOnContentBrowserGetSelection)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FContentBrowserCommandExtender,TSharedRef<FUICommandList>,FOnContentBrowserGetSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018795"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 116 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<FExtender>,FContentBrowserMenuExtender)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FContentBrowserMenuExtender). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1018796"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 117 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FContentBrowserMenuExtender_SelectedAssets,const TArray<FAssetData> &)
```

Явное объявление · строки 117–117

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FContentBrowserMenuExtender_SelectedAssets,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018797"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 118 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FContentBrowserMenuExtender_SelectedPaths,const TArray<FString> &)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FContentBrowserMenuExtender_SelectedPaths,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018798"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 121 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnContentBrowserCanShowSetAssetAccessMenu,const FStringView,const FAssetData &)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnContentBrowserCanShowSetAssetAccessMenu,const FStringView,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1018799"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 124 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(TSharedPtr<SWidget>,FOnGetFolderContextMenu,const TArray<FString> &,FContentBrowserMenuExtender_SelectedPaths,FOnCreateNewFolder)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnGetFolderContextMenu,const TArray<FString> &,FContentBrowserMenuExtender_SelectedPaths,FOnCreateNewFolder). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1018800"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 127 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsAssetValidForCustomToolTip,FAssetData &)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsAssetValidForCustomToolTip,FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018801"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 130 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SToolTip>,FOnGetCustomAssetToolTip,FAssetData &)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SToolTip>,FOnGetCustomAssetToolTip,FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018802"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 133 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FString,FOnGetCustomAssetColumnData,FAssetData &,FName)
```

Явное объявление · строки 133–133

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnGetCustomAssetColumnData,FAssetData &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1018803"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 134 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnGetCustomAssetColumnDisplayText,FAssetData &,FName)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetCustomAssetColumnDisplayText,FAssetData &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1018804"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 137 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateAssetViewExtraStateIndicators,const FAssetData &)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateAssetViewExtraStateIndicators,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018805"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 140 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FPathViewStateIconGenerator,const FContentBrowserItem &)
```

Явное объявление · строки 140–140

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FPathViewStateIconGenerator,const FContentBrowserItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018806"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 144 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FGetItemDataAttribute,const FContentBrowserItemData &,const bool,const FName,FContentBrowserItemDataAttributeValue &)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetItemDataAttribute,const FContentBrowserItemData &,const bool,const FName,FContentBrowserItemDataAttributeValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1018807"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 147 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnVisualizeAssetToolTip,const TSharedPtr<SWidget> &,FAssetData &)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnVisualizeAssetToolTip,const TSharedPtr<SWidget> &,FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1018808"></a>

## DECLARE_DELEGATE

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 150 · prototype

```
DECLARE_DELEGATE(FOnAssetDialogCancelled)
```

Явное объявление · строки 150–150

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetDialogCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018809"></a>

## DECLARE_DELEGATE

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 153 · prototype

```
DECLARE_DELEGATE(FOnAssetToolTipClosing)
```

Явное объявление · строки 153–153

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetToolTipClosing). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1018810"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 156 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetsChosenForOpen,const TArray<FAssetData> &)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsChosenForOpen,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018811"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 159 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectPathChosenForSave,const FString &)
```

Явное объявление · строки 159–159

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectPathChosenForSave,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018812"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 162 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsFolderShowPrivateContentToggleableDelegate,const FStringView)
```

Явное объявление · строки 162–162

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsFolderShowPrivateContentToggleableDelegate,const FStringView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018813"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 175 · prototype

```
FAssetViewDragAndDropExtender::FPayload::FPayload(TSharedPtr<FDragDropOperation> InDragDropOp,const TArray<FName> & InPackagePaths,const TArray<FCollectionRef> & InCollectionSources)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016879)

<a id="sym-1018814"></a>

## FAssetViewDragAndDropExtender::FPayload::FPayload

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 178 · prototype

```
FAssetViewDragAndDropExtender::FPayload::FPayload(TSharedPtr<FDragDropOperation> InDragDropOp,const TArray<FName> & InPackagePaths,const TArray<FCollectionNameType> & InCollections)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016882)

<a id="sym-1018815"></a>

## FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 194 · prototype

```
FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDropDelegate,const FPayload &)
```

Явное объявление · строки 194–194

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDropDelegate,const FPayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018816"></a>

## FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 195 · prototype

```
FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDragOverDelegate,const FPayload &)
```

Явное объявление · строки 195–195

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDragOverDelegate,const FPayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018817"></a>

## FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 196 · prototype

```
FAssetViewDragAndDropExtender::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDragLeaveDelegate,const FPayload &)
```

Явное объявление · строки 196–196

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDragLeaveDelegate,const FPayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1018818"></a>

## FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 198 · function

```
FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender(FOnDropDelegate InOnDropDelegate)
```

AST · строки 198–202

```
199 Инициализирует — : OnDropDelegate(MoveTemp(InOnDropDelegate)) , OnDragOverDelegate() , OnDragLeaveDelegate()
202 Пустое тело функции.
```

<a id="sym-1018819"></a>

## FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 204 · function

```
FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender(FOnDropDelegate InOnDropDelegate,FOnDragOverDelegate InOnDragOverDelegate)
```

AST · строки 204–208

```
205 Инициализирует — : OnDropDelegate(MoveTemp(InOnDropDelegate)) , OnDragOverDelegate(MoveTemp(InOnDragOverDelegate)) , OnDragLeaveDelegate()
208 Пустое тело функции.
```

<a id="sym-1018820"></a>

## FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 210 · function

```
FAssetViewDragAndDropExtender::FAssetViewDragAndDropExtender(FOnDropDelegate InOnDropDelegate,FOnDragOverDelegate InOnDragOverDelegate,FOnDragLeaveDelegate InOnDragLeaveDelegate)
```

AST · строки 210–214

```
211 Инициализирует — : OnDropDelegate(MoveTemp(InOnDropDelegate)) , OnDragOverDelegate(MoveTemp(InOnDragOverDelegate)) , OnDragLeaveDelegate(MoveTemp(InOnDragLeaveDelegate))
214 Пустое тело функции.
```

<a id="sym-1018821"></a>

## FAssetViewCustomColumn::FAssetViewCustomColumn

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 242 · function

```
FAssetViewCustomColumn::FAssetViewCustomColumn()
```

AST · строки 242–244

```
243 Инициализирует — : DataType(UObject::FAssetRegistryTag::TT_Alphabetical)
244 Пустое тело функции.
```

<a id="sym-1018822"></a>

## FAssetViewCustomColumn::FAssetViewCustomColumn

Source/Editor/ContentBrowser/Public/ContentBrowserDelegates.h, строка 246 · function

```
FAssetViewCustomColumn::FAssetViewCustomColumn(FName InColumnName,const FText & InDisplayName,const FText & InTooltipText,UObject::FAssetRegistryTag::ETagType InDataType,const FOnGetCustomAssetColumnData & InOnGetColumnData,const FOnGetCustomAssetColumnDisplayText & InOnGetColumnDisplayText=FOnGetCustomAssetColumnDisplayText ())
```

AST · строки 246–253

```
247 Инициализирует — : ColumnName(InColumnName) , DisplayName(InDisplayName) , TooltipText(InTooltipText) , DataType(InDataType) , OnGetColumnData(InOnGetColumnData) , OnGetColumnDisplayText(InOnGetColumnDisplayText)
253 Пустое тело функции.
```

<a id="sym-1018823"></a>

## UContentBrowserFrontEndFilterExtension::AddFrontEndFilterExtensions

Source/Editor/ContentBrowser/Public/ContentBrowserFrontEndFilterExtension.h, строка 19 · function

```
void UContentBrowserFrontEndFilterExtension::AddFrontEndFilterExtensions(TSharedPtr<class FFrontendFilterCategory> DefaultCategory,TArray<TSharedRef<class FFrontendFilter>> & InOutFilterList) const
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1018824"></a>

## ContentBrowserInstanceUtils::GetConfigNames

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 13 · prototype

```
UE_API TArray<FName> ContentBrowserInstanceUtils::GetConfigNames()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015837)

Комментарий исходника

```
Gets a list of names for all existing content browser configs
```

<a id="sym-1018825"></a>

## ContentBrowserInstanceUtils::SaveAllConfigs

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 16 · prototype

```
UE_API void ContentBrowserInstanceUtils::SaveAllConfigs()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015838)

Комментарий исходника

```
Saves all content browser configs
```

<a id="sym-1018826"></a>

## ContentBrowserInstanceUtils::GetShowPluginContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 21 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowPluginContent(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015839)

Комментарий исходника

```
Gets whether we are allowed to display plugin content
@param InstanceName Instance name of the content browser
```

<a id="sym-1018827"></a>

## ContentBrowserInstanceUtils::SetShowPluginContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 28 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowPluginContent(const FName & InstanceName,const bool bInShowPluginContent,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015840)

Комментарий исходника

```
Sets whether we are allowed to display plugin content
@param InstanceName Instance name of the content browser to be modified
@param bInShowPluginContent True to display plugin content
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018828"></a>

## ContentBrowserInstanceUtils::GetShowLocalizedContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 33 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowLocalizedContent(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015841)

Комментарий исходника

```
Gets whether we are allowed to display localized content
@param InstanceName Instance name of the content browser
```

<a id="sym-1018829"></a>

## ContentBrowserInstanceUtils::SetShowLocalizedContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 40 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowLocalizedContent(const FName & InstanceName,const bool bInShowLocalizedContent,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015842)

Комментарий исходника

```
Sets whether we are allowed to display localized content
@param InstanceName Instance name of the content browser to be modified
@param bInShowLocalizedContent True to display localized content
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018830"></a>

## ContentBrowserInstanceUtils::GetShowEngineContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 45 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowEngineContent(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015843)

Комментарий исходника

```
Gets whether we are allowed to display engine content
@param InstanceName Instance name of the content browser
```

<a id="sym-1018831"></a>

## ContentBrowserInstanceUtils::SetShowEngineContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 52 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowEngineContent(const FName & InstanceName,const bool bInShowEngineContent,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015844)

Комментарий исходника

```
Sets whether we are allowed to display engine content
@param InstanceName Instance name of the content browser to be modified
@param bInShowEngineContent True to display engine content
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018832"></a>

## ContentBrowserInstanceUtils::GetShowDeveloperContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 57 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowDeveloperContent(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015845)

Комментарий исходника

```
Gets whether we are allowed to display developer content
@param InstanceName Instance name of the content browser
```

<a id="sym-1018833"></a>

## ContentBrowserInstanceUtils::SetShowDeveloperContent

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 64 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowDeveloperContent(const FName & InstanceName,const bool bInShowDeveloperContent,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015846)

Комментарий исходника

```
Sets whether we are allowed to display developer content
@param InstanceName Instance name of the content browser to be modified
@param bInShowDeveloperContent True to display developer content
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018834"></a>

## ContentBrowserInstanceUtils::GetShowCppFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 69 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowCppFolders(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015847)

Комментарий исходника

```
Gets whether we are allowed to display cpp folders
@param InstanceName Instance name of the content browser
```

<a id="sym-1018835"></a>

## ContentBrowserInstanceUtils::SetShowCppFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 76 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowCppFolders(const FName & InstanceName,const bool bInShowCppFolders,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015848)

Комментарий исходника

```
Sets whether we are allowed to display cpp folders
@param InstanceName Instance name of the content browser to be modified
@param bInShowCppFolders True to display cpp folders
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018836"></a>

## ContentBrowserInstanceUtils::GetShowFavorites

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 81 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowFavorites(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015849)

Комментарий исходника

```
Gets whether we are allowed to display favorites
@param InstanceName Instance name of the content browser
```

<a id="sym-1018837"></a>

## ContentBrowserInstanceUtils::SetShowFavorites

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 88 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowFavorites(const FName & InstanceName,const bool bInShowFavorites,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015850)

Комментарий исходника

```
Sets whether we are allowed to display favorites
@param InstanceName Instance name of the content browser to be modified
@param bInShowFavorites True to display favorites
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018838"></a>

## ContentBrowserInstanceUtils::GetFavoritesExpanded

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 93 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetFavoritesExpanded(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015851)

Комментарий исходника

```
Gets whether we are allowed to expand favorites
@param InstanceName Instance name of the content browser
```

<a id="sym-1018839"></a>

## ContentBrowserInstanceUtils::SetFavoritesExpanded

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 100 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetFavoritesExpanded(const FName & InstanceName,const bool bInFavoritesExpanded,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015852)

Комментарий исходника

```
Sets whether we are allowed to expand favorites
@param InstanceName Instance name of the content browser to be modified
@param bInFavoritesExpanded True to expand favorites
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018840"></a>

## ContentBrowserInstanceUtils::GetSourcesExpanded

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 105 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetSourcesExpanded(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015853)

Комментарий исходника

```
Gets whether we are allowed to expand sources
@param InstanceName Instance name of the content browser
```

<a id="sym-1018841"></a>

## ContentBrowserInstanceUtils::SetSourcesExpanded

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 112 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetSourcesExpanded(const FName & InstanceName,const bool bInSourcesExpanded,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015854)

Комментарий исходника

```
Sets whether we are allowed to expand sources
@param InstanceName Instance name of the content browser to be modified
@param bInSourcesExpanded True to expand sources
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018842"></a>

## ContentBrowserInstanceUtils::GetFilterRecursively

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 117 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetFilterRecursively(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015855)

Комментарий исходника

```
Gets whether we are allowed to filter recursively when a filter is applied
@param InstanceName Instance name of the content browser
```

<a id="sym-1018843"></a>

## ContentBrowserInstanceUtils::SetFilterRecursively

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 124 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetFilterRecursively(const FName & InstanceName,const bool bInFilterRecursively,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015856)

Комментарий исходника

```
Sets whether we are allowed to filter recursively when a filter is applied
@param InstanceName Instance name of the content browser to be modified
@param bInFilterRecursively True to filter recursively
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018844"></a>

## ContentBrowserInstanceUtils::GetShowFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 129 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowFolders(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015857)

Комментарий исходника

```
Gets whether we are allowed to display folders
@param InstanceName Instance name of the content browser
```

<a id="sym-1018845"></a>

## ContentBrowserInstanceUtils::SetShowFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 136 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowFolders(const FName & InstanceName,const bool bInShowFolders,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015858)

Комментарий исходника

```
Sets whether we are allowed to display folders
@param InstanceName Instance name of the content browser to be modified
@param bInShowFolders True to display folders
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018846"></a>

## ContentBrowserInstanceUtils::GetShowEmptyFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 141 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetShowEmptyFolders(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015859)

Комментарий исходника

```
Gets whether we are allowed to display empty folders
@param InstanceName Instance name of the content browser
```

<a id="sym-1018847"></a>

## ContentBrowserInstanceUtils::SetShowEmptyFolders

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 148 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetShowEmptyFolders(const FName & InstanceName,const bool bInShowEmptyFolders,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015860)

Комментарий исходника

```
Sets whether we are allowed to display empty folders
@param InstanceName Instance name of the content browser to be modified
@param bInShowEmptyFolders True to display empty folders
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018848"></a>

## ContentBrowserInstanceUtils::GetSearchClasses

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 153 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetSearchClasses(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015861)

Комментарий исходника

```
Gets whether we are allowed to search in asset class names
@param InstanceName Instance name of the content browser
```

<a id="sym-1018849"></a>

## ContentBrowserInstanceUtils::SetSearchClasses

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 160 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetSearchClasses(const FName & InstanceName,const bool bInSearchClasses,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015862)

Комментарий исходника

```
Sets whether we are allowed to search in asset class names
@param InstanceName Instance name of the content browser to be modified
@param bInSearchClasses True to search in asset class names
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018850"></a>

## ContentBrowserInstanceUtils::GetSearchAssetPaths

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 165 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetSearchAssetPaths(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015863)

Комментарий исходника

```
Gets whether we are allowed to search asset paths (instead of asset name only)
@param InstanceName Instance name of the content browser
```

<a id="sym-1018851"></a>

## ContentBrowserInstanceUtils::SetSearchAssetPaths

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 172 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetSearchAssetPaths(const FName & InstanceName,const bool bInSearchAssetPaths,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015864)

Комментарий исходника

```
Sets whether we are allowed to search asset paths (instead of asset name only)
@param InstanceName Instance name of the content browser to be modified
@param bInSearchAssetPaths True to search asset paths
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018852"></a>

## ContentBrowserInstanceUtils::GetSearchCollections

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 177 · prototype

```
UE_API bool ContentBrowserInstanceUtils::GetSearchCollections(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015865)

Комментарий исходника

```
Gets whether we are allowed to search for collection names
@param InstanceName Instance name of the content browser
```

<a id="sym-1018853"></a>

## ContentBrowserInstanceUtils::SetSearchCollections

Source/Editor/ContentBrowser/Public/ContentBrowserInstanceUtils.h, строка 184 · prototype

```
UE_API void ContentBrowserInstanceUtils::SetSearchCollections(const FName & InstanceName,const bool bInSearchCollections,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015866)

Комментарий исходника

```
Sets whether we are allowed to search for collection names
@param InstanceName Instance name of the content browser to be modified
@param bInSearchCollections True to search for collection names
@param bInSaveConfig True to save the config after modification
```

<a id="sym-1018854"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedObjects

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 78 · function

```
TArray<UObject * > UContentBrowserAssetContextMenuContext::GetSelectedObjects() const
```

Возвращает результат LoadSelectedObjectsIfNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает LoadSelectedObjectsIfNeeded()
```

<a id="sym-1018855"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedObjectsInMemory

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 84 · function

```
TArray<ExpectedAssetType * > UContentBrowserAssetContextMenuContext::GetSelectedObjectsInMemory() const
```

AST · строки 84–102

```
86 Объявляет — TArray<ExpectedAssetType*> Result;
87 Вызывает Result.Reserve(SelectedAssets.Num())
88 Перебор — for (const FAssetData& Asset : SelectedAssets)
90   Если (Asset.IsInstanceOf(ExpectedAssetType::StaticClass()))
92     Если (UObject* AssetObject = Asset.FastGetAsset(false))
94       Если (ExpectedAssetType* AssetObjectTyped = Cast<ExpectedAssetType>(AssetObject))
96         Вызывает Result.Add(AssetObjectTyped)
101 Возвращает Result
```

<a id="sym-1018856"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIfNeeded

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 110 · prototype

```
UE_API TArray<UObject * > UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIfNeeded() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015870)

Комментарий исходника

```
Loads the selected assets (if needed) which is based on AssetViewUtils::LoadAssetsIfNeeded, this exists primarily
for backwards compatability.  Reliance on a black box to determine 'neededness' is not recommended, this function
will likely be deprecated a few versions after GetSelectedObjects.
```

<a id="sym-1018857"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjects

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 116 · function

```
TArray<UObject * > UContentBrowserAssetContextMenuContext::LoadSelectedObjects(TSet<FName> LoadTags) const
```

AST · строки 116–119

```
118 Возвращает LoadSelectedObjects<UObject>(LoadTags)
```

<a id="sym-1018858"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjects

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 125 · function

```
TArray<ExpectedAssetType * > UContentBrowserAssetContextMenuContext::LoadSelectedObjects(TSet<FName> LoadTags={}) const
```

Границы Ctags · строки 125–128

```
127 Возвращает LoadSelectedObjectsIf<ExpectedAssetType>(LoadTags, [](const FAssetData& AssetData){ return true; })
```

<a id="sym-1018859"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjects::__anonb030ae790102

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 127 · function

```
UContentBrowserAssetContextMenuContext::LoadSelectedObjects::__anonb030ae790102(const FAssetData& AssetData)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает true
```

<a id="sym-1018860"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIf

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 134 · function

```
TArray<ExpectedAssetType * > UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIf(TFunctionRef<bool (const FAssetData & AssetData)> PredicateFilter) const
```

AST · строки 134–137

```
136 Возвращает LoadSelectedObjectsIf<ExpectedAssetType>({}, PredicateFilter)
```

<a id="sym-1018861"></a>

## UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIf

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 143 · function

```
TArray<ExpectedAssetType * > UContentBrowserAssetContextMenuContext::LoadSelectedObjectsIf(TSet<FName> LoadTags,TFunctionRef<bool (const FAssetData & AssetData)> PredicateFilter) const
```

AST · строки 143–164

```
145 Объявляет — TArray<ExpectedAssetType*> Result;
146 Вызывает Result.Reserve(SelectedAssets.Num())
147 Перебор — for (const FAssetData& Asset : SelectedAssets)
149   Если (Asset.IsInstanceOf(ExpectedAssetType::StaticClass()))
151     Если (PredicateFilter(Asset))
153       Если (UObject* AssetObject = Asset.GetAsset(LoadTags))
155         Если (ExpectedAssetType* AssetObjectTyped = Cast<ExpectedAssetType>(AssetObject))
157           Вызывает Result.Add(AssetObjectTyped)
163 Возвращает Result
```

<a id="sym-1018862"></a>

## UContentBrowserAssetContextMenuContext::LoadFirstSelectedObject

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 170 · function

```
ExpectedAssetType * UContentBrowserAssetContextMenuContext::LoadFirstSelectedObject(const TSet<FName> & LoadTags={}) const
```

AST · строки 170–184

```
172 Перебор — for (const FAssetData& Asset : SelectedAssets)
174   Если (Asset.IsInstanceOf(ExpectedAssetType::StaticClass()))
176     Если (ExpectedAssetType* ExpectedType = Cast<ExpectedAssetType>(Asset.GetAsset(LoadTags)))
178       Возвращает ExpectedType
183 Возвращает nullptr
```

<a id="sym-1018863"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetsOfType

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 189 · prototype

```
UE_API TArray<FAssetData> UContentBrowserAssetContextMenuContext::GetSelectedAssetsOfType(const UClass * AssetClass,EIncludeSubclasses IncludeSubclasses=EIncludeSubclasses::Yes) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015871)

Комментарий исходника

```
Returns a filtered array of assets that are of the desired class and potentially any subclasses.
```

<a id="sym-1018864"></a>

## UContentBrowserAssetContextMenuContext::GetSingleSelectedAssetOfType

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 196 · prototype

```
UE_API const FAssetData * UContentBrowserAssetContextMenuContext::GetSingleSelectedAssetOfType(const UClass * AssetClass,EIncludeSubclasses IncludeSubclasses=EIncludeSubclasses::Yes) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015874)

Комментарий исходника

```
Sometimes you want to write actions that will only operate on a singular selected asset, in those cases you
can use the following function which will only return a live ptr if it's an instance of that asset type, and
only one thing is selected.
```

<a id="sym-1018865"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 202 · function

```
TArray<TSoftObjectPtr<ExpectedAssetType>> UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects(EIncludeSubclasses IncludeSubclasses=EIncludeSubclasses::Yes) const
```

AST · строки 202–222

```
204 Объявляет — TArray<TSoftObjectPtr<ExpectedAssetType>> Result;
205 Вызывает Result.Reserve(SelectedAssets.Num())
206 Если (IncludeSubclasses == EIncludeSubclasses::Yes)
208   Вызывает Algo::TransformIf(SelectedAssets, Result, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf(ExpectedAssetType::StaticClass()); }, [](const FAssetData& AssetData) { return TSoftObjectPtr<ExpectedAssetType>(AssetData.ToSoftObjectPath()); } )
213 Иначе
215   Вызывает Algo::TransformIf(SelectedAssets, Result, [](const FAssetData& AssetData) { return AssetData.GetClass() == ExpectedAssetType::StaticClass(); }, [](const FAssetData& AssetData) { return TSoftObjectPtr<ExpectedAssetType>(AssetData.ToSoftObjectPath()); } )
221 Возвращает Result
```

<a id="sym-1018866"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790202

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 209 · function

```
UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790202(const FAssetData& AssetData)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает AssetData.IsInstanceOf(ExpectedAssetType::StaticClass())
```

<a id="sym-1018867"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790302

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 210 · function

```
UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790302(const FAssetData& AssetData)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает TSoftObjectPtr<ExpectedAssetType>(AssetData.ToSoftObjectPath())
```

<a id="sym-1018868"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790402

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 216 · function

```
UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790402(const FAssetData& AssetData)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает AssetData.GetClass() == ExpectedAssetType::StaticClass()
```

<a id="sym-1018869"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790502

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 217 · function

```
UContentBrowserAssetContextMenuContext::GetSelectedAssetSoftObjects::__anonb030ae790502(const FAssetData& AssetData)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает TSoftObjectPtr<ExpectedAssetType>(AssetData.ToSoftObjectPath())
```

<a id="sym-1018870"></a>

## UContentBrowserAssetContextMenuContext::GetSelectedItems

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 225 · prototype

```
UE_API const TArray<FContentBrowserItem> & UContentBrowserAssetContextMenuContext::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015875)

Комментарий исходника

```
Read-only access to the list of currently selected items
```

<a id="sym-1018871"></a>

## UContentBrowserAssetContextMenuContext::FindContextWithAssets

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 232 · function

```
const UContentBrowserAssetContextMenuContext * UContentBrowserAssetContextMenuContext::FindContextWithAssets(const MenuOrSectionType & MenuOrSection)
```

AST · строки 232–241

```
234 Объявляет — const UContentBrowserAssetContextMenuContext* Context = MenuOrSection.template FindContext<UContentBrowserAssetContextMenuContext>();
235 Если (!Context || Context->SelectedAssets.IsEmpty())
237   Возвращает nullptr
240 Возвращает Context
```

<a id="sym-1018872"></a>

## UContentBrowserAssetContextMenuContext::GetNumAssetsSelected

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 244 · function

```
int32 UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(const MenuOrSectionType & MenuOrSection)
```

AST · строки 244–251

```
246 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuOrSection))
248   Возвращает Context->SelectedAssets.Num()
250 Возвращает 0
```

<a id="sym-1018873"></a>

## UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 254 · function

```
ExpectedType * UContentBrowserAssetContextMenuContext::LoadSingleSelectedAsset(const MenuOrSectionType & MenuOrSection)
```

AST · строки 254–264

```
256 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuOrSection))
258   Если (ensure(Context->SelectedAssets.Num() == 1))
260     Возвращает Cast<ExpectedType>(Context->SelectedAssets[0].GetAsset())
263 Возвращает nullptr
```

<a id="sym-1018874"></a>

## UContentBrowserFolderContext::GetSelectedPackagePaths

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 322 · function

```
const TArray<FString> & UContentBrowserFolderContext::GetSelectedPackagePaths() const
```

Границы Ctags · строки 322–322

```
322 Возвращает SelectedPackagePaths
```

<a id="sym-1018875"></a>

## UContentBrowserToolbarMenuContext::GetCurrentPath

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 341 · prototype

```
UE_API FName UContentBrowserToolbarMenuContext::GetCurrentPath() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015868)

<a id="sym-1018876"></a>

## UContentBrowserToolbarMenuContext::CanWriteToCurrentPath

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 343 · prototype

```
UE_API bool UContentBrowserToolbarMenuContext::CanWriteToCurrentPath() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015869)

<a id="sym-1018877"></a>

## UE::ContentBrowser::ExtendToolMenu_AssetContextMenu

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 354 · prototype

```
UToolMenu * UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015877)

<a id="sym-1018878"></a>

## UE::ContentBrowser::ExtendToolMenu_AssetContextMenu

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 355 · prototype

```
UToolMenu * UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(TSoftClassPtr<UObject> AssetSoftClass)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015878)

<a id="sym-1018879"></a>

## UE::ContentBrowser::ExtendToolMenu_AssetContextMenus

Source/Editor/ContentBrowser/Public/ContentBrowserMenuContexts.h, строка 356 · prototype

```
TArray<UToolMenu * > UE::ContentBrowser::ExtendToolMenu_AssetContextMenus(TConstArrayView<UClass * > AssetClasses)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015876)

<a id="sym-1018880"></a>

## FAssetViewExtraStateGenerator::FAssetViewExtraStateGenerator

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 35 · function

```
FAssetViewExtraStateGenerator::FAssetViewExtraStateGenerator(FOnGenerateAssetViewExtraStateIndicators InIconGenerator,FOnGenerateAssetViewExtraStateIndicators InToolTipGenerator)
```

AST · строки 35–39

```
36 Инициализирует — : IconGenerator(MoveTemp(InIconGenerator)) , ToolTipGenerator(MoveTemp(InToolTipGenerator)) , Handle(FDelegateHandle::GenerateNewHandle)
39 Пустое тело функции.
```

<a id="sym-1018881"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 114 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFilterChanged,const FARFilter &,bool)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterChanged,const FARFilter &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018882"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 116 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSearchBoxChanged,const FText &,bool)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSearchBoxChanged,const FText &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018883"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 118 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetSelectionChanged,const TArray<FAssetData> &,bool)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetSelectionChanged,const TArray<FAssetData> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1018884"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 120 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSourcesViewChanged,bool)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourcesViewChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018885"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 122 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetPathChanged,const FString &)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPathChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018886"></a>

## FContentBrowserModule::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 124 · prototype

```
FContentBrowserModule::DECLARE_DELEGATE_OneParam(FAddPathViewPluginFilters,TArray<TSharedRef<FContentBrowserPluginFilter>> &)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (FAddPathViewPluginFilters,TArray<TSharedRef<FContentBrowserPluginFilter>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018887"></a>

## FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 126 · prototype

```
FContentBrowserModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnContentBrowserSettingChanged,FName)
```

Явное объявление · строки 126–126

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentBrowserSettingChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018888"></a>

## FContentBrowserModule::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 128 · prototype

```
FContentBrowserModule::DECLARE_DELEGATE_OneParam(FDefaultSelectedPathsDelegate,TArray<FName> &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FDefaultSelectedPathsDelegate,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018889"></a>

## FContentBrowserModule::DECLARE_DELEGATE_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 130 · prototype

```
FContentBrowserModule::DECLARE_DELEGATE_OneParam(FDefaultPathsToExpandDelegate,TArray<FName> &)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (FDefaultPathsToExpandDelegate,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1018890"></a>

## FContentBrowserModule::DECLARE_DELEGATE_RetVal

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 132 · prototype

```
FContentBrowserModule::DECLARE_DELEGATE_RetVal(TSharedPtr<IContentBrowserViewExtender>,FCreateViewExtender)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IContentBrowserViewExtender>,FCreateViewExtender). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1018891"></a>

## FContentBrowserModule::StartupModule

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 137 · prototype

```
void FContentBrowserModule::StartupModule()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015896)

Комментарий исходника

```
Called right after the plugin DLL has been loaded and the plugin object has been created
```

<a id="sym-1018892"></a>

## FContentBrowserModule::ShutdownModule

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 142 · prototype

```
void FContentBrowserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015897)

Комментарий исходника

```
Called before the plugin is unloaded, right before the plugin object is destroyed.
```

<a id="sym-1018893"></a>

## FContentBrowserModule::Get

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 145 · prototype

```
IContentBrowserSingleton & FContentBrowserModule::Get() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015898)

Комментарий исходника

```
Gets the content browser singleton
```

<a id="sym-1018894"></a>

## FContentBrowserModule::AddAssetViewExtraStateGenerator

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 152 · prototype

```
FDelegateHandle FContentBrowserModule::AddAssetViewExtraStateGenerator(const FAssetViewExtraStateGenerator & Generator)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015902)

Комментарий исходника

```
Add a generator to add extra state functionality to the content browser's assets.
@param Generator the delegates that add functionality. 
@return FDelegateHandle the handle to the extra state generator.
```

<a id="sym-1018895"></a>

## FContentBrowserModule::RemoveAssetViewExtraStateGenerator

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 158 · prototype

```
void FContentBrowserModule::RemoveAssetViewExtraStateGenerator(const FDelegateHandle & GeneratorHandle)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015903)

Комментарий исходника

```
Remove an asset view extra state generator.
@param GeneratorHandle the extra state generator's handle.
```

<a id="sym-1018896"></a>

## FContentBrowserModule::GetAllAssetContextMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 161 · function

```
TArray<FContentBrowserMenuExtender_SelectedPaths> & FContentBrowserModule::GetAllAssetContextMenuExtenders()
```

Границы Ctags · строки 161–161

```
161 Возвращает AssetContextMenuExtenders
```

<a id="sym-1018897"></a>

## FContentBrowserModule::GetAllPathViewContextMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 162 · function

```
TArray<FContentBrowserMenuExtender_SelectedPaths> & FContentBrowserModule::GetAllPathViewContextMenuExtenders()
```

Границы Ctags · строки 162–162

```
162 Возвращает PathViewContextMenuExtenders
```

<a id="sym-1018898"></a>

## FContentBrowserModule::GetAllCollectionListContextMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 163 · function

```
TArray<FContentBrowserMenuExtender> & FContentBrowserModule::GetAllCollectionListContextMenuExtenders()
```

Границы Ctags · строки 163–163

```
163 Возвращает CollectionListContextMenuExtenders
```

<a id="sym-1018899"></a>

## FContentBrowserModule::GetAllCollectionViewContextMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 164 · function

```
TArray<FContentBrowserMenuExtender> & FContentBrowserModule::GetAllCollectionViewContextMenuExtenders()
```

Границы Ctags · строки 164–164

```
164 Возвращает CollectionViewContextMenuExtenders
```

<a id="sym-1018900"></a>

## FContentBrowserModule::GetAllAssetViewContextMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 165 · function

```
TArray<FContentBrowserMenuExtender_SelectedAssets> & FContentBrowserModule::GetAllAssetViewContextMenuExtenders()
```

Границы Ctags · строки 165–165

```
165 Возвращает AssetViewContextMenuExtenders
```

<a id="sym-1018901"></a>

## FContentBrowserModule::GetAllAssetViewViewMenuExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 166 · function

```
TArray<FContentBrowserMenuExtender> & FContentBrowserModule::GetAllAssetViewViewMenuExtenders()
```

Границы Ctags · строки 166–166

```
166 Возвращает AssetViewViewMenuExtenders
```

<a id="sym-1018902"></a>

## FContentBrowserModule::GetAllPathViewStateIconGenerators

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 167 · function

```
TArray<FPathViewStateIconGenerator> & FContentBrowserModule::GetAllPathViewStateIconGenerators()
```

Границы Ctags · строки 167–167

```
167 Возвращает PathViewStateIconGenerators
```

<a id="sym-1018903"></a>

## FContentBrowserModule::GetAllContentBrowserCommandExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 170 · function

```
TArray<FContentBrowserCommandExtender> & FContentBrowserModule::GetAllContentBrowserCommandExtenders()
```

Границы Ctags · строки 170–170

```
170 Возвращает ContentBrowserCommandExtenders
```

<a id="sym-1018904"></a>

## FContentBrowserModule::GetAllAssetViewExtraStateGenerators

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 173 · function

```
const TArray<FAssetViewExtraStateGenerator> & FContentBrowserModule::GetAllAssetViewExtraStateGenerators()
```

Границы Ctags · строки 173–173

```
173 Возвращает AssetViewExtraStateGenerators
```

<a id="sym-1018905"></a>

## FContentBrowserModule::GetAssetViewDragAndDropExtenders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 176 · function

```
TArray<FAssetViewDragAndDropExtender> & FContentBrowserModule::GetAssetViewDragAndDropExtenders()
```

Границы Ctags · строки 176–176

```
176 Возвращает AssetViewDragAndDropExtenders
```

<a id="sym-1018906"></a>

## FContentBrowserModule::GetAddPathViewPluginFilters

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 179 · function

```
TArray<FAddPathViewPluginFilters> & FContentBrowserModule::GetAddPathViewPluginFilters()
```

Границы Ctags · строки 179–179

```
179 Возвращает PathViewPluginFilters
```

<a id="sym-1018907"></a>

## FContentBrowserModule::GetAllItemDataAttributeDelegates

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 184 · function

```
FContentBrowserModule::GetAllItemDataAttributeDelegates()
```

Границы Ctags · строки 184–184

```
184 Возвращает ItemDataAttributeDelegates
```

<a id="sym-1018908"></a>

## FContentBrowserModule::SetContentBrowserViewExtender

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 188 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void FContentBrowserModule::SetContentBrowserViewExtender(const FCreateViewExtender & InCreateViewExtender)
```

Комментарий исходника

```
Register a delegate that creates a custom view that can show up inside SAssetView in the Content Browser
```

<a id="sym-1018909"></a>

## FContentBrowserModule::GetContentBrowserViewExtender

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 190 · prototype

```
FCreateViewExtender FContentBrowserModule::GetContentBrowserViewExtender()
```

[Разбор связанной реализации](symbols-1016.md#sym-1015900)

Комментарий исходника

```
Get the currently registered custom view
```

<a id="sym-1018910"></a>

## FContentBrowserModule::GetOnFilterChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 193 · function

```
FOnFilterChanged & FContentBrowserModule::GetOnFilterChanged()
```

Границы Ctags · строки 193–193

```
193 Возвращает OnFilterChanged
```

<a id="sym-1018911"></a>

## FContentBrowserModule::GetOnSearchBoxChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 194 · function

```
FOnSearchBoxChanged & FContentBrowserModule::GetOnSearchBoxChanged()
```

Границы Ctags · строки 194–194

```
194 Возвращает OnSearchBoxChanged
```

<a id="sym-1018912"></a>

## FContentBrowserModule::GetOnAssetSelectionChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 195 · function

```
FOnAssetSelectionChanged & FContentBrowserModule::GetOnAssetSelectionChanged()
```

Границы Ctags · строки 195–195

```
195 Возвращает OnAssetSelectionChanged
```

<a id="sym-1018913"></a>

## FContentBrowserModule::GetOnSourcesViewChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 196 · function

```
FOnSourcesViewChanged & FContentBrowserModule::GetOnSourcesViewChanged()
```

Границы Ctags · строки 196–196

```
196 Возвращает OnSourcesViewChanged
```

<a id="sym-1018914"></a>

## FContentBrowserModule::GetOnAssetPathChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 197 · function

```
FOnAssetPathChanged & FContentBrowserModule::GetOnAssetPathChanged()
```

Границы Ctags · строки 197–197

```
197 Возвращает OnAssetPathChanged
```

<a id="sym-1018915"></a>

## FContentBrowserModule::GetOnContentBrowserSettingChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 198 · function

```
FOnContentBrowserSettingChanged & FContentBrowserModule::GetOnContentBrowserSettingChanged()
```

Границы Ctags · строки 198–198

```
198 Возвращает OnContentBrowserSettingChanged
```

<a id="sym-1018916"></a>

## FContentBrowserModule::GetOnDeleteFolders

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 199 · function

```
FOnDeleteFolders & FContentBrowserModule::GetOnDeleteFolders()
```

Границы Ctags · строки 199–199

```
199 Возвращает OnDeleteFolders
```

<a id="sym-1018917"></a>

## FContentBrowserModule::GetOnContentBrowserCanShowSetAssetAccessMenu

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 200 · function

```
FOnContentBrowserCanShowSetAssetAccessMenu & FContentBrowserModule::GetOnContentBrowserCanShowSetAssetAccessMenu()
```

Границы Ctags · строки 200–200

```
200 Возвращает OnContentBrowserCanShowSetAssetAccessMenu
```

<a id="sym-1018918"></a>

## FContentBrowserModule::GetDefaultSelectedPathsDelegate

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 203 · function

```
FDefaultSelectedPathsDelegate & FContentBrowserModule::GetDefaultSelectedPathsDelegate()
```

Границы Ctags · строки 203–203

```
203 Возвращает DefaultSelectedPathsDelegate
```

<a id="sym-1018919"></a>

## FContentBrowserModule::GetDefaultPathsToExpandDelegate

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 206 · function

```
FDefaultPathsToExpandDelegate & FContentBrowserModule::GetDefaultPathsToExpandDelegate()
```

Границы Ctags · строки 206–206

```
206 Возвращает DefaultPathsToExpandDelegate
```

<a id="sym-1018920"></a>

## FContentBrowserModule::GetRecentlyOpenedAssets

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 208 · prototype

```
FMainMRUFavoritesList * FContentBrowserModule::GetRecentlyOpenedAssets() const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015901)

<a id="sym-1018921"></a>

## FContentBrowserModule::RegisterDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 212 · prototype

```
void FContentBrowserModule::RegisterDynamicTagAssetClass(const FTopLevelAssetPath & InClassPathName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015906)

<a id="sym-1018922"></a>

## FContentBrowserModule::UnregisterDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 213 · prototype

```
void FContentBrowserModule::UnregisterDynamicTagAssetClass(const FTopLevelAssetPath & InClassPathName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015907)

<a id="sym-1018923"></a>

## FContentBrowserModule::IsDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 214 · prototype

```
bool FContentBrowserModule::IsDynamicTagAssetClass(const FTopLevelAssetPath & InClassPathName) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015908)

<a id="sym-1018924"></a>

## FContentBrowserModule::AddDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 217 · function

```
void FContentBrowserModule::AddDynamicTagAssetClass(const FName & InName)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1018925"></a>

## FContentBrowserModule::RemoveDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 219 · function

```
void FContentBrowserModule::RemoveDynamicTagAssetClass(const FName & InName)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1018926"></a>

## FContentBrowserModule::IsDynamicTagAssetClass

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 221 · function

```
bool FContentBrowserModule::IsDynamicTagAssetClass(const FName & InName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–221

```
221 Возвращает false
```

<a id="sym-1018927"></a>

## FContentBrowserModule::GetOnSetFolderColor

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 223 · function

```
FOnSetFolderColor & FContentBrowserModule::GetOnSetFolderColor()
```

Границы Ctags · строки 223–226

```
225 Возвращает OnSetFolderColor
```

<a id="sym-1018928"></a>

## FContentBrowserModule::RegisterWizard

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 238 · prototype

```
void FContentBrowserModule::RegisterWizard(const FWizard & InWizard)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015910)

<a id="sym-1018929"></a>

## FContentBrowserModule::UnregisterWizard

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 239 · prototype

```
void FContentBrowserModule::UnregisterWizard(const FName WizardIdentifier)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015911)

<a id="sym-1018930"></a>

## FContentBrowserModule::GetWizards

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 240 · prototype

```
const TArray<FWizard> & FContentBrowserModule::GetWizards() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1018931"></a>

## FContentBrowserModule::RegisterAssetSearchOverride

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 245 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.8,"Asset Search Override is experimental.")bool FContentBrowserModule::RegisterAssetSearchOverride(TUniquePtr<UE::Editor::ContentBrowser::Extension::IAssetSearchOverride> && InOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018932"></a>

## FContentBrowserModule::UnregisterAssetSearchOverride

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 250 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.8,"Asset Search Override is experimental.")void FContentBrowserModule::UnregisterAssetSearchOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1018933"></a>

## FContentBrowserModule::GetActiveAssetSearchOverride

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 255 · prototype

```
FContentBrowserModule::GetActiveAssetSearchOverride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1018934"></a>

## FContentBrowserModule::ContentBrowserSettingChanged

Source/Editor/ContentBrowser/Public/ContentBrowserModule.h, строка 262 · prototype

```
void FContentBrowserModule::ContentBrowserSettingChanged(FName InName)
```

[Разбор связанной реализации](symbols-1016.md#sym-1015905)

Комментарий исходника

```
Handle changes to content browser settings
```

<a id="sym-1018935"></a>

## FContentBrowserPluginFilter::GetName

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 24 · prototype

```
FString FContentBrowserPluginFilter::GetName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018936"></a>

## FContentBrowserPluginFilter::GetDisplayName

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 27 · prototype

```
FText FContentBrowserPluginFilter::GetDisplayName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018937"></a>

## FContentBrowserPluginFilter::GetToolTipText

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 30 · prototype

```
FText FContentBrowserPluginFilter::GetToolTipText() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018938"></a>

## FContentBrowserPluginFilter::GetColor

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 33 · function

```
FLinearColor FContentBrowserPluginFilter::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.6f, 0.6f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FLinearColor(0.6f, 0.6f, 0.6f, 1)
```

<a id="sym-1018939"></a>

## FContentBrowserPluginFilter::GetIconName

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 36 · function

```
FName FContentBrowserPluginFilter::GetIconName() const
```

AST · строки 36–36

```
36 Возвращает NAME_None
```

<a id="sym-1018940"></a>

## FContentBrowserPluginFilter::IsInverseFilter

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 39 · function

```
bool FContentBrowserPluginFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1018941"></a>

## FContentBrowserPluginFilter::ActiveStateChanged

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 42 · function

```
void FContentBrowserPluginFilter::ActiveStateChanged(bool bActive)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1018942"></a>

## FContentBrowserPluginFilter::SaveSettings

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 45 · function

```
void FContentBrowserPluginFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1018943"></a>

## FContentBrowserPluginFilter::LoadSettings

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 48 · function

```
void FContentBrowserPluginFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1018944"></a>

## FContentBrowserPluginFilter::SetActive

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 51 · function

```
void FContentBrowserPluginFilter::SetActive(bool bInActive)
```

Передаёт управление SetActiveEvent.Broadcast с аргументами bInActive. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает SetActiveEvent.Broadcast(bInActive)
```

<a id="sym-1018945"></a>

## FContentBrowserPluginFilter::DECLARE_DERIVED_EVENT

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 54 · prototype

```
FContentBrowserPluginFilter::DECLARE_DERIVED_EVENT(FContentBrowserPluginFilter,IFilter<FPluginFilterType>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1018946"></a>

## FContentBrowserPluginFilter::OnChanged

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 55 · function

```
FChangedEvent & FContentBrowserPluginFilter::OnChanged()
```

Границы Ctags · строки 55–55

```
55 Возвращает ChangedEvent
```

<a id="sym-1018947"></a>

## FContentBrowserPluginFilter::BroadcastChangedEvent

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 58 · function

```
void FContentBrowserPluginFilter::BroadcastChangedEvent() const
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1018948"></a>

## FContentBrowserPluginFilter::DECLARE_EVENT_OneParam

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 64 · prototype

```
FContentBrowserPluginFilter::DECLARE_EVENT_OneParam(FContentBrowserPluginFilter,FSetActiveEvent,bool)
```

Явное объявление · строки 64–64

```
Объявляет событие. Аргументы объявления — (FContentBrowserPluginFilter,FSetActiveEvent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1018949"></a>

## FContentBrowserPluginFilter_ContentOnlyPlugins::GetName

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 72 · function

```
FString FContentBrowserPluginFilter_ContentOnlyPlugins::GetName() const
```

Возвращает результат TEXT с аргументами "Content Only Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает TEXT("Content Only Plugins")
```

<a id="sym-1018950"></a>

## FContentBrowserPluginFilter_ContentOnlyPlugins::GetDisplayName

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 73 · function

```
FText FContentBrowserPluginFilter_ContentOnlyPlugins::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ContentBrowserPluginFilter_ContentOnlyPlugins", "Content Only Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает LOCTEXT("ContentBrowserPluginFilter_ContentOnlyPlugins", "Content Only Plugins")
```

<a id="sym-1018951"></a>

## FContentBrowserPluginFilter_ContentOnlyPlugins::GetToolTipText

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 74 · function

```
FText FContentBrowserPluginFilter_ContentOnlyPlugins::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ContentBrowserPluginFilter_ContentOnlyPluginsTooltip", "Show Content Only Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает LOCTEXT("ContentBrowserPluginFilter_ContentOnlyPluginsTooltip", "Show Content Only Plugins")
```

<a id="sym-1018952"></a>

## FContentBrowserPluginFilter_ContentOnlyPlugins::PassesFilter

Source/Editor/ContentBrowser/Public/ContentBrowserPluginFilters.h, строка 77 · prototype

```
bool FContentBrowserPluginFilter_ContentOnlyPlugins::PassesFilter(FPluginFilterType InItem) const
```

[Разбор связанной реализации](symbols-1016.md#sym-1015917)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-1018953"></a>

## UE::Telemetry::ContentBrowser::FBackendFilterTelemetry::FBackendFilterTelemetry

Source/Editor/ContentBrowser/Public/ContentBrowserTelemetry.h, строка 18 · function

```
UE::Telemetry::ContentBrowser::FBackendFilterTelemetry::FBackendFilterTelemetry(FGuid InViewCorrelationGuid,FGuid InFilterSessionCorrelationGuid)
```

AST · строки 18–22

```
19 Инициализирует — : ViewCorrelationGuid(InViewCorrelationGuid) , FilterSessionCorrelationGuid(InFilterSessionCorrelationGuid)
21 Пустое тело функции.
```

<a id="sym-1018954"></a>

## UE::Telemetry::ContentBrowser::FFrontendFilterTelemetry::FFrontendFilterTelemetry

Source/Editor/ContentBrowser/Public/ContentBrowserTelemetry.h, строка 42 · function

```
UE::Telemetry::ContentBrowser::FFrontendFilterTelemetry::FFrontendFilterTelemetry()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1018955"></a>

## UE::Telemetry::ContentBrowser::FFrontendFilterTelemetry::FFrontendFilterTelemetry

Source/Editor/ContentBrowser/Public/ContentBrowserTelemetry.h, строка 46 · function

```
UE::Telemetry::ContentBrowser::FFrontendFilterTelemetry::FFrontendFilterTelemetry(FGuid InViewCorrelationGuid,FGuid InFilterSessionCorrelationGuid)
```

AST · строки 46–50

```
47 Инициализирует — : ViewCorrelationGuid(InViewCorrelationGuid) , FilterSessionCorrelationGuid(InFilterSessionCorrelationGuid)
49 Пустое тело функции.
```

<a id="sym-1018956"></a>

## UE::Editor::ContentBrowser::IContentSource::~IContentSource

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 45 · prototype

```
UE::Editor::ContentBrowser::IContentSource::~IContentSource()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018957"></a>

## UE::Editor::ContentBrowser::IContentSource::GetName

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 48 · prototype

```
FName UE::Editor::ContentBrowser::IContentSource::GetName()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018958"></a>

## UE::Editor::ContentBrowser::IContentSource::GetDisplayName

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 51 · prototype

```
FText UE::Editor::ContentBrowser::IContentSource::GetDisplayName()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018959"></a>

## UE::Editor::ContentBrowser::IContentSource::GetIcon

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 54 · prototype

```
FSlateIcon UE::Editor::ContentBrowser::IContentSource::GetIcon()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018960"></a>

## UE::Editor::ContentBrowser::IContentSource::GetAssetViewInitParams

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 57 · prototype

```
void UE::Editor::ContentBrowser::IContentSource::GetAssetViewInitParams(FTableViewerInitParams & OutInitParams)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018961"></a>

## UE::Editor::ContentBrowser::IContentSource::OnContentSourceEnabled

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 60 · function

```
void UE::Editor::ContentBrowser::IContentSource::OnContentSourceEnabled()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1018962"></a>

## UE::Editor::ContentBrowser::IContentSource::OnContentSourceDisabled

Source/Editor/ContentBrowser/Public/ContentSources/IContentSource.h, строка 63 · function

```
void UE::Editor::ContentBrowser::IContentSource::OnContentSourceDisabled()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1018963"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 15 · prototype

```
UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FContentBrowserItem & FolderItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018964"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 19 · prototype

```
UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FContentBrowserItemPath & FolderPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018965"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 23 · prototype

```
UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(const FName & FolderPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018966"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 27 · prototype

```
UE_EXPERIMENTAL (5.8,"The Content Browser extension utils are experimental hooks that may be removed in the future")void UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor(const FName & FolderPath,const FLinearColor & FolderColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018967"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 31 · prototype

```
UE_EXPERIMENTAL (5.8,"The Content Browser extension utils are experimental hooks that may be removed in the future")bool UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(const FContentBrowserItemPath & ItemPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018968"></a>

## UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserExtensionUtils.h, строка 35 · prototype

```
UE_EXPERIMENTAL (5.8,"The Content Browser extension utils are experimental hooks that may be removed in the future")void UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite(const FString & FolderPath,bool bIsFavorite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1018969"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ICBSearchOverrideInstance

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 24 · prototype

```
UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ICBSearchOverrideInstance()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016337)

<a id="sym-1018970"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::~ICBSearchOverrideInstance

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 25 · prototype

```
UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::~ICBSearchOverrideInstance()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016338)

<a id="sym-1018971"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsOverrideActive

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 27 · prototype

```
bool UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsOverrideActive() const
```

[Разбор связанной реализации](symbols-1017.md#sym-1016339)

<a id="sym-1018972"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ToggleOverride

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 28 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::ToggleOverride()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016340)

<a id="sym-1018973"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SetUserSearching

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 34 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SetUserSearching(bool bIsSearching)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016341)

Комментарий исходника

```
Call from the override to notify the Content Browser to update the asset view's user-searching state.
Pass true when a search is in progress, false when results are cleared.
```

<a id="sym-1018974"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::RequestQuickFrontendListRefresh

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 40 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::RequestQuickFrontendListRefresh()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016342)

Комментарий исходника

```
Call from the override to trigger a quick frontend list refresh on the asset view.
Use this when the search query changes so the filter pipeline re-runs immediately.
```

<a id="sym-1018975"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetOverrideModeToggleWidget

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 42 · prototype

```
TSharedRef<class SWidget> UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetOverrideModeToggleWidget()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018976"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnSearchTextChanged

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 45 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnSearchTextChanged(const FText & NewText)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018977"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnSearchTextCommitted

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 48 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnSearchTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018978"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnItemsAvailable

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 55 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnItemsAvailable(TArrayView<const TSharedPtr<FAssetViewItem>> Items)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018979"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SortItemList

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 57 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::SortItemList(TArrayView<TSharedPtr<FAssetViewItem>> Items)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018980"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsSortOverridden

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 63 · function

```
bool UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::IsSortOverridden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1018981"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::HasPendingResults

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 69 · function

```
bool UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::HasPendingResults() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1018982"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::PublishResults

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 75 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::PublishResults(TArrayView<TSharedPtr<FAssetViewItem>> Items)
```

[Разбор связанной реализации](symbols-1017.md#sym-1016343)

Комментарий исходника

```
Call when results are ready. The asset view will inject these items into the
visible set on the next tick.
```

<a id="sym-1018983"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetInternalApi

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 78 · prototype

```
class:FInternalApiWrapper & UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::GetInternalApi()
```

[Разбор связанной реализации](symbols-1017.md#sym-1016344)

Комментарий исходника

```
Private API for ContentBrowser internals.
```

<a id="sym-1018984"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnFilteringResetImplementation

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 88 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnFilteringResetImplementation()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018985"></a>

## UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnAllKnownItemsAvailableImplementation

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 93 · prototype

```
void UE::Editor::ContentBrowser::Extension::ICBSearchOverrideInstance::OnAllKnownItemsAvailableImplementation()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018986"></a>

## UE::Editor::ContentBrowser::Extension::IAssetSearchOverride::~IAssetSearchOverride

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 108 · prototype

```
UE::Editor::ContentBrowser::Extension::IAssetSearchOverride::~IAssetSearchOverride()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018987"></a>

## UE::Editor::ContentBrowser::Extension::IAssetSearchOverride::MakePerViewOverride

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserSearchOverride.h, строка 110 · prototype

```
TSharedRef<ICBSearchOverrideInstance> UE::Editor::ContentBrowser::Extension::IAssetSearchOverride::MakePerViewOverride() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018988"></a>

## IContentBrowserViewExtender::CreateView

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 20 · prototype

```
TSharedRef<SWidget> IContentBrowserViewExtender::CreateView(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018989"></a>

## IContentBrowserViewExtender::~IContentBrowserViewExtender

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 22 · prototype

```
IContentBrowserViewExtender::~IContentBrowserViewExtender()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1018990"></a>

## IContentBrowserViewExtender::OnItemListChanged

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 25 · prototype

```
void IContentBrowserViewExtender::OnItemListChanged(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018991"></a>

## IContentBrowserViewExtender::OnSelectionChanged

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 29 · prototype

```
FOnSelectionChanged & IContentBrowserViewExtender::OnSelectionChanged()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018992"></a>

## IContentBrowserViewExtender::OnItemScrolledIntoView

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 33 · prototype

```
FOnItemScrolledIntoView & IContentBrowserViewExtender::OnItemScrolledIntoView()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018993"></a>

## IContentBrowserViewExtender::OnItemDoubleClicked

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 37 · prototype

```
FOnMouseButtonClick & IContentBrowserViewExtender::OnItemDoubleClicked()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018994"></a>

## IContentBrowserViewExtender::OnContextMenuOpened

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 40 · prototype

```
FOnContextMenuOpening & IContentBrowserViewExtender::OnContextMenuOpened()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018995"></a>

## IContentBrowserViewExtender::GetSelectedItems

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 43 · prototype

```
TArray<TSharedPtr<FAssetViewItem>> IContentBrowserViewExtender::GetSelectedItems()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018996"></a>

## IContentBrowserViewExtender::SetSelection

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 46 · prototype

```
void IContentBrowserViewExtender::SetSelection(const TSharedPtr<FAssetViewItem> & Item,bool bSelected,const ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018997"></a>

## IContentBrowserViewExtender::ClearSelection

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 49 · prototype

```
void IContentBrowserViewExtender::ClearSelection()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018998"></a>

## IContentBrowserViewExtender::FocusList

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 52 · prototype

```
void IContentBrowserViewExtender::FocusList()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1018999"></a>

## IContentBrowserViewExtender::RequestScrollIntoView

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 55 · prototype

```
void IContentBrowserViewExtender::RequestScrollIntoView(const TSharedPtr<FAssetViewItem> & Item)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1019000"></a>

## IContentBrowserViewExtender::IsRightClickScrolling

Source/Editor/ContentBrowser/Public/Experimental/ContentBrowserViewExtender.h, строка 58 · prototype

```
bool IContentBrowserViewExtender::IsRightClickScrolling()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

